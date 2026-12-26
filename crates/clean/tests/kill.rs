//! The program is killed at every single step of a cleaning, and again at every step of the recovery.
//! After that, every file must be known and nothing may be lost.
// A release build has no made-up Trash and no fence. See real_trash.rs.
#![cfg(debug_assertions)]
#![allow(clippy::disallowed_methods)]

mod lab;

use lab::*;
use phclean_clean::*;
use phclean_core::scan::Control;
use phclean_safety::Method;
use phclean_testkit::World;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const NAMES: [&str; 3] = ["a", "deep/b", "deep/c"];

/// The part that gets killed. It runs only when a test below or tools/test/power-cut.sh starts it.
#[test]
fn child() {
    let (Ok(root), Ok(job)) = (std::env::var("PHCLEAN_TEST_ROOT"), std::env::var("PHCLEAN_TEST_JOB")) else { return };
    match job.split_once(' ') {
        // For the power cut, on the volume that ROOT names.
        Some(("make", _)) => {
            let world = world_at(Some(Path::new(&root)));
            println!("ROOT={}", world.area.root().display());
            return world.area.keep();
        }
        Some(("check", job)) => {
            for (name, decision) in [("put-back", Decision::PutBack), ("finish", Decision::Finish)] {
                if let Some(job) = job.strip_suffix(name) {
                    return check(World::again(Path::new(&root)), job.trim(), decision, "after the power cut");
                }
            }
            unreachable!();
        }
        _ => {}
    }
    let lab = Lab::on(World::again(Path::new(&root)));
    let confirmed = || Some(Confirmation::from_system_dialog());
    let run = |plan: PlanView, confirmed| lab.engine.execute(plan.id, confirmed, IfRefused::PutBack, &Control::default()).unwrap();
    match job.as_str() {
        "trash" => drop(run(lab.plan("REVIEW", Method::Trash).unwrap(), None)),
        "refused" => {
            lab.refuse(true);
            run(lab.plan("REVIEW", Method::Trash).unwrap(), None);
        }
        "delete" => drop(run(lab.plan("SAFE", Method::Delete).unwrap(), confirmed())),
        "single" => {
            let (scan, found) = lab.duplicates(&lab.world.home("Pictures"));
            let remove = found.groups[0].copies.iter().skip(1).map(|c| c.id).collect();
            let plan = lab.engine.create_plan(Selection::Duplicates { scan: &scan, found: &found, remove: &remove }, Method::Trash).unwrap();
            run(plan, None);
        }
        "put back" => drop(lab.engine.resolve(Decision::PutBack)),
        "finish" => drop(lab.engine.resolve(Decision::Finish)),
        _ => unreachable!(),
    }
}

/// Returns true if the child came to its end before the step.
fn killed_at(world: &World, job: &str, step: u32) -> bool {
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child", "--nocapture"])
        .env("PHCLEAN_TEST_ROOT", world.area.root())
        .env("PHCLEAN_TEST_JOB", job)
        .env("PHCLEAN_TEST_KILL_AT", step.to_string())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(!text.contains("panicked"), "{job} {step}: {text}");
    !out.status.success()
}

fn world() -> World {
    world_at(None)
}

fn world_at(volume: Option<&Path>) -> World {
    let world = World::at(volume);
    for n in NAMES {
        world.old_file(world.cache().join("App/Cache").join(n), n.as_bytes(), 9);
        world.old_file(world.home("Pictures").join(n), b"the same", 9);
    }
    world
}

/// The files of the user wherever they are now, without the notes of the made-up Trash and the folder of PhClean's database.
fn contents(world: &World) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut all = files(world.area.root());
    all.retain(|p, _| {
        let name = p.file_name().unwrap().to_string_lossy();
        !name.starts_with("$I") && !name.starts_with("phclean") && name != ".phclean-made-up-files"
    });
    // After a power cut, one file can have both names. It counts once, with the name of the user.
    let mut seen = std::collections::HashSet::new();
    all.retain(|p, _| seen.insert(phclean_testkit::snapshot(p).identity.number));
    all
}

fn check(world: World, job: &str, decision: Decision, what: &str) {
    let before = contents(&world);
    if job != "delete" {
        assert_eq!(before.len(), 6, "{what}: nothing is lost before the recovery: {before:?}");
    }
    let lab = Lab::on(world);
    let result = match lab.engine.unfinished().unwrap() {
        Some(u) => {
            assert_eq!(u.unknown, 0, "{what}: {u:?}");
            let plan = lab.plan("REVIEW", Method::Trash);
            if let Ok(plan) = plan {
                let refused = lab.engine.execute(plan.id, None, IfRefused::PutBack, &Control::default());
                assert!(matches!(refused, Err(EngineError::Unfinished)), "{what}: nothing new starts before the decision");
            }
            let result = lab.engine.resolve(decision).unwrap();
            assert!(u.at_place + u.staged + u.finished <= result.items.len(), "{what}: {u:?}");
            Some(result)
        }
        None => None,
    };
    assert!(lab.engine.unfinished().unwrap().is_none(), "{what}");
    assert_eq!(lab.engine.leftovers(), Vec::<PathBuf>::new(), "{what}: nothing stays in the staging folder");
    let runs = lab.engine.db().runs().unwrap();
    let items = runs.first().map(|r| lab.engine.db().items(&r.id).unwrap()).unwrap_or_default();
    if let Some(result) = &result {
        assert_eq!(result.items, items, "{what}: the journal says the same");
    }
    let mut deleted = 0;
    for i in &items {
        let there = i.original.exists();
        match i.state {
            ItemState::Trashed => assert!(!there, "{what}: {i:?}"),
            ItemState::Returned | ItemState::Skipped => assert!(there, "{what}: {i:?}"),
            ItemState::Deleted if job == "delete" => {
                assert!(!there, "{what}: {i:?}");
                deleted += 1;
            }
            _ => panic!("{what}: {i:?}"),
        }
    }
    let now = contents(&lab.world);
    assert_eq!(now.len() + deleted, 6, "{what}: {now:?}");
    if let Some(run) = runs.first() {
        let trashed = items.iter().filter(|i| i.state == ItemState::Trashed).map(|i| i.position).collect();
        for r in lab.engine.restore(&run.id, &trashed, None).unwrap() {
            assert!(r.result.is_ok(), "{what}: {r:?}");
        }
        assert_eq!(lab.engine.trash().unwrap(), [], "{what}");
    }
    let again = contents(&lab.world);
    assert!(again.len() + deleted == 6 && again.keys().all(|p| p.starts_with(&lab.world.places.home)), "{what}: {again:?}");
}

fn every_step(job: &str) {
    let mut kills = 0;
    let mut step = 1;
    loop {
        let one = world();
        if !killed_at(&one, job, step) {
            break;
        }
        check(one, job, if step % 2 == 0 { Decision::PutBack } else { Decision::Finish }, &format!("{job}, step {step}"));
        kills += 1;
        for (name, decision) in [("put back", Decision::PutBack), ("finish", Decision::Finish)] {
            for second in 1.. {
                let two = world();
                assert!(killed_at(&two, job, step));
                if !killed_at(&two, name, second) {
                    break;
                }
                check(two, job, decision, &format!("{job}, step {step}, then {name}, step {second}"));
                kills += 1;
            }
        }
        step += 1;
    }
    println!("{job}: {} steps, {kills} kills", step - 1);
    assert!(step > 8, "the steps are gone");
}

#[test]
fn cleaning_to_the_trash() {
    every_step("trash");
}

#[test]
fn cleaning_when_the_trash_refuses() {
    every_step("refused");
}

#[test]
fn deleting() {
    every_step("delete");
}

#[test]
fn single_files_to_the_trash() {
    every_step("single");
}

/// A power cut can leave a moved file under both names. Only the second name may go.
#[cfg(unix)]
#[test]
fn a_file_with_two_names() {
    let mut linked = 0;
    for step in 1.. {
        let decisions = [Decision::PutBack, Decision::Finish];
        for decision in decisions {
            let world = world();
            if !killed_at(&world, "trash", step) {
                assert!(linked > 5, "no file was in between");
                return;
            }
            for (path, content) in files(&world.places.own.join("staging")) {
                let name = NAMES.iter().find(|n| n.as_bytes() == content).unwrap();
                std::fs::hard_link(path, world.cache().join("App/Cache").join(name)).unwrap();
                linked += 1;
            }
            check(world, "trash", decision, &format!("two names, step {step}, {decision:?}"));
        }
    }
}
