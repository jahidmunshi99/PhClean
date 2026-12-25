//! Opens a window, draws a storage map with 2,000 areas, and measures it. For P4-08 and P4-12.
//! With PHCLEAN_POC_RESULT=file it writes the numbers there and closes. Otherwise it shows them.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::OnceLock;
use std::time::Instant;

static STARTED: OnceLock<Instant> = OnceLock::new();

#[derive(serde::Deserialize)]
struct Measured {
    layout_ms: f64,
    draw_ms: f64,
    slowest_draw_ms: f64,
    frame_ms: f64,
    slowest_frame_ms: f64,
    frames: u32,
    blocked: bool,
    engine: String,
}

#[tauri::command]
fn report(app: tauri::AppHandle, m: Measured) -> String {
    let up = STARTED.get().map(|s| s.elapsed().as_millis()).unwrap_or(0);
    let view = tauri::webview_version().unwrap_or_else(|e| e.to_string());
    let text = format!(
        "| Measured | Value |\n|---|---|\n| System | {} {} |\n| Web view | {view} |\n| Browser engine | {} |\n\
         | Layout of 2,000 areas | {:.1} ms |\n| Draw 2,000 areas, middle and slowest | {:.1} ms, {:.1} ms |\n\
         | Time between pictures, middle and slowest of {} | {:.1} ms, {:.1} ms |\n\
         | Page rules stop a request to the internet | {} |\n| From start to the end of the measurement | {up} ms |\n",
        std::env::consts::OS,
        std::env::consts::ARCH,
        m.engine.replace('|', "/"),
        m.layout_ms,
        m.draw_ms,
        m.slowest_draw_ms,
        m.frames,
        m.frame_ms,
        m.slowest_frame_ms,
        m.blocked
    );
    if let Some(file) = std::env::var_os("PHCLEAN_POC_RESULT") {
        let ok = std::fs::write(file, &text).is_ok();
        app.exit(if ok { 0 } else { 1 });
    }
    text
}

/// Tells about problems of the page through its title. That works even if the page cannot call the program.
const WATCH: &str = r#"
  const say = text => { document.title = `page: ${text}` }
  addEventListener('error', e => say(`error ${e.message || e.target?.src} ${e.filename || ''}:${e.lineno || ''}`), true)
  addEventListener('unhandledrejection', e => say(`rejected ${e.reason}`))
  document.addEventListener('securitypolicyviolation', e => say(`blocked ${e.effectiveDirective} ${e.blockedURI}`))
  setTimeout(() => say(`after 3 s: ${location.origin}, ${document.readyState}, ${document.visibilityState}, map library ${typeof d3}, program ${typeof window.__TAURI__}`), 3000)
"#;

fn main() {
    STARTED.get_or_init(Instant::now);
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![report])
        .setup(|app| {
            let window = &app.config().app.windows[0];
            tauri::WebviewWindowBuilder::from_config(app.handle(), window)?
                .initialization_script(WATCH)
                .on_document_title_changed(|_, title| eprintln!("{title}"))
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the window opens");
}
