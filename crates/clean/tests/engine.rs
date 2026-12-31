//! Cleaning, the Trash, putting back and the history, with made-up files and a made-up Trash.
// A release build has no made-up Trash and no fence. See real_trash.rs.
#![cfg(debug_assertions)]
#![allow(clippy::disallowed_methods)]

mod lab;

use lab::*;
use phclean_clean::*;
use phclean_core::scan::{Control, Exclusions, scan};
use phclean_core::tree::Id;
use phclean_safety::{Method, Reason};
use phclean_testkit::age;
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::time::Duration;

fn trash(plan: &PlanView, lab: &Lab) -> Result<RunResult, EngineError> {
    lab.engine.execute(plan.id, None, IfRefused::PutBack, &Control::default())
}

#[test]
fn cleans_into_one_folder_of_the_trash_and_puts_everything_back() {
    let lab = Lab::new();
    // The names are equal in different folders, or hard to store.
    let names = ["a", "deep/a", "deep/er/a", "with space ü.txt", "deep/%41"];
    let paths: Vec<_> = names.iter().map(|n| lab.cached(n)).collect();
    let personal = lab.world.file(lab.world.home("Documents/a"), b"mine");
    let before = files(&lab.world.places.root);
    let result = lab.clean();
    assert_eq!(states(&result), [ItemState::Trashed; 5]);
    assert_eq!((result.record.state, result.record.cleaned, result.record.scanned > 4), (RunState::Done, 5, true));
    assert!(paths.iter().all(|p| !p.exists()) && personal.exists());
    let listed = lab.engine.trash().unwrap();
    assert_eq!(listed.len(), 1, "one entry for the whole cleaning");
    assert!(listed[0].is_folder && listed[0].from.as_ref().unwrap().file_name().unwrap().to_string_lossy().starts_with("PhClean 20"));
    assert_eq!(files(&listed[0].place).len(), 5);

    let some = BTreeSet::from([0, 3]);
    assert!(lab.engine.restore(&result.record.id, &some, None).unwrap().iter().all(|r| r.result.is_ok()));
    assert_eq!(lab.engine.trash().unwrap().len(), 1, "the rest is still there");
    let back = lab.engine.restore(&result.record.id, &all(&result), None).unwrap();
    assert_eq!(back.iter().filter(|r| r.result.is_ok()).count(), 3, "two were back already");
    let now = files(&lab.world.places.root);
    assert!(before.iter().filter(|(p, _)| !p.starts_with(&lab.world.places.own)).all(|(p, c)| now.get(p) == Some(c)));
    assert_eq!(lab.engine.trash().unwrap(), [], "the empty folder left the Trash");
    assert!(lab.engine.db().items(&result.record.id).unwrap().iter().all(|i| i.state == ItemState::Restored));
}

#[test]
fn a_plan_runs_once_and_not_after_a_new_scan() {
    let lab = Lab::new();
    lab.cached("a");
    let old = lab.plan("REVIEW", Method::Trash).unwrap();
    let plan = lab.plan("REVIEW", Method::Trash).unwrap();
    let not_valid = |r| assert!(matches!(r, Err(EngineError::Plan(PlanError::NotValid))));
    not_valid(trash(&old, &lab));
    lab.engine.scan_started();
    not_valid(trash(&plan, &lab));
    let plan = lab.plan("REVIEW", Method::Trash).unwrap();
    trash(&plan, &lab).unwrap();
    not_valid(trash(&plan, &lab));
}

#[test]
fn a_plan_expires() {
    let lab = Lab::new();
    let a = lab.cached("a");
    let Lab { world, engine, refuses } = lab;
    let lab = Lab { world, engine: engine.with_expiry(Duration::from_millis(20)), refuses };
    let plan = lab.plan("REVIEW", Method::Trash).unwrap();
    std::thread::sleep(Duration::from_millis(40));
    assert!(matches!(trash(&plan, &lab), Err(EngineError::Plan(PlanError::NotValid))));
    assert!(a.exists());
}

#[test]
fn only_items_of_the_scan_can_be_selected() {
    let lab = Lab::new();
    lab.cached("a");
    let quick = lab.quick("REVIEW");
    let select = |items: HashSet<Id>| lab.engine.create_plan(Selection::Rules { quick: &quick, items: &items }, Method::Trash).err();
    assert!(matches!(select(HashSet::new()), Some(EngineError::Plan(PlanError::Empty))));
    let item = quick.found[0].items[0];
    assert!(matches!(select(HashSet::from([item, 99_999])), Some(EngineError::Plan(PlanError::UnknownItem))));
    assert!(matches!(select(HashSet::from([item, 0])), Some(EngineError::Plan(PlanError::UnknownItem))), "a folder");
}

#[test]
fn files_that_changed_after_the_preview_stay() {
    let lab = Lab::new();
    let names = ["bigger", "gone", "newer", "ok", "replaced"];
    let [bigger, gone, newer, ok, replaced] = names.map(|n| lab.cached(n));
    let plan = lab.plan("REVIEW", Method::Trash).unwrap();
    fs::write(&bigger, "more than before").unwrap();
    fs::remove_file(&gone).unwrap();
    age(&newer, 3);
    fs::rename(&replaced, lab.world.home("Documents/x")).unwrap();
    lab.world.old_file(&replaced, b"replaced", 9);
    let late = lab.cached("late");
    let result = trash(&plan, &lab).unwrap();
    let codes: Vec<_> = result.items.iter().map(|i| i.error.as_deref().unwrap_or("")).collect();
    assert_eq!(codes, ["CHANGED", "NOT_FOUND", "CHANGED", "", "CHANGED"]);
    assert!(bigger.exists() && newer.exists() && replaced.exists() && late.exists() && !ok.exists());
    assert_eq!((result.record.cleaned, result.record.skipped, result.record.failed), (1, 4, 0));
}

#[test]
fn if_the_trash_refuses_everything_goes_back() {
    let lab = Lab::new();
    for i in 0..1200 {
        lab.cached(&format!("d{}/f{i}", i % 7));
    }
    let before = files(&lab.world.cache());
    lab.refuse(true);
    let result = lab.clean();
    assert!(result.trash_refused);
    assert_eq!((result.record.state, result.record.cleaned, result.record.cleaned_bytes), (RunState::Returned, 0, 0));
    assert_eq!(files(&lab.world.cache()), before);
    assert_eq!(lab.engine.leftovers(), Vec::<std::path::PathBuf>::new());
    // Nothing is blocked after that.
    lab.refuse(false);
    assert_eq!(lab.clean().record.cleaned, 1200);
}

#[test]
fn the_quarantine_needs_consent_and_is_never_emptied_by_itself() {
    let lab = Lab::new();
    let (a, b) = (lab.cached("a"), lab.cached("b"));
    lab.refuse(true);
    let plan = lab.plan("REVIEW", Method::Trash).unwrap();
    let result = lab.engine.execute(plan.id, None, IfRefused::Quarantine, &Control::default()).unwrap();
    assert_eq!(states(&result), [ItemState::Quarantined; 2]);
    assert!(!a.exists() && !b.exists() && result.items.iter().all(|i| i.new_place.as_ref().unwrap().exists()));
    assert_eq!(lab.engine.db().clear_history(None).unwrap(), 0, "the record is needed to put them back");
    assert_eq!((lab.engine.leftovers().len(), lab.engine.unrecorded().unwrap().len()), (1, 0));
    let back = lab.engine.restore(&result.record.id, &BTreeSet::from([0]), None).unwrap();
    assert_eq!(back[0].result, Ok(a.clone()));
    assert_eq!(fs::read(&a).unwrap(), b"a");
    assert_eq!(lab.engine.delete_quarantined(&result.record.id, Confirmation::from_system_dialog()).unwrap(), 1);
    assert!(lab.engine.leftovers().is_empty() && a.exists());
}

#[test]
fn deleting_needs_the_safe_class_and_a_confirmation() {
    let lab = Lab::new();
    let a = lab.cached("a");
    let plan = lab.plan("REVIEW", Method::Delete).unwrap();
    assert_eq!(plan.items[0].refused, Some(Reason::NotForDeletion));
    let plan = lab.plan("SAFE", Method::Delete).unwrap();
    assert!(matches!(trash(&plan, &lab), Err(EngineError::Plan(PlanError::NotConfirmed))));
    assert!(a.exists());
    let plan = lab.plan("SAFE", Method::Delete).unwrap();
    let result = lab.engine.execute(plan.id, Some(Confirmation::from_system_dialog()), IfRefused::PutBack, &Control::default()).unwrap();
    assert_eq!(states(&result), [ItemState::Deleted]);
    assert!(!a.exists() && lab.engine.trash().unwrap().is_empty() && lab.engine.leftovers().is_empty());
    assert!(result.record.free_change.is_some());
}

#[test]
fn without_the_private_folder_nothing_is_deleted() {
    let lab = Lab::new();
    let paths = ["a", "b"].map(|n| lab.cached(n));
    fs::write(lab.world.places.own.join("staging"), "in the way").unwrap();
    let plan = lab.plan("SAFE", Method::Delete).unwrap();
    let result = lab.engine.execute(plan.id, Some(Confirmation::from_system_dialog()), IfRefused::PutBack, &Control::default()).unwrap();
    assert_eq!(states(&result), [ItemState::Failed; 2]);
    assert!(paths.iter().all(|p| p.exists()));
    assert_eq!(lab.engine.trash().unwrap(), []);
    // The Trash takes them one by one.
    let result = lab.clean();
    assert_eq!(states(&result), [ItemState::Trashed; 2]);
    assert_eq!(lab.engine.trash().unwrap().len(), 2);
}

#[test]
fn stops_between_two_files() {
    let lab = Lab::new();
    let a = lab.cached("a");
    let plan = lab.plan("REVIEW", Method::Trash).unwrap();
    let control = Control::default();
    control.cancel();
    let result = lab.engine.execute(plan.id, None, IfRefused::PutBack, &control).unwrap();
    assert_eq!((result.record.state, states(&result)), (RunState::Stopped, vec![ItemState::Skipped]));
    assert!(a.exists() && lab.engine.leftovers().is_empty());
}

#[test]
fn putting_back_never_overwrites() {
    let lab = Lab::new();
    let (a, b) = (lab.cached("a"), lab.cached("deep/b"));
    let result = lab.clean();
    let run = result.record.id.clone();
    fs::write(&a, "new").unwrap();
    fs::remove_dir(b.parent().unwrap()).unwrap();
    let back = lab.engine.restore(&run, &all(&result), None).unwrap();
    assert_eq!(back[0].result.as_ref().unwrap_err().code(), "EXISTS");
    assert_eq!(back[1].result, Ok(b.clone()), "the missing folder was created again");
    assert_eq!((fs::read(&a).unwrap(), fs::read(&b).unwrap()), (b"new".to_vec(), b"deep/b".to_vec()));
    // Another folder works, also a new one in the home folder. A place of the system does not.
    let odd = if cfg!(windows) { "Windows" } else { "etc" };
    lab.world.area.dir(lab.world.places.root.join(odd)).unwrap();
    let system = lab.engine.restore(&run, &BTreeSet::from([0]), Some(&lab.world.places.root.join(odd))).unwrap();
    assert!(system[0].result.is_err());
    let other = lab.world.home("Documents/back");
    assert_eq!(lab.engine.restore(&run, &BTreeSet::from([0]), Some(&other)).unwrap()[0].result, Ok(other.join("a")));
    assert_eq!(fs::read(other.join("a")).unwrap(), b"a");
}

#[test]
fn only_what_phclean_put_into_the_trash_goes_back() {
    let lab = Lab::new();
    let [a, b] = ["a", "b"].map(|n| lab.cached(n));
    let plan = lab.plan("REVIEW", Method::Trash).unwrap();
    assert_eq!((plan.up_to(), plan.items[0].rule.as_deref()), (plan.items.iter().map(|i| i.frees).sum(), Some("test.app")));
    let result = trash(&plan, &lab).unwrap();
    let run = &result.record.id;
    assert_eq!(lab.engine.can_return(run).unwrap(), all(&result));
    let bundle = lab.engine.trash().unwrap().remove(0);
    assert_eq!(lab.engine.trashed_bundles().unwrap(), BTreeSet::from([bundle.place.clone()]));
    // Another program changes one file there.
    let place = files(&bundle.place).into_iter().find(|(_, content)| content == b"a").unwrap().0;
    fs::write(&place, "something else").unwrap();
    let back = lab.engine.restore(run, &all(&result), None).unwrap();
    assert_eq!(back[0].result.as_ref().unwrap_err().code(), "CHANGED");
    assert_eq!(back[1].result, Ok(b));
    assert!(!a.exists() && place.exists());
    // The number of an entry with another old place is not an entry of the Trash.
    let wrong = phclean_clean::trash::Trashed { from: Some(lab.world.home("Documents/x")), ..bundle.clone() };
    assert!(lab.engine.restore_from_trash(&wrong, None).is_err());
    assert!(lab.engine.delete_from_trash(&[wrong], Confirmation::from_system_dialog()).is_err());
    assert!(bundle.place.exists());
}

#[test]
fn says_what_could_not_be_deleted_from_the_trash() {
    let lab = Lab::new();
    lab.cached("a");
    lab.clean();
    let listed = lab.engine.trash().unwrap();
    // Too deep, on purpose. Names of one letter keep the path short enough for Windows.
    fs::create_dir_all((0..260).fold(listed[0].place.clone(), |p, _| p.join("d"))).unwrap();
    assert_eq!(lab.engine.delete_from_trash(&listed, Confirmation::from_system_dialog()).unwrap(), 1);
    assert!(listed[0].place.exists());
}

#[test]
fn says_when_the_trash_was_emptied() {
    let lab = Lab::new();
    lab.cached("a");
    let result = lab.clean();
    let listed = lab.engine.trash().unwrap();
    assert_eq!(lab.engine.delete_from_trash(&listed, Confirmation::from_system_dialog()).unwrap(), 0);
    assert_eq!(lab.engine.trash().unwrap(), []);
    let back = lab.engine.restore(&result.record.id, &all(&result), None).unwrap();
    assert_eq!(back[0].result.as_ref().unwrap_err().code(), "NOT_FOUND");
    // An entry that is not in the Trash is refused, whatever its path says.
    let mut made_up = listed[0].clone();
    made_up.place = lab.world.home("Documents");
    assert!(lab.engine.delete_from_trash(&[made_up], Confirmation::from_system_dialog()).is_err());
    assert!(lab.world.home("Documents").exists());
}

#[test]
fn duplicates_go_one_by_one_and_one_copy_always_stays() {
    let lab = Lab::new();
    let folder = lab.world.home("Pictures");
    let [a, b, c] = ["a", "b", "c"].map(|n| lab.world.old_file(folder.join(n), b"the same picture", 5));
    let (scan, found) = lab.duplicates(&folder);
    let ids: Vec<Id> = found.groups[0].copies.iter().map(|c| c.id).collect();
    let plan =
        |ids: &[Id], method| lab.engine.create_plan(Selection::Duplicates { scan: &scan, found: &found, remove: &ids.iter().copied().collect() }, method);
    assert!(matches!(plan(&ids, Method::Trash), Err(EngineError::Plan(PlanError::NoCopyStays))));
    assert!(matches!(plan(&ids[1..], Method::Delete), Err(EngineError::Plan(PlanError::TrashOnly))));
    let view = plan(&ids[1..], Method::Trash).unwrap();
    let result = trash(&view, &lab).unwrap();
    assert_eq!(states(&result), [ItemState::Trashed; 2]);
    assert_eq!([&a, &b, &c].iter().filter(|p| p.exists()).count(), 1);
    let listed = lab.engine.trash().unwrap();
    assert_eq!(listed.len(), 2, "each file by itself");
    lab.engine.restore_from_trash(&listed[0], None).unwrap();
    lab.engine.restore(&result.record.id, &all(&result), None).unwrap();
    assert!(a.exists() && b.exists() && c.exists() && lab.engine.trash().unwrap().is_empty());
}

#[test]
fn a_copy_with_one_other_byte_stays() {
    let lab = Lab::new();
    let folder = lab.world.home("Pictures");
    let content = vec![7; 3_000_000];
    let paths = ["a", "b"].map(|n| lab.world.old_file(folder.join(n), &content, 5));
    let (scan, found) = lab.duplicates(&folder);
    let copy = &found.groups[0].copies[1];
    let remove = HashSet::from([copy.id]);
    let select = || lab.engine.create_plan(Selection::Duplicates { scan: &scan, found: &found, remove: &remove }, Method::Trash).unwrap();
    // Same size and same time, but one byte in the middle is different.
    let time = fs::metadata(&copy.path).unwrap().modified().unwrap();
    let change = |byte: u8| {
        use std::io::{Seek, SeekFrom, Write};
        let mut f = fs::File::options().write(true).open(&copy.path).unwrap();
        f.seek(SeekFrom::Start(1_500_000)).unwrap();
        f.write_all(&[byte]).unwrap();
        f.set_modified(time).unwrap();
    };
    change(8);
    let result = trash(&select(), &lab).unwrap();
    assert_eq!((states(&result), result.items[0].error.as_deref()), (vec![ItemState::Skipped], Some("CHANGED")));
    change(7);
    let view = select();
    let kept = &found.groups[0].copies[0].path;
    fs::rename(kept, lab.world.home("moved")).unwrap();
    let result = trash(&view, &lab).unwrap();
    assert_eq!(states(&result), [ItemState::Skipped], "the copy that should stay is gone");
    fs::rename(lab.world.home("moved"), kept).unwrap();
    assert_eq!(states(&trash(&select(), &lab).unwrap()), [ItemState::Trashed]);
    assert!(kept.exists() && paths.iter().filter(|p| p.exists()).count() == 1);
}

#[test]
fn large_files_go_to_the_trash_but_protected_ones_do_not() {
    let lab = Lab::new();
    let film = lab.world.file(lab.world.home("Documents/film"), b"long");
    let key = lab.world.file(lab.world.home(".ssh/id"), b"key");
    let scan = scan(std::slice::from_ref(&lab.world.places.home), &Exclusions::default(), &Control::default());
    let find = |p: &std::path::Path| scan.tree.ids().find(|&i| scan.tree.path(i) == p).unwrap();
    let items = HashSet::from([find(&film), find(&key)]);
    let view = lab.engine.create_plan(Selection::LargeFiles { scan: &scan, items: &items }, Method::Trash).unwrap();
    assert_eq!(view.allowed().map(|i| &i.path).collect::<Vec<_>>(), [&film]);
    let result = trash(&view, &lab).unwrap();
    assert_eq!((result.record.cleaned, result.record.skipped), (1, 1));
    assert!(!film.exists() && key.exists());
}

#[test]
fn only_one_phclean_for_each_user() {
    let lab = Lab::new();
    let bin = phclean_clean::trash::MadeUpBin::new(lab.world.area.path("trash").unwrap());
    assert!(matches!(Lab::engine(&lab.world, Box::new(bin)), Err(EngineError::AlreadyOpen)));
}

#[test]
fn a_damaged_database_blocks_cleaning_while_files_wait() {
    let lab = Lab::new();
    lab.cached("a");
    lab.refuse(true);
    let plan = lab.plan("REVIEW", Method::Trash).unwrap();
    lab.engine.execute(plan.id, None, IfRefused::Quarantine, &Control::default()).unwrap();
    let Lab { world, engine, .. } = lab;
    drop(engine);
    for end in ["-wal", "-shm"] {
        let _ = fs::remove_file(world.places.own.join(format!("phclean.db{end}")));
    }
    fs::write(world.places.own.join("phclean.db"), vec![0x55; 9000]).unwrap();
    let lab = Lab::on(world);
    assert!(lab.engine.db().damaged.as_ref().is_some_and(|p| p.exists()), "the old file is kept");
    let Lab { world, engine, .. } = lab;
    drop(engine);
    let lab = Lab::on(world);
    assert!(lab.engine.db().damaged.is_none(), "after a second start, the new database is fine");
    lab.cached("b");
    let plan = lab.plan("REVIEW", Method::Trash).unwrap();
    assert!(matches!(trash(&plan, &lab), Err(EngineError::Leftovers)));
    assert_eq!((lab.engine.leftovers().len(), lab.engine.unrecorded().unwrap().len()), (1, 1));
    lab.refuse(true);
    assert_eq!(lab.engine.trash_leftovers().unwrap(), 1, "what the Trash refuses is counted");
    assert_eq!(lab.engine.leftovers().len(), 1, "and it stays");
    lab.refuse(false);
    assert_eq!(lab.engine.trash_leftovers().unwrap(), 0);
    assert_eq!(files(&lab.engine.trash().unwrap()[0].place).values().next().unwrap(), b"a", "the user finds the file in the Trash");
    assert_eq!(lab.clean().record.cleaned, 1);
}

/// Deleting the history leaves no old folder names in any file of PhClean.
#[test]
fn a_deleted_history_is_gone() {
    let lab = Lab::new();
    lab.cached("a");
    lab.clean();
    let own = &lab.world.places.own;
    let copy = own.join("phclean.db.version-0");
    std::fs::copy(own.join("phclean.db"), &copy).unwrap();
    let holds = || {
        let name = lab.world.places.home.file_name().unwrap().to_string_lossy().into_owned();
        let part = lab.world.places.home.parent().unwrap().join(name).to_string_lossy().into_owned();
        let wide: Vec<u8> = part.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let part = if cfg!(windows) { wide } else { part.into_bytes() };
        let files = std::fs::read_dir(own).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_file() && !p.ends_with("phclean.lock"));
        files.filter(|p| std::fs::read(p).unwrap().windows(part.len()).any(|w| w == part)).count()
    };
    assert!(holds() > 0);
    lab.engine.forget_history().unwrap();
    assert_eq!(holds(), 0);
    assert!(!copy.exists() && lab.engine.db().runs().unwrap().is_empty());
}

#[test]
fn the_log_is_short_and_can_be_turned_off() {
    let lab = Lab::new();
    lab.engine.note("one");
    assert!(lab.engine.log_text().unwrap().ends_with(" UTC  one\n"));
    for _ in 0..5001 {
        lab.engine.db().note("x").unwrap();
    }
    assert_eq!(lab.engine.db().log().unwrap().len(), 5000);
    lab.engine.tidy_log().unwrap();
    assert_eq!(lab.engine.db().log().unwrap().len(), 5000, "nothing is old");
    lab.engine.set_setting("log_days", "off").unwrap();
    lab.engine.note("two");
    lab.engine.tidy_log().unwrap();
    assert_eq!(lab.engine.log_text().unwrap(), "");
}

#[test]
fn settings_cannot_weaken_safety() {
    let lab = Lab::new();
    for (key, value) in [
        ("theme", "dark"),
        ("language", "pt-BR"),
        ("history_days", "30"),
        ("rule.linux.temp", "off"),
        ("duplicate_min_size", "1"),
        ("large_file_size", "1"),
        ("log_days", "off"),
        ("log_days", "7"),
        ("scan_depth", "all"),
        ("scan_depth", "5"),
        ("first_method", "ask"),
        ("welcome", "done"),
        ("rows", "compact"),
    ] {
        lab.engine.set_setting(key, value).unwrap();
        assert_eq!(lab.engine.db().setting(key).unwrap().as_deref(), Some(value));
    }
    for (key, value) in [
        ("policy", "off"),
        ("protected", ""),
        ("theme", "x"),
        ("history_days", "0"),
        ("rule.", "on"),
        ("rule.a", "maybe"),
        ("duplicate_min_size", "-1"),
        ("duplicate_min_size", "0"),
        ("large_file_size", "0"),
        ("log_days", "0"),
        ("log_days", "400"),
        ("scan_depth", "0"),
        ("scan_depth", "deep"),
        ("first_method", "delete"),
        ("welcome", "no"),
        ("rows", "x"),
        ("language", "en us"),
        ("language", "en-US-abcdefgh"),
    ] {
        assert!(matches!(lab.engine.set_setting(key, value), Err(EngineError::Setting)), "{key}={value}");
    }
}

#[test]
fn the_history_can_be_read_exported_and_forgotten() {
    let lab = Lab::new();
    lab.cached("a,b");
    lab.clean();
    let shown = |hide| lab.engine.history_report(hide).unwrap();
    let home = lab.world.places.home.to_string_lossy().into_owned();
    let text = |hide| shown(hide).to_csv();
    assert!(text(false).contains(&home) && !text(true).contains(&home) && text(true).contains('~'));
    assert_eq!(lab.engine.tidy_history().unwrap(), 0, "it is not old");
    let report = lab.world.home("report.csv");
    save_report(&report, &text(true)).unwrap();
    assert_eq!(fs::read_to_string(&report).unwrap(), text(true));
    assert!(save_report(&report, "other").is_err());
    assert_eq!(fs::read_to_string(&report).unwrap(), text(true), "a file is never replaced");
    assert_eq!(lab.engine.db().clear_history(None).unwrap(), 1);
    assert!(lab.engine.db().runs().unwrap().is_empty());
    assert_eq!(lab.engine.trash().unwrap().len(), 1, "forgetting does not touch files");
}

#[cfg(unix)]
#[test]
fn only_the_user_can_read_what_phclean_keeps() {
    use std::os::unix::fs::PermissionsExt;
    let lab = Lab::new();
    lab.cached("a");
    lab.refuse(true);
    lab.clean();
    let mode = |p: &str| fs::metadata(lab.world.places.own.join(p)).unwrap().permissions().mode() & 0o777;
    assert_eq!((mode("phclean.db"), mode("staging")), (0o600, 0o700));
}
