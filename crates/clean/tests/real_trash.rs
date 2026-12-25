//! The Trash of the system itself, with made-up files.
//!
//! On Linux, the Trash of the made-up computer is inside the test folder, so these tests run everywhere.
//! Windows and macOS have only one Trash for each user. There they run only in a release build on GitHub's own machines, never on a
//! computer of a person: the fence of the other builds would stop them, and `allowed` checks the machine.
#![cfg(any(target_os = "linux", not(debug_assertions)))]
#![allow(clippy::disallowed_methods)]

mod lab;

use lab::*;
use phclean_clean::trash::{SystemBin, Trashed};
use phclean_clean::*;
use phclean_core::scan::Control;
use phclean_platform::Places;
use phclean_safety::Method;
use phclean_testkit::World;
use std::collections::BTreeSet;

fn lab() -> Option<Lab> {
    if !cfg!(target_os = "linux") && std::env::var_os("GITHUB_ACTIONS").is_none() {
        println!("not run: this is not a test machine");
        return None;
    }
    let world = World::new();
    // The Trash of a Mac is in the home folder of the person who runs the test.
    let places = if cfg!(target_os = "macos") { Places::of_this_user().unwrap() } else { world.places.clone() };
    let bin = Box::new(SystemBin::new(&places));
    Some(Lab::with(world, bin))
}

/// The entries that this test made, whatever else is in the Trash.
fn mine(lab: &Lab, result: &RunResult) -> Vec<Trashed> {
    let bundles = lab.engine.db().bundles(&result.record.id).unwrap();
    let places: Vec<_> = bundles.into_iter().filter_map(|b| b.trashed_at).chain(result.items.iter().filter_map(|i| i.new_place.clone())).collect();
    lab.engine.trash().unwrap().into_iter().filter(|t| places.contains(&t.place)).collect()
}

#[test]
fn a_bundle_goes_there_and_comes_back() {
    let Some(lab) = lab() else { return };
    let paths: Vec<_> = (0..1000).map(|i| lab.cached(&format!("d{}/f ü{i}", i % 9))).collect();
    let before = files(&lab.world.cache());
    let result = lab.clean();
    assert_eq!((result.record.state, result.record.cleaned), (RunState::Done, 1000), "{:?}", result.items[0]);
    assert!(paths.iter().all(|p| !p.exists()));
    let entries = mine(&lab, &result);
    assert_eq!(entries.len(), 1);
    assert!(entries[0].is_folder);
    if !cfg!(target_os = "macos") {
        let from = entries[0].from.as_ref().unwrap();
        assert!(from.starts_with(&lab.world.places.own), "{}", from.display());
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
        assert!((now - entries[0].deleted_at.unwrap()).abs() < 120, "{:?}", entries[0]);
    }
    let back = lab.engine.restore(&result.record.id, &all(&result), None).unwrap();
    assert!(back.iter().all(|r| r.result.is_ok()), "{:?}", back.iter().find(|r| r.result.is_err()));
    assert_eq!(files(&lab.world.cache()), before);
    assert_eq!(mine(&lab, &result), [], "nothing stays in the Trash");
}

#[test]
fn single_files_go_there_come_back_and_are_deleted() {
    let Some(lab) = lab() else { return };
    let folder = lab.world.home("Pictures");
    for n in ["one.txt", "two ü.txt", "sub/one.txt"] {
        lab.world.old_file(folder.join(n), b"the same", 5);
    }
    let clean = || {
        let (scan, found) = lab.duplicates(&folder);
        let remove = found.groups[0].copies.iter().skip(1).map(|c| c.id).collect();
        let plan = lab.engine.create_plan(Selection::Duplicates { scan: &scan, found: &found, remove: &remove }, Method::Trash).unwrap();
        lab.engine.execute(plan.id, None, IfRefused::PutBack, &Control::default()).unwrap()
    };
    let result = clean();
    assert_eq!(states(&result), [ItemState::Trashed; 2], "{:?}", result.items);
    let entries = mine(&lab, &result);
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|e| e.size == Some(8) && !e.is_folder), "{entries:?}");
    // One goes back through the list of the Trash, where the system tells the old place, and one through the history.
    if !cfg!(target_os = "macos") {
        let to = lab.engine.restore_from_trash(&entries[0], None).unwrap();
        assert_eq!(std::fs::read(to).unwrap(), b"the same");
    }
    lab.engine.restore(&result.record.id, &all(&result), None).unwrap();
    assert_eq!(files(&folder).len(), 3);
    assert_eq!(mine(&lab, &result), []);

    let result = clean();
    let entries = mine(&lab, &result);
    assert_eq!(lab.engine.delete_from_trash(&entries, Confirmation::from_system_dialog()).unwrap(), 0);
    assert_eq!(mine(&lab, &result), []);
    let back = lab.engine.restore(&result.record.id, &BTreeSet::from([result.items[0].position]), None).unwrap();
    assert_eq!(back[0].result.as_ref().unwrap_err().code(), "NOT_FOUND");
}
