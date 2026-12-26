//! An open folder in which files can change. The only place with calls that move, create or remove something.

use crate::fence;
use phclean_platform::{Folder, Kind, Meta, Problem, Purpose, Result, Snapshot};
use phclean_safety::{Allowed, Returnable};
use std::ffi::{OsStr, OsString};
use std::ops::Deref;
use std::path::{Path, PathBuf};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix as system;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;

enum Held<'a> {
    Own(Folder),
    Lent(&'a Folder),
}

/// Folders inside each other that PhClean deletes from the Trash. Deeper ones stay, and the system can still empty its Trash.
const LEVELS: u32 = 200;

pub struct Dir<'a> {
    folder: Held<'a>,
    path: PathBuf,
}

impl Deref for Dir<'_> {
    type Target = Folder;
    fn deref(&self) -> &Folder {
        match &self.folder {
            Held::Own(f) => f,
            Held::Lent(f) => f,
        }
    }
}

impl Dir<'static> {
    /// Opens one of PhClean's own folders or a Trash folder. User folders come only through `Allowed` or `Returnable`.
    pub fn open(path: &Path) -> Result<Dir<'static>> {
        fence::check(path)?;
        let mut steps = Folder::open_all(path, Purpose::Receive)?;
        let last = steps.pop().ok_or(Problem::InvalidName)?;
        Ok(Dir { folder: Held::Own(last.folder), path: last.path })
    }

    /// The same, and creates missing folders, readable only by the user.
    pub fn open_or_create(path: &Path) -> Result<Dir<'static>> {
        match Dir::open(path) {
            Err(Problem::NotFound) => {
                let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return Err(Problem::InvalidName) };
                match Dir::open_or_create(parent)?.create(name) {
                    Err(Problem::Exists) => Dir::open(path),
                    other => other,
                }
            }
            other => other,
        }
    }
}

impl<'a> Dir<'a> {
    pub fn of(allowed: &'a Allowed) -> Result<Dir<'a>> {
        fence::check(allowed.path())?;
        Ok(Dir { folder: Held::Lent(allowed.folder()), path: allowed.path().parent().unwrap_or(Path::new("")).to_path_buf() })
    }

    pub fn back(to: &'a Returnable) -> Result<Dir<'a>> {
        fence::check(to.path())?;
        Ok(Dir { folder: Held::Lent(to.folder()), path: to.path().to_path_buf() })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Creates a folder and opens it. Fails if the name is taken. The new folder is on the disk before anything moves into it.
    pub fn create(&self, name: &OsStr) -> Result<Dir<'static>> {
        let path = self.path.join(name);
        fence::check(&path)?;
        let folder = system::create(self, name)?;
        self.sync(false)?;
        Ok(Dir { folder: Held::Own(folder), path })
    }

    pub fn dir(&self, name: &OsStr) -> Result<Dir<'static>> {
        let path = self.path.join(name);
        fence::check(&path)?;
        Ok(Dir { folder: Held::Own(self.enter(name, Purpose::Receive, false)?), path })
    }

    /// Waits until the names in this folder are safe from a power cut.
    /// `whole_disk` also empties the cache of the disk itself, where the system offers that. Once for each batch is enough.
    pub fn sync(&self, whole_disk: bool) -> Result<()> {
        system::sync(self, whole_disk)
    }

    /// Moves an item into another folder, if it still is the item that was planned. Never overwrites, never leaves the volume.
    pub fn move_to(&self, name: &OsStr, planned: &Snapshot, to: &Dir, new_name: &OsStr) -> Result<()> {
        fence::check(&self.path)?;
        fence::check(&to.path)?;
        let item = system::Item::open(self, name)?;
        let now = item.meta().snapshot;
        if now.kind == Kind::Link || planned.kind == Kind::Link {
            return Err(Problem::Link);
        }
        if now != *planned {
            return Err(Problem::Changed);
        }
        fence::moment("move");
        item.rename(self, name, to, new_name)?;
        // Between the look and the move, another program could have put a different file at this place.
        // On FAT volumes a file gets a new number when it moves. There, Windows is asked again through the handle that moved.
        let moved = system::Item::open(to, new_name)?;
        if moved.meta().snapshot.identity == item.now()?.snapshot.identity {
            return Ok(());
        }
        fence::moment("back");
        match moved.rename(to, new_name, self, name) {
            Ok(()) => Err(Problem::SwappedAndPutBack),
            Err(_) => Err(Problem::SwappedAndKept),
        }
    }

    /// Deletes one file for good, if it still is the expected one.
    pub fn delete_file(&self, name: &OsStr, expected: &Snapshot) -> Result<()> {
        fence::check(&self.path)?;
        let now = self.look(name)?;
        if now.snapshot.kind != Kind::File {
            return Err(Problem::Link);
        }
        if now.snapshot != *expected {
            return Err(Problem::Changed);
        }
        system::delete(self, name, &now)
    }

    pub fn delete_empty_folder(&self, name: &OsStr) -> Result<()> {
        fence::check(&self.path)?;
        let now = self.look(name)?;
        if now.snapshot.kind != Kind::Folder {
            return Err(Problem::Link);
        }
        system::delete(self, name, &now)
    }

    /// Deletes an item of the Trash with everything in it. A link is deleted itself, never what it leads to.
    pub fn delete_all(&self, name: &OsStr) -> Result<()> {
        self.delete_levels(name, LEVELS)
    }

    /// Every level needs memory and an open folder, and a Mac gives a program only 256 of those.
    fn delete_levels(&self, name: &OsStr, levels: u32) -> Result<()> {
        fence::check(&self.path)?;
        let now = self.look(name)?;
        if now.snapshot.kind == Kind::Folder {
            let levels = levels.checked_sub(1).ok_or(Problem::InvalidName)?;
            let inner = self.dir(name)?;
            let mut names: Vec<OsString> = Vec::new();
            inner.entries(&mut |e| {
                names.push(e.name);
                true
            })?;
            for n in names {
                inner.delete_levels(&n, levels)?;
            }
        }
        system::delete(self, name, &now)
    }

    /// Writes a small new file of PhClean's own. Fails if the name is taken.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn write_new(&self, name: &OsStr, content: &[u8]) -> Result<()> {
        use std::io::Write;
        fence::check(&self.path)?;
        let mut file = system::new_file(self, name)?;
        file.write_all(content)?;
        file.sync_all()?;
        Ok(())
    }
}

/// True if this can be the planned item after a move or a restart.
/// The number of the device changes at a restart, and on FAT volumes the number of the file changes with a move.
pub fn is_still(now: &Meta, planned: &Snapshot, has_lasting_numbers: bool) -> bool {
    let n = &now.snapshot;
    n.kind == planned.kind && n.size == planned.size && n.modified == planned.modified && (!has_lasting_numbers || n.identity.number == planned.identity.number)
}

/// FAT volumes have no lasting file numbers.
pub fn has_lasting_numbers(folder: &Folder) -> bool {
    folder.volume_facts().is_ok_and(|f| !f.file_system.to_lowercase().contains("fat") && f.file_system != "msdos")
}

#[cfg(test)]
mod tests {
    use super::*;
    use phclean_testkit::{Area, link_dir, snapshot};
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    fn open(area: &Area, name: &str) -> Dir<'static> {
        Dir::open(&area.dir(name).unwrap()).unwrap()
    }

    #[test]
    fn moves_only_the_planned_file_and_never_overwrites() {
        let area = Area::new(None).unwrap();
        let (from, to) = (open(&area, "from"), open(&area, "to"));
        let a = area.file("from/a", b"a").unwrap();
        let planned = snapshot(&a);
        area.file("to/taken", b"taken").unwrap();
        assert_eq!(from.move_to("a".as_ref(), &planned, &to, "taken".as_ref()), Err(Problem::Exists));
        fs::write(&a, "bb").unwrap();
        assert_eq!(from.move_to("a".as_ref(), &planned, &to, "a".as_ref()), Err(Problem::Changed));
        from.move_to("a".as_ref(), &snapshot(&a), &to, "a".as_ref()).unwrap();
        assert_eq!(from.move_to("a".as_ref(), &planned, &to, "b".as_ref()), Err(Problem::NotFound));
        assert_eq!(fs::read(area.root().join("to/taken")).unwrap(), b"taken");
        for bad in ["../x", "a/b", "..", ""] {
            assert!(to.move_to("a".as_ref(), &snapshot(&area.root().join("to/a")), &from, bad.as_ref()).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_link_is_neither_moved_nor_followed() {
        let area = Area::new(None).unwrap();
        let (from, to) = (open(&area, "from"), open(&area, "to"));
        let precious = area.file("precious/keep", b"keep").unwrap();
        let link = area.path("from/link").unwrap();
        link_dir(precious.parent().unwrap(), &link).unwrap();
        let planned = from.look("link".as_ref()).unwrap().snapshot;
        assert_eq!(from.move_to("link".as_ref(), &planned, &to, "x".as_ref()), Err(Problem::Link));
        // Also when the plan had a real file there, or the other way round.
        let file = snapshot(&area.file("from/file", b"file").unwrap());
        assert_eq!(from.move_to("link".as_ref(), &file, &to, "x".as_ref()), Err(Problem::Link));
        assert_eq!(from.move_to("file".as_ref(), &planned, &to, "x".as_ref()), Err(Problem::Link));
        assert!(from.delete_file("link".as_ref(), &planned).is_err() && from.delete_empty_folder("link".as_ref()).is_err());
        assert_eq!(Dir::open(&link).err(), Some(Problem::Link));
        // In the Trash, only the link itself goes away.
        area.dir("from/folder").unwrap();
        link_dir(precious.parent().unwrap(), &area.path("from/folder/link").unwrap()).unwrap();
        from.delete_all("folder".as_ref()).unwrap();
        from.delete_all("link".as_ref()).unwrap();
        assert_eq!(fs::read(precious).unwrap(), b"keep");
    }

    /// Another program can nest folders deeper than any path. PhClean must not run out of memory for its steps and end in the middle.
    #[test]
    fn very_deep_folders_stay_in_the_trash() {
        let area = Area::new(None).unwrap();
        let top = open(&area, "a");
        for (name, levels) in [("deep", LEVELS), ("deeper", LEVELS + 1)] {
            let mut inner = top.create(name.as_ref()).unwrap();
            for _ in 1..levels {
                inner = inner.create("d".as_ref()).unwrap();
            }
        }
        assert_eq!(top.delete_all("deep".as_ref()), Ok(()));
        assert_eq!(top.delete_all("deeper".as_ref()), Err(Problem::InvalidName));
        assert_eq!(top.look("deep".as_ref()).err(), Some(Problem::NotFound));
        assert!(top.look("deeper".as_ref()).is_ok());
    }

    /// A restart changes the number of the device, but nothing else of a file.
    #[test]
    fn only_the_same_file_is_still_the_planned_one() {
        let area = Area::new(None).unwrap();
        let dir = open(&area, "a");
        let planned = snapshot(&area.file("a/x", b"x").unwrap());
        let now = dir.look("x".as_ref()).unwrap();
        let with = |change: &dyn Fn(&mut Snapshot)| {
            let mut other = planned;
            change(&mut other);
            [true, false].map(|lasting| is_still(&now, &other, lasting))
        };
        assert_eq!(with(&|_| ()), [true, true]);
        assert_eq!(with(&|p| p.identity.volume += 1), [true, true]);
        assert_eq!(with(&|p| p.identity.number += 1), [false, true]);
        assert_eq!(with(&|p| p.size += 1), [false, false]);
        assert_eq!(with(&|p| p.modified += 1), [false, false]);
        assert_eq!(with(&|p| p.kind = Kind::Folder), [false, false]);
        assert!(has_lasting_numbers(&dir), "the disk of the test computer is not FAT");
    }

    /// Another program swaps the file exactly while it moves. Whatever happens, no file is lost, and success means the right one.
    /// The usual run is short. `PHCLEAN_RACES=100000` is the full test.
    #[test]
    fn a_file_swapped_during_the_move_is_never_lost() {
        let rounds: usize = std::env::var("PHCLEAN_RACES").ok().and_then(|n| n.parse().ok()).unwrap_or(1500);
        let area = Area::new(None).unwrap();
        let (from, to) = (open(&area, "from"), open(&area, "to"));
        area.dir("side").unwrap();
        let [x, new, old] = ["from/x", "side/new", "side/old"].map(|n| area.path(n).unwrap());
        // Both threads wait without sleeping, so that they really start together.
        let gate = AtomicUsize::new(0);
        let meet = |number: usize| {
            gate.fetch_add(1, SeqCst);
            let (mut turns, started) = (0u64, std::time::Instant::now());
            while gate.load(SeqCst) < number * 2 {
                turns += 1;
                if turns > 20_000 {
                    std::thread::yield_now()
                } else {
                    std::hint::spin_loop()
                }
                assert!(turns % 100_000 != 0 || started.elapsed().as_secs() < 60, "the other thread has failed");
            }
        };
        let (mut right, mut swapped, mut refused, mut taken) = (0, 0, 0, 0);
        std::thread::scope(|s| {
            s.spawn(|| {
                for n in 0..rounds {
                    meet(n * 2 + 1);
                    for _ in 0..(n * 7919) % 2048 {
                        std::hint::spin_loop();
                    }
                    // Without the first step there is nothing to swap in: Unix would overwrite, and then the test itself loses a file.
                    if fs::rename(&x, &old).is_ok() {
                        let _ = fs::rename(&new, &x);
                    }
                    meet(n * 2 + 2);
                }
            });
            for n in 0..rounds {
                fs::write(&x, "planned").unwrap();
                fs::write(&new, "precious").unwrap();
                let planned = snapshot(&x);
                meet(n * 2 + 1);
                let result = from.move_to("x".as_ref(), &planned, &to, "x".as_ref());
                meet(n * 2 + 2);
                let arrived = area.root().join("to/x");
                let mut found: Vec<_> = [&x, &new, &old, &arrived].into_iter().filter_map(|p| fs::read(p).ok()).collect();
                found.sort();
                assert_eq!(found, [b"planned".to_vec(), b"precious".to_vec()], "{result:?}");
                match result {
                    // On Windows, the other program can have opened the file before, and then it moves it out of the new folder again.
                    Ok(()) if cfg!(windows) && !arrived.exists() => {
                        assert_eq!(fs::read(&old).unwrap(), b"planned");
                        taken += 1;
                    }
                    Ok(()) => {
                        assert_eq!(fs::read(&arrived).unwrap(), b"planned");
                        right += 1;
                    }
                    Err(Problem::SwappedAndKept | Problem::SwappedAndPutBack) => swapped += 1,
                    Err(_) => refused += 1,
                }
                for p in [&x, &new, &old, &arrived] {
                    let _ = fs::remove_file(p);
                }
            }
        });
        println!("{rounds} rounds: {right} moved, {swapped} swapped and noticed, {refused} refused before the move, {taken} moved on by the other");
    }
}
