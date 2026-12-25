//! After a crash or a power cut: finds every item of the unfinished cleaning. The disk decides, not the journal.

use crate::db::{Bundle, Item, ItemState, Record, RunState};
use crate::dir::{Dir, has_lasting_numbers, is_still};
use crate::engine::{Engine, EngineError};
use crate::fence::step;
use crate::plan::IfRefused;
use crate::run::{Job, RunResult};
use crate::trash::{Trashed, holder};
use phclean_platform::Folder;
use phclean_safety::Method;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Recommended.
    PutBack,
    Finish,
}

/// What the user sees before the decision.
#[derive(Clone, Debug)]
pub struct Unfinished {
    pub record: Record,
    pub at_place: usize,
    pub staged: usize,
    pub finished: usize,
    pub unknown: usize,
}

enum Spot {
    AtPlace,
    Staged,
    Trashed(Option<PathBuf>),
    /// Another file has the name in the bundle.
    Stray,
    Nowhere,
}

impl Engine {
    pub fn unfinished(&self) -> Result<Option<Unfinished>, EngineError> {
        let Some(record) = self.db().unfinished()? else { return Ok(None) };
        let (items, bundles) = self.unfinished_items(&record.id)?;
        let trash = self.bin.list().unwrap_or_default();
        let mut u = Unfinished { record, at_place: 0, staged: 0, finished: 0, unknown: 0 };
        for i in items.iter().filter(|i| i.state != ItemState::Skipped) {
            match (i.state, find(i, &bundles, &trash)) {
                (ItemState::Planned | ItemState::Staged, Spot::AtPlace) => u.at_place += 1,
                (ItemState::Planned | ItemState::Staged, Spot::Staged) => u.staged += 1,
                (ItemState::Planned | ItemState::Staged, Spot::Stray) => u.unknown += 1,
                (ItemState::Planned | ItemState::Staged, Spot::Nowhere) if u.record.method == "trash" => u.unknown += 1,
                (ItemState::Returned, _) => u.at_place += 1,
                _ => u.finished += 1,
            }
        }
        Ok(Some(u))
    }

    fn unfinished_items(&self, id: &str) -> Result<(Vec<Item>, Vec<Bundle>), EngineError> {
        let db = self.db();
        let (items, mut bundles) = (db.items(id)?, db.bundles(id)?);
        drop(db);
        for b in bundles.iter_mut().filter(|b| b.trashed_at.is_none() && !exists(&b.staged_at)) {
            // The program ended after the bundle went to the Trash and before that was written down.
            let trash = self.bin.list().unwrap_or_default();
            let found = trash.into_iter().find(|t| match &t.from {
                Some(from) => *from == b.staged_at,
                None => t.place.file_name() == b.staged_at.file_name(),
            });
            b.trashed_at = found.map(|t| t.place);
        }
        Ok((items, bundles))
    }

    /// Ends an unfinished cleaning. Can itself be interrupted at any time and then starts again.
    pub fn resolve(&self, decision: Decision) -> Result<RunResult, EngineError> {
        let _job = self.start_job()?;
        let Some(record) = self.db().unfinished()? else { return Err(EngineError::NoRecord) };
        let (items, bundles) = self.unfinished_items(&record.id)?;
        let trash = self.bin.list().unwrap_or_default();
        let method = if record.method == "delete" { Method::Delete } else { Method::Trash };
        for b in bundles.iter() {
            if let Some(place) = &b.trashed_at {
                self.db().save_bundle_place(&record.id, b.number, place)?;
            }
        }
        step();
        let mut job = Job::resume(self, record.id.clone(), items);
        for i in 0..job.items.len() {
            if !matches!(job.items[i].state, ItemState::Planned | ItemState::Staged) {
                continue;
            }
            match find(&job.items[i], &bundles, &trash) {
                Spot::AtPlace => {
                    self.remove_second_name(&job.items[i], &bundles, &trash)?;
                    let state = if job.items[i].state == ItemState::Staged { ItemState::Returned } else { ItemState::Skipped };
                    job.set(i, state, Some("INTERRUPTED"));
                }
                Spot::Staged => job.set(i, ItemState::Staged, None),
                Spot::Trashed(place) => {
                    job.items[i].new_place = place;
                    job.set(i, ItemState::Trashed, None);
                }
                Spot::Stray => {
                    let (number, name) = job.items[i].bundle.clone().unwrap_or_default();
                    if let Some(b) = bundles.iter().find(|b| b.number == number) {
                        job.keep_stray(i, &Dir::open(&b.staged_at)?, &name)?;
                    }
                    job.set(i, ItemState::Failed, Some("SWAPPED_KEPT"));
                }
                Spot::Nowhere if method == Method::Delete => job.set(i, ItemState::Deleted, None),
                Spot::Nowhere => job.set(i, ItemState::Unknown, Some("NOT_FOUND")),
            }
        }
        job.save()?;
        let mut refused = false;
        for b in bundles.iter().filter(|b| b.trashed_at.is_none()) {
            let staged: Vec<usize> = (0..job.items.len())
                .filter(|&i| job.items[i].state == ItemState::Staged && job.items[i].bundle.as_ref().is_some_and(|x| x.0 == b.number))
                .collect();
            if decision == Decision::PutBack && !staged.is_empty() {
                job.put_back(b, &staged, "INTERRUPTED")?;
            } else {
                refused |= job.finish_bundle(b, method, IfRefused::PutBack)?;
            }
        }
        step();
        let record = self.db().finish(&job.id, RunState::Recovered, None)?;
        step();
        Ok(RunResult { record, items: job.items, trash_refused: refused })
    }
}

impl Engine {
    /// A power cut in the middle of a move can leave one file under both names, on btrfs for example. The user's name stays.
    fn remove_second_name(&self, item: &Item, bundles: &[Bundle], trash: &[Trashed]) -> Result<(), EngineError> {
        let second = match &item.bundle {
            Some((number, name)) => bundles.iter().find(|b| b.number == *number).map(|b| b.trashed_at.as_ref().unwrap_or(&b.staged_at).join(name)),
            None => trash.iter().find(|t| t.from.as_ref() == Some(&item.original) && is_at(item, &t.place) == Some(true)).map(|t| t.place.clone()),
        };
        let Some(second) = second else { return Ok(()) };
        let (Ok((ours, name)), Some(users)) = (holder(&second), item.original.parent()) else { return Ok(()) };
        let first = Folder::open(users)?.look(item.original.file_name().unwrap_or_default())?;
        // Only if both names certainly lead to the same file. On FAT volumes nobody can tell.
        if let Ok(now) = ours.look(name)
            && now.snapshot == first.snapshot
            && has_lasting_numbers(&ours)
        {
            ours.delete_file(name, &now.snapshot)?;
            if item.bundle.is_none() {
                self.bin.forget(&second)?;
            }
        }
        Ok(())
    }
}

fn exists(path: &Path) -> bool {
    matches!((path.parent(), path.file_name()), (Some(p), Some(n)) if Folder::open(p).is_ok_and(|f| f.look(n).is_ok()))
}

/// True if the planned item is at this path. `None` if there is nothing.
fn is_at(item: &Item, path: &Path) -> Option<bool> {
    let folder = Folder::open(path.parent()?).ok()?;
    let now = folder.look(path.file_name()?).ok()?;
    Some(is_still(&now, &item.snapshot, has_lasting_numbers(&folder)))
}

fn find(item: &Item, bundles: &[Bundle], trash: &[Trashed]) -> Spot {
    if is_at(item, &item.original) == Some(true) {
        return Spot::AtPlace;
    }
    let bundle = item.bundle.as_ref().and_then(|(number, name)| Some((bundles.iter().find(|b| b.number == *number)?, name)));
    if let Some((b, name)) = bundle {
        if let Some(place) = &b.trashed_at {
            return if is_at(item, &place.join(name)) == Some(true) { Spot::Trashed(None) } else { Spot::Nowhere };
        }
        return match is_at(item, &b.staged_at.join(name)) {
            Some(true) => Spot::Staged,
            Some(false) => Spot::Stray,
            None => Spot::Nowhere,
        };
    }
    let same = |t: &&Trashed| t.from.as_ref().is_none_or(|f| *f == item.original) && is_at(item, &t.place) == Some(true);
    match trash.iter().find(same) {
        Some(t) => Spot::Trashed(Some(t.place.clone())),
        None => Spot::Nowhere,
    }
}
