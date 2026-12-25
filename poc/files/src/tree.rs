//! A fast scan that opens every folder through its parent and keeps a compact tree. For P4-07.

use crate::folder::{Folder, Kind, Refusal};
use std::ffi::OsString;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

pub struct Entry {
    pub name: OsString,
    pub kind: Kind,
    pub size: u64,
    pub on_disk: u64,
    pub modified: i64,
    pub number: u64,
    /// The content is not on this computer.
    #[cfg_attr(target_os = "linux", expect(dead_code))]
    pub cloud_only: bool,
}

/// One item. 48 bytes, plus the name in a shared store.
struct Node {
    size: u64,
    on_disk: u64,
    modified: i64,
    number: u64,
    parent: u32,
    name: u32,
    name_length: u16,
    kind: Kind,
}

#[derive(Default)]
pub struct Tree {
    nodes: Vec<Node>,
    names: Vec<u8>,
    pub unreadable: u64,
}

impl Tree {
    pub fn count(&self, kind: Kind) -> usize {
        self.nodes.iter().filter(|n| n.kind == kind).count()
    }

    pub fn bytes(&self) -> u64 {
        self.nodes.iter().filter(|n| n.kind == Kind::File).map(|n| n.size).sum()
    }

    /// Adds the sizes of all folders from the leaves up, as the storage map needs it.
    pub fn folder_sizes(&self) -> Vec<u64> {
        let mut sums: Vec<u64> = self.nodes.iter().map(|n| n.on_disk).collect();
        for i in (1..self.nodes.len()).rev() {
            sums[self.nodes[i].parent as usize] += sums[i];
        }
        sums
    }

    pub fn memory(&self) -> usize {
        self.nodes.capacity() * size_of::<Node>() + self.names.capacity()
    }

    fn add(&mut self, parent: u32, e: &Entry) -> u32 {
        let name = e.name.as_encoded_bytes();
        let (start, id) = (self.names.len() as u32, self.nodes.len() as u32);
        self.names.extend_from_slice(name);
        self.nodes.push(Node {
            size: e.size,
            on_disk: e.on_disk,
            modified: e.modified,
            number: e.number,
            parent,
            name: start,
            name_length: name.len() as u16,
            kind: e.kind,
        });
        id
    }

    /// Uses every field once, so that the measured layout is the real one.
    pub fn newest_name(&self) -> Option<String> {
        let n = self.nodes.iter().max_by_key(|n| (n.modified, n.number))?;
        let bytes = &self.names[n.name as usize..n.name as usize + n.name_length as usize];
        Some(String::from_utf8_lossy(bytes).into_owned())
    }
}

/// A folder that waits to be read. It keeps its parent open until then.
struct Job {
    parent: Arc<Folder>,
    name: OsString,
    slot: Slot,
}

/// Where the number of the folder's own node will appear.
type Slot = Arc<std::sync::OnceLock<u32>>;

struct Shared {
    queue: Mutex<Vec<Job>>,
    wake: Condvar,
    /// Folders that are queued or being read.
    open: AtomicUsize,
    cancel: AtomicBool,
    failed: AtomicUsize,
}

struct Batch {
    parent: Slot,
    entries: Vec<(Entry, Option<Slot>)>,
}

pub struct Scan {
    pub tree: Tree,
    pub time: Duration,
    /// Time from the cancel request until every worker had stopped.
    pub cancelled_after: Option<Duration>,
    pub longest_queue: usize,
}

pub fn scan(root: &Path, workers: usize, cancel_after: Option<Duration>) -> Result<Scan, Refusal> {
    let started = Instant::now();
    let top = Arc::new(Folder::open(root)?);
    let shared =
        Shared { queue: Mutex::new(Vec::new()), wake: Condvar::new(), open: AtomicUsize::new(1), cancel: AtomicBool::new(false), failed: AtomicUsize::new(0) };
    let (send, receive) = mpsc::sync_channel::<Batch>(1024);
    let longest = AtomicUsize::new(0);
    let mut tree = Tree::default();
    let root_slot = Slot::default();
    let root_entry = Entry { name: OsString::new(), kind: Kind::Folder, size: 0, on_disk: 0, modified: 0, number: 0, cloud_only: false };
    let _ = root_slot.set(tree.add(0, &root_entry));

    let mut cancelled = None;
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|i| {
                let (send, shared, longest) = (send.clone(), &shared, &longest);
                let first = (i == 0).then(|| (top.clone(), root_slot.clone()));
                scope.spawn(move || {
                    if let Some((folder, slot)) = first {
                        read(&folder, slot, shared, &send, longest);
                    }
                    work(shared, &send, longest)
                })
            })
            .collect();
        drop(send);
        let canceller = cancel_after.map(|after| {
            let shared = &shared;
            scope.spawn(move || {
                std::thread::sleep(after);
                shared.cancel.store(true, Relaxed);
                shared.wake.notify_all();
                Instant::now()
            })
        });
        for batch in receive {
            // The parent's own batch always comes before those of its children.
            let parent = *batch.parent.get().expect("parent first");
            for (entry, slot) in batch.entries {
                let id = tree.add(parent, &entry);
                if let Some(slot) = slot {
                    let _ = slot.set(id);
                }
            }
        }
        for h in handles {
            let _ = h.join();
        }
        let ended = Instant::now();
        cancelled = canceller.map(|c| ended.saturating_duration_since(c.join().unwrap()));
    });
    tree.unreadable = shared.failed.load(Relaxed) as u64;
    Ok(Scan { tree, time: started.elapsed(), cancelled_after: cancelled, longest_queue: longest.load(Relaxed) })
}

fn work(shared: &Shared, send: &mpsc::SyncSender<Batch>, longest: &AtomicUsize) {
    loop {
        let job = {
            let mut queue = shared.queue.lock().unwrap();
            loop {
                if shared.cancel.load(Relaxed) || shared.open.load(Relaxed) == 0 {
                    return;
                }
                match queue.pop() {
                    Some(job) => break job,
                    None => queue = shared.wake.wait_timeout(queue, Duration::from_millis(50)).unwrap().0,
                }
            }
        };
        match job.parent.child(&job.name) {
            Ok(folder) => {
                drop(job.parent);
                read(&Arc::new(folder), job.slot, shared, send, longest);
            }
            Err(_) => {
                shared.failed.fetch_add(1, Relaxed);
                finish(shared);
            }
        }
    }
}

fn finish(shared: &Shared) {
    if shared.open.fetch_sub(1, Relaxed) == 1 {
        shared.wake.notify_all();
    }
}

fn read(folder: &Arc<Folder>, slot: Slot, shared: &Shared, send: &mpsc::SyncSender<Batch>, longest: &AtomicUsize) {
    let flush = |entries: &mut Vec<(Entry, Option<Slot>)>| {
        let mut jobs = Vec::new();
        for (e, s) in entries.iter_mut().filter(|(e, _)| e.kind == Kind::Folder) {
            let own = Slot::default();
            *s = Some(own.clone());
            jobs.push(Job { parent: folder.clone(), name: e.name.clone(), slot: own });
        }
        let _ = send.send(Batch { parent: slot.clone(), entries: std::mem::take(entries) });
        if !jobs.is_empty() {
            shared.open.fetch_add(jobs.len(), Relaxed);
            let mut queue = shared.queue.lock().unwrap();
            queue.extend(jobs);
            longest.fetch_max(queue.len(), Relaxed);
            drop(queue);
            shared.wake.notify_all();
        }
        !shared.cancel.load(Relaxed)
    };
    let mut entries = Vec::with_capacity(256);
    let result = folder.entries(&mut |e| {
        entries.push((e, None));
        entries.len() < 256 || flush(&mut entries)
    });
    if !entries.is_empty() {
        flush(&mut entries);
    }
    if result.is_err() {
        shared.failed.fetch_add(1, Relaxed);
    }
    finish(shared);
}

#[cfg(not(target_os = "macos"))]
pub fn is_dots(name: &std::ffi::OsStr) -> bool {
    name == "." || name == ".."
}
