//! Scanning, sizes, duplicates and previews with made-up files.
#![allow(clippy::disallowed_methods)]

use phclean_core::analysis::{Analysis, FileType, MOST_AREAS};
use phclean_core::duplicates::{self, Keep, Options, same_content};
use phclean_core::preview::{Preview, preview};
use phclean_core::scan::*;
use phclean_core::tree::{Id, Tree};
use phclean_platform::{Kind, Problem};
use phclean_safety::{Policy, Reason};
use phclean_testkit::*;
use proptest::prelude::*;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn look(root: &Path) -> Scan {
    scan_with(&[root.to_path_buf()], &Exclusions::default(), &Control::default(), 4, usize::MAX)
}

fn id(tree: &Tree, path: &Path) -> Id {
    tree.ids().find(|&i| tree.path(i) == path).unwrap_or_else(|| panic!("{}", path.display()))
}

fn paths(tree: &Tree) -> BTreeSet<PathBuf> {
    tree.ids().map(|i| tree.path(i)).collect()
}

#[test]
fn finds_everything_once_and_follows_nothing() {
    let area = Area::new(None).unwrap();
    let outside = Area::new(None).unwrap();
    outside.file("secret", b"x").unwrap();
    let mut expected = BTreeSet::from([area.dir("top").unwrap()]);
    for i in 0..700 {
        expected.insert(area.file(format!("top/f{i}"), b"x").unwrap());
    }
    for i in 0..30 {
        let mut folder = PathBuf::from("top");
        for d in 0..i % 7 {
            folder.push(format!("d{i}-{d}"));
            expected.insert(area.path(&folder).unwrap());
        }
        expected.insert(area.file(folder.join(format!("ü 漢字 {i}")), &vec![1; i]).unwrap());
    }
    let top = area.path("top").unwrap();
    let link = area.path("top/link").unwrap();
    link_dir(outside.root(), &link).unwrap();
    link_dir(&top, &area.path("top/circle").unwrap()).unwrap();
    expected.extend([link.clone(), area.path("top/circle").unwrap()]);
    let found = look(&top);
    assert!(!found.cancelled && found.missing.is_empty() && found.tree.unreadable().is_empty());
    assert_eq!(paths(&found.tree), expected);
    assert_eq!(found.tree.len(), expected.len());
    assert_eq!(found.tree.kind(id(&found.tree, &link)), Kind::Link);
    for i in found.tree.ids().filter(|&i| found.tree.kind(i) == Kind::File) {
        assert_eq!(found.tree.snapshot(i), snapshot(&found.tree.path(i)));
    }
    let next = look(&top);
    assert!(next.id > found.id);
}

#[test]
fn several_roots_and_missing_ones() {
    let area = Area::new(None).unwrap();
    area.file("a/b/x", b"x").unwrap();
    let (a, b, none) = (area.path("a").unwrap(), area.path("a/b").unwrap(), area.path("none").unwrap());
    let found = scan(&[b.clone(), a.clone(), a.clone(), none.clone()], &Exclusions::default(), &Control::default());
    // The inner folder is a root of its own, so it is not read a second time below the outer one.
    let files: Vec<_> = found.tree.ids().filter(|&i| found.tree.kind(i) == Kind::File).collect();
    assert_eq!(files.len(), 1);
    assert_eq!(found.tree.path(files[0]), b.join("x"));
    assert_eq!(found.missing, [(none, Problem::NotFound)]);
}

/// What was not looked at is unknown, never empty.
#[test]
fn a_scan_goes_as_deep_as_the_user_wants() {
    let area = Area::new(None).unwrap();
    for path in ["a", "1/b", "1/2/c", "1/2/3/d", "1/2/3/4/e"] {
        area.file(path, b"x").unwrap();
    }
    let look = |levels| scan(&[area.root().to_path_buf()], &Exclusions::default().up_to(levels), &Control::default()).tree;
    for (levels, files, unknown) in [(None, 5, 0), (Some(2), 3, 1), (Some(0), 1, 1), (Some(9), 5, 0)] {
        let tree = look(levels);
        let all = Analysis::new(&tree).total(tree.roots()[0].id);
        // The mark of a made-up folder is a file too.
        assert_eq!((all.files, all.unknown), (files + 1, unknown), "{levels:?}");
        assert!(tree.unreadable().values().all(|p| *p == Problem::TooDeep));
    }
}

#[test]
fn exclusions_are_not_even_opened() {
    let area = Area::new(None).unwrap();
    for f in ["keep/a", "node_modules/b", "x/node_modules/c", "private/d", "x/big.ISO", "x/e"] {
        area.file(f, b"x").unwrap();
    }
    let control = Control::default();
    let names = ["Node_Modules".to_owned(), "*.iso".into()];
    let except = Exclusions::new([area.path("private").unwrap()], names);
    let found = scan_with(&[area.root().into()], &except, &control, 3, usize::MAX);
    let names: BTreeSet<_> = found.tree.ids().map(|i| found.tree.name(i).to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["", ".phclean-made-up-files", "a", "e", "keep", "x"].map(String::from).into());
    assert_eq!(control.folders.load(std::sync::atomic::Ordering::Relaxed), 3);
    assert!(except.covers(&area.path("private/deep/file").unwrap()));
    assert!(!except.covers(&area.path("private2").unwrap()));
}

#[cfg(unix)]
#[test]
fn unreadable_folders_are_unknown_not_empty() {
    use std::os::unix::fs::PermissionsExt;
    let area = Area::new(None).unwrap();
    area.file("open/a", b"x").unwrap();
    area.file("closed/b", b"x").unwrap();
    let closed = area.path("closed").unwrap();
    let set = |mode| std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(mode)).unwrap();
    set(0);
    // The administrator can read everything, so there is nothing to test then.
    let blocked = std::fs::read_dir(&closed).is_err();
    let found = look(area.root());
    set(0o700);
    if blocked {
        assert_eq!(found.tree.unreadable()[&id(&found.tree, &closed)], Problem::AccessDenied);
        let analysis = Analysis::new(&found.tree);
        assert_eq!(analysis.total(0).unknown, 1);
        // It stays visible even if there is no room for areas.
        assert!(analysis.folder(0, 0).areas.iter().any(|a| a.total.unknown == 1));
    }
}

#[test]
fn pause_and_cancel() {
    let area = Area::new(None).unwrap();
    for i in 0..60 {
        for j in 0..20 {
            area.file(format!("{i}/{j}"), b"").unwrap();
        }
    }
    let control = Arc::new(Control::default());
    control.pause();
    let (root, shared) = (area.root().to_path_buf(), control.clone());
    let job = std::thread::spawn(move || scan_with(&[root], &Exclusions::default(), &shared, 2, usize::MAX));
    std::thread::sleep(Duration::from_millis(300));
    assert!(!job.is_finished());
    control.resume();
    assert_eq!(job.join().unwrap().tree.len(), 1 + 1 + 60 * 21);

    let control = Arc::new(Control::default());
    control.pause();
    let (root, shared) = (area.root().to_path_buf(), control.clone());
    let job = std::thread::spawn(move || scan_with(&[root], &Exclusions::default(), &shared, 2, usize::MAX));
    std::thread::sleep(Duration::from_millis(100));
    let start = Instant::now();
    control.cancel();
    assert!(job.join().unwrap().cancelled);
    assert!(start.elapsed() < Duration::from_secs(1), "{:?}", start.elapsed());
}

#[test]
fn sizes_add_up() {
    let area = Area::new(None).unwrap();
    let first = area.file("a/one", &vec![1; 300_000]).unwrap();
    std::fs::hard_link(&first, area.path("a/two").unwrap()).unwrap();
    let deep = area.file("b/c/d/deep", &vec![1; 100_000]).unwrap();
    // Some file systems decide only later how much space a new file takes.
    for file in [&first, &deep] {
        std::fs::File::options().write(true).open(file).unwrap().sync_all().unwrap();
    }
    for i in 0..50 {
        area.file(format!("small/{i}.txt"), &[1; 10]).unwrap();
    }
    let found = look(area.root());
    let tree = &found.tree;
    let analysis = Analysis::new(tree);
    let at = |p: &str| id(tree, &area.path(p).unwrap());
    // Hard links count once, at the first path.
    assert!(!tree.is_another_name(at("a/one")) && tree.is_another_name(at("a/two")));
    assert_eq!(analysis.total(at("a")).size, 300_000);
    assert_eq!(analysis.total(at("a")).files, 1);
    let marker = tree.size(at(".phclean-made-up-files"));
    assert_eq!(analysis.total(0).size, 400_500 + marker);
    let small = analysis.folder(at("small"), 20);
    assert_eq!((small.areas.len(), small.other_items, small.other.size), (20, 30, 300));
    assert_eq!(analysis.folder(0, MOST_AREAS).areas[0].id, at("a"));
    assert_eq!(analysis.largest_files(100_000, 10), [at("a/one"), at("b/c/d/deep")]);
    assert_eq!(analysis.largest_files(100_000, 1).len(), 1);
    // "b" and "b/c" only repeat "b/c/d".
    let folders = analysis.largest_folders(10);
    assert!(folders.contains(&at("b/c/d")) && !folders.contains(&at("b")) && !folders.contains(&at("b/c")), "{folders:?}");
    let types = analysis.types();
    assert_eq!(types.iter().find(|t| t.0 == FileType::Document).unwrap().1.files, 50);
    assert_eq!(types.iter().map(|t| t.1.size).sum::<u64>(), analysis.total(0).size);
    assert_eq!(FileType::of("a.TAR"), FileType::Archive);
    assert_eq!(FileType::of("README"), FileType::Other);
}

#[test]
fn too_many_files_are_counted_together() {
    let area = Area::new(None).unwrap();
    for i in 0..500 {
        area.file(format!("d/{i}"), &[1; 10]).unwrap();
    }
    let found = scan_with(&[area.path("d").unwrap()], &Exclusions::default(), &Control::default(), 2, 100);
    assert_eq!(found.tree.len(), 100);
    let analysis = Analysis::new(&found.tree);
    assert_eq!((analysis.total(0).size, analysis.total(0).files), (5000, 500));
    let areas = analysis.folder(0, 10);
    assert_eq!((areas.areas.len(), areas.other_items), (10, 490));
}

fn options(world: &World) -> Options {
    Options { min_size: 1, readers: 3, always_keep: vec![], passing: world.places.downloads.clone() }
}

fn policy(world: &World) -> Policy {
    Policy::new(&world.places, false).with_running(&["x"])
}

#[test]
fn exact_duplicates_only() {
    let world = World::new();
    let big: Vec<u8> = (0..3_000_000u32).map(|i| (i * 7 % 251) as u8).collect();
    let a = world.file(world.home("Documents/a.bin"), &big);
    let b = world.file(world.home("Pictures/other name"), &big);
    // Different only in the middle: the same size, start and end.
    let mut near = big.clone();
    near[1_500_000] ^= 1;
    world.file(world.home("Documents/near.bin"), &near);
    // Small files, read as a whole.
    let s = [world.file(world.home("Documents/s1"), b"hello"), world.file(world.home("Downloads/s2"), b"hello")];
    world.file(world.home("Documents/s3"), b"world");
    // Another name of the same file is not a duplicate.
    std::fs::hard_link(&a, world.home("Documents/z")).unwrap();
    world.file(world.home("Documents/empty1"), b"");
    world.file(world.home("Documents/empty2"), b"");
    let found = look(&world.places.home);
    let result = duplicates::find(&found.tree, &policy(&world), &options(&world), &Control::default());
    assert!(!result.cancelled);
    let groups: Vec<BTreeSet<_>> = result.groups.iter().map(|g| g.copies.iter().map(|c| c.path.clone()).collect()).collect();
    assert_eq!(groups, [BTreeSet::from([a.clone(), b.clone()]), BTreeSet::from(s)]);
    assert_eq!(result.groups[0].hash, *blake3::hash(&big).as_bytes());
    assert_eq!((result.skipped.small, result.skipped.other_names, result.skipped.changed), (2, 1, 0));
    let names = result.groups[0].copies.iter().find(|c| c.path == a).unwrap().names;
    assert_eq!(names, 2);
    let small = duplicates::find(&found.tree, &policy(&world), &Options { min_size: 1000, ..options(&world) }, &Control::default());
    assert_eq!((small.groups.len(), small.skipped.small), (1, 5));
    let exact = duplicates::find(&found.tree, &policy(&world), &Options { min_size: 5, ..options(&world) }, &Control::default());
    assert_eq!((exact.groups.len(), exact.skipped.small), (2, 2), "a file of exactly this size counts");
}

#[test]
fn which_copy_stays() {
    let world = World::new();
    let check = |copies: &[(&str, u64)], keep: &str, why: Keep, marked: Option<&str>| {
        let paths: Vec<_> = copies.iter().map(|(p, days)| world.old_file(world.home(p), format!("{copies:?}").as_bytes(), *days)).collect();
        let found = look(&world.places.home);
        let options = Options { always_keep: marked.iter().map(|m| world.home(m)).collect(), ..options(&world) };
        let result = duplicates::find(&found.tree, &policy(&world), &options, &Control::default());
        let group = result.groups.iter().find(|g| g.copies.iter().any(|c| paths.contains(&c.path))).unwrap();
        assert_eq!((group.copies[0].path.clone(), group.why), (world.home(keep).components().collect(), why), "{copies:?}");
        paths.iter().for_each(|p| std::fs::remove_file(p).unwrap());
    };
    check(&[("x/a", 1), ("Downloads/a", 9)], "Downloads/a", Keep::Marked, Some("Downloads"));
    world.file(world.home("work/Cargo.toml"), b"[package]");
    check(&[("x/a", 9), ("work/a", 1)], "work/a", Keep::Protected, None);
    check(&[("x/a", 1), ("Downloads/a", 9)], "x/a", Keep::NotInDownloads, None);
    check(&[("x/aa", 9), ("x/a", 5)], "x/aa", Keep::Older, None);
    // The same time to the nanosecond.
    let (a, b) = (world.file(world.home("t/bb"), b"time"), world.file(world.home("t/a"), b"time"));
    let (c, d) = (world.file(world.home("u/b"), b"tick"), world.file(world.home("u/a"), b"tick"));
    let then = std::time::SystemTime::now() - Duration::from_secs(1000);
    for f in [&a, &b, &c, &d] {
        std::fs::File::options().write(true).open(f).unwrap().set_modified(then).unwrap();
    }
    let found = look(&world.places.home);
    let result = duplicates::find(&found.tree, &policy(&world), &options(&world), &Control::default());
    let stays: Vec<_> = result.groups.iter().map(|g| (g.copies[0].path.clone(), g.why)).collect();
    assert_eq!(stays, [(b, Keep::ShorterPath), (d, Keep::Alphabet)]);
}

#[test]
fn copies_in_projects_cannot_be_selected() {
    let world = World::new();
    world.file(world.home("work/.git/HEAD"), b"ref");
    world.file(world.home("work/data"), b"same content");
    world.file(world.home("Documents/data"), b"same content");
    let found = look(&world.places.home);
    let result = duplicates::find(&found.tree, &policy(&world), &options(&world), &Control::default());
    let refused: Vec<_> = result.groups[0].copies.iter().map(|c| c.refused.clone()).collect();
    assert_eq!(refused, [Some(Reason::Project), None]);
    assert_eq!(result.groups[0].up_to(), 12);
}

#[test]
fn changed_and_gone_files_are_dropped() {
    let world = World::new();
    let a = world.file(world.home("x/a"), b"same");
    let b = world.file(world.home("x/b"), b"same");
    let c = world.file(world.home("x/c"), b"same");
    let found = look(&world.places.home);
    std::fs::write(&b, b"diff").unwrap();
    age(&b, 1);
    std::fs::remove_file(&c).unwrap();
    let result = duplicates::find(&found.tree, &policy(&world), &options(&world), &Control::default());
    assert!(result.groups.is_empty() && a.exists());
    assert_eq!(result.skipped.changed, 2);
    let control = Control::default();
    control.cancel();
    assert!(duplicates::find(&found.tree, &policy(&world), &options(&world), &control).cancelled);
}

#[test]
fn comparing_byte_by_byte() {
    let area = Area::new(None).unwrap();
    let data = vec![5u8; (1 << 20) + 3];
    let open = |name: &str, content: &[u8]| std::fs::File::open(area.file(name, content).unwrap()).unwrap();
    let mut a = open("a", &data);
    assert!(same_content(&mut a, &mut open("b", &data)).unwrap());
    let mut other = data.clone();
    *other.last_mut().unwrap() = 6;
    assert!(!same_content(&mut a, &mut open("c", &other)).unwrap());
    assert!(!same_content(&mut a, &mut open("d", &data[1..])).unwrap());
    assert!(!same_content(&mut open("e", b""), &mut a).unwrap());
}

#[test]
fn previews() {
    let area = Area::new(None).unwrap();
    let see = |name: &str, content: &[u8]| preview(&area.file(name, content).unwrap()).unwrap();
    assert_eq!(see("a.txt", b"hello"), Preview::Text { text: "hello".into(), cut: false });
    let long = "ü".repeat(40_000); // the limit falls between two letters or in one
    assert!(matches!(see("b.log", format!("a{long}").as_bytes()), Preview::Text { text, cut: true } if text.len() == 65_535));
    assert_eq!(see("c.txt", b"a\0b"), Preview::Facts);
    assert_eq!(see("d.txt", &[0xff, 0xfe, 1]), Preview::Facts);
    for active in ["e.svg", "e.html", "e.pdf", "e.docx", "e"] {
        assert_eq!(see(active, b"<svg onload='x'>"), Preview::Facts);
    }
    let png = |width: u32, height: u32| [b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".as_slice(), &width.to_be_bytes(), &height.to_be_bytes(), &[7; 100_000]].concat();
    // A small file whose picture would need 40 GB of memory.
    assert_eq!(see("bomb.png", &png(100_000, 100_000)), Preview::Facts);
    assert_eq!(see("empty.png", &png(0, 9)), Preview::Facts);
    let png = png(640, 480);
    let large = std::fs::File::options().write(true).open(area.file("large.png", &png).unwrap()).unwrap();
    large.set_len(20_000_000).unwrap();
    assert!(matches!(preview(&area.path("large.png").unwrap()).unwrap(), Preview::Picture { bytes, .. } if bytes.len() == 20_000_000));
    large.set_len(20_000_001).unwrap();
    assert_eq!(preview(&area.path("large.png").unwrap()).unwrap(), Preview::Facts);
    assert_eq!(see("wrong name.txt", &png), Preview::Picture { kind: "image/png", bytes: png.clone() });
    link_dir(area.root(), &area.path("link").unwrap()).unwrap();
    assert_eq!(preview(&area.path("link/a.txt").unwrap()), Err(Problem::Link));
}

/// The starts of real pictures of 300 x 200 points, and the same with the greatest measures.
#[test]
fn only_pictures_of_a_usual_size_are_shown() {
    let area = Area::new(None).unwrap();
    let jpeg = |tables: &[u8], measures: [u8; 4]| {
        [b"\xff\xd8\xff\xe0\0\x10JFIF\0\x01\x01\0\0\x01\0\x01\0\0".as_slice(), tables, b"\xff\xc2\0\x11\x08", &measures, b"\x03\x01"].concat()
    };
    let webp = |rest: &[u8]| [b"RIFF\0\0\0\0WEBP".as_slice(), rest].concat();
    let cases = [
        (jpeg(b"\xff\xff\xdb\0\x04\xff\xc0", [0, 200, 1, 44]), true),
        (jpeg(b"", [0xff; 4]), false),
        (jpeg(b"\xff\xdb\xff\xff", [0, 200, 1, 44]), false),
        (b"GIF89a\x2c\x01\xc8\0\0".to_vec(), true),
        (b"GIF89a\xff\xff\xff\xff\0".to_vec(), false),
        (webp(b"VP8X\x0a\0\0\0\0\0\0\0\x2b\x01\0\xc7\0\0"), true),
        (webp(b"VP8X\x0a\0\0\0\0\0\0\0\xff\xff\xff\xff\xff\xff"), false),
        (webp(b"VP8L\0\0\0\0\x2f\x2b\xc1\x31\0"), true),
        (webp(b"VP8L\0\0\0\0\x2f\xff\xff\xff\xff"), false),
        (webp(b"VP8 \0\0\0\0\0\0\0\x9d\x01\x2a\x2c\x01\xc8\0"), true),
        (webp(b"VP8 \0\0\0\0\0\0\0\x9d\x01\x2a\xff\xff\xff\xff"), false),
        (webp(b"VP9 "), false),
    ];
    for (i, (content, shown)) in cases.iter().enumerate() {
        let result = preview(&area.file(i.to_string(), content).unwrap()).unwrap();
        assert_eq!(matches!(result, Preview::Picture { .. }), *shown, "{i}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]
    /// Whatever the contents are: files are in one group exactly if their bytes are the same.
    #[test]
    fn groups_match_contents(contents in proptest::collection::vec((0u8..3, prop_oneof![Just(5usize), Just(40_000)]), 2..12)) {
        let world = World::new();
        let make = |(kind, size): (u8, usize)| { let mut v = vec![1u8; size]; v[size / 2] = kind; v };
        let files: Vec<_> = contents.iter().enumerate().map(|(i, c)| (world.file(world.home(&format!("x/{i}")), &make(*c)), *c)).collect();
        let found = look(&world.home("x"));
        let result = duplicates::find(&found.tree, &policy(&world), &options(&world), &Control::default());
        let mut expected: BTreeSet<BTreeSet<PathBuf>> = BTreeSet::new();
        for (_, c) in &files {
            let same: BTreeSet<_> = files.iter().filter(|f| f.1 == *c).map(|f| f.0.clone()).collect();
            if same.len() > 1 { expected.insert(same); }
        }
        let got: BTreeSet<BTreeSet<PathBuf>> = result.groups.iter().map(|g| g.copies.iter().map(|c| c.path.clone()).collect()).collect();
        prop_assert_eq!(got, expected);
    }
}

/// SAF-06, with a volume that every Linux has: `/dev/shm` inside `/dev`. Only looked at.
#[cfg(target_os = "linux")]
#[test]
fn stays_on_its_volume() {
    use std::os::unix::fs::MetadataExt;
    let dev = |p: &str| std::fs::metadata(p).unwrap().dev();
    if dev("/dev") == dev("/dev/shm") {
        println!("not run: /dev/shm is not a volume here");
        return;
    }
    let file = Area::new(Some(Path::new("/dev/shm"))).unwrap();
    let scan = look(Path::new("/dev"));
    assert!(scan.tree.len() > 5);
    assert!(paths(&scan.tree).iter().all(|p| p.parent() != Some(Path::new("/dev/shm"))), "{}", file.root().display());
}

/// DUP-05: a file that says its content is elsewhere is listed and never opened. The attribute "offline" stands for a cloud service.
#[cfg(windows)]
#[test]
fn cloud_files_are_not_read() {
    let world = World::new();
    let [a, b] = ["a", "b"].map(|n| world.old_file(world.home("Pictures").join(n), b"the same", 5));
    let done = std::process::Command::new("attrib").arg("+O").arg(&a).status().unwrap();
    assert!(done.success());
    let scan = look(&world.home("Pictures"));
    assert!(scan.tree.is_cloud_only(id(&scan.tree, &a)) && !scan.tree.is_cloud_only(id(&scan.tree, &b)));
    let policy = Policy::new(&world.places, false).with_running(&[]);
    let options = Options { min_size: 1, readers: 1, always_keep: vec![], passing: vec![] };
    let found = duplicates::find(&scan.tree, &policy, &options, &Control::default());
    assert_eq!((found.groups.len(), found.skipped.cloud_only), (0, 1));
    assert_eq!(policy.judge(&a, &snapshot(&a), &phclean_safety::Tool::Picked, phclean_safety::Method::Trash).err(), Some(Reason::CloudOnly));
}

/// The progress of a scan counts places that are really finished.
#[test]
fn finished_places_are_told() {
    let world = World::new();
    let places: Vec<_> = ["Documents", "Pictures", "Downloads"].map(|n| world.home(n)).to_vec();
    world.file(places[0].join("a/b/c"), b"x");
    world.file(places[2].join("d"), b"x");
    let control = Control::default();
    scan(&places, &Exclusions::default(), &control);
    let mut finished = control.finished();
    finished.sort();
    let mut expected = places.clone();
    expected.sort();
    assert_eq!(finished, expected);
    let stopped = Control::default();
    stopped.cancel();
    scan(&places, &Exclusions::default(), &stopped);
    assert!(stopped.finished().is_empty());
}
