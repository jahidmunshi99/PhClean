//! The window of PhClean. It passes the commands of the interface on to `phclean-service` and has no opinion of its own.
//!
//! The interface can only use the commands in capabilities/main.json. It cannot open other pages or windows.
#![forbid(unsafe_code)]

mod desktop;

use phclean_service::types::{Failure, Reply};
use phclean_service::{App, Computer};
use serde_json::Value;
use std::sync::{Arc, PoisonError, RwLock};
use tauri::ipc::{Invoke, InvokeBody, InvokeError};
use tauri::webview::WebviewWindowBuilder;
use tauri::{AppHandle, Manager, RunEvent, WebviewUrl, WindowEvent, Wry};

/// Empty before the engine is ready and after the window is closed.
type Slot = Arc<RwLock<Option<Reply<App>>>>;

fn call(app: &AppHandle, name: &str, args: Value) -> Reply<Value> {
    if name == "close_app" {
        app.exit(0);
        return Ok(Value::Null);
    }
    let slot = app.state::<Slot>();
    let slot = slot.read().unwrap_or_else(PoisonError::into_inner);
    match &*slot {
        Some(Ok(service)) => service.call(name, args),
        Some(Err(failure)) => Err(failure.clone()),
        None => Err(Failure::new("BUSY")),
    }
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

fn is_cleaning(app: &AppHandle) -> bool {
    app.state::<Slot>().try_read().is_ok_and(|s| matches!(&*s, Some(Ok(service)) if service.is_cleaning()))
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
    let slot = Slot::default();
    let (ready, started) = std::sync::mpsc::channel();
    let opening = slot.clone();
    let (window, opened) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        // Questions of the interface wait here until the engine is open.
        let mut slot = opening.write().unwrap_or_else(PoisonError::into_inner);
        let _ = ready.send(());
        *slot = opened.recv().ok().map(|app| computer().and_then(|c| App::open(c, Box::new(desktop::System(app)))));
    });
    let _ = started.recv();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(slot)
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
            RunEvent::WindowEvent { event: WindowEvent::CloseRequested { api, .. }, .. } if is_cleaning(app) => {
                api.prevent_close();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.eval("dispatchEvent(new Event('ask-close'))");
                }
            }
            RunEvent::Exit => {
                let slot = app.state::<Slot>().inner().clone();
                let mut slot = slot.write().unwrap_or_else(PoisonError::into_inner);
                if let Some(Ok(service)) = &*slot {
                    let _ = service.call("cancel_job", Value::Null);
                }
                // This removes the made-up files and the notes of the version that only looks.
                *slot = None;
            }
            _ => {}
        });
}
