//! In every build for development and tests, only files inside a marked test folder can be moved or removed.
//! A release build has no fence, because it works for the user.

use phclean_platform::Problem;
use std::path::{Component, Path};

/// Written by `phclean-testkit` into each test folder.
const MARKER: &str = ".phclean-made-up-files";
const PREFIX: &str = "phclean-test-";

pub fn check(path: &Path) -> Result<(), Problem> {
    if cfg!(debug_assertions) && !is_inside(path) { Err(Problem::AccessDenied) } else { Ok(()) }
}

fn is_inside(path: &Path) -> bool {
    let plain = path.is_absolute() && !path.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir));
    plain
        && path.ancestors().any(|a| {
            let named = a.file_name().is_some_and(|n| n.to_string_lossy().starts_with(PREFIX));
            named && std::fs::symlink_metadata(a.join(MARKER)).is_ok_and(|m| m.is_file())
        })
}

/// Tests kill the program at every step. A release build has no steps.
pub fn step() {
    #[cfg(debug_assertions)]
    {
        use std::sync::OnceLock;
        use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
        static AT: OnceLock<u32> = OnceLock::new();
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let at = *AT.get_or_init(|| std::env::var("PHCLEAN_TEST_KILL_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(0));
        if at != 0 && COUNT.fetch_add(1, Relaxed) + 1 == at {
            // Windows would first collect a crash report for each abort. Both leave everything as it is.
            if cfg!(windows) { std::process::exit(99) } else { std::process::abort() }
        }
    }
}

/// A test can act as another program at the worst moment, for example between the last look at a file and its move.
#[cfg(debug_assertions)]
type Other = Box<dyn FnMut(&str)>;
#[cfg(debug_assertions)]
thread_local!(static OTHER: std::cell::RefCell<Option<Other>> = const { std::cell::RefCell::new(None) });

#[cfg(debug_assertions)]
pub fn other_program(acts: Option<Other>) {
    OTHER.set(acts);
}

pub fn moment(_name: &str) {
    #[cfg(debug_assertions)]
    if let Some(mut acts) = OTHER.take() {
        acts(_name);
        OTHER.set(Some(acts));
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use phclean_testkit::Area;

    #[test]
    fn nothing_outside_a_marked_folder() {
        let area = Area::new(None).unwrap();
        assert_eq!(check(&area.path("a/b").unwrap()), Ok(()));
        for outside in [area.root().parent().unwrap().to_path_buf(), area.root().join("../x"), std::env::temp_dir().join("x"), "relative".into()] {
            assert_eq!(check(&outside), Err(Problem::AccessDenied), "{}", outside.display());
        }
        let marker = area.path(MARKER).unwrap();
        std::fs::remove_file(&marker).unwrap();
        assert_eq!(check(&area.root().join("a")), Err(Problem::AccessDenied), "the marker is gone");
        std::fs::write(marker, "").unwrap();
    }
}
