use crate::db::{Db, Record};
use crate::dir::Dir;
use crate::plan::{Plan, PlanError};
use crate::trash::Bin;
use phclean_core::export::{Cell, Table, path_cell};
use phclean_platform::{Folder, Places, Problem, Purpose, volumes};
use phclean_safety::{Policy, Reason, STAGING};
use std::ffi::OsString;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

/// Everything that can change files. The app has exactly one.
pub struct Engine {
    pub(crate) policy: Policy,
    pub(crate) places: Places,
    pub(crate) bin: Box<dyn Bin>,
    pub(crate) expiry: Duration,
    db: Mutex<Db>,
    plan: Mutex<Option<Plan>>,
    /// Held while files are moved, so that two jobs never overlap.
    pub(crate) busy: Mutex<()>,
    /// Keeps a second PhClean of the same user from starting.
    _lock: File,
}

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("PhClean is already open")]
    AlreadyOpen,
    #[error("the last cleaning did not finish. Please decide first what to do with it")]
    Unfinished,
    #[error("there are files of an earlier cleaning without a record. Please decide first what to do with them")]
    Leftovers,
    #[error("another job is changing files")]
    Busy,
    #[error("there is no such record")]
    NoRecord,
    #[error("this setting is not known or not safe")]
    Setting,
    #[error(transparent)]
    Plan(#[from] PlanError),
    #[error("the journal could not be written: {0}")]
    Journal(#[from] rusqlite::Error),
    #[error(transparent)]
    Problem(#[from] Problem),
    #[error("{0}")]
    Refused(Reason),
}

impl From<Reason> for EngineError {
    fn from(r: Reason) -> EngineError {
        EngineError::Refused(r)
    }
}

type Result<T> = std::result::Result<T, EngineError>;

impl Engine {
    pub fn open(places: Places, policy: Policy, bin: Box<dyn Bin>) -> Result<Engine> {
        let own = Dir::open_or_create(&places.own)?;
        let lock = File::options().create(true).truncate(false).write(true).open(own.path().join("phclean.lock")).map_err(Problem::from)?;
        lock.try_lock().map_err(|_| EngineError::AlreadyOpen)?;
        let db = Db::open(own.path())?;
        Ok(Engine { policy, bin, expiry: Duration::from_secs(15 * 60), db: Mutex::new(db), plan: Mutex::new(None), busy: Mutex::new(()), _lock: lock, places })
    }

    /// For tests.
    pub fn with_expiry(mut self, expiry: Duration) -> Engine {
        self.expiry = expiry;
        self
    }

    pub fn db(&self) -> MutexGuard<'_, Db> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The one policy for looking and for cleaning.
    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    pub fn places(&self) -> &Places {
        &self.places
    }

    pub(crate) fn plan(&self) -> MutexGuard<'_, Option<Plan>> {
        self.plan.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn start_job(&self) -> Result<MutexGuard<'_, ()>> {
        match self.busy.try_lock() {
            Ok(guard) => Ok(guard),
            Err(std::sync::TryLockError::Poisoned(e)) => Ok(e.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => Err(EngineError::Busy),
        }
    }

    /// The same, and only if nothing of an earlier cleaning is open.
    pub(crate) fn start_cleaning(&self) -> Result<MutexGuard<'_, ()>> {
        let guard = self.start_job()?;
        if self.db().unfinished()?.is_some() {
            return Err(EngineError::Unfinished);
        }
        if !self.unrecorded()?.is_empty() {
            return Err(EngineError::Leftovers);
        }
        Ok(guard)
    }

    /// The staging folder for a volume. `None` if PhClean cannot have one there.
    pub(crate) fn staging(&self, volume: u64, sample: &Path) -> Option<Dir<'static>> {
        let own = Dir::open(&self.places.own).ok()?;
        if own.identity().ok()?.volume == volume {
            return Dir::open_or_create(&self.places.own.join("staging")).ok();
        }
        let top = top_of_volume(sample, volume).ok()?;
        let name = staging_name();
        let dir = Dir::open_or_create(&top.join(&name)).ok()?;
        // Someone else could have made a folder with this name.
        let now = Folder::open(&top).ok()?.look(&name).ok()?;
        (now.mine && now.snapshot.identity == dir.identity().ok()?).then_some(dir)
    }

    /// Everything in the staging folders.
    pub fn leftovers(&self) -> Vec<PathBuf> {
        let mut all = Vec::new();
        let tops = volumes().into_iter().map(|v| v.place.join(staging_name()));
        for folder in std::iter::once(self.places.own.join("staging")).chain(tops) {
            let Ok(open) = Folder::open(&folder) else { continue };
            let _ = open.entries(&mut |e| {
                all.push(folder.join(e.name));
                true
            });
        }
        all
    }

    /// What is in the staging folders and in no record, for example after a damaged database. Nobody knows the old places.
    pub fn unrecorded(&self) -> Result<Vec<PathBuf>> {
        let mut all = self.leftovers();
        if !all.is_empty() {
            // One volume can be seen at two places, so the names count. They hold the time or the number of their cleaning.
            let known = self.db().staged()?;
            all.retain(|p| !known.iter().any(|k| k.file_name() == p.file_name()));
        }
        Ok(all)
    }

    /// Puts what has no record into the Trash, where the user can look at it. What the Trash refuses stays.
    pub fn trash_leftovers(&self) -> Result<usize> {
        let _job = self.start_job()?;
        if self.db().unfinished()?.is_some() {
            return Err(EngineError::Unfinished);
        }
        let mut left = 0;
        for place in self.unrecorded()? {
            let (Some(parent), Some(name)) = (place.parent(), place.file_name()) else { continue };
            let dir = Dir::open(parent)?;
            let now = dir.look(name)?.snapshot;
            if self.bin.put(&dir, name, &now).is_err() {
                left += 1;
            }
        }
        Ok(left)
    }

    /// Settings cannot make cleaning less safe: only these names and values are known.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        let days = || value.parse::<u32>().is_ok_and(|d| (1..=3650).contains(&d));
        let good = match key {
            "theme" => ["system", "light", "dark"].contains(&value),
            "language" => value.len() <= 10 && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
            "history_days" => days(),
            "duplicate_min_size" => value.parse::<u64>().is_ok_and(|n| n >= 1),
            // Files of the log are short, so a year is no use.
            "log_days" => value == "off" || value.parse::<u32>().is_ok_and(|d| (1..=90).contains(&d)),
            "scan_depth" => value == "all" || value.parse::<u32>().is_ok_and(|d| (1..=100).contains(&d)),
            "large_file_size" => value.parse::<u64>().is_ok_and(|n| n >= 1),
            // "Delete" can never be the first choice (D-1).
            "first_method" => ["trash", "ask"].contains(&value),
            "welcome" => value == "done",
            "rows" => ["normal", "compact"].contains(&value),
            _ => match key.strip_prefix("rule.") {
                Some(id) => !id.is_empty() && id.len() < 80 && ["on", "off"].contains(&value),
                None => false,
            },
        };
        if !good {
            return Err(EngineError::Setting);
        }
        Ok(self.db().set_setting(key, value)?)
    }

    /// Forgets old records after the time that the user chose. Without a choice, after 90 days.
    pub fn tidy_history(&self) -> Result<usize> {
        let days = self.db().setting("history_days")?.and_then(|d| d.parse::<i64>().ok()).unwrap_or(90);
        Ok(self.db().clear_history(Some(crate::time::seconds() - days * 86_400))?)
    }

    /// Deletes the whole history, also what older versions of the database still hold. Records of files that PhClean keeps
    /// apart stay.
    pub fn forget_history(&self) -> Result<()> {
        let db = self.db();
        db.clear_history(None)?;
        Ok(db.sweep()?)
    }

    /// Days that lines of the technical log stay. `None` means that the user wants no log.
    fn log_days(&self) -> Option<i64> {
        match self.db().setting("log_days").ok().flatten().as_deref() {
            Some("off") => None,
            days => Some(days.and_then(|d| d.parse().ok()).unwrap_or(30)),
        }
    }

    /// Adds a line to the technical log. It must never contain a name or a path. A log that cannot be written stops nothing.
    pub fn note(&self, line: &str) {
        if self.log_days().is_some() {
            let _ = self.db().note(line);
        }
    }

    pub fn tidy_log(&self) -> Result<()> {
        let before = self.log_days().map(|d| crate::time::seconds() - d * 86_400);
        Ok(self.db().clear_log(before)?)
    }

    /// The technical log as text, the oldest line first.
    pub fn log_text(&self) -> Result<String> {
        let line = |(at, text): (i64, String)| {
            let d = crate::time::utc(at);
            format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC  {text}\n", d.year, d.month, d.day, d.hour, d.minute, d.second)
        };
        Ok(self.db().log()?.into_iter().map(line).collect())
    }

    /// The history as a report. `hide` replaces the home folder by `~`.
    pub fn history_report(&self, hide: bool) -> Result<Table> {
        let home = hide.then_some(self.places.home.as_path());
        let columns = vec!["started", "tool", "method", "result", "path", "size", "item_result", "error"];
        let mut rows = Vec::new();
        let db = self.db();
        for Record { id, started_at, tool, method, state, .. } in db.runs()? {
            for i in db.items(&id)? {
                let error = i.error.as_deref().unwrap_or("");
                let start: Vec<Cell> = vec![(started_at as u64).into(), tool.as_str().into(), method.as_str().into(), state.name().into()];
                rows.push(start.into_iter().chain([path_cell(&i.original, home), i.on_disk.into(), i.state.name().into(), error.into()]).collect());
            }
        }
        Ok(Table { columns, rows })
    }
}

/// Writes a report to a new file. An existing file is never replaced.
pub fn save_report(path: &Path, text: &str) -> Result<()> {
    use std::io::Write;
    let mut file = std::fs::File::create_new(path).map_err(Problem::from)?;
    file.write_all(text.as_bytes()).and_then(|()| file.sync_all()).map_err(Problem::from)?;
    Ok(())
}

fn staging_name() -> OsString {
    #[cfg(unix)]
    let user = rustix::process::geteuid().as_raw().to_string();
    #[cfg(windows)]
    let user: String = std::env::var("USERNAME").unwrap_or_default().chars().filter(|c| c.is_alphanumeric()).collect();
    format!("{STAGING}-{user}").into()
}

/// The highest folder on the way that is still on this volume.
pub(crate) fn top_of_volume(path: &Path, volume: u64) -> std::result::Result<PathBuf, Problem> {
    let steps = Folder::open_all(path, Purpose::Look)?;
    steps.iter().rev().take_while(|s| s.identity.volume == volume).last().map(|s| s.path.clone()).ok_or(Problem::NotFound)
}
