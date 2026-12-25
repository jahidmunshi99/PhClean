//! The commands as the interface uses them, with the real engine and made-up files.

use phclean_service::{App, COMMANDS, Practice, WINDOW_COMMANDS};
use serde_json::{Value, json};
use std::path::Path;
use std::time::{Duration, Instant};

fn app() -> App {
    App::open(Practice::new(20)).unwrap()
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
    let before = files(app.practice.home());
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
    assert_eq!(files(app.practice.home()), before);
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
    let before = files(app.practice.home());
    let found = scan(&app);
    let rows: Vec<_> = found["rows"].as_array().unwrap().iter().filter(|r| r["locked"].is_null()).map(|r| r["id"].clone()).collect();
    app.practice.trash_refuses(true);
    let plan = ask(&app, "create_plan", json!({ "scan": found["scan"], "tool": "rules", "rows": rows, "method": "trash" }));
    ask(&app, "execute_plan", json!({ "plan": plan["id"] }));
    let job = wait(&app);
    let run = ask(&app, "get_run", json!({ "run": job["run"] }));
    assert_eq!((&run["state"], &run["cleaned"]), (&json!("returned"), &json!(0)), "{run}");
    assert_eq!(files(app.practice.home()), before);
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
        assert_eq!(p["files"], 0, "no rule may delete for good");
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
    let app = App::open(Practice::new(1)).unwrap();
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
fn the_window_grants_nothing_else() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../src-tauri/capabilities/main.json")).unwrap();
    let main: Value = serde_json::from_str(&text).unwrap();
    let granted: Vec<_> = main["permissions"].as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_owned()).collect();
    let real: Vec<_> = COMMANDS.iter().chain(WINDOW_COMMANDS).map(|c| format!("allow-{}", c.replace('_', "-"))).collect();
    assert_eq!(granted, real);
    assert_eq!(main["windows"], json!(["main"]));
}
