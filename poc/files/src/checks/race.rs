//! P4-05: an attacker swaps folders and files for links while PhClean moves them.

use crate::area::{Area, link_dir};
use crate::folder::{Folder, Refusal, move_checked};
use crate::report::Report;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

type Any = Box<dyn std::error::Error>;

#[derive(Default)]
struct Count {
    moved: u64,
    refused: u64,
    put_back: u64,
    kept: u64,
    wrong: u64,
    taken_back: u64,
}

impl Count {
    fn add(&mut self, c: &Count) {
        self.moved += c.moved;
        self.refused += c.refused;
        self.put_back += c.put_back;
        self.kept += c.kept;
        self.wrong += c.wrong;
        self.taken_back += c.taken_back;
    }
}

const ROUND: u64 = 2_000;

pub fn run(at: Option<&Path>, attempts: u64, title: &str) -> Result<bool, Any> {
    let mut report = Report::new(format!("P4-05 Swaps during a move, {title}"));
    for (what, by_path) in
        [("Folder swapped for a link", false), ("File swapped for another file", false), ("Folder swapped for a link, simple move by path", true)]
    {
        let folder_swap = what.starts_with("Folder");
        let n = attempts;
        let started = Instant::now();
        // A round can end with both files in each other's place. New rounds start clean.
        let (mut count, mut swaps) = (Count::default(), 0);
        for _ in 0..n.div_ceil(ROUND) {
            let (c, s) = attack(at, ROUND, folder_swap, by_path)?;
            count.add(&c);
            swaps += s;
        }
        let text = format!(
            "{n} attempts, {swaps} swaps, {} moved, {} refused, {} wrong file put back, {} wrong file kept aside, {} taken away by the attacker, **{} wrong file taken**, {:.0} s",
            count.moved,
            count.refused,
            count.put_back,
            count.kept,
            count.taken_back,
            count.wrong,
            started.elapsed().as_secs_f32()
        );
        if by_path {
            // The control run shows that the attack works at all.
            report.note(format!("Control: {}", what.to_lowercase()), text);
        } else {
            report.check(count.wrong == 0 && swaps > 0 && count.moved > 0, what, text);
        }
    }
    Ok(report.finish())
}

fn attack(at: Option<&Path>, attempts: u64, folder_swap: bool, by_path: bool) -> Result<(Count, u64), Any> {
    let area = Area::new(at)?;
    let tree = area.dir("tree")?;
    let staging_path = area.dir("staging")?;
    area.file("tree/cache/item", b"cache")?;
    let precious = area.file("outside/item", b"PRECIOUS")?;
    let cache = tree.join("cache");
    link_dir(precious.parent().unwrap(), &tree.join("link"))?;
    area.file("tree/decoy", b"DECOY")?;

    let (stop, swaps) = (AtomicBool::new(false), AtomicU64::new(0));
    let n = OsStr::new;
    let root = Folder::open(&tree)?;
    let staging = Folder::open(&staging_path)?;
    let planned = root.child(n("cache"))?.item(n("item"))?.stamp();
    let (away, link, item, decoy, item_away) = (tree.join("away"), tree.join("link"), cache.join("item"), tree.join("decoy"), tree.join("item-away"));

    let count = std::thread::scope(|scope| {
        scope.spawn(|| {
            while !stop.load(Relaxed) {
                let (a, b, aside) = if folder_swap { (&cache, &link, &away) } else { (&item, &decoy, &item_away) };
                if fs::rename(a, aside).is_ok() {
                    // Attacker and mover share a name, so each step is repeated until it works.
                    if fs::rename(b, a).is_ok() {
                        swaps.fetch_add(1, Relaxed);
                        std::hint::spin_loop();
                        while fs::rename(a, b).is_err() && fs::symlink_metadata(a).is_ok() && !stop.load(Relaxed) {}
                    }
                    while fs::rename(aside, a).is_err() && fs::symlink_metadata(aside).is_ok() && !stop.load(Relaxed) {}
                }
            }
        });
        let result = (|| -> Result<Count, Any> {
            let mut count = Count::default();
            for _ in 0..attempts {
                let staged = staging_path.join("staged");
                let mut held = None;
                let outcome = if by_path {
                    // What a simple cleaner does: look at the path, then move the path.
                    match fs::symlink_metadata(&cache) {
                        Ok(m) if m.is_dir() => fs::rename(cache.join("item"), &staged).map_err(|_| Refusal::NotFound),
                        _ => Err(Refusal::Link),
                    }
                } else {
                    root.child(n("cache")).and_then(|folder| {
                        let r = move_checked(&folder, n("item"), &planned, &staging, n("staged"));
                        held = Some(folder);
                        r
                    })
                };
                match outcome {
                    Ok(()) => {
                        // On Windows the attacker's rename can also follow the open file and take it out of the staging folder.
                        let Ok(content) = fs::read(&staged) else {
                            count.taken_back += 1;
                            continue;
                        };
                        if content == b"cache" {
                            count.moved += 1
                        } else {
                            count.wrong += 1
                        }
                        // Put it back where it came from, for the next attempt.
                        if content == b"PRECIOUS" {
                            fs::rename(&staged, &precious)?;
                        } else {
                            // Through handles also in the control run, so that the test cannot damage its own setup.
                            while let Ok(i) = staging.item(n("staged")) {
                                let folder = match held.take() {
                                    Some(folder) => folder,
                                    None => match root.child(n("cache")) {
                                        Ok(folder) => folder,
                                        Err(_) => continue,
                                    },
                                };
                                if staging.rename(n("staged"), &i, &folder, n("item")).is_err() {
                                    held = Some(folder);
                                }
                            }
                        }
                    }
                    Err(Refusal::SwappedAndPutBack) => count.put_back += 1,
                    Err(Refusal::SwappedAndKept) => {
                        count.kept += 1;
                        // Its name is taken by the attacker. Free the staging name again.
                        while staged.exists() && fs::rename(&staged, &decoy).is_err() {}
                    }
                    Err(_) => count.refused += 1,
                }
            }
            Ok(count)
        })();
        stop.store(true, Relaxed);
        result
    })?;
    if fs::read(&precious)? != b"PRECIOUS" {
        return Err("the file outside is not intact".into());
    }
    Ok((count, swaps.load(Relaxed)))
}
