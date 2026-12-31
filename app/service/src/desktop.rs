//! What only the desktop of the user can answer: dialogs of the system and the file manager.
//!
//! The engine asks here directly. The interface can start these questions, but it can neither answer them nor see paths.

use std::path::{Path, PathBuf};

pub trait Desktop: Send + Sync {
    /// Opens the folder dialog of the system. `start` is where it begins.
    fn choose_folder(&self, start: &Path) -> Option<PathBuf>;
    fn choose_file(&self, start: &Path) -> Option<PathBuf>;
    /// Asks where a report goes.
    fn save_as(&self, name: &str) -> Option<PathBuf>;
    /// Asks in a dialog of the system, outside the web view, before something is deleted for good.
    fn confirm_deletion(&self, question: &str, text: &str) -> bool;
    /// Shows a file or folder in the file manager. Never opens or runs it.
    fn show(&self, path: &Path) -> bool;
    /// Opens the page of the system where the user decides what apps may read. Only macOS has one that matters here.
    fn open_privacy_settings(&self) -> bool;
    /// Opens one of the fixed pages of PhClean in the browser.
    fn open_page(&self, address: &'static str) -> bool;
}

/// For tests: answers as told.
#[derive(Clone, Debug, Default)]
pub struct Pretend {
    pub folder: Option<PathBuf>,
    pub file: Option<PathBuf>,
    pub agrees: bool,
}

impl Desktop for Pretend {
    fn choose_folder(&self, _: &Path) -> Option<PathBuf> {
        self.folder.clone()
    }
    fn choose_file(&self, _: &Path) -> Option<PathBuf> {
        self.file.clone()
    }
    fn save_as(&self, name: &str) -> Option<PathBuf> {
        self.folder.as_ref().map(|f| f.join(name))
    }
    fn confirm_deletion(&self, _: &str, _: &str) -> bool {
        self.agrees
    }
    fn show(&self, path: &Path) -> bool {
        path.exists()
    }
    fn open_privacy_settings(&self) -> bool {
        true
    }
    fn open_page(&self, _: &'static str) -> bool {
        true
    }
}
