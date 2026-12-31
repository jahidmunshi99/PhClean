//! The dialogs and the file manager of the real system. They are drawn outside the web view.

use phclean_service::desktop::Desktop;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder, MessageDialogButtons, MessageDialogKind};

pub struct System(pub AppHandle);

/// Waits for the end in the background, so that no finished program stays in the list of the system.
fn is_started(started: std::io::Result<std::process::Child>) -> bool {
    match started {
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
            true
        }
        Err(_) => false,
    }
}

impl System {
    fn files(&self) -> FileDialogBuilder<tauri::Wry> {
        let dialog = self.0.dialog().file();
        match self.0.get_webview_window("main") {
            Some(window) => dialog.set_parent(&window),
            None => dialog,
        }
    }
}

impl Desktop for System {
    fn choose_folder(&self, start: &Path) -> Option<PathBuf> {
        self.files().set_directory(start).blocking_pick_folder()?.into_path().ok()
    }

    fn choose_file(&self, start: &Path) -> Option<PathBuf> {
        self.files().set_directory(start).blocking_pick_file()?.into_path().ok()
    }

    fn save_as(&self, name: &str) -> Option<PathBuf> {
        self.files().set_file_name(name).blocking_save_file()?.into_path().ok()
    }

    fn confirm_deletion(&self, question: &str, text: &str) -> bool {
        let buttons = MessageDialogButtons::OkCancelCustom("Delete permanently".into(), "Cancel".into());
        let dialog = self.0.dialog().message(text).title(question).kind(MessageDialogKind::Warning).buttons(buttons);
        match self.0.get_webview_window("main") {
            Some(window) => dialog.parent(&window).blocking_show(),
            None => dialog.blocking_show(),
        }
    }

    /// Starts only the file manager of the system, with a fixed name and the path as one argument. No shell reads it.
    #[allow(clippy::disallowed_methods)]
    fn show(&self, path: &Path) -> bool {
        #[cfg(windows)]
        let started = {
            use std::os::windows::process::CommandExt;
            // The file manager wants quotes around the path only. A path on Windows cannot contain a quote.
            let mut argument = std::ffi::OsString::from("/select,\"");
            argument.push(path);
            argument.push("\"");
            let Some(program) = phclean_platform::windows_program("explorer.exe") else { return false };
            std::process::Command::new(program).raw_arg(argument).spawn()
        };
        #[cfg(target_os = "macos")]
        let started = std::process::Command::new("/usr/bin/open").arg("-R").arg(path).spawn();
        #[cfg(target_os = "linux")]
        // There is no common way to select a file on every desktop, so this opens its folder.
        let started = std::process::Command::new("xdg-open").arg(if path.is_dir() { path } else { path.parent().unwrap_or(path) }).spawn();
        is_started(started)
    }

    #[allow(clippy::disallowed_methods)]
    fn open_privacy_settings(&self) -> bool {
        #[cfg(target_os = "macos")]
        return is_started(std::process::Command::new("/usr/bin/open").arg("x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension").spawn());
        #[cfg(not(target_os = "macos"))]
        false
    }

    /// The address is one of the fixed ones in the program.
    #[allow(clippy::disallowed_methods)]
    fn open_page(&self, address: &'static str) -> bool {
        #[cfg(windows)]
        let started = {
            let Some(program) = phclean_platform::windows_program("System32\\rundll32.exe") else { return false };
            std::process::Command::new(program).args(["url.dll,FileProtocolHandler", address]).spawn()
        };
        #[cfg(target_os = "macos")]
        let started = std::process::Command::new("/usr/bin/open").arg(address).spawn();
        #[cfg(target_os = "linux")]
        let started = std::process::Command::new("xdg-open").arg(address).spawn();
        is_started(started)
    }
}
