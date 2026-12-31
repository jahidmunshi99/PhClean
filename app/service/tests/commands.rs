//! The commands as the interface uses them, with the real engine and made-up files.

use phclean_service::desktop::Pretend;
use phclean_service::{App, COMMANDS, Practice, WINDOW_COMMANDS};
use serde_json::{Value, json};
use std::path::Path;
use std::time::{Duration, Instant};

fn open(desktop: Pretend, share: u32) -> App {
    App::open(Practice::new(share), Box::new(desktop)).unwrap()
}

fn app() -> App {
    open(Pretend::default(), 20)
}

fn ask(app: &App, name: &str, args: Value) -> Value {
    app.call(name, args).unwrap_or_else(|f| panic!("{name}: {f:?}"))
}

fn wait(app: &App) -> Value {
    let start = Instant::now();
    loop {
        let job = ask(app, "get_job", Value::Null);
        if ["done", "stopped", "failed"].contains(&job["state"].as_str().unwrap()) {
            return job;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "{job}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn scan(app: &App) -> Value {
    ask(app, "start_scan", json!({ "kind": "quick", "groups": ["temporary", "caches", "developer"] }));
    let job = wait(app);
    assert_eq!(job["state"], "done", "{job}");
    assert!(job["parts"].as_array().unwrap().iter().all(|p| p["state"] == "done"), "{job}");
    ask(app, "get_candidates", Value::Null)
}

fn files(folder: &Path) -> usize {
    std::fs::read_dir(folder).unwrap().map(|e| e.unwrap()).map(|e| if e.path().is_dir() { files(&e.path()) } else { 1 }).sum()
}

fn code(app: &App, name: &str, args: Value) -> String {
    app.call(name, args).unwrap_err().code
}

#[test]
fn from_scan_to_put_back() {
    let app = app();
    let before = files(app.practice().home());
    let found = scan(&app);
    let rows = found["rows"].as_array().unwrap();
    let edge = rows.iter().find(|r| r["name"].as_str().unwrap().contains("Edge")).unwrap();
    assert_eq!(edge["locked"]["reason"], "Running");
    let open: Vec<_> = rows.iter().filter(|r| r["locked"].is_null()).map(|r| r["id"].clone()).collect();
    assert!(open.len() > 5, "{rows:#?}");
    let page = ask(&app, "get_files", json!({ "scan": found["scan"], "row": open[0], "offset": 0, "limit": 3 }));
    let left_out = page["lines"][0]["id"].clone();
    let plan = ask(&app, "create_plan", json!({ "scan": found["scan"], "tool": "rules", "rows": open, "without": [left_out], "method": "trash" }));
    assert_eq!(plan["refused"], json!([]));
    assert_eq!(plan["can_delete"], false);
    let list = ask(&app, "get_plan", json!({ "plan": plan["id"], "offset": 0, "limit": 500 }));
    assert_eq!(list["total"], plan["files"]);
    ask(&app, "execute_plan", json!({ "plan": plan["id"] }));
    let job = wait(&app);
    assert_eq!((&job["state"], &job["files"]), (&json!("done"), &plan["files"]));
    let run = ask(&app, "get_run", json!({ "run": job["run"] }));
    assert_eq!((&run["cleaned"], &run["can_return"], &run["bytes"]), (&plan["files"], &plan["files"], &plan["bytes"]));
    assert_eq!(code(&app, "execute_plan", json!({ "plan": plan["id"] })), "PLAN_NOT_VALID", "only once");
    assert_eq!(code(&app, "create_plan", json!({ "scan": found["scan"], "tool": "rules", "rows": [0], "method": "trash" })), "OLD_SCAN");
    assert!(ask(&app, "get_candidates", Value::Null).is_null());
    let back = ask(&app, "restore_items", json!({ "run": job["run"] }));
    assert_eq!((&back["returned"], &back["stayed"]), (&plan["files"], &json!([])));
    assert_eq!(files(app.practice().home()), before);
    assert_eq!(ask(&app, "get_history", Value::Null).as_array().unwrap().len(), 1);
    assert_eq!(code(&app, "restore_items", json!({ "run": job["run"] })), "NOTHING_CHOSEN");
}

#[test]
fn a_file_that_changed_stays_and_is_named() {
    let app = app();
    let found = scan(&app);
    let row = found["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Temporary files").unwrap();
    let args = json!({ "scan": found["scan"], "tool": "rules", "rows": [row["id"]], "method": "trash" });
    let first = ask(&app, "get_files", json!({ "scan": found["scan"], "row": row["id"], "offset": 0, "limit": 1 }));
    let path = Path::new(first["lines"][0]["folder"].as_str().unwrap()).join(first["lines"][0]["name"].as_str().unwrap());
    #[allow(clippy::disallowed_methods)]
    std::fs::write(&path, "new").unwrap();
    let plan = ask(&app, "create_plan", args);
    assert_eq!(plan["refused"].as_array().unwrap().len(), 1, "{plan}");
    assert_eq!(plan["refused"][0]["files"], 1);
    ask(&app, "execute_plan", json!({ "plan": plan["id"] }));
    let job = wait(&app);
    let run = ask(&app, "get_run", json!({ "run": job["run"] }));
    assert_eq!(run["stayed"][0]["files"], 1, "{run}");
    assert!(path.exists());
}

#[test]
fn a_refusing_trash_leaves_everything() {
    let app = app();
    let before = files(app.practice().home());
    let found = scan(&app);
    let rows: Vec<_> = found["rows"].as_array().unwrap().iter().filter(|r| r["locked"].is_null()).map(|r| r["id"].clone()).collect();
    app.practice().trash_refuses(true);
    let plan = ask(&app, "create_plan", json!({ "scan": found["scan"], "tool": "rules", "rows": rows, "method": "trash" }));
    ask(&app, "execute_plan", json!({ "plan": plan["id"] }));
    let job = wait(&app);
    let run = ask(&app, "get_run", json!({ "run": job["run"] }));
    assert_eq!((&run["state"], &run["cleaned"]), (&json!("returned"), &json!(0)), "{run}");
    assert_eq!(files(app.practice().home()), before);
}

#[test]
fn a_deep_scan_finds_copies() {
    let app = app();
    let places = ask(&app, "get_places", Value::Null);
    ask(&app, "start_scan", json!({ "kind": "deep", "places": [places[0]["id"]], "duplicates": true }));
    assert_eq!(wait(&app)["state"], "done");
    let last = ask(&app, "get_overview", Value::Null)["last"].clone();
    assert_eq!(last["duplicates"], (3_400 * 2 + 2_900 + 1_700) * 1024);
}

fn settle(app: &App, key: &str, value: &str) {
    ask(app, "set_setting", json!({ "key": key, "value": value }));
}

#[test]
fn a_type_of_file_is_left_alone() {
    let app = app();
    let add = |t: &str| json!({ "kind": "name", "file_type": t, "item": null });
    let copies = || {
        let scan = deep(&app);
        ask(&app, "get_duplicates", json!({ "scan": scan, "sort": "size", "offset": 0, "limit": 9 }))["total"].clone()
    };
    assert_eq!(copies(), 3);
    for bad in ["", ".", "*", "a/b", "..", "a*", "a?", "a..b", "\u{202e}", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "a b", "[a]"] {
        assert_eq!(code(&app, "add_exclusion", add(bad)), "FILE_TYPE", "{bad:?}");
    }
    assert_eq!(code(&app, "add_exclusion", json!({ "kind": "name", "item": null })), "FILE_TYPE");
    let list = ask(&app, "add_exclusion", add(" *.PDF "));
    assert_eq!((&list[0]["value"], &list[0]["found"]), (&json!("*.pdf"), &json!(true)));
    assert_eq!(copies(), 2);
    assert_eq!(ask(&app, "remove_exclusion", json!({ "id": 0 })), json!([]));
}

#[test]
fn the_next_deep_scan_starts_with_the_same_places() {
    let practice = Practice::new(20);
    let pictures = practice.home().join("Pictures");
    let app = App::open(practice, Box::new(Pretend { folder: Some(pictures.clone()), ..Pretend::default() })).unwrap();
    let first = ask(&app, "get_places", Value::Null);
    assert_eq!((&first[0]["kind"], &first[0]["usual"]), (&json!("home"), &json!(true)));
    let places = ask(&app, "choose_folder", Value::Null);
    let id = &places.as_array().unwrap().last().unwrap()["id"];
    ask(&app, "start_scan", json!({ "kind": "deep", "places": [id] }));
    wait(&app);
    let usual: Vec<_> = ask(&app, "get_places", Value::Null).as_array().unwrap().iter().filter(|p| p["usual"] == true).map(|p| p["path"].clone()).collect();
    assert_eq!(usual, [json!(pictures.to_string_lossy())]);
}

#[test]
fn the_log_names_no_file_and_no_folder() {
    let practice = Practice::new(20);
    let (home, root) = (practice.home().to_path_buf(), practice.root().to_path_buf());
    let app = App::open(practice, Box::new(Pretend { folder: Some(home.clone()), ..Pretend::default() })).unwrap();
    settle(&app, "scan_depth", "1");
    let scan_id = deep(&app);
    let found = scan(&app);
    let row = found["rows"].as_array().unwrap().iter().find(|r| r["name"] == "Temporary files").unwrap();
    let plan = ask(&app, "create_plan", json!({ "scan": found["scan"], "tool": "rules", "rows": [row["id"]], "method": "trash" }));
    app.practice().trash_refuses(true);
    ask(&app, "execute_plan", json!({ "plan": plan["id"] }));
    wait(&app);
    code(&app, "/home/secret.txt", Value::Null);
    code(&app, "open_page", json!({ "page": "secret.txt" }));
    code(&app, "get_run", json!({ "run": "secret.txt" }));
    code(&app, "get_files", json!({ "scan": scan_id, "secret.txt": 1 }));
    let log = ask(&app, "get_log", Value::Null)["text"].as_str().unwrap().to_owned();
    for part in [
        "start: version",
        "TOO_DEEP",
        "quick: ",
        "cleaning: cache, trash, returned",
        "TRASH_UNAVAILABLE",
        "unknown command: UNKNOWN_COMMAND",
        "open_page: BAD_INPUT",
    ] {
        assert!(log.contains(part), "{part} is missing in\n{log}");
    }
    let names = ["secret", "installer", "Beach", root.file_name().unwrap().to_str().unwrap(), "/home", "Users"];
    assert!(names.iter().all(|n| !log.contains(n)) && !log.contains('\\'), "{log}");
    assert_eq!(ask(&app, "save_report", json!({ "what": "log", "format": "txt", "hide": true })), json!(true));
    let saved = std::fs::read_to_string(home.join("phclean-log.txt")).unwrap();
    assert!(saved.starts_with(&log));
    assert_eq!(ask(&app, "clear_log", Value::Null)["text"], "");
}

/// The interface could be faulty or taken over. Nothing it sends may do more than the design allows.
#[test]
fn strange_input_is_refused() {
    let app = app();
    let found = scan(&app);
    let locked = found["rows"].as_array().unwrap().iter().find(|r| !r["locked"].is_null()).unwrap()["id"].clone();
    let plan = |rows: Value, method: &str| json!({ "scan": found["scan"], "tool": "rules", "rows": rows, "method": method });
    assert_eq!(code(&app, "create_plan", plan(json!([locked]), "trash")), "PLAN_EMPTY", "an open program");
    assert_eq!(code(&app, "create_plan", plan(json!([9999]), "trash")), "PLAN_EMPTY");
    assert_eq!(code(&app, "create_plan", plan(json!([]), "trash")), "PLAN_EMPTY");
    assert_eq!(code(&app, "create_plan", plan(json!(["/etc/passwd"]), "trash")), "BAD_INPUT");
    assert_eq!(code(&app, "create_plan", json!({ "scan": 1, "tool": "rules", "path": "/", "method": "trash" })), "BAD_INPUT", "unknown field");
    let open: Vec<_> = found["rows"].as_array().unwrap().iter().filter(|r| r["locked"].is_null()).map(|r| r["id"].clone()).collect();
    if let Ok(p) = app.call("create_plan", plan(json!(open), "delete")) {
        let lines = p["lines"].as_array().unwrap();
        assert!(lines.iter().all(|l| l["class"] == "safe" || l["files"] == 0), "only safe rules may delete for good: {lines:?}");
        assert_eq!(code(&app, "execute_plan", json!({ "plan": p["id"] })), "NOT_CONFIRMED");
    }
    assert_eq!(code(&app, "create_plan", json!({ "scan": found["scan"], "tool": "large_files", "items": [1], "method": "trash" })), "OLD_SCAN");
    assert_eq!(code(&app, "set_setting", json!({ "key": "policy", "value": "off" })), "SETTING");
    assert_eq!(code(&app, "delete_everything", Value::Null), "UNKNOWN_COMMAND");
    assert_eq!(code(&app, "start_scan", json!({ "kind": "deep", "places": [7] })), "UNKNOWN_ITEM");
    assert_eq!(code(&app, "start_scan", json!({ "kind": "clean" })), "BAD_INPUT");
    for name in COMMANDS {
        for args in [json!({ "x": 1 }), json!([1]), json!("a"), json!({ "scan": -1 }), json!({ "run": "../../x", "offset": 4294967295u32, "limit": 0 })] {
            // Any answer is fine, but the program must not fall over.
            let _ = app.call(name, args);
        }
    }
}

#[test]
fn a_scan_can_wait_and_stop() {
    let app = open(Pretend::default(), 1);
    ask(&app, "start_scan", json!({ "kind": "deep", "places": [0], "duplicates": true }));
    let paused = ask(&app, "pause_job", Value::Null);
    if paused["state"] == "paused" {
        assert_eq!(code(&app, "start_scan", json!({ "kind": "deep", "places": [0] })), "BUSY");
    }
    ask(&app, "cancel_job", Value::Null);
    let end = wait(&app);
    assert!(end["state"] == "stopped" || end["state"] == "done", "{end}");
    if end["state"] == "stopped" {
        assert!(end["scan"].is_null());
    }
}

/// The window grants exactly the commands that exist, one by one.
#[test]
fn only_the_pages_of_phclean_can_be_opened() {
    let app = app();
    for page in ["releases", "source", "problems"] {
        ask(&app, "open_page", json!({ "page": page }));
    }
    for page in ["", "https://example.com", "releases/../../x"] {
        assert_eq!(code(&app, "open_page", json!({ "page": page })), "BAD_INPUT");
    }
}

#[test]
fn the_window_grants_nothing_else() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../src-tauri/capabilities/main.json")).unwrap();
    let main: Value = serde_json::from_str(&text).unwrap();
    let granted: Vec<_> = main["permissions"].as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_owned()).collect();
    let real: Vec<_> = COMMANDS.iter().chain(WINDOW_COMMANDS).map(|c| format!("allow-{}", c.replace('_', "-"))).collect();
    assert_eq!(granted, real);
    assert_eq!(main["windows"], json!(["main"]));
}

fn deep(app: &App) -> Value {
    let places = ask(app, "get_places", Value::Null);
    ask(app, "start_scan", json!({ "kind": "deep", "places": [places[0]["id"]], "duplicates": true }));
    wait(app)["scan"].clone()
}

#[test]
fn copies_are_listed_and_one_always_stays() {
    let app = app();
    let scan = deep(&app);
    let list = ask(&app, "get_duplicates", json!({ "scan": scan, "sort": "size", "offset": 0, "limit": 10 }));
    assert_eq!((&list["total"], &list["groups"][0]["copies"], &list["groups"][0]["kind"]), (&json!(3), &json!(3), &json!("image")), "{list}");
    let some = ask(&app, "get_duplicates", json!({ "scan": scan, "sort": "name", "kind": "document", "offset": 0, "limit": 10 }));
    assert_eq!(some["total"], 1);
    let group = ask(&app, "get_copies", json!({ "scan": scan, "group": list["groups"][0]["id"] }));
    assert!(group["copies"][0]["file"]["folder"].as_str().unwrap().ends_with("Pictures"), "{group}");
    let ids: Vec<_> = group["copies"].as_array().unwrap().iter().map(|c| c["file"]["id"].clone()).collect();
    let plan = |items: Value| json!({ "scan": scan, "tool": "duplicates", "items": items, "method": "trash" });
    assert_eq!(code(&app, "create_plan", plan(json!(ids))), "NO_COPY_STAYS");
    let plan = ask(&app, "create_plan", plan(list["groups"][0]["removable"].clone()));
    assert_eq!(plan["files"], 2);
    ask(&app, "execute_plan", json!({ "plan": plan["id"] }));
    assert_eq!(wait(&app)["state"], "done");
    let after = ask(&app, "get_duplicates", json!({ "scan": scan, "sort": "size", "offset": 0, "limit": 10 }));
    assert_eq!(after["total"], 2, "the group is gone from the list");
}

#[test]
fn the_map_adds_up_and_large_files_can_be_found() {
    let app = app();
    let scan = deep(&app);
    let storage = ask(&app, "get_storage", json!({ "scan": scan }));
    let top = ask(&app, "get_folder", json!({ "scan": scan, "folder": null }));
    assert_eq!((&top["bytes"], &top["files"]), (&storage["bytes"], &storage["files"]));
    let sum: u64 = top["areas"].as_array().unwrap().iter().map(|a| a["bytes"].as_u64().unwrap()).sum();
    assert_eq!(sum + top["other_bytes"].as_u64().unwrap(), top["bytes"].as_u64().unwrap());
    let videos = top["areas"].as_array().unwrap().iter().find(|a| a["name"] == "Videos").unwrap();
    let inside = ask(&app, "get_folder", json!({ "scan": scan, "folder": videos["id"] }));
    assert_eq!((inside["steps"].as_array().unwrap().len(), inside["areas"].as_array().unwrap().len()), (2, 2));
    let file = inside["areas"][0]["id"].clone();
    assert_eq!(code(&app, "get_folder", json!({ "scan": scan, "folder": file })), "UNKNOWN_ITEM");
    assert_eq!(code(&app, "get_folder", json!({ "scan": scan, "folder": 4_000_000_000u32 })), "UNKNOWN_ITEM");
    let large = ask(&app, "get_largest", json!({ "scan": scan, "min_size": 10_000_000, "sort": "size", "offset": 0, "limit": 10 }));
    assert_eq!((&large["total"], &large["lines"][0]["name"]), (&json!(3), &json!("Holiday 2025.mp4")), "{large}");
    assert!(large["lines"][0]["why"].is_null());
    let letter = ask(&app, "get_largest", json!({ "scan": scan, "min_size": 1, "search": "letter", "sort": "size", "offset": 0, "limit": 10 }));
    let shown = ask(&app, "get_preview", json!({ "scan": scan, "item": letter["lines"][0]["id"] }));
    assert!(["text", "facts"].contains(&shown["kind"].as_str().unwrap()));
    ask(&app, "show_in_folder", json!({ "scan": scan, "item": letter["lines"][0]["id"] }));
}

#[test]
fn the_trash_needs_the_dialog_of_the_system() {
    for agrees in [false, true] {
        let app = open(Pretend { agrees, ..Pretend::default() }, 20);
        let found = scan(&app);
        let rows: Vec<_> = found["rows"].as_array().unwrap().iter().filter(|r| r["locked"].is_null()).map(|r| r["id"].clone()).collect();
        let plan = ask(&app, "create_plan", json!({ "scan": found["scan"], "tool": "rules", "rows": rows, "method": "trash" }));
        ask(&app, "execute_plan", json!({ "plan": plan["id"] }));
        let run = wait(&app)["run"].clone();
        let trash = ask(&app, "get_trash", Value::Null);
        assert_eq!((&trash["lines"][0]["cleaning"], &trash["bytes"]), (&json!(true), &plan["bytes"]), "{trash}");
        assert_eq!(code(&app, "restore_from_trash", json!({ "items": [0] })), "USE_HISTORY");
        assert_eq!(ask(&app, "delete_from_trash", json!({ "items": [] })), json!({ "agreed": agrees, "failed": 0 }));
        let left = if agrees { json!(0) } else { plan["files"].clone() };
        assert_eq!(ask(&app, "get_run", json!({ "run": run }))["can_return"], left, "the history knows what is gone");
    }
}

#[test]
fn places_can_be_left_alone() {
    let practice = Practice::new(20);
    let pictures = practice.home().join("Pictures");
    let app = App::open(practice, Box::new(Pretend { folder: Some(pictures), file: Some("/etc/hosts".into()), agrees: true })).unwrap();
    let list = ask(&app, "add_exclusion", json!({ "kind": "path" }));
    assert_eq!((list.as_array().unwrap().len(), &list[0]["found"]), (1, &json!(true)));
    let refused = code(&app, "add_exclusion", json!({ "kind": "path", "file": true }));
    assert!(["ONLY_PRACTICE", "NOT_FOUND"].contains(&refused.as_str()), "{refused}");
    let scan = deep(&app);
    let found = ask(&app, "get_duplicates", json!({ "scan": scan, "sort": "size", "offset": 0, "limit": 10 }));
    assert_eq!(found["total"], 1, "only the report is left: {found}");
    assert_eq!(ask(&app, "remove_exclusion", json!({ "id": 0 })), json!([]));
    assert_eq!(ask(&app, "choose_folder", Value::Null).as_array().unwrap().len(), 2);
    assert_eq!(ask(&app, "save_report", json!({ "what": "storage", "format": "csv", "hide": true })), json!(true));
    assert_eq!(code(&app, "save_report", json!({ "what": "storage", "format": "csv", "hide": true })), "EXISTS", "never overwrites");
    let access = ask(&app, "get_access", Value::Null);
    assert_eq!((&access[0]["place"], &access[0]["state"]), (&json!("home"), &json!("open")));
    assert!(ask(&app, "get_stored", Value::Null)["scan"].as_u64().unwrap() > 0);
    ask(&app, "forget_scan", Value::Null);
    assert_eq!(ask(&app, "get_stored", Value::Null)["scan"], 0);
}
