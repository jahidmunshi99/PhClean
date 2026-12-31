//! The window of PhClean. It passes the commands of the interface on to `phclean-service` and has no opinion of its own.
//!
//! The interface can only use the commands in capabilities/main.json. It cannot open other pages or windows.
#![forbid(unsafe_code)]

mod desktop;

use phclean_service::types::Reply;
use phclean_service::{App, Computer, Running};
use serde_json::Value;
use std::sync::Arc;
use tauri::ipc::{Invoke, InvokeBody, InvokeError};
use tauri::webview::WebviewWindowBuilder;
use tauri::{AppHandle, Manager, RunEvent, WebviewUrl, WindowEvent, Wry};

fn call(app: &AppHandle, name: &str, args: Value) -> Reply<Value> {
    if name == "close_app" {
        app.exit(0);
        return Ok(Value::Null);
    }
    app.state::<Arc<Running>>().call(name, args)
}

/// Runs every command on its own thread. The window never waits for a disk.
fn answer(invoke: Invoke<Wry>) -> bool {
    let Invoke { message, resolver, .. } = invoke;
    let args = match message.payload() {
        InvokeBody::Json(json) => json.get("args").cloned().unwrap_or(Value::Null),
        InvokeBody::Raw(_) => Value::Null,
    };
    let (app, name) = (message.webview_ref().app_handle().clone(), message.command().to_owned());
    std::thread::spawn(move || {
        let result = call(&app, &name, args);
        resolver.respond(result.map_err(|f| InvokeError::from(serde_json::to_value(f).unwrap_or_default())));
    });
    true
}

/// The build decides which files PhClean works with. No setting and no argument can change it.
fn computer() -> Reply<Computer> {
    #[cfg(not(debug_assertions))]
    return Ok(Computer::Real);
    #[cfg(debug_assertions)]
    if cfg!(feature = "look") { Computer::look() } else { Ok(phclean_service::Practice::new(1).into()) }
}

/// Opens the window. `change` lets the test of the window watch the page. The app itself changes nothing.
pub fn run(change: impl FnOnce(WebviewWindowBuilder<'_, Wry, AppHandle>) -> WebviewWindowBuilder<'_, Wry, AppHandle> + Send + 'static) {
    #[cfg(windows)]
    phclean_platform::only_system_libraries();
    let running = Arc::<Running>::default();
    let (ready, started) = std::sync::mpsc::channel::<()>();
    let opening = running.clone();
    let (window, opened) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        opening.open(move || drop(ready), || opened.recv().ok().map(|app| computer().and_then(|c| App::open(c, Box::new(desktop::System(app))))));
    });
    let _ = started.recv();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(running)
        .invoke_handler(answer)
        .setup(move |app| {
            window.send(app.handle().clone())?;
            let settings = app.config().app.windows.first().ok_or("the settings describe the window")?.clone();
            debug_assert_eq!(settings.url, WebviewUrl::default());
            // The page is part of the program. No link may lead anywhere else.
            let window = WebviewWindowBuilder::from_config(app.handle(), &settings)?
                .on_navigation(|url| matches!((url.scheme(), url.host_str()), ("tauri", Some("localhost")) | ("http", Some("tauri.localhost" | "localhost"))));
            change(window).build()?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the settings of the window are valid")
        .run(|app, event| match event {
            RunEvent::WindowEvent { event: WindowEvent::CloseRequested { api, .. }, .. } if app.state::<Arc<Running>>().is_cleaning() => {
                api.prevent_close();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.eval("dispatchEvent(new Event('ask-close'))");
                }
            }
            RunEvent::Exit => app.state::<Arc<Running>>().end(),
            _ => {}
        });
}
