//! Reads folders with several threads. Reads names, sizes and times, never contents, and follows no link.

use crate::matches;
use crate::tree::{Id, Tree};
use phclean_platform::{Entry, Folder, Identity, Kind, Meta, Problem, Snapshot, volume_of};
use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, mpsc};
use std::time::Duration;

/// Entries that are handled together. Pausing and cancelling are checked after each batch.
const BATCH: usize = 256;
/// Above this number of items, small files are only counted.
const MANY: usize = 5_000_000;
const SMALL: u64 = 1 << 20;

/// What the user does not want to be looked at.
#[derive(Clone, Debug, Default)]
pub struct Exclusions {
    paths: Vec<PathBuf>,
    names: Vec<String>,
    deepest: Option<usize>,
}

const PATHS_IGNORE_CASE: bool = cfg!(not(target_os = "linux"));

impl Exclusions {
    /// `paths` are full paths of files or folders. `names` are patterns for single names, such as `node_modules` or `*.iso`.
    pub fn new(paths: impl IntoIterator<Item = PathBuf>, names: impl IntoIterator<Item = String>) -> Exclusions {
        Exclusions { paths: paths.into_iter().map(|p| fold(&p)).collect(), names: names.into_iter().collect(), deepest: None }
    }

    /// Folders more than `levels` below the start of a scan are counted as not looked at.
    pub fn up_to(self, levels: Option<usize>) -> Exclusions {
        Exclusions { deepest: levels, ..self }
    }

    /// True if this path, or a folder above it, is excluded.
    pub fn covers(&self, path: &Path) -> bool {
        let path_covered = !self.paths.is_empty() && {
            let folded = fold(path);
            self.paths.iter().any(|p| folded.starts_with(p))
        };
        path_covered || path.iter().any(|n| self.covers_name(n))
    }

    fn covers_name(&self, name: &OsStr) -> bool {
        !self.names.is_empty() && self.names.iter().any(|p| matches(p, &name.to_string_lossy(), true))
    }

    /// One entry of a folder that is itself not excluded.
    fn covers_entry(&self, folder: &Path, name: &OsStr) -> bool {
        self.covers_name(name) || !self.paths.is_empty() && self.covers(&folder.join(name))
    }
}

fn fold(path: &Path) -> PathBuf {
    if PATHS_IGNORE_CASE { path.to_string_lossy().to_lowercase().into() } else { path.to_path_buf() }
}

/// Pause, resume, cancel and progress of one job. Shared with the interface.
#[derive(Default)]
pub struct Control {
    cancel: AtomicBool,
    pause: AtomicBool,
    lock: Mutex<()>,
    wake: Condvar,
    pub folders: AtomicU64,
    pub files: AtomicU64,
    pub bytes: AtomicU64,
    /// Places that were read completely, in the order in which they were finished.
    finished: Mutex<Vec<PathBuf>>,
}

impl Control {
    pub fn finished(&self) -> Vec<PathBuf> {
        guard(&self.finished).clone()
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Relaxed);
        self.wake.notify_all();
    }
    pub fn pause(&self) {
        self.pause.store(true, Relaxed);
    }
    pub fn resume(&self) {
        self.pause.store(false, Relaxed);
        self.wake.notify_all();
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Relaxed)
    }

    /// Waits while paused. False if the job should stop.
    pub fn go_on(&self) -> bool {
        if self.pause.load(Relaxed) {
            let mut held = guard(&self.lock);
            while self.pause.load(Relaxed) && !self.is_cancelled() {
                held = self.wake.wait_timeout(held, Duration::from_millis(100)).map_or_else(|e| e.into_inner().0, |w| w.0);
            }
        }
        !self.is_cancelled()
    }
}

fn guard<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct Scan {
    /// Goes up with every scan in this session. A plan is valid only for the newest one.
    pub id: u64,
    pub tree: Tree,
    pub cancelled: bool,
    /// Places that could not be opened at all.
    pub missing: Vec<(PathBuf, Problem)>,
}

/// A folder that waits to be read. It keeps its parent open until then.
struct Job {
    parent: Arc<Folder>,
    name: OsString,
    /// Of the folder above.
    path: Arc<Path>,
    slot: Slot,
    place: Arc<Place>,
    /// Folders between the start of the scan and this one, and this one.
    level: usize,
}

/// One of the places that the scan was asked for.
struct Place {
    path: PathBuf,
    /// Its folders that wait or are being read.
    open: AtomicUsize,
}

/// Where the number of the folder's own item will appear.
type Slot = Arc<OnceLock<Id>>;

struct Shared<'a> {
    queue: Mutex<Vec<Job>>,
    wake: Condvar,
    /// Folders that wait or are being read.
    open: AtomicUsize,
    seen: Mutex<HashSet<Identity>>,
    exclusions: &'a Exclusions,
    control: &'a Control,
}

enum Message {
    Entries(Slot, Vec<(Entry, Option<Slot>)>),
    Unreadable(Slot, Problem),
}

/// Scans the folders with a number of threads that fits their volume.
pub fn scan(roots: &[PathBuf], exclusions: &Exclusions, control: &Control) -> Scan {
    let workers = roots.iter().map(|r| volume_of(r).map_or(2, |v| v.workers())).min().unwrap_or(1);
    scan_with(roots, exclusions, control, workers, MANY)
}

pub fn scan_with(roots: &[PathBuf], exclusions: &Exclusions, control: &Control, workers: usize, many: usize) -> Scan {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let mut tree = Tree::default();
    let mut missing = Vec::new();
    let mut first = Vec::new();
    let mut seen = HashSet::new();
    for root in roots.iter().filter(|r| !exclusions.covers(r)) {
        match Folder::open(root).and_then(|f| Ok((f.identity()?, f))) {
            Ok((identity, folder)) => {
                if seen.insert(identity) {
                    let slot = Slot::default();
                    let _ = slot.set(tree.add_root(root, &root_meta(identity)));
                    let place = Arc::new(Place { path: root.clone(), open: AtomicUsize::new(1) });
                    first.push((Arc::new(folder), Arc::<Path>::from(root.as_path()), slot, place));
                }
            }
            Err(problem) => missing.push((root.clone(), problem)),
        }
    }
    let shared =
        Shared { queue: Mutex::new(Vec::new()), wake: Condvar::new(), open: AtomicUsize::new(first.len()), seen: Mutex::new(seen), exclusions, control };
    let first = Mutex::new(first);
    // Bounded: if the tree grows slowly, the readers wait instead of filling the memory.
    let (send, receive) = mpsc::sync_channel::<Message>(1024);
    std::thread::scope(|scope| {
        for _ in 0..workers.max(1) {
            let (send, shared, first) = (send.clone(), &shared, &first);
            scope.spawn(move || {
                loop {
                    let next = guard(first).pop();
                    let Some((folder, path, slot, place)) = next else { break };
                    read(&folder, &path, slot, &place, 0, shared, &send);
                }
                work(shared, &send);
            });
        }
        drop(send);
        for message in receive {
            // Nobody uses a scan that was stopped, so what still waits here is dropped, and the readers end.
            if control.is_cancelled() {
                break;
            }
            // The item of a folder is always added before the message about its content was sent.
            match message {
                Message::Unreadable(slot, problem) => {
                    if let Some(&id) = slot.get() {
                        tree.set_unreadable(id, problem);
                    }
                }
                Message::Entries(slot, entries) => {
                    let Some(&parent) = slot.get() else { continue };
                    for (entry, slot) in entries {
                        let few = tree.len() < many || entry.meta.snapshot.size >= SMALL && tree.has_room();
                        if entry.meta.snapshot.kind == Kind::Folder || few {
                            let id = tree.add(parent, &entry.name, &entry.meta);
                            if let Some(slot) = slot {
                                let _ = slot.set(id);
                            }
                        } else {
                            tree.add_rest(parent, &entry.meta);
                        }
                    }
                }
            }
        }
    });
    if !control.is_cancelled() {
        tree.mark_other_names();
    }
    Scan { id: NEXT.fetch_add(1, Relaxed), tree, cancelled: control.is_cancelled(), missing }
}

fn root_meta(identity: Identity) -> Meta {
    let snapshot = Snapshot { identity, size: 0, modified: 0, kind: Kind::Folder };
    Meta { snapshot, on_disk: 0, accessed: 0, links: 1, cloud_only: false, mine: true }
}

fn work(shared: &Shared, send: &mpsc::SyncSender<Message>) {
    loop {
        let job = {
            let mut queue = guard(&shared.queue);
            loop {
                if shared.open.load(Relaxed) == 0 || shared.control.is_cancelled() {
                    return;
                }
                // The newest first: deep folders are finished early, and the queue stays small.
                match queue.pop() {
                    Some(job) => break job,
                    None => queue = shared.wake.wait_timeout(queue, Duration::from_millis(20)).map_or_else(|e| e.into_inner().0, |w| w.0),
                }
            }
        };
        if shared.exclusions.deepest.is_some_and(|d| job.level > d) {
            let _ = send.send(Message::Unreadable(job.slot, Problem::TooDeep));
            finish(shared, &job.place);
            continue;
        }
        let opened = if shared.control.go_on() { job.parent.child(&job.name).and_then(|f| Ok((f.identity()?, f))) } else { return };
        drop(job.parent);
        match opened {
            // Bind mounts and firmlinks show the same folder at two places.
            Ok((identity, _)) if !guard(&shared.seen).insert(identity) => finish(shared, &job.place),
            Ok((_, folder)) => read(&Arc::new(folder), &job.path.join(&job.name).into(), job.slot, &job.place, job.level, shared, send),
            Err(problem) => {
                let _ = send.send(Message::Unreadable(job.slot, problem));
                finish(shared, &job.place);
            }
        }
    }
}

fn finish(shared: &Shared, place: &Place) {
    if place.open.fetch_sub(1, Relaxed) == 1 && !shared.control.is_cancelled() {
        guard(&shared.control.finished).push(place.path.clone());
    }
    if shared.open.fetch_sub(1, Relaxed) == 1 {
        shared.wake.notify_all();
    }
}

fn read(folder: &Arc<Folder>, path: &Arc<Path>, slot: Slot, place: &Arc<Place>, level: usize, shared: &Shared, send: &mpsc::SyncSender<Message>) {
    let control = shared.control;
    let flush = |entries: &mut Vec<(Entry, Option<Slot>)>| {
        let mut jobs = Vec::new();
        let (mut files, mut bytes) = (0, 0);
        for (entry, slot) in entries.iter_mut() {
            if entry.meta.snapshot.kind == Kind::Folder {
                let own = Slot::default();
                *slot = Some(own.clone());
                jobs.push(Job { parent: folder.clone(), name: entry.name.clone(), path: path.clone(), slot: own, place: place.clone(), level: level + 1 });
            } else {
                files += 1;
                bytes += entry.meta.snapshot.size;
            }
        }
        control.files.fetch_add(files, Relaxed);
        control.bytes.fetch_add(bytes, Relaxed);
        let _ = send.send(Message::Entries(slot.clone(), std::mem::take(entries)));
        if !jobs.is_empty() {
            place.open.fetch_add(jobs.len(), Relaxed);
            shared.open.fetch_add(jobs.len(), Relaxed);
            guard(&shared.queue).extend(jobs);
            shared.wake.notify_all();
        }
        control.go_on()
    };
    let mut entries = Vec::with_capacity(BATCH);
    let result = folder.entries(&mut |entry| {
        if shared.exclusions.covers_entry(path, &entry.name) {
            return true;
        }
        entries.push((entry, None));
        entries.len() < BATCH || flush(&mut entries)
    });
    if !entries.is_empty() {
        flush(&mut entries);
    }
    if let Err(problem) = result {
        let _ = send.send(Message::Unreadable(slot, problem));
    }
    control.folders.fetch_add(1, Relaxed);
    finish(shared, place);
}
