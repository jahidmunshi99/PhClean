//! P4-01: move by open folder handle, on whatever volume `--at` names.

use crate::area::{Area, link_dir, link_file};
use crate::folder::{Folder, Kind, Refusal, move_checked};
use crate::report::Report;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::Path;

type Any = Box<dyn std::error::Error>;

pub fn run(at: Option<&Path>, other: Option<&Path>, title: &str) -> Result<bool, Any> {
    let mut report = Report::new(format!("P4-01 Move by handle, {title}"));
    let area = Area::new(at)?;
    let from_path = area.dir("from")?;
    let staging_path = area.dir("staging")?;
    let from = Folder::open(&from_path)?;
    let staging = Folder::open(&staging_path)?;
    let n = OsStr::new;

    // Plain move.
    let file = area.file("from/plain.txt", b"made up")?;
    let before = from.item(n("plain.txt"))?.stamp();
    let moved = move_checked(&from, n("plain.txt"), &before, &staging, n("1"));
    if moved == Err(Refusal::NoSafeMove) {
        let kept = fs::read(&file)? == b"made up" && staging.item(n("1")).err() == Some(Refusal::NotFound);
        report.check(kept, "The volume has no safe move", "refused, the file stays in its place. PhClean must not clean here".into());
        return Ok(report.finish());
    }
    let after = staging.item(n("1"))?.stamp();
    let same = after == before;
    let alike = (after.size, after.modified, after.kind) == (before.size, before.modified, before.kind);
    let content = fs::read(staging_path.join("1")).unwrap_or_default() == b"made up";
    report.check(moved.is_ok() && alike && content && !file.exists(), "Move a file", format!("{moved:?}, same size and time: {alike}"));
    report.note("The system's number for the file stays the same", same.to_string());

    // A whole folder.
    area.file("from/folder/a/b.txt", b"x")?;
    let before = from.item(n("folder"))?.stamp();
    let moved = move_checked(&from, n("folder"), &before, &staging, n("2"));
    report.check(moved.is_ok() && staging_path.join("2/a/b.txt").exists(), "Move a folder", format!("{moved:?}"));

    // The list of a folder agrees with the items.
    let mut list = Vec::new();
    staging.entries(&mut |e| {
        list.push((e.name.to_string_lossy().into_owned(), e.kind, e.size));
        true
    })?;
    list.sort_by(|a, b| a.0.cmp(&b.0));
    let right = list.len() == 2 && list[0] == ("1".into(), Kind::File, 7) && list[1].1 == Kind::Folder;
    report.check(right, "List a folder", format!("{list:?}"));

    // Never overwrite.
    area.file("from/new.txt", b"new")?;
    area.file("staging/taken", b"old")?;
    let before = from.item(n("new.txt"))?.stamp();
    let moved = move_checked(&from, n("new.txt"), &before, &staging, n("taken"));
    let kept = fs::read(staging_path.join("taken"))? == b"old" && from_path.join("new.txt").exists();
    report.check(moved == Err(Refusal::Exists) && kept, "Target name is taken", format!("{moved:?}, both files unchanged: {kept}"));

    // Changed after the scan.
    let before = from.item(n("new.txt"))?.stamp();
    fs::write(from_path.join("new.txt"), b"longer than before")?;
    let moved = move_checked(&from, n("new.txt"), &before, &staging, n("3"));
    report.check(moved == Err(Refusal::Changed) && from_path.join("new.txt").exists(), "Content changed since the scan", format!("{moved:?}"));

    // Replaced by another file of equal size and time.
    area.file("from/swap", b"one")?;
    let before = from.item(n("swap"))?.stamp();
    area.file("from/other", b"two")?;
    let time = fs::metadata(from_path.join("swap"))?.modified()?;
    fs::File::options().write(true).open(from_path.join("other"))?.set_modified(time)?;
    fs::rename(from_path.join("swap"), from_path.join("swap-old"))?;
    fs::rename(from_path.join("other"), from_path.join("swap"))?;
    let moved = move_checked(&from, n("swap"), &before, &staging, n("4"));
    report.check(moved == Err(Refusal::Changed), "Another file with the same name, size and time", format!("{moved:?}"));

    // Links. Some volumes have none.
    let outside = area.file("outside/precious.txt", b"precious")?;
    let outside_dir = outside.parent().unwrap();
    match link_file(&outside, &from_path.join("link.txt")) {
        Ok(()) => {
            let stamp = from.item(n("link.txt"))?.stamp();
            let moved = move_checked(&from, n("link.txt"), &stamp, &staging, n("5"));
            report.check(stamp.kind == Kind::Link && moved == Err(Refusal::Link), "The item is a link to a file", format!("{:?}, {moved:?}", stamp.kind));
        }
        Err(e) => report.note("The item is a link to a file", format!("this volume or user cannot create one: {e}")),
    }
    match link_dir(outside_dir, &from_path.join("linkdir")) {
        Ok(()) => {
            let one = from.child(n("linkdir")).map(|_| ()).unwrap_err_or();
            let deep = Folder::open(&from_path.join("linkdir")).map(|_| ()).unwrap_err_or();
            report.check(one == "Link" && deep == "Link", "A folder in the path is a link or junction", format!("{one}, {deep}"));
            #[cfg(windows)]
            report.note("The same with OBJ_DONT_REPARSE", from.child_dont_reparse(n("linkdir")).map(|_| ()).unwrap_err_or());
        }
        Err(e) => report.note("A folder in the path is a link or junction", format!("this volume cannot have one: {e}")),
    }

    // The parent folder is replaced while it is open.
    area.file("from/parent/item", b"inside")?;
    let parent = from.child(n("parent"))?;
    let before = parent.item(n("item"))?.stamp();
    fs::rename(from_path.join("parent"), from_path.join("parent-moved"))?;
    area.file("from/parent/item", b"decoy")?;
    let moved = move_checked(&parent, n("item"), &before, &staging, n("6"));
    let right = fs::read(staging_path.join("6")).unwrap_or_default() == b"inside" && from_path.join("parent/item").exists();
    report.check(moved.is_ok() && right, "The parent is replaced while it is open", format!("{moved:?}, took the checked file, not the decoy: {right}"));

    // Names that are easy to mishandle.
    for (label, name) in odd_names() {
        // Written through the handle of the folder, because some names cannot be written as a path.
        let made = create(&from, &from_path, &name);
        if let Err(e) = made {
            report.note(format!("Name: {label}"), format!("this volume refuses the name: {e}"));
            continue;
        }
        let result = from.item(&name).and_then(|i| move_checked(&from, &name, &i.stamp(), &staging, n("odd")));
        let back = staging.item(n("odd")).and_then(|i| staging.rename(n("odd"), &i, &from, &name));
        report.check(result.is_ok() && back.is_ok(), format!("Name: {label}"), format!("away {result:?}, back {back:?}"));
    }
    for bad in ["..", ".", "a/b", ""] {
        let r = from.item(n(bad)).map(|_| ()).unwrap_err_or();
        report.check(r == "Name", format!("Refuse the name {bad:?}"), r);
    }

    // A path much longer than 260 characters.
    let mut deep = Folder::open(&from_path)?;
    for _ in 0..40 {
        deep = deep.create_child(n("a folder with a name of 40 characters ok"))?;
    }
    let inner = deep.create_child(n("last"))?;
    drop(inner);
    let planned = deep.item(n("last"))?.stamp();
    let moved = move_checked(&deep, n("last"), &planned, &staging, n("7"));
    report.check(moved.is_ok(), "Item below a path of 1,600 characters", format!("{moved:?}"));

    // In use.
    area.file("from/open.txt", b"open")?;
    let before = from.item(n("open.txt"))?.stamp();
    let holder = hold(&from_path.join("open.txt"))?;
    let moved = move_checked(&from, n("open.txt"), &before, &staging, n("8"));
    if cfg!(windows) {
        report.check(moved == Err(Refusal::InUse), "Open in a program that does not share it", format!("{moved:?}"));
    } else {
        report.note("Open in another program", format!("{moved:?}, so the file moves and the program keeps it"));
    }
    drop(holder);

    // Hard link and read-only.
    area.file("from/hard", b"hard")?;
    match fs::hard_link(from_path.join("hard"), from_path.join("hard2")) {
        Ok(()) => {
            let before = from.item(n("hard"))?.stamp();
            let moved = move_checked(&from, n("hard"), &before, &staging, n("9"));
            report.check(moved.is_ok() && from_path.join("hard2").exists(), "File with two hard links", format!("{moved:?}, the other name stays"));
        }
        Err(e) => report.note("File with two hard links", format!("this volume has none: {e}")),
    }
    let ro = area.file("from/readonly", b"ro")?;
    let mut rights = fs::metadata(&ro)?.permissions();
    rights.set_readonly(true);
    fs::set_permissions(&ro, rights)?;
    let before = from.item(n("readonly"))?.stamp();
    let moved = move_checked(&from, n("readonly"), &before, &staging, n("10"));
    report.note("Read-only file", format!("{moved:?}"));

    // Another volume.
    if let Some(other) = other {
        let far = Area::new(Some(other))?;
        let target = Folder::open(&far.dir("staging")?)?;
        area.file("from/far", b"far")?;
        let before = from.item(n("far"))?.stamp();
        let moved = move_checked(&from, n("far"), &before, &target, n("far"));
        report.check(moved == Err(Refusal::OtherVolume) && from_path.join("far").exists(), "Move to another volume", format!("{moved:?}"));
    } else {
        report.not_run("Move to another volume", "no second volume was given");
    }
    // The top of a mounted volume, seen from the folder that contains it.
    #[cfg(unix)]
    if let Some(at) = at.map(fs::canonicalize).transpose()? {
        use std::os::unix::fs::MetadataExt;
        if let (Some(up), Some(name)) = (at.parent(), at.file_name())
            && fs::metadata(up)?.dev() != fs::metadata(&at)?.dev()
        {
            let r = Folder::open(up)?.child(name).map(|_| ()).unwrap_err_or();
            report.check(r == "OtherVolume", "Enter a mount point during a scan", r);
        }
    }
    drop((from, staging, parent, deep));
    Ok(report.finish())
}

trait Words {
    fn unwrap_err_or(self) -> String;
}

impl Words for Result<(), Refusal> {
    fn unwrap_err_or(self) -> String {
        match self {
            Ok(()) => "accepted".into(),
            Err(e) => e.to_string(),
        }
    }
}

fn odd_names() -> Vec<(&'static str, OsString)> {
    let mut names: Vec<(&str, OsString)> = vec![
        ("255 characters", "x".repeat(255).into()),
        ("leading dash", "-rf".into()),
        ("right-to-left mark", "photo\u{202e}gnp.exe".into()),
        ("composed and decomposed accents", "e\u{301}é".into()),
        ("emoji", "🗑️".into()),
        ("only spaces", "   ".into()),
        ("space at the end", "end ".into()),
        ("dot at the end", "end.".into()),
        ("device name", "CON".into()),
        ("new line", "a\nb".into()),
        ("quotes and percent", "a'\"%41$(b)`".into()),
    ];
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        names.push(("not valid Unicode", OsString::from_vec(vec![b'a', 0xff, 0xfe])));
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        names.push(("not valid Unicode", OsString::from_wide(&[0x61, 0xd800])));
    }
    names
}

/// Creates a small folder, because `create_child` can write every name the volume accepts.
fn create(folder: &Folder, _path: &Path, name: &OsStr) -> Result<(), Refusal> {
    folder.create_child(name).map(|_| ())
}

fn hold(path: &Path) -> std::io::Result<fs::File> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        fs::File::options().read(true).share_mode(1).open(path)
    }
    #[cfg(unix)]
    fs::File::open(path)
}
