//! Opening, looking and listing, on every file system that the test machine offers through its temporary folder.
#![allow(clippy::disallowed_methods)]

use phclean_platform::*;
use phclean_testkit::{Area, link_dir, link_file, meta};
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io::Read;

fn list(folder: &Folder) -> BTreeMap<OsString, Meta> {
    let mut all = BTreeMap::new();
    folder.entries(&mut |e| all.insert(e.name, e.meta).is_none()).unwrap();
    all
}

#[test]
fn listing_and_looking_agree() {
    let area = Area::new(None).unwrap();
    for (name, size) in [("empty", 0), ("small", 5), ("big", 300_000), ("ü 漢字 % $(x) 'q'", 1), ("-rf", 2)] {
        area.file(name, &vec![7; size]).unwrap();
    }
    area.dir("folder").unwrap();
    link_dir(&area.path("folder").unwrap(), &area.path("link").unwrap()).unwrap();
    let folder = Folder::open(area.root()).unwrap();
    let all = list(&folder);
    assert_eq!(all.len(), 8, "{:?}", all.keys()); // with the marker
    for (name, listed) in &all {
        let looked = folder.look(name).unwrap();
        // Windows may write the times and sizes of open or new files to the list later, so only the lasting facts are compared there.
        assert_eq!(listed.snapshot.identity, looked.snapshot.identity, "{name:?}");
        assert_eq!(listed.snapshot.kind, looked.snapshot.kind, "{name:?}");
        assert!(!listed.cloud_only && listed.mine);
        if listed.snapshot.kind == Kind::File {
            assert_eq!(listed.snapshot, looked.snapshot, "{name:?}");
            assert_eq!(looked.links, 1);
        }
    }
    assert_eq!(all[OsStr::new("big")].snapshot.size, 300_000);
    assert!(all[OsStr::new("big")].on_disk >= 300_000);
    assert_eq!(all[OsStr::new("folder")].snapshot.kind, Kind::Folder);
    assert_eq!(all[OsStr::new("link")].snapshot.kind, Kind::Link);
    // The same handle can be read again and sees new files.
    area.file("later", b"").unwrap();
    assert_eq!(list(&folder).len(), 9);
    // Reading stops when asked.
    let mut seen = 0;
    folder
        .entries(&mut |_| {
            seen += 1;
            seen < 3
        })
        .unwrap();
    assert_eq!(seen, 3);
}

#[test]
fn links_are_never_followed() {
    let area = Area::new(None).unwrap();
    area.file("real/inner/a", b"x").unwrap();
    let (real, link) = (area.path("real").unwrap(), area.path("link").unwrap());
    link_dir(&real, &link).unwrap();
    let root = Folder::open(area.root()).unwrap();
    assert_eq!(root.child(OsStr::new("link")).err(), Some(Problem::Link));
    assert_eq!(Folder::open(&link).err(), Some(Problem::Link));
    assert_eq!(Folder::open(&link.join("inner")).err(), Some(Problem::Link));
    if link_file(&real.join("inner/a"), &area.path("file link").unwrap()).is_ok() {
        assert_eq!(root.open_file(OsStr::new("file link")).err(), Some(Problem::Link));
        assert_eq!(root.look(OsStr::new("file link")).unwrap().snapshot.kind, Kind::Link);
    }
}

#[test]
fn only_plain_names_and_full_paths() {
    let area = Area::new(None).unwrap();
    area.file("a/b", b"x").unwrap();
    let root = Folder::open(area.root()).unwrap();
    for name in ["", ".", "..", "a/b", "a/", "/", "a\0"] {
        assert_eq!(root.look(OsStr::new(name)).err(), Some(Problem::InvalidName), "{name:?}");
        assert_eq!(root.child(OsStr::new(name)).err(), Some(Problem::InvalidName), "{name:?}");
    }
    assert_eq!(Folder::open("relative".as_ref()).err(), Some(Problem::InvalidName));
    assert_eq!(Folder::open(&area.root().join("..")).err(), Some(Problem::InvalidName));
    assert_eq!(root.look(OsStr::new("missing")).err(), Some(Problem::NotFound));
    assert_eq!(root.child(OsStr::new("missing")).err(), Some(Problem::NotFound));
    assert_eq!(root.child(OsStr::new("a")).unwrap().open_file(OsStr::new("b")).unwrap().1.snapshot.size, 1);
    assert!(root.child(OsStr::new("a")).unwrap().child(OsStr::new("b")).is_err());
    assert_eq!(root.open_file(OsStr::new("a")).err(), Some(Problem::InvalidName));
}

#[test]
fn reads_content_through_the_folder() {
    let area = Area::new(None).unwrap();
    area.file("a", b"hello").unwrap();
    let (mut file, meta) = Folder::open(area.root()).unwrap().open_file(OsStr::new("a")).unwrap();
    let mut text = String::new();
    file.read_to_string(&mut text).unwrap();
    assert_eq!((text.as_str(), meta.snapshot.size), ("hello", 5));
}

#[test]
fn hard_links_have_one_identity() {
    let area = Area::new(None).unwrap();
    let a = area.file("a", b"x").unwrap();
    let b = area.path("b").unwrap();
    std::fs::hard_link(&a, &b).unwrap();
    assert_eq!(meta(&a).snapshot, meta(&b).snapshot);
    assert_eq!(meta(&a).links, 2);
    assert_ne!(meta(&area.file("c", b"x").unwrap()).snapshot.identity, meta(&a).snapshot.identity);
}

#[test]
fn the_way_to_a_folder() {
    let area = Area::new(None).unwrap();
    let deep = area.dir("a/b").unwrap();
    let steps = Folder::open_all(&deep, Purpose::Receive).unwrap();
    assert_eq!(steps.last().unwrap().path, deep);
    for s in &steps {
        assert_eq!(s.identity, Folder::open(&s.path).unwrap().identity().unwrap());
    }
}

#[test]
fn very_long_paths() {
    let area = Area::new(None).unwrap();
    // Built one level at a time: some systems refuse such a path in one piece.
    let mut path = area.root().to_path_buf();
    for _ in 0..8 {
        path.push("n".repeat(100));
    }
    let made = std::fs::create_dir_all(&path);
    if cfg!(windows) && made.is_err() {
        return; // long paths can be switched off there
    }
    made.unwrap();
    std::fs::write(path.join("a"), b"x").unwrap();
    assert_eq!(Folder::open(&path).unwrap().look(OsStr::new("a")).unwrap().snapshot.size, 1);
}

#[test]
fn volumes_and_programs() {
    let area = Area::new(None).unwrap();
    let facts = Folder::open(area.root()).unwrap().volume_facts().unwrap();
    assert!(!facts.read_only && !facts.file_system.is_empty(), "{facts:?}");
    assert_eq!(facts.reach, Reach::Local, "{facts:?}");
    for v in volumes() {
        assert!((1..=8).contains(&v.workers()) && v.available <= v.total, "{v:?}");
    }
    let running = Running::now();
    let me = std::env::current_exe().unwrap();
    assert!(running.is_known() && running.has(&me.file_name().unwrap().to_string_lossy()));
    assert!(!running.has("phclean does not exist"));
}
