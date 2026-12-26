//! The commands without a window, for the browser tests of the interface: one question for each line on the input, one
//! answer for each line on the output. Works only with made-up files, like everything before Phase 7.

use phclean_service::desktop::Pretend;
use phclean_service::{App, Practice};
use serde_json::{Value, json};
use std::io::{BufRead, Write, stdin, stdout};

#[allow(clippy::disallowed_macros)]
fn main() {
    let share = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(4);
    let practice = Practice::new(share);
    // The dialogs of the system answer at once: this folder, and yes.
    let pretend = Pretend { folder: Some(practice.home().join("Pictures")), file: Some(practice.home().join("Videos/Birthday.mp4")), agrees: true };
    let app = App::open(practice, Box::new(pretend)).unwrap_or_else(|f| panic!("{f:?}"));
    for line in stdin().lock().lines().map_while(Result::ok) {
        let mut ask: Value = serde_json::from_str(&line).expect("a question in JSON");
        let name = ask["name"].as_str().unwrap_or_default().to_owned();
        let answer = match name.as_str() {
            // What a test may change on the practice computer. The window has no such commands.
            "test:trash_refuses" => {
                app.practice.trash_refuses(ask["args"] == true);
                json!({ "ok": null })
            }
            "test:home" => json!({ "ok": app.practice.home() }),
            name => match app.call(name, ask["args"].take()) {
                Ok(value) => json!({ "ok": value }),
                Err(failure) => json!({ "err": failure }),
            },
        };
        let mut out = stdout().lock();
        writeln!(out, "{answer}").and_then(|()| out.flush()).expect("the test reads the answer");
    }
}
