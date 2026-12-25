//! Runs a confirmed plan once.

use crate::db::{Bundle, Item, ItemState, Record, RunState};
use crate::dir::{Dir, has_lasting_numbers, is_still};
use crate::engine::{Engine, EngineError};
use crate::fence::step;
use crate::plan::{IfRefused, Plan, PlanError, PlanItem};
use crate::restore::Confirmation;
use crate::time;
use crate::trash::NotTrashed;
use phclean_core::duplicates::same_content;
use phclean_core::scan::Control;
use phclean_platform::{Folder, Problem, Snapshot, volume_of};
use phclean_safety::{Allowed, Method, POLICY_VERSION, Reason, Tool};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

/// Results are saved after this many items or this time, whatever comes first.
const BATCH: usize = 500;
const PAUSE: Duration = Duration::from_secs(1);

#[derive(Debug)]
pub struct RunResult {
    pub record: Record,
    pub items: Vec<Item>,
    /// The Trash did not take the files. They are back at their places, or in the quarantine if the user agreed to that.
    pub trash_refused: bool,
}

pub(crate) struct Job<'e> {
    pub engine: &'e Engine,
    pub id: String,
    pub items: Vec<Item>,
    /// Items with a result that is not saved yet.
    unsaved: Vec<usize>,
    /// The folders these items came from.
    left: Vec<Allowed>,
    saved_at: Instant,
}

impl Engine {
    /// `confirmed` is needed only for permanent deletion.
    pub fn execute(&self, plan: u64, confirmed: Option<Confirmation>, if_refused: IfRefused, control: &Control) -> Result<RunResult, EngineError> {
        let _job = self.start_cleaning()?;
        let plan = self.take_plan(plan)?;
        if plan.method == Method::Delete && confirmed.is_none() {
            return Err(PlanError::NotConfirmed.into());
        }
        let now = time::seconds();
        let id = format!("{now}-{}-{}", std::process::id(), plan.id);
        let record = Record {
            id: id.clone(),
            started_at: now,
            finished_at: None,
            tool: plan.tool.into(),
            method: if plan.method == Method::Trash { "trash" } else { "delete" }.into(),
            state: RunState::Running,
            policy_version: POLICY_VERSION,
            scanned: plan.scanned,
            cleaned: 0,
            skipped: 0,
            failed: 0,
            cleaned_bytes: 0,
            free_change: None,
        };
        // Caches go to the Trash as one folder. Files that the user picked go one by one, so that the system can put them back too.
        let bundles = if matches!(plan.tools[..], [Tool::Picked]) { BTreeMap::new() } else { self.bundles(&plan, now) };
        let items: Vec<Item> = plan.items.iter().enumerate().map(|(n, i)| to_item(n as u32, i, &bundles)).collect();
        let list: Vec<Bundle> = bundles.values().map(|(number, at)| Bundle { number: *number, staged_at: at.clone(), trashed_at: None }).collect();
        step();
        self.db().save_plan(&record, &items, &list)?;
        step();
        let before = free_space(&items);
        let mut job = Job { engine: self, id, items, unsaved: Vec::new(), left: Vec::new(), saved_at: Instant::now() };
        let mut open = BTreeMap::new();
        for b in &list {
            let (Some(parent), Some(name)) = (b.staged_at.parent(), b.staged_at.file_name()) else { continue };
            open.insert(b.number, Dir::open(parent).and_then(|p| p.create(name)));
            step();
        }
        let stopped = job.move_all(&plan, &open, control)?;
        drop(open);
        let mut refused = false;
        for b in &list {
            refused |= job.finish_bundle(b, plan.method, if_refused)?;
        }
        for i in 0..job.items.len() {
            if job.items[i].state == ItemState::Planned {
                job.set(i, ItemState::Skipped, Some("CANCELLED"));
            }
        }
        job.save()?;
        let change = before.zip(free_space(&job.items)).map(|(before, after)| after as i64 - before as i64);
        let nothing_left = !job.items.iter().any(|i| matches!(i.state, ItemState::Trashed | ItemState::Deleted | ItemState::Quarantined));
        let state = if refused && nothing_left {
            RunState::Returned
        } else if stopped {
            RunState::Stopped
        } else {
            RunState::Done
        };
        let record = self.db().finish(&job.id, state, change)?;
        Ok(RunResult { record, items: job.items, trash_refused: refused })
    }

    /// One staging folder for each volume. Volumes without one are cleaned item by item.
    fn bundles(&self, plan: &Plan, now: i64) -> BTreeMap<u64, (u32, PathBuf)> {
        let mut found = BTreeMap::new();
        let d = time::local(now);
        let title = format!("PhClean {:04}-{:02}-{:02} {:02}.{:02}", d.year, d.month, d.day, d.hour, d.minute);
        for item in plan.items.iter().filter(|i| i.refused.is_none()) {
            let volume = item.snapshot.identity.volume;
            if found.contains_key(&volume) {
                continue;
            }
            let Some(staging) = item.path.parent().and_then(|p| self.staging(volume, p)) else { continue };
            let free = (1..1000).map(|n| if n == 1 { title.clone() } else { format!("{title} ({n})") });
            if let Some(name) = free.into_iter().find(|n| staging.look(OsStr::new(n)).err() == Some(Problem::NotFound)) {
                found.insert(volume, (found.len() as u32, staging.path().join(name)));
            }
        }
        found
    }
}

fn to_item(position: u32, i: &PlanItem, bundles: &BTreeMap<u64, (u32, PathBuf)>) -> Item {
    let bundle = bundles.get(&i.snapshot.identity.volume).filter(|_| i.refused.is_none());
    Item {
        position,
        original: i.path.clone(),
        snapshot: i.snapshot,
        on_disk: i.frees,
        rule: i.rule.clone(),
        state: if i.refused.is_some() { ItemState::Skipped } else { ItemState::Planned },
        new_place: None,
        bundle: bundle.map(|b| (b.0, stored_name(position, i.path.file_name().unwrap_or_default()))),
        error: i.refused.as_ref().map(|r| r.code().into()),
    }
}

/// A unique name that still tells people what the file was.
fn stored_name(position: u32, name: &OsStr) -> String {
    let readable: String = name.to_string_lossy().chars().map(|c| if c.is_control() || "<>:\"/\\|?*\u{fffd}".contains(c) { '_' } else { c }).collect();
    // 255 is the limit, in bytes on Linux and in letters elsewhere.
    let mut end = readable.len().min(200);
    while !readable.is_char_boundary(end) {
        end -= 1;
    }
    format!("{position:06} {}", readable[..end].trim_end_matches([' ', '.']))
}

fn free_space(items: &[Item]) -> Option<u64> {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut sum = 0;
    let mut volumes: Vec<u64> = Vec::new();
    for i in items {
        if volumes.contains(&i.snapshot.identity.volume) {
            continue;
        }
        volumes.push(i.snapshot.identity.volume);
        let v = volume_of(&i.original)?;
        if !seen.contains(&v.place) {
            sum += v.available;
            seen.push(v.place);
        }
    }
    Some(sum)
}

impl<'e> Job<'e> {
    pub fn resume(engine: &'e Engine, id: String, items: Vec<Item>) -> Job<'e> {
        Job { engine, id, items, unsaved: Vec::new(), left: Vec::new(), saved_at: Instant::now() }
    }

    pub fn set(&mut self, i: usize, state: ItemState, error: Option<&str>) {
        self.items[i].state = state;
        self.items[i].error = error.map(str::to_owned);
        self.unsaved.push(i);
    }

    /// First the disk, then the journal: the journal must never know more than the disk.
    pub fn save(&mut self) -> Result<(), EngineError> {
        for allowed in self.left.drain(..) {
            Dir::of(&allowed)?.sync(false)?;
        }
        if !self.unsaved.is_empty() {
            step();
            let items = self.unsaved.iter().map(|&i| &self.items[i]);
            self.engine.db().save_items(&self.id, items)?;
            self.unsaved.clear();
            step();
        }
        self.saved_at = Instant::now();
        Ok(())
    }

    /// Returns true if it was stopped before the end.
    fn move_all(&mut self, plan: &Plan, bundles: &BTreeMap<u32, Result<Dir<'static>, Problem>>, control: &Control) -> Result<bool, EngineError> {
        let mut at = 0;
        // The items of a plan are sorted by tool and folder.
        for same in plan.items.chunk_by(|a, b| (a.tool, a.path.parent()) == (b.tool, b.path.parent())) {
            let range = at..at + same.len();
            at = range.end;
            if same.iter().all(|i| i.refused.is_some()) {
                continue;
            }
            let parent = same[0].path.parent().unwrap_or(Path::new(""));
            let mut place = match self.engine.policy.place(parent, &plan.tools[same[0].tool]) {
                Ok(place) => place,
                Err(reason) => {
                    for i in range.filter(|&i| self.items[i].state == ItemState::Planned).collect::<Vec<_>>() {
                        self.refuse(i, &reason);
                    }
                    continue;
                }
            };
            for i in range {
                if self.items[i].state != ItemState::Planned {
                    continue;
                }
                if !control.go_on() {
                    self.save_moves(bundles)?;
                    return Ok(true);
                }
                let planned = &plan.items[i];
                let result = compare_with_kept(planned)
                    .map_err(Reason::from)
                    .and_then(|kept| place.judge(planned.path.file_name().unwrap_or_default(), &planned.snapshot, plan.method).map(|a| (kept, a)));
                step();
                let stop = match result {
                    Err(reason) => {
                        self.refuse(i, &reason);
                        false
                    }
                    Ok((_kept, allowed)) => match self.items[i].bundle.clone() {
                        Some((number, name)) => match &bundles[&number] {
                            Ok(bundle) => self.stage(i, allowed, bundle, &name)?,
                            Err(problem) => {
                                self.fail(i, problem);
                                false
                            }
                        },
                        None if plan.method == Method::Delete => {
                            // Deleting needs the private folder in between. Without one, nothing is deleted.
                            self.fail(i, &Problem::NoSafeMove);
                            false
                        }
                        None => self.trash_single(i, allowed, planned)?,
                    },
                };
                control.files.fetch_add(1, Relaxed);
                control.bytes.fetch_add(planned.frees, Relaxed);
                if self.unsaved.len() >= BATCH || self.saved_at.elapsed() > PAUSE {
                    self.save_moves(bundles)?;
                }
                if stop {
                    self.save_moves(bundles)?;
                    return Ok(true);
                }
            }
        }
        self.save_moves(bundles)?;
        Ok(false)
    }

    fn save_moves(&mut self, bundles: &BTreeMap<u32, Result<Dir<'static>, Problem>>) -> Result<(), EngineError> {
        // The new places first: after a power cut, a file may be in both folders, but never in none.
        for bundle in bundles.values().flatten() {
            bundle.sync(true)?;
        }
        step();
        self.save()
    }

    fn refuse(&mut self, i: usize, reason: &Reason) {
        match reason {
            Reason::Problem(p) => self.fail(i, p),
            _ => self.set(i, ItemState::Skipped, Some(reason.code())),
        }
    }

    fn fail(&mut self, i: usize, problem: &Problem) {
        // "Already gone", "changed" and "in use" are no faults.
        let state = match problem {
            Problem::NotFound | Problem::Changed | Problem::InUse | Problem::Link | Problem::CloudOnly => ItemState::Skipped,
            _ => ItemState::Failed,
        };
        self.set(i, state, Some(problem.code()));
    }

    /// Moves one item into the private folder. Returns true if the job must stop.
    fn stage(&mut self, i: usize, allowed: Allowed, bundle: &Dir, name: &str) -> Result<bool, EngineError> {
        let moved = Dir::of(&allowed)?.move_to(allowed.name(), allowed.snapshot(), bundle, name.as_ref());
        step();
        match moved {
            Ok(()) => {
                self.set(i, ItemState::Staged, None);
                // One entry for each folder is enough.
                if self.left.last().is_none_or(|a| a.path().parent() != allowed.path().parent()) {
                    self.left.push(allowed);
                }
                Ok(false)
            }
            Err(problem) => {
                self.fail(i, &problem);
                if problem == Problem::SwappedAndKept {
                    self.keep_stray(i, bundle, name)?;
                }
                Ok(matches!(problem, Problem::SwappedAndPutBack | Problem::SwappedAndKept | Problem::DiskFull))
            }
        }
    }

    /// A file that nobody planned must not go away with the bundle. It stays in the staging folder, and the result names it.
    pub fn keep_stray(&mut self, i: usize, bundle: &Dir, name: &str) -> Result<(), EngineError> {
        let parent = Dir::open(bundle.path().parent().unwrap_or(Path::new("")))?;
        let own = format!("Kept {} {name}", self.id);
        let now = bundle.look(name.as_ref())?.snapshot;
        bundle.move_to(name.as_ref(), &now, &parent, own.as_ref())?;
        self.items[i].new_place = Some(parent.path().join(own));
        Ok(())
    }

    fn trash_single(&mut self, i: usize, allowed: Allowed, planned: &PlanItem) -> Result<bool, EngineError> {
        let from = Dir::of(&allowed)?;
        let mut stop = false;
        match self.engine.bin.put(&from, allowed.name(), allowed.snapshot()) {
            Ok(place) => {
                self.items[i].new_place = Some(place.clone());
                self.set(i, ItemState::Trashed, None);
                // If the kept copy is gone now, this was the last one. It comes back.
                let kept_is_there = planned.kept.as_ref().is_none_or(|(path, snapshot)| look(path).is_ok_and(|now| now == *snapshot));
                if !kept_is_there {
                    self.set(i, ItemState::Trashed, Some("CHANGED"));
                    if self.take_back(&place, &from, allowed.name()).is_ok() {
                        self.items[i].new_place = None;
                        self.set(i, ItemState::Returned, Some("CHANGED"));
                    }
                }
            }
            Err(NotTrashed { problem, stray }) => {
                self.items[i].new_place = stray;
                self.fail(i, &problem);
                stop = matches!(problem, Problem::SwappedAndPutBack | Problem::SwappedAndKept | Problem::DiskFull);
            }
        }
        step();
        from.sync(true)?;
        self.save()?;
        Ok(stop)
    }

    fn take_back(&self, place: &Path, to: &Dir, name: &OsStr) -> Result<(), Problem> {
        let (bin, own) = crate::trash::holder(place)?;
        let now = bin.look(own)?.snapshot;
        bin.move_to(own, &now, to, name)?;
        let _ = self.engine.bin.forget(place);
        Ok(())
    }

    /// The second half: the bundle leaves the staging folder. Returns true if the Trash refused.
    pub fn finish_bundle(&mut self, b: &Bundle, method: Method, if_refused: IfRefused) -> Result<bool, EngineError> {
        let mine: Vec<usize> = (0..self.items.len())
            .filter(|&i| self.items[i].state == ItemState::Staged && self.items[i].bundle.as_ref().is_some_and(|x| x.0 == b.number))
            .collect();
        let (Some(parent), Some(name)) = (b.staged_at.parent(), b.staged_at.file_name()) else { return Ok(false) };
        let staging = match Dir::open(parent) {
            // The power went before the staging folder reached the disk.
            Err(Problem::NotFound) if mine.is_empty() => return Ok(false),
            other => other?,
        };
        if mine.is_empty() {
            // Not there, or not empty because of a file that is reported on its own.
            let _ = staging.delete_empty_folder(name);
            return Ok(false);
        }
        if method == Method::Delete {
            let bundle = staging.dir(name)?;
            let lasting = has_lasting_numbers(&bundle);
            for i in mine {
                let (_, stored) = self.items[i].bundle.clone().unwrap_or_default();
                let result = bundle.look(stored.as_ref()).and_then(|now| {
                    if !is_still(&now, &self.items[i].snapshot, lasting) {
                        return Err(Problem::Changed);
                    }
                    bundle.delete_file(stored.as_ref(), &now.snapshot)
                });
                step();
                match result {
                    Ok(()) => self.set(i, ItemState::Deleted, None),
                    Err(problem) => {
                        self.items[i].new_place = Some(b.staged_at.join(stored));
                        self.set(i, ItemState::Quarantined, Some(problem.code()));
                    }
                }
                if self.unsaved.len() >= BATCH || self.saved_at.elapsed() > PAUSE {
                    bundle.sync(true)?;
                    self.save()?;
                }
            }
            bundle.sync(true)?;
            self.save()?;
            drop(bundle);
            let _ = staging.delete_empty_folder(name);
            return Ok(false);
        }
        let now = staging.look(name)?.snapshot;
        step();
        match self.engine.bin.put(&staging, name, &now) {
            Ok(place) => {
                step();
                staging.sync(true)?;
                self.engine.db().save_bundle_place(&self.id, b.number, &place)?;
                step();
                mine.iter().for_each(|&i| self.set(i, ItemState::Trashed, None));
                self.save()?;
                Ok(false)
            }
            Err(NotTrashed { problem, .. }) => {
                if if_refused == IfRefused::Quarantine {
                    for i in mine {
                        let stored = self.items[i].bundle.as_ref().map(|x| b.staged_at.join(&x.1));
                        self.items[i].new_place = stored;
                        self.set(i, ItemState::Quarantined, Some(problem.code()));
                    }
                    self.save()?;
                } else {
                    self.put_back(b, &mine, problem.code())?;
                }
                Ok(true)
            }
        }
    }

    /// Moves staged items back to their places. What cannot go back stays in the quarantine and is reported.
    pub fn put_back(&mut self, b: &Bundle, items: &[usize], code: &str) -> Result<(), EngineError> {
        let (Some(parent), Some(name)) = (b.staged_at.parent(), b.staged_at.file_name()) else { return Ok(()) };
        let staging = Dir::open(parent)?;
        let bundle = staging.dir(name)?;
        let lasting = has_lasting_numbers(&bundle);
        for &i in items {
            let item = &self.items[i];
            let (_, stored) = item.bundle.clone().unwrap_or_default();
            let result = self.engine.return_one(&bundle, stored.as_ref(), &item.snapshot, lasting, &item.original);
            step();
            match result {
                Ok(()) => self.set(i, ItemState::Returned, Some(code)),
                Err(reason) => {
                    self.items[i].new_place = Some(b.staged_at.join(&stored));
                    self.set(i, ItemState::Quarantined, Some(reason.code()));
                }
            }
            if self.unsaved.len() >= BATCH || self.saved_at.elapsed() > PAUSE {
                bundle.sync(true)?;
                self.save()?;
            }
        }
        bundle.sync(true)?;
        self.save()?;
        drop(bundle);
        let _ = staging.delete_empty_folder(name);
        Ok(())
    }
}

fn look(path: &Path) -> Result<Snapshot, Problem> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return Err(Problem::InvalidName) };
    Ok(Folder::open(parent)?.look(name)?.snapshot)
}

/// Reads both files completely. Any difference keeps the copy. The kept file stays open until the copy has moved.
fn compare_with_kept(item: &PlanItem) -> Result<Option<std::fs::File>, Problem> {
    let Some((path, snapshot)) = &item.kept else { return Ok(None) };
    let open = |path: &Path, planned: &Snapshot| {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return Err(Problem::InvalidName) };
        let (file, meta) = Folder::open(parent)?.open_file(name)?;
        if meta.snapshot != *planned { Err(Problem::Changed) } else { Ok(file) }
    };
    let mut kept = open(path, snapshot)?;
    let mut copy = open(&item.path, &item.snapshot)?;
    if !same_content(&mut kept, &mut copy)? {
        return Err(Problem::Changed);
    }
    Ok(Some(kept))
}
