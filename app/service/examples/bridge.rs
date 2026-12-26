//! The commands without a window, for the browser tests of the interface: one question for each line on the input, one
//! answer for each line on the output. `bridge 20` has made-up files, `bridge look` only looks at the real ones, and a
//! release build cleans real files, which only GitHub's throwaway computers allow.

use phclean_service::desktop::Pretend;
use phclean_service::{App, Computer};
use serde_json::{Value, json};
use std::io::{BufRead, Write, stdin, stdout};

/// What a test may change on the practice computer. The window has no such commands.
#[cfg(debug_assertions)]
fn of_a_test(app: &App, name: &str, args: &Value) -> Option<Value> {
    match name {
        "test:trash_refuses" => {
            app.practice().trash_refuses(*args == true);
            Some(json!({ "ok": null }))
        }
        "test:home" => Some(json!({ "ok": app.practice().home() })),
        _ => None,
    }
}

#[cfg(debug_assertions)]
fn computer(kind: Option<&str>) -> (Computer, Pretend) {
    if kind == Some("look") {
        return (Computer::look().expect("a folder for the notes"), Pretend::default());
    }
    let practice = phclean_service::Practice::new(kind.and_then(|n| n.parse().ok()).unwrap_or(4));
    // The dialogs of the system answer at once: this folder, and yes.
    let pretend = Pretend { folder: Some(practice.home().join("Pictures")), file: Some(practice.home().join("Videos/Birthday.mp4")), agrees: true };
    (practice.into(), pretend)
}

#[cfg(not(debug_assertions))]
fn of_a_test(_: &App, _: &str, _: &Value) -> Option<Value> {
    None
}

/// This program can clean real files, and its dialogs always answer yes. It must never run where files matter.
#[cfg(not(debug_assertions))]
fn computer(_: Option<&str>) -> (Computer, Pretend) {
    let is = |name: &str| std::env::var(name).is_ok_and(|v| v == "true");
    assert!(is("GITHUB_ACTIONS") && is("PHCLEAN_THROWAWAY"), "only for the throwaway computers of GitHub");
    (Computer::Real, Pretend { agrees: true, ..Pretend::default() })
}

#[allow(clippy::disallowed_macros)]
fn main() {
    let (computer, pretend) = computer(std::env::args().nth(1).as_deref());
    let app = App::open(computer, Box::new(pretend)).unwrap_or_else(|f| panic!("{f:?}"));
    for line in stdin().lock().lines().map_while(Result::ok) {
        let mut ask: Value = serde_json::from_str(&line).expect("a question in JSON");
        let name = ask["name"].as_str().unwrap_or_default().to_owned();
        let answer = of_a_test(&app, &name, &ask["args"]).unwrap_or_else(|| match app.call(&name, ask["args"].take()) {
            Ok(value) => json!({ "ok": value }),
            Err(failure) => json!({ "err": failure }),
        });
        let mut out = stdout().lock();
        writeln!(out, "{answer}").and_then(|()| out.flush()).expect("the test reads the answer");
    }
}
