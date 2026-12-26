//! Opens the real window with made-up files and walks through the main task. For the test on each system:
//! `cargo run --profile checked -p phclean --example walk`. A number makes each page stay that many milliseconds.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use tauri::Manager;

#[allow(clippy::disallowed_macros)]
fn main() {
    let app = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let axe = std::fs::read_to_string(format!("{app}/node_modules/axe-core/axe.min.js")).expect("npm ci was run in app/");
    let wait: u32 = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(0);
    let script = format!("{axe}\n;const WAIT = {wait}\n{}", include_str!("walk.js"));
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(150));
        println!("failed: no end after 150 seconds");
        std::process::exit(1);
    });
    println!("web view: {}", tauri::webview_version().unwrap_or_else(|e| e.to_string()));
    phclean::run(move |window| {
        let pages = AtomicU32::new(0);
        window.initialization_script(script).on_document_title_changed(move |window, title| {
            let Some(text) = title.strip_prefix("walk: ") else { return };
            println!("{text}");
            if text.starts_with("ok ") {
                pages.fetch_add(1, Ordering::Relaxed);
            } else if text == "done" && pages.load(Ordering::Relaxed) >= 24 {
                window.app_handle().exit(0);
            } else {
                window.app_handle().exit(1);
            }
        })
    });
}
