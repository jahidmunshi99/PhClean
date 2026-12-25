//! P4-11: the program is killed at every step of a cleaning, and at every step of the recovery.

use crate::area::Area;
use crate::folder::{Folder, Refusal, Stamp, move_checked};
use crate::report::Report;
use rusqlite::Connection;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::Path;
use std::process::Command;

type Any = Box<dyn std::error::Error>;

const ITEMS: usize = 6;
const STAGING: &str = "PhClean 2026-12-25 14.30";

pub fn run(at: Option<&Path>, title: &str) -> Result<bool, Any> {
    let mut report = Report::new(format!("P4-11 Killed at every step, {title}"));
    let (mut cleaning, mut recovery) = (0, 0);
    let mut endings: BTreeMap<&str, u32> = BTreeMap::new();
    let mut problems = Vec::new();
    'steps: for step in 1.. {
        // The recovery is also killed: at step 1, 2, 3 ... until it gets through.
        for second in 1.. {
            let area = setup(at)?;
            let finished = child("clean", &area, step)?;
            if finished {
                cleaning = step - 1;
                verify(&area, &mut problems, "no kill")?;
                break 'steps;
            }
            let through = child("recover", &area, second)?;
            if !through {
                recovery = recovery.max(second);
                child("recover", &area, 0)?;
            }
            let end = verify(&area, &mut problems, &format!("cleaning step {step}, recovery step {second}"))?;
            *endings.entry(end).or_default() += 1;
            if through {
                break;
            }
        }
    }
    let runs: u32 = endings.values().sum();
    report.check(
        problems.is_empty() && cleaning > 0 && recovery > 0,
        "Every file is whole and in one known place",
        format!("{runs} kills, at {cleaning} steps of the cleaning and up to {recovery} steps of the recovery. Problems: {}", problems.len()),
    );
    for p in problems.iter().take(10) {
        report.check(false, "Problem", p.clone());
    }
    for (end, n) in endings {
        report.note(format!("Ended with: {end}"), format!("{n} times"));
    }
    report.note("Power cut", "not part of this test: a killed program does not lose what waits in the system's cache. run/power.sh tests it on Linux");
    Ok(report.finish())
}

fn setup(at: Option<&Path>) -> Result<Area, Any> {
    let area = Area::new(at)?;
    for i in 0..ITEMS {
        area.file(format!("place {i}/item"), format!("content {i}").as_bytes())?;
    }
    area.dir("trash")?;
    Ok(area)
}

/// For run/power.sh: makes the files and prints where they are.
pub fn setup_main(at: &Path) -> Result<bool, Any> {
    let area = setup(Some(at))?;
    println!("{}", area.root().display());
    area.keep();
    Ok(true)
}

/// For run/power.sh: checks every file after the recovery.
pub fn verify_main(root: &Path) -> Result<bool, Any> {
    let mut problems = Vec::new();
    let end = verify(&Area::existing(root)?, &mut problems, "after the power cut")?;
    println!("{end}{}", problems.iter().map(|p| format!(", PROBLEM {p}")).collect::<String>());
    Ok(problems.is_empty())
}

/// Runs this program again and returns if it got to its end.
fn child(what: &str, area: &Area, step: u32) -> Result<bool, Any> {
    let status = Command::new(std::env::current_exe()?)
        .args(["crash-child", "--title", what, "--n", &step.to_string(), "--at"])
        .arg(area.root())
        .stderr(std::process::Stdio::null())
        .status()?;
    match status.code() {
        Some(0) => Ok(true),
        Some(3) => Err(format!("the {what} step {step} reported an error").into()),
        _ => Ok(false),
    }
}

thread_local!(static LEFT: Cell<u32> = const { Cell::new(0) });

/// Kills the program without any cleanup when the chosen step is reached. 0 never does.
fn step() {
    LEFT.with(|left| {
        if left.get() == 1 {
            std::process::abort();
        }
        left.set(left.get().saturating_sub(1));
    });
}

pub fn child_main(root: &Path, what: &str, at_step: u32) -> Result<bool, Any> {
    let area = Area::existing(root)?;
    LEFT.set(at_step);
    let db = Connection::open(area.path("journal.db")?)?;
    db.pragma_update(None, "journal_mode", "WAL")?;
    db.pragma_update(None, "synchronous", "FULL")?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS run (state TEXT NOT NULL, volume TEXT, number TEXT);
         CREATE TABLE IF NOT EXISTS item (id INTEGER PRIMARY KEY, place TEXT, volume TEXT, number TEXT, size INTEGER, modified TEXT, state TEXT);",
    )?;
    match what {
        "clean" => clean(&area, &db)?,
        _ => recover(&area, &db)?,
    }
    Ok(true)
}

fn clean(area: &Area, db: &Connection) -> Result<(), Any> {
    let top = Folder::open(area.root())?;
    step();
    // 1. The whole plan is saved before the first file moves.
    let mut plan = Vec::new();
    db.execute_batch("BEGIN")?;
    for i in 0..ITEMS {
        let place = format!("place {i}");
        let s = top.child(OsStr::new(&place))?.item(OsStr::new("item"))?.stamp();
        db.execute(
            "INSERT INTO item VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'planned')",
            (i as i64, &place, s.volume.to_string(), s.number.to_string(), s.size as i64, s.modified.to_string()),
        )?;
        plan.push((place, s));
    }
    db.execute("INSERT INTO run (state) VALUES ('started')", ())?;
    step();
    db.execute_batch("COMMIT")?;
    step();
    // 2. Each file moves into the staging folder. Results are saved in batches of two.
    let staging = top.create_child(OsStr::new(STAGING))?;
    step();
    let mut waiting = Vec::new();
    for (i, (place, stamp)) in plan.iter().enumerate() {
        let folder = top.child(OsStr::new(place))?;
        step();
        move_checked(&folder, OsStr::new("item"), stamp, &staging, &staged_name(i))?;
        step();
        waiting.push(folder);
        if i % 2 == 1 {
            // The journal must never know more than the disk. Without this, Btrfs lost moves that were already recorded.
            staging.sync()?;
            for folder in waiting.drain(..) {
                folder.sync()?;
            }
            step();
            db.execute("UPDATE item SET state = 'staged' WHERE id <= ?1", [i as i64])?;
            step();
        }
    }
    drop(staging);
    // 3. The identity of the bundle is saved, so that it can be found in the Trash.
    let bundle = top.item(OsStr::new(STAGING))?.stamp();
    db.execute("UPDATE run SET state = 'to trash', volume = ?1, number = ?2", (bundle.volume.to_string(), bundle.number.to_string()))?;
    step();
    // 4. Stands for the Trash of the system, which also moves the folder in one step.
    let trash = top.child(OsStr::new("trash"))?;
    move_checked(&top, OsStr::new(STAGING), &top.item(OsStr::new(STAGING))?.stamp(), &trash, OsStr::new("$R1"))?;
    step();
    trash.sync()?;
    top.sync()?;
    step();
    db.execute("UPDATE run SET state = 'done'", ())?;
    step();
    Ok(())
}

fn staged_name(i: usize) -> OsString {
    format!("{i:06}").into()
}

/// Looks where each planned file is, and puts staged files back.
fn recover(area: &Area, db: &Connection) -> Result<(), Any> {
    let top = Folder::open(area.root())?;
    step();
    let run: Option<(String, Option<String>)> = db.query_row("SELECT state, number FROM run", (), |r| Ok((r.get(0)?, r.get(1)?))).ok();
    let Some((state, bundle)) = run else { return Ok(()) }; // Nothing was planned, so nothing moved.
    if state == "done" || state == "recovered" {
        return Ok(());
    }
    step();
    // Is the bundle already in the Trash? It is known by its identity, not by its name.
    if let Some(number) = bundle {
        let trash = top.child(OsStr::new("trash"))?;
        let mut found = false;
        trash.entries(&mut |e| {
            found |= trash.item(&e.name).is_ok_and(|i| i.stamp().number.to_string() == number);
            true
        })?;
        if found {
            trash.sync()?;
            db.execute("UPDATE run SET state = 'done'", ())?;
            step();
            return Ok(());
        }
    }
    let staging = match top.child(OsStr::new(STAGING)) {
        Ok(folder) => folder,
        Err(Refusal::NotFound) => {
            db.execute("UPDATE run SET state = 'recovered'", ())?;
            step();
            return Ok(());
        }
        Err(e) => return Err(e.into()),
    };
    // Device numbers change when the computer restarts, so the saved one says nothing. Everything is on the volume of the staging folder.
    let volume = top.item(OsStr::new(STAGING))?.stamp().volume;
    let mut query = db.prepare("SELECT id, place, number, size, modified FROM item")?;
    let items: Vec<(i64, String, Stamp)> = query
        .query_map((), |r| {
            let text = |i: usize| r.get::<_, String>(i);
            let stamp = Stamp {
                volume,
                number: text(2)?.parse().unwrap(),
                size: r.get::<_, i64>(3)? as u64,
                modified: text(4)?.parse().unwrap(),
                kind: crate::folder::Kind::File,
            };
            Ok((r.get(0)?, r.get(1)?, stamp))
        })?
        .collect::<Result<_, _>>()?;
    for (id, place, stamp) in items {
        // The disk decides, not the saved state, because results are saved in batches.
        let folder = top.child(OsStr::new(&place))?;
        match move_checked(&staging, &staged_name(id as usize), &stamp, &folder, OsStr::new("item")) {
            Ok(()) => folder.sync()?,
            Err(Refusal::NotFound) => {}
            Err(e) => return Err(e.into()),
        }
        step();
    }
    staging.sync()?;
    db.execute("UPDATE run SET state = 'recovered'", ())?;
    step();
    Ok(())
}

/// Every file must be whole, exist once, and be where the journal says.
fn verify(area: &Area, problems: &mut Vec<String>, when: &str) -> Result<&'static str, Any> {
    let db = Connection::open(area.path("journal.db")?)?;
    let state: String = db.query_row("SELECT state FROM run", (), |r| r.get(0)).unwrap_or_else(|_| "nothing planned".into());
    let trashed = state == "done";
    for i in 0..ITEMS {
        let content = format!("content {i}");
        let at_place = fs::read(area.root().join(format!("place {i}/item"))).ok();
        let in_trash = fs::read(area.root().join("trash/$R1").join(staged_name(i))).ok();
        let in_staging = fs::read(area.root().join(STAGING).join(staged_name(i))).ok();
        let (expected, others) = if trashed { (&in_trash, [&at_place, &in_staging]) } else { (&at_place, [&in_trash, &in_staging]) };
        if expected.as_deref() != Some(content.as_bytes()) || others.iter().any(|o| o.is_some()) {
            problems.push(format!("{when}: item {i} is not where the state {state:?} says"));
        }
    }
    Ok(match state.as_str() {
        "done" => "all files in the Trash",
        "recovered" => "all files put back",
        "nothing planned" => "nothing had moved",
        _ => {
            problems.push(format!("{when}: the state is still {state:?}"));
            "unfinished"
        }
    })
}
