//! P4-02, P4-03 and P4-06: the Trash of each system.
//!
//! On Windows and macOS this needs `--real-trash yes`, because the system offers only one Trash per user.
//! It is meant for throwaway computers and touches only entries that it made itself.

use crate::area::Area;
use crate::folder::Folder;
use crate::report::Report;
use std::fs;
use std::path::Path;

type Any = Box<dyn std::error::Error>;

#[cfg(target_os = "linux")]
pub fn run(at: Option<&Path>, _real: bool, _expect: &str, title: &str) -> Result<bool, Any> {
    use crate::trash::linux::Trash;
    use std::ffi::OsStr;
    use std::os::unix::fs::PermissionsExt;
    let mut report = Report::new(format!("P4-06 Trash, {title}"));
    let area = Area::new(at)?;
    let data = area.dir("data home")?;
    let user = rustix::process::getuid().as_raw();

    // The area stands for the top of a volume, so nothing is written outside it.
    let volume = area.dir("volume")?;
    for (label, trash) in [("home Trash", Trash::home(&data)?), ("Trash of a volume", Trash::volume(&volume, user)?)] {
        let base = if label == "home Trash" { "files" } else { "volume/files" };
        let mut names: Vec<String> = ["plain.txt", "a b%20c.txt", "new\nline", "ünï 🗑️", ".hidden"].map(String::from).into();
        names.push("x".repeat(255));
        let mut ok = 0;
        for name in &names {
            let path = area.file(Path::new(base).join(name), name.as_bytes())?;
            trash.put(&path)?;
            let listed = trash.list()?;
            let entry = listed.iter().find(|t| t.place == path);
            let gone = !path.exists();
            if let Some(entry) = entry
                && gone
                && !entry.date.is_empty()
            {
                trash.restore(entry)?;
                ok += u32::from(fs::read(&path)? == name.as_bytes());
            }
        }
        report.check(
            ok as usize == names.len() && trash.list()?.is_empty(),
            format!("Put, list, put back: {label}"),
            format!("{ok} of {} names, including long and odd ones", names.len()),
        );

        // The same name three times, and a taken place.
        let path = area.path(Path::new(base).join("same"))?;
        for i in 0..3 {
            fs::write(&path, i.to_string())?;
            trash.put(&path)?;
        }
        fs::write(&path, "new file")?;
        let entries = trash.list()?;
        let refused = trash.restore(&entries[0]).map_err(|e| e.to_string());
        let kept = fs::read(&path)? == b"new file" && trash.list()?.len() == 3;
        report.check(
            refused == Err("Exists".into()) && kept,
            format!("Put back where a new file is: {label}"),
            format!("{refused:?}, nothing overwritten, 3 entries kept"),
        );
    }

    // A bundle.
    let trash = Trash::home(&data)?;
    for i in 0..10_000 {
        area.file(format!("PhClean 2026-12-25 14.30/{}/{i}", i / 100), b"")?;
    }
    let started = std::time::Instant::now();
    trash.put(&area.path("PhClean 2026-12-25 14.30")?)?;
    report.check(true, "Bundle with 10,000 files", format!("{:.1} ms", started.elapsed().as_secs_f64() * 1e3));

    // Traps in the Trash folder of a volume.
    let trap = area.dir("trap")?;
    let outside = area.dir("outside")?;
    std::os::unix::fs::symlink(&outside, trap.join(".Trash"))?;
    let chosen = Trash::volume(&trap, user)?;
    report.check(chosen.root == trap.join(format!(".Trash-{user}")), "The shared folder \".Trash\" is a link", "not used, the own folder is used");
    let loose = area.dir("loose")?;
    fs::create_dir(loose.join(".Trash"))?;
    let chosen = Trash::volume(&loose, user)?;
    report.check(chosen.root == loose.join(format!(".Trash-{user}")), "\".Trash\" without the sticky bit", "not used, the own folder is used");
    fs::set_permissions(loose.join(".Trash"), fs::Permissions::from_mode(0o1777))?;
    let chosen = Trash::volume(&loose, user)?;
    report.check(chosen.root.starts_with(loose.join(".Trash")), "\".Trash\" with the sticky bit", "used, with one folder for each user");
    let bad = area.dir("bad")?;
    std::os::unix::fs::symlink(&outside, bad.join(format!(".Trash-{user}")))?;
    let refused = Trash::volume(&bad, user).map(|_| ()).map_err(|e| e.to_string());
    report.check(refused.is_err(), "The own Trash folder is a link", format!("{refused:?}"));
    // An entry that points out of its volume.
    let volume_trash = Trash::volume(&volume, user)?;
    let before = volume_trash.list()?.len();
    fs::write(volume_trash.root.join("info/evil.trashinfo"), "[Trash Info]\nPath=../outside/x\nDeletionDate=2026-12-25T00:00:00\n")?;
    fs::write(volume_trash.root.join("files/evil"), "x")?;
    report.check(volume_trash.list()?.len() == before, "Entry with \"..\" in its place", "ignored");

    // Other programs, with the same made-up home Trash.
    let path = area.file("files/from gio.txt", b"gio")?;
    match std::process::Command::new("gio").arg("trash").arg(&path).env("XDG_DATA_HOME", &data).output() {
        Ok(o) if o.status.success() => {
            let entry = trash.list()?.into_iter().find(|t| t.place == path);
            let back = entry.as_ref().map(|e| trash.restore(e).is_ok() && path.exists());
            report.check(back == Some(true), "File that GNOME's tool \"gio\" put in the Trash", "listed and put back");
        }
        Ok(o) => report.note("File that \"gio\" put in the Trash", String::from_utf8_lossy(&o.stderr).trim().to_string()),
        Err(_) => report.not_run("File that \"gio\" put in the Trash", "gio is not installed here"),
    }
    drop(Folder::open(area.root())?.item(OsStr::new("files")));
    Ok(report.finish())
}

#[cfg(target_os = "macos")]
pub fn run(at: Option<&Path>, real: bool, _expect: &str, title: &str) -> Result<bool, Any> {
    use crate::folder::move_checked;
    use crate::trash::macos::put;
    use std::os::unix::fs::MetadataExt;
    if !real {
        return Err("needs --real-trash yes, on a throwaway computer".into());
    }
    let mut report = Report::new(format!("P4-03, P4-06 Trash, {title}"));
    let area = Area::new(at)?;
    let mut mine = Vec::new();
    for i in 0..10_000 {
        area.file(format!("PhClean 2026-12-25 14.30/{}/{i}", i / 100), b"x")?;
    }
    for (label, name) in [("One file", "one.txt"), ("A file with the same name again", "one.txt"), ("Bundle with 10,000 files", "PhClean 2026-12-25 14.30")] {
        let path = area.path(name)?;
        if name == "one.txt" {
            fs::write(&path, label)?;
        }
        let before = fs::symlink_metadata(&path)?;
        let started = std::time::Instant::now();
        match put(&path) {
            Ok(place) => {
                let time = started.elapsed().as_secs_f64() * 1e3;
                let after = fs::symlink_metadata(&place);
                let same = after.as_ref().is_ok_and(|a| a.ino() == before.ino() && a.dev() == before.dev());
                report.check(
                    same && !path.exists(),
                    label,
                    format!("in {} as {:?}, same identity: {same}, {time:.0} ms", shorten(&place), place.file_name().unwrap()),
                );
                mine.push((place, path, before));
            }
            Err(e) => {
                report.check(path.exists(), label, format!("refused and left in place: {e}"));
            }
        }
    }
    // Put back, last first, so that both files with the same name are tried.
    for (place, path, before) in mine.iter().rev() {
        let by_number = Path::new("/.vol").join(before.dev().to_string()).join(before.ino().to_string());
        report
            .note("Found again by its number alone", format!("{:?}", fs::symlink_metadata(&by_number).map(|m| m.ino() == before.ino()).map_err(|e| e.kind())));
        let result = Folder::open(place.parent().unwrap()).and_then(|bin| {
            let name = place.file_name().unwrap();
            let stamp = bin.item(name)?.stamp();
            move_checked(&bin, name, &stamp, &Folder::open(path.parent().unwrap())?, path.file_name().unwrap())
        });
        if result == Err(crate::folder::Refusal::NoSafeMove) {
            let kept = place.exists() && !path.exists();
            report.check(kept, "Put back on a volume without a safe move", "refused, the file stays in the Trash. PhClean must not clean here");
            continue;
        }
        let taken = path.file_name().unwrap() == "one.txt" && result == Err(crate::folder::Refusal::Exists);
        report.check(
            result.is_ok() || taken,
            format!("Put back {:?} from {}", path.file_name().unwrap(), shorten(place)),
            format!("{result:?}{}", if taken { ", the first copy is already back and is not overwritten" } else { "" }),
        );
        if taken {
            let bin = Folder::open(place.parent().unwrap())?;
            let name = place.file_name().unwrap();
            move_checked(&bin, name, &bin.item(name)?.stamp(), &Folder::open(area.root())?, "second copy".as_ref())?;
        }
    }
    if let Some((place, ..)) = mine.first() {
        let list = fs::read_dir(place.parent().unwrap()).map(|l| l.count()).map_err(|e| e.to_string());
        report.note("List the Trash folder", format!("{list:?} entries, without a question from macOS"));
    }
    let locked = area.file("locked.txt", b"x")?;
    std::process::Command::new("chflags").arg("uchg").arg(&locked).status()?;
    let result = put(&locked);
    let place = result.clone().unwrap_or(locked.clone());
    std::process::Command::new("chflags").arg("nouchg").arg(&place).status()?;
    report.check(place.exists(), "File that is locked in Finder", format!("{:?}", result.as_ref().map(|p| shorten(p))));
    if place != locked {
        fs::rename(&place, &locked)?;
    }
    Ok(report.finish())
}

/// Hides the name of the user.
#[cfg(target_os = "macos")]
fn shorten(place: &Path) -> String {
    let folder = place.parent().unwrap_or(place).display().to_string();
    match std::env::var("HOME") {
        Ok(home) => folder.replace(&home, "~"),
        Err(_) => folder,
    }
}

#[cfg(windows)]
pub fn run(at: Option<&Path>, real: bool, expect: &str, title: &str) -> Result<bool, Any> {
    use crate::folder::Stamp;
    use crate::trash::windows as bin;
    use std::path::PathBuf;
    if !real {
        return Err("needs --real-trash yes, on a throwaway computer".into());
    }
    let mut report = Report::new(format!("P4-02, P4-06 Recycle Bin, {title}"));
    bin::start()?;
    let area = Area::new(at)?;
    let stamp = |p: &Path| -> Option<Stamp> { Folder::open(p.parent()?).ok()?.item(p.file_name()?).ok().map(|i| i.stamp()) };
    let calls: [(&str, fn(&Path) -> windows::core::Result<PathBuf>); 3] = [
        ("RecycleItem", |p| bin::recycle_item(p, 0)),
        ("IFileOperation with guard", |p| bin::file_operation(p, true)),
        ("IFileOperation without guard", |p| bin::file_operation(p, false)),
    ];
    // "big" is larger than what the test volume allows in its bin.
    let big: u64 = std::env::var("PHCLEAN_POC_BIG_MB").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    for (call, put) in calls {
        // Only the first call is part of the design. The others show why.
        let chosen = call == "RecycleItem";
        let mut cases = vec![("one file", "one.txt"), ("folder with 2,000 files", "PhClean 2026-12-25 14.30")];
        if big > 0 {
            cases.push(("file larger than the bin", "big.bin"));
            cases.push(("folder larger than the bin", "big folder"));
        }
        for (what, name) in cases {
            let path = area.path(format!("{}/{name}", call.replace(' ', "-")))?;
            fs::create_dir_all(path.parent().unwrap())?;
            match name {
                "one.txt" => fs::write(&path, b"made up")?,
                "big.bin" => fs::File::create(&path)?.set_len(big * 1_000_000)?,
                "big folder" => {
                    fs::create_dir(&path)?;
                    for i in 0..10 {
                        fs::File::create(path.join(i.to_string()))?.set_len(big * 100_000)?;
                    }
                }
                _ => {
                    for i in 0..2_000 {
                        area.file(path.join(format!("{}/{i}", i / 100)), b"x")?;
                    }
                }
            }
            let before = stamp(&path);
            let started = std::time::Instant::now();
            let result = put(&path);
            let time = started.elapsed().as_secs_f64() * 1e3;
            let case = format!("{call}: {what}");
            let answer = match &result {
                Ok(_) => "accepted".to_string(),
                Err(e) => format!("{:08X} {}", e.code().0, e.message().trim()),
            };
            let still = path.exists();
            let place = result.ok().filter(|p| p.exists());
            let same = place.as_ref().is_some_and(|p| stamp(p).zip(before).is_some_and(|(a, b)| a.same_item(&b)));
            let (state, safe) = match (still, &place) {
                (true, _) => ("left in place", true),
                (false, Some(_)) => ("in the bin", true),
                (false, None) => ("**deleted for good**", false),
            };
            // "The parameter is incorrect" would be a mistake of this test, not a refusal by Windows.
            let safe = safe && !answer.starts_with("80070057");
            let wanted = if expect == "refuse" || name.starts_with("big") { still } else { place.is_some() };
            let text = format!("{state}, same identity: {same}, answer: {answer}, {time:.0} ms");
            if chosen {
                report.check(safe && wanted, case, text);
            } else {
                report.note(case, text);
            }
            // List and put back.
            if let Some(place) = place {
                let entries = bin::list()?;
                let entry = entries.iter().find(|e| e.now_at.as_os_str().eq_ignore_ascii_case(place.as_os_str()));
                match entry {
                    Some(e) => {
                        let from_ok = Path::new(&e.from).as_os_str().eq_ignore_ascii_case(path.parent().unwrap().as_os_str());
                        let back = bin::restore(e, path.parent().unwrap(), name);
                        // The number of a file is not stable on FAT volumes, so size, time and kind decide here.
                        let same = stamp(&path).zip(before).is_some_and(|(a, b)| (a.size, a.modified, a.kind) == (b.size, b.modified, b.kind));
                        report.check(
                            back.is_ok() && same && from_ok,
                            format!("{call}: list and put back {what}"),
                            format!(
                                "listed as {:?} with the right folder: {from_ok}, put back: {:?}, same size and time: {same}",
                                e.name,
                                back.map_err(|e| e.message())
                            ),
                        );
                        let left = bin::list()?.iter().any(|e| e.now_at == place);
                        report.check(!left, format!("{call}: entry is gone afterwards"), format!("{}", !left));
                    }
                    None => report.check(false, format!("{call}: list {what}"), "not in the list"),
                }
            }
        }
    }
    if big > 0 {
        // The bin holds 50 MB here. Does a new item push out an older one?
        let mut places = Vec::new();
        for name in ["older", "newer"] {
            let path = area.path(name)?;
            fs::File::create(&path)?.set_len(30_000_000)?;
            places.push(bin::recycle_item(&path, 0).map_err(|e| e.message()));
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
        let still: Vec<bool> = places.iter().map(|p| p.as_ref().is_ok_and(|p| p.exists())).collect();
        report.note("Two items of 30 MB in a bin that holds 50 MB", format!("older still in the bin: {}, newer in the bin: {}", still[0], still[1]));
    }
    Ok(report.finish())
}
