//! Long work runs on its own thread. There is one job at a time, and the interface asks how far it is.

use crate::types::{Failure, Job, JobState, Kind, Part, PartState, Reply};
use crate::{App, Shared, lock};
use phclean_core::scan::Control;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// A part of a scan and its folders. It is done when all of them were read.
pub struct Piece {
    pub name: String,
    pub folders: Vec<PathBuf>,
}

pub struct Running {
    id: u64,
    kind: Kind,
    pub control: Control,
    started: Instant,
    total: Option<u64>,
    pieces: Mutex<Vec<Piece>>,
    stage: Mutex<&'static str>,
    paused: Mutex<bool>,
    end: Mutex<Option<End>>,
}

struct End {
    seconds: u64,
    result: Reply<Outcome>,
}

pub enum Outcome {
    /// The number of the finished scan, or none if it was stopped.
    Scan(Option<u64>),
    Run(String),
}

#[derive(Default)]
pub struct Slot(Mutex<Option<Arc<Running>>>);

impl Slot {
    pub fn is_busy(&self) -> bool {
        lock(&self.0).as_ref().is_some_and(|j| lock(&j.end).is_none())
    }
}

impl Running {
    pub fn stage(&self, stage: &'static str) {
        *lock(&self.stage) = stage;
    }
    pub fn pieces(&self, pieces: Vec<Piece>) {
        *lock(&self.pieces) = pieces;
    }

    fn view(&self) -> Job {
        let c = &self.control;
        let finished = c.finished();
        let parts = lock(&self.pieces)
            .iter()
            .map(|p| {
                let done = p.folders.iter().filter(|f| finished.contains(f)).count();
                let state = if done == p.folders.len() {
                    PartState::Done
                } else if finished.is_empty() && c.files.load(Relaxed) == 0 {
                    PartState::Waiting
                } else {
                    PartState::Running
                };
                Part { name: p.name.clone(), state }
            })
            .collect();
        let mut job = Job {
            id: self.id,
            kind: self.kind.clone(),
            state: JobState::Running,
            stage: (*lock(&self.stage)).into(),
            files: c.files.load(Relaxed),
            folders: c.folders.load(Relaxed),
            bytes: c.bytes.load(Relaxed),
            total: self.total,
            parts,
            seconds: self.started.elapsed().as_secs(),
            scan: None,
            run: None,
            failure: None,
        };
        match &*lock(&self.end) {
            None if c.is_cancelled() => job.state = JobState::Stopping,
            None if *lock(&self.paused) => job.state = JobState::Paused,
            None => {}
            Some(end) => {
                job.seconds = end.seconds;
                job.state = if c.is_cancelled() { JobState::Stopped } else { JobState::Done };
                match &end.result {
                    Ok(Outcome::Scan(id)) => job.scan = *id,
                    Ok(Outcome::Run(id)) => job.run = Some(id.clone()),
                    Err(f) => {
                        job.state = JobState::Failed;
                        job.failure = Some(f.clone());
                    }
                }
            }
        }
        job
    }
}

impl Shared {
    /// Starts a job, if no other one runs.
    pub(crate) fn start(
        self: &Arc<Self>,
        kind: Kind,
        total: Option<u64>,
        work: impl FnOnce(&Shared, &Running) -> Reply<Outcome> + Send + 'static,
    ) -> Reply<Job> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let mut slot = lock(&self.job.0);
        if slot.as_ref().is_some_and(|j| lock(&j.end).is_none()) {
            return Err(Failure::new("BUSY"));
        }
        let running = Arc::new(Running {
            id: NEXT.fetch_add(1, Relaxed),
            kind,
            control: Control::default(),
            started: Instant::now(),
            total,
            pieces: Mutex::default(),
            stage: Mutex::new("places"),
            paused: Mutex::new(false),
            end: Mutex::new(None),
        });
        *slot = Some(running.clone());
        let (shared, job) = (self.clone(), running.clone());
        std::thread::spawn(move || {
            // A mistake in the program must not leave a job that never ends.
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&shared, &job)));
            let result = result.unwrap_or_else(|_| Err(Failure::new("INTERNAL")));
            shared.log_end(&job, &result);
            *lock(&job.end) = Some(End { seconds: job.started.elapsed().as_secs(), result });
        });
        Ok(running.view())
    }

    fn log_end(&self, job: &Running, result: &Reply<Outcome>) {
        let what = format!("{:?}", job.kind).to_lowercase();
        let lines = match result {
            Err(failure) => vec![crate::log::failed(&what, failure)],
            Ok(Outcome::Scan(None)) => vec![format!("{what}: stopped")],
            Ok(Outcome::Scan(Some(_))) => {
                let c = &job.control;
                let numbers = format!("{} files, {} folders, {} s", c.files.load(Relaxed), c.folders.load(Relaxed), job.started.elapsed().as_secs());
                vec![format!("{what}: {numbers}, {}", self.unreadable(&job.kind))]
            }
            Ok(Outcome::Run(id)) => {
                let db = self.engine.db();
                match (db.run(id), db.items(id)) {
                    (Ok(record), Ok(items)) => crate::log::cleaned(&record, &items),
                    _ => vec![format!("{what}: no record")],
                }
            }
        };
        for line in lines {
            self.engine.note(&line);
        }
    }

    /// Why folders could not be read in the newest scan, as codes.
    fn unreadable(&self, kind: &Kind) -> String {
        let session = lock(&self.session);
        let codes = |scan: &phclean_core::scan::Scan| {
            let all = scan.tree.unreadable().values().chain(scan.missing.iter().map(|m| &m.1)).map(|p| p.code());
            crate::log::counted(all)
        };
        match kind {
            Kind::Quick => session.quick.as_ref().map(|q| codes(&q.quick.scan)),
            _ => session.deep.as_ref().map(|d| codes(&d.scan)),
        }
        .unwrap_or_default()
    }

    /// True while files are being moved.
    pub(crate) fn is_cleaning(&self) -> bool {
        lock(&self.job.0).as_ref().is_some_and(|j| matches!(j.kind, Kind::Clean | Kind::Restore) && lock(&j.end).is_none())
    }
}

impl App {
    fn current(&self) -> Option<Arc<Running>> {
        lock(&self.shared.job.0).clone()
    }

    pub fn get_job(&self) -> Reply<Option<Job>> {
        Ok(self.current().map(|j| j.view()))
    }

    /// Only a scan can wait. A cleaning goes on or stops.
    pub fn pause_job(&self) -> Reply<Option<Job>> {
        if let Some(j) = self.current().filter(|j| matches!(j.kind, Kind::Quick | Kind::Deep)) {
            *lock(&j.paused) = true;
            j.control.pause();
        }
        self.get_job()
    }

    pub fn resume_job(&self) -> Reply<Option<Job>> {
        if let Some(j) = self.current() {
            *lock(&j.paused) = false;
            j.control.resume();
        }
        self.get_job()
    }

    pub fn cancel_job(&self) -> Reply<Option<Job>> {
        if let Some(j) = self.current().filter(|j| lock(&j.end).is_none()) {
            j.control.cancel();
        }
        self.get_job()
    }

    /// For closing the window: files are being moved right now.
    pub fn is_cleaning(&self) -> bool {
        self.shared.is_cleaning()
    }
}
