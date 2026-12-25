//! Cleaning on other volumes, with the Trash of the system. The scripts in tools/test make small test volumes and name them here.
//! Only in a release build, because the staging folder at the top of a volume is outside the fence of the other builds.
#![cfg(not(debug_assertions))]
#![allow(clippy::disallowed_methods)]

mod lab;

use lab::*;
use phclean_clean::trash::SystemBin;
use phclean_clean::*;
use phclean_core::scan::Control;
use phclean_safety::Method;
use phclean_testkit::{Area, World};
use std::path::PathBuf;

/// What must happen on this volume: `clean`, `stay` (nothing may be cleaned there) or `refuse` (the Trash does not take anything).
#[test]
fn on_the_named_volume() {
    let (Some(at), Ok(expect)) = (std::env::var_os("PHCLEAN_TEST_VOLUME"), std::env::var("PHCLEAN_TEST_EXPECT")) else {
        println!("not run: no test volume");
        return;
    };
    assert!(std::env::var_os("GITHUB_ACTIONS").is_some(), "only for test machines");
    // PhClean's own folder and the Trash of the home folder are on the main volume.
    let main = Area::new(None).unwrap();
    let mut world = World::at(Some(&PathBuf::from(at)));
    world.places.own = main.dir("data/phclean").unwrap();
    let bin = Box::new(SystemBin::new(&world.places));
    let lab = Lab::with(world, bin);
    for i in 0..50 {
        lab.cached(&format!("d{}/f{i}", i % 3));
    }
    let folder = lab.world.home("Pictures");
    for n in ["one", "two"] {
        lab.world.old_file(folder.join(n), b"the same", 5);
    }
    let before = files(&lab.world.places.root);

    let bundle = lab.clean();
    let (scan, found) = lab.duplicates(&folder);
    if found.groups.is_empty() && expect == "stay" {
        // Seen on macOS 15 with exFAT: the search left both files out. That is careful, but such a volume shows fewer duplicates.
        println!("no duplicates found here: {:?}", found.skipped);
        assert_eq!((bundle.record.cleaned, files(&lab.world.places.root)), (0, before));
        return;
    }
    let remove = found.groups[0].copies.iter().skip(1).map(|c| c.id).collect();
    let plan = lab.engine.create_plan(Selection::Duplicates { scan: &scan, found: &found, remove: &remove }, Method::Trash).unwrap();
    let single = lab.engine.execute(plan.id, None, IfRefused::PutBack, &Control::default()).unwrap();
    println!("bundle: {:?} {:?}\nsingle: {:?} {:?}", bundle.record, bundle.items[0], single.record, single.items[0]);

    if expect == "clean" {
        assert_eq!((bundle.record.cleaned, single.record.cleaned), (50, 1));
        assert_eq!(files(&lab.world.places.root).len(), before.len() - 51);
        for r in [&bundle, &single] {
            let back = lab.engine.restore(&r.record.id, &all(r), None).unwrap();
            assert!(back.iter().all(|b| b.result.is_ok()), "{back:?}");
        }
    } else {
        assert_eq!((bundle.record.cleaned, single.record.cleaned), (0, 0));
        assert!(expect == "stay" || bundle.trash_refused, "{:?}", bundle.items[0]);
    }
    assert_eq!(files(&lab.world.places.root), before, "every file is back");
    assert_eq!(lab.engine.leftovers(), Vec::<PathBuf>::new());

    // Deleting for good needs no Trash, only the private folder.
    let plan = lab.plan("SAFE", Method::Delete).unwrap();
    let gone = lab.engine.execute(plan.id, Some(Confirmation::from_system_dialog()), IfRefused::PutBack, &Control::default()).unwrap();
    assert_eq!(gone.record.cleaned, if expect == "stay" { 0 } else { 50 }, "{:?}", gone.items[0]);
    assert_eq!(lab.engine.leftovers(), Vec::<PathBuf>::new());
}
