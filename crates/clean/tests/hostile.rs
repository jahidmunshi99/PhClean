//! Another program acts at the worst moment. The moments are exact here. `a_file_swapped_during_the_move_is_never_lost` tries random ones.
#![cfg(debug_assertions)]
#![allow(clippy::disallowed_methods)]

mod lab;

use lab::*;
use phclean_clean::*;
use phclean_core::scan::Control;
use phclean_safety::Method;
use std::collections::BTreeSet;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

/// Runs `acts` once at the moment, the n-th time that it comes.
fn at(moment: &'static str, n: usize, acts: impl FnOnce() + 'static) -> Box<dyn FnMut(&str)> {
    let (mut acts, mut count) = (Some(acts), 0);
    Box::new(move |now| {
        if now == moment {
            count += 1;
            if count == n
                && let Some(acts) = acts.take()
            {
                acts();
            }
        }
    })
}

/// Swaps in a different file, and if `block`, takes the place again as soon as it moved.
fn swap(place: &Path, side: &Path, block: bool) {
    let (place, side) = (place.to_path_buf(), side.to_path_buf());
    let again = place.clone();
    let mut first = at("move", 1, move || {
        fs::rename(&place, &side).unwrap();
        fs::write(&place, "precious").unwrap();
    });
    let mut second = at("back", 1, move || fs::write(&again, "newer").unwrap());
    other_program(Some(Box::new(move |now| {
        first(now);
        if block {
            second(now);
        }
    })));
}

fn everything(lab: &Lab) -> Vec<String> {
    let mut all: Vec<_> = files(lab.world.area.root())
        .into_iter()
        .filter(|(p, _)| {
            let name = p.file_name().unwrap().to_string_lossy();
            !name.starts_with("phclean") && !name.starts_with("$I") && !name.starts_with(".phclean")
        })
        .map(|(_, c)| String::from_utf8(c).unwrap())
        .collect();
    all.sort();
    all
}

#[test]
fn a_swapped_file_goes_back_and_the_cleaning_stops() {
    let lab = Lab::new();
    let (a, b) = (lab.cached("a"), lab.cached("b"));
    swap(&a, &lab.world.home("side"), false);
    let result = lab.clean();
    other_program(None);
    assert_eq!(everything(&lab), ["a", "b", "precious"]);
    if cfg!(windows) {
        // Windows moves the opened file itself, wherever its name is now.
        assert_eq!(result.record.cleaned, 2);
        assert_eq!(fs::read(&a).unwrap(), b"precious");
        return;
    }
    assert_eq!((fs::read(&a).unwrap(), fs::read(&b).unwrap()), (b"precious".to_vec(), b"b".to_vec()));
    assert_eq!((result.record.state, result.record.cleaned), (RunState::Stopped, 0));
    assert_eq!(result.items.iter().map(|i| i.error.as_deref().unwrap()).collect::<Vec<_>>(), ["SWAPPED", "CANCELLED"]);
    assert!(lab.engine.leftovers().is_empty());
}

#[cfg(unix)]
#[test]
fn a_swapped_file_that_cannot_go_back_is_kept_named_and_put_back() {
    let lab = Lab::new();
    let (first, a) = (lab.cached("0"), lab.cached("a"));
    let side = lab.world.home("side");
    // The first file moves normally.
    let (place, block, moved) = (a.clone(), a.clone(), side.clone());
    let mut swap = at("move", 2, move || {
        fs::rename(&place, &moved).unwrap();
        fs::write(&place, "precious").unwrap();
    });
    let mut again = at("back", 1, move || fs::write(&block, "newer").unwrap());
    other_program(Some(Box::new(move |now| {
        swap(now);
        again(now);
    })));
    let result = lab.clean();
    other_program(None);
    assert_eq!(states(&result), [ItemState::Trashed, ItemState::Failed]);
    assert_eq!((result.items[1].error.as_deref(), result.record.state), (Some("SWAPPED_KEPT"), RunState::Stopped));
    let kept = result.items[1].new_place.clone().unwrap();
    assert_eq!((fs::read(&kept).unwrap(), fs::read(&a).unwrap(), fs::read(&side).unwrap()), (b"precious".to_vec(), b"newer".to_vec(), b"a".to_vec()));
    assert!(!first.exists() && !kept.starts_with(lab.world.area.root().join("trash")), "it did not go to the Trash with the others");
    assert_eq!(lab.engine.db().clear_history(None).unwrap(), 0, "its record stays");
    let back = lab.engine.restore(&result.record.id, &BTreeSet::from([1]), None).unwrap();
    assert_eq!(back[0].result.as_ref().unwrap_err().code(), "EXISTS");
    let other = lab.world.home("Documents");
    assert_eq!(lab.engine.restore(&result.record.id, &BTreeSet::from([1]), Some(&other)).unwrap()[0].result, Ok(other.join("a")));
    assert_eq!(fs::read(other.join("a")).unwrap(), b"precious");
}

/// Two equal pictures. Returns the plan, the copy that goes and the copy that stays.
fn pictures(lab: &Lab) -> (PlanView, PathBuf, PathBuf) {
    let folder = lab.world.home("Pictures");
    for n in ["one", "two"] {
        lab.world.old_file(folder.join(n), b"same", 5);
    }
    let (scan, found) = lab.duplicates(&folder);
    let copies = &found.groups[0].copies;
    let plan = lab.engine.create_plan(Selection::Duplicates { scan: &scan, found: &found, remove: &[copies[1].id].into() }, Method::Trash).unwrap();
    (plan, copies[1].path.clone(), copies[0].path.clone())
}

fn run(lab: &Lab, plan: &PlanView) -> RunResult {
    lab.engine.execute(plan.id, None, IfRefused::PutBack, &Control::default()).unwrap()
}

#[cfg(unix)]
#[test]
fn a_swapped_single_file_goes_back_or_is_named_in_the_trash() {
    let lab = Lab::new();
    let (plan, copy, _) = pictures(&lab);
    swap(&copy, &lab.world.home("side"), false);
    let result = run(&lab, &plan);
    assert_eq!((result.items[0].error.as_deref(), fs::read(&copy).unwrap()), (Some("SWAPPED"), b"precious".to_vec()));
    assert!(lab.engine.trash().unwrap().is_empty());

    let lab = Lab::new();
    let (plan, copy, _) = pictures(&lab);
    swap(&copy, &lab.world.home("side"), true);
    let result = run(&lab, &plan);
    other_program(None);
    let kept = result.items[0].new_place.clone().unwrap();
    assert_eq!((result.items[0].error.as_deref(), fs::read(&kept).unwrap()), (Some("SWAPPED_KEPT"), b"precious".to_vec()));
    assert_eq!(lab.engine.trash().unwrap()[0].from.as_ref(), Some(&copy), "the Trash shows it with its old place");
    fs::remove_file(&copy).unwrap();
    assert_eq!(lab.engine.restore(&result.record.id, &all(&result), None).unwrap()[0].result, Ok(copy.clone()));
    assert_eq!(fs::read(&copy).unwrap(), b"precious");
    assert!(lab.engine.trash().unwrap().is_empty());
}

#[test]
fn the_last_copy_comes_back_from_the_trash() {
    let lab = Lab::new();
    let (plan, copy, kept) = pictures(&lab);
    let away = lab.world.home("away");
    other_program(Some(at("move", 1, move || {
        // Windows does not let anyone move the copy that is held open. Then it simply stays.
        let _ = fs::rename(&kept, away);
    })));
    let result = run(&lab, &plan);
    other_program(None);
    if lab.world.home("away").exists() {
        assert_eq!((states(&result), result.items[0].error.as_deref()), (vec![ItemState::Returned], Some("CHANGED")));
        assert!(copy.exists() && lab.engine.trash().unwrap().is_empty());
    } else {
        assert_eq!(states(&result), [ItemState::Trashed]);
    }
}

#[test]
fn a_place_taken_while_the_trash_refuses_keeps_both_files() {
    let lab = Lab::new();
    let a = lab.cached("a");
    lab.refuse(true);
    let place = a.clone();
    // The first move is into the staging folder, the second one goes back.
    other_program(Some(at("move", 2, move || fs::write(place, "newer").unwrap())));
    let result = lab.clean();
    other_program(None);
    assert_eq!((states(&result), result.items[0].error.as_deref()), (vec![ItemState::Quarantined], Some("EXISTS")));
    assert_eq!(result.record.state, RunState::Done, "one file is not at its place, and the result says so");
    assert_eq!(everything(&lab), ["a", "newer"]);
    fs::remove_file(&a).unwrap();
    assert!(lab.engine.restore(&result.record.id, &all(&result), None).unwrap()[0].result.is_ok());
}

/// Ends the program after two files have moved, changes something, and starts it again.
fn after_a_crash(change: impl FnOnce(&Path, &[PathBuf])) -> (Lab, Vec<PathBuf>) {
    let lab = Lab::new();
    let paths: Vec<_> = ["a", "b", "c"].map(|n| lab.cached(n)).into();
    let plan = lab.plan("REVIEW", Method::Trash).unwrap();
    other_program(Some(at("move", 3, || panic!("the made-up end of the program"))));
    assert!(catch_unwind(AssertUnwindSafe(|| run(&lab, &plan))).is_err());
    other_program(None);
    let Lab { world, engine, .. } = lab;
    drop(engine);
    let staging = world.places.own.join("staging");
    let bundle = fs::read_dir(staging).unwrap().next().unwrap().unwrap().path();
    change(&bundle, &paths);
    (Lab::on(world), paths)
}

#[test]
fn recovery_keeps_a_different_file_that_it_finds() {
    let (lab, paths) = after_a_crash(|bundle, _| fs::write(bundle.join("000000 a"), "precious").unwrap());
    let u = lab.engine.unfinished().unwrap().unwrap();
    assert_eq!((u.at_place, u.staged, u.finished, u.unknown), (1, 1, 0, 1));
    let result = lab.engine.resolve(Decision::PutBack).unwrap();
    assert_eq!(states(&result), [ItemState::Failed, ItemState::Returned, ItemState::Skipped]);
    assert_eq!(result.items[0].error.as_deref(), Some("SWAPPED_KEPT"));
    assert_eq!(fs::read(result.items[0].new_place.as_ref().unwrap()).unwrap(), b"precious");
    assert!(paths[1].exists() && paths[2].exists());
    assert!(lab.engine.restore(&result.record.id, &BTreeSet::from([0]), None).unwrap()[0].result.is_ok());
    assert!(lab.engine.leftovers().is_empty());
}

#[test]
fn recovery_says_what_it_cannot_find() {
    let (lab, _) = after_a_crash(|bundle, _| fs::remove_file(bundle.join("000001 b")).unwrap());
    let result = lab.engine.resolve(Decision::Finish).unwrap();
    assert_eq!(states(&result), [ItemState::Trashed, ItemState::Unknown, ItemState::Skipped]);
    assert_eq!((result.record.cleaned, result.record.failed, result.record.skipped), (1, 1, 1));
}

#[test]
fn recovery_removes_the_second_name_of_a_file() {
    let (lab, paths) = after_a_crash(|bundle, paths| fs::hard_link(bundle.join("000000 a"), &paths[0]).unwrap());
    let result = lab.engine.resolve(Decision::Finish).unwrap();
    assert_eq!(states(&result), [ItemState::Skipped, ItemState::Trashed, ItemState::Skipped]);
    assert_eq!(fs::read(&paths[0]).unwrap(), b"a");
    assert!(lab.engine.leftovers().is_empty());
    assert_eq!(files(&lab.engine.trash().unwrap()[0].place).len(), 1, "only the other file went to the Trash");
}
