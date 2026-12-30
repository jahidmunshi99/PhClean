//! The engine between the first and the last moment of the window.

use crate::App;
use crate::types::{Failure, Reply};
use serde_json::Value;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard};
use std::time::{Duration, Instant};

/// How long the end waits for commands that only read. They cannot leave anything half done.
const PATIENCE: Duration = Duration::from_secs(1);

/// Empty before the engine is ready and after the window is closed.
type Opened = Option<Reply<Arc<App>>>;

#[derive(Default)]
pub struct Running(RwLock<Opened>);

impl Running {
    /// Opens the engine. Commands that arrive after `ready` wait until it is open.
    pub fn open(&self, ready: impl FnOnce(), open: impl FnOnce() -> Option<Reply<App>>) {
        let mut slot = self.0.write().unwrap_or_else(PoisonError::into_inner);
        ready();
        *slot = open().map(|app| app.map(Arc::new));
    }

    pub fn call(&self, name: &str, args: Value) -> Reply<Value> {
        let (app, _change) = self.hold(name)?;
        app.call(name, args)
    }

    /// The end waits for the lock, so a command that changes something is never cut off. One that only reads gets no lock:
    /// a full Trash or a slow drive must not keep PhClean alive after its window is closed.
    fn hold(&self, name: &str) -> Reply<(Arc<App>, Option<RwLockReadGuard<'_, Opened>>)> {
        let slot = self.0.read().unwrap_or_else(PoisonError::into_inner);
        let app = match &*slot {
            Some(Ok(app)) => app.clone(),
            Some(Err(failure)) => return Err(failure.clone()),
            None => return Err(Failure::new("BUSY")),
        };
        Ok((app, (!name.starts_with("get_")).then_some(slot)))
    }

    pub fn is_cleaning(&self) -> bool {
        self.0.try_read().is_ok_and(|slot| matches!(&*slot, Some(Ok(app)) if app.is_cleaning()))
    }

    /// Waits for commands that change something, stops a scan, and closes the engine. This also removes the made-up files, and
    /// the notes of the version that only looks.
    pub fn end(&self) {
        let last = self.0.write().unwrap_or_else(PoisonError::into_inner).take();
        let Some(Ok(app)) = last else { return };
        let _ = app.call("cancel_job", Value::Null);
        let began = Instant::now();
        while Arc::strong_count(&app) > 1 && began.elapsed() < PATIENCE {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::Practice;
    use crate::desktop::Pretend;
    use std::sync::mpsc::channel;

    fn running() -> Arc<Running> {
        let running = Running::default();
        running.open(|| (), || Some(App::open(Practice::new(1), Box::<Pretend>::default())));
        running.call("get_job", Value::Null).unwrap();
        Arc::new(running)
    }

    #[test]
    fn a_slow_look_does_not_keep_the_program_alive() {
        let running = running();
        let looking = running.hold("get_trash").unwrap();
        let began = Instant::now();
        running.end();
        assert!(began.elapsed() < PATIENCE * 5, "{:?}", began.elapsed());
        assert_eq!(running.call("get_job", Value::Null).unwrap_err().code, "BUSY");
        drop(looking);
    }

    #[test]
    fn a_change_is_never_cut_off() {
        let running = running();
        let change = running.hold("restore_items").unwrap();
        let (ended, end) = channel();
        let other = running.clone();
        let thread = std::thread::spawn(move || {
            other.end();
            ended.send(()).unwrap();
        });
        assert!(end.recv_timeout(PATIENCE * 2).is_err(), "the end did not wait");
        drop(change);
        end.recv_timeout(PATIENCE * 5).unwrap();
        thread.join().unwrap();
    }
}
