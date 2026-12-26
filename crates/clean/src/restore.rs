//! Putting items back, and the Trash screen.

use crate::db::{Bundle, Item, ItemState};
use crate::dir::{Dir, has_lasting_numbers, is_still};
use crate::engine::{Engine, EngineError};
use crate::trash::{Trashed, holder};
use phclean_platform::{Problem, Snapshot};
use phclean_safety::{Reason, Returnable};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Proof that the user confirmed a permanent deletion in a dialog of the system, outside the interface.
pub struct Confirmation(());

impl Confirmation {
    /// Only the code that shows the system dialog calls this, after the user agreed.
    pub fn from_system_dialog() -> Confirmation {
        Confirmation(())
    }
}

/// The result for one item: its new place, or why it could not go back.
#[derive(Debug, PartialEq, Eq)]
pub struct Returned {
    pub position: u32,
    pub result: Result<PathBuf, Reason>,
}

fn is_stray(item: &Item) -> bool {
    item.error.as_deref() == Some("SWAPPED_KEPT")
}

/// Where a file of a cleaning is now, if it can be put back from there.
fn now_at(item: &Item, bundles: &[Bundle]) -> Option<PathBuf> {
    let in_bundle = || item.bundle.as_ref().and_then(|(n, name)| Some(bundles.iter().find(|b| b.number == *n)?.trashed_at.as_ref()?.join(name)));
    match item.state {
        ItemState::Trashed => item.new_place.clone().or_else(in_bundle),
        ItemState::Quarantined => item.new_place.clone(),
        ItemState::Failed if is_stray(item) => item.new_place.clone(),
        _ => None,
    }
}

impl Engine {
    /// The files of a cleaning that are still where PhClean put them. Someone may have emptied the Trash since then.
    pub fn can_return(&self, run: &str) -> Result<BTreeSet<u32>, EngineError> {
        let (items, bundles) = {
            let db = self.db();
            (db.items(run)?, db.bundles(run)?)
        };
        let is_there = |i: &&Item| now_at(i, &bundles).is_some_and(|p| p.symlink_metadata().is_ok());
        Ok(items.iter().filter(is_there).map(|i| i.position).collect())
    }

    /// The folders in the Trash that hold the files of earlier cleanings.
    pub fn trashed_bundles(&self) -> Result<BTreeSet<PathBuf>, EngineError> {
        let db = self.db();
        let mut all = BTreeSet::new();
        for run in db.runs()? {
            all.extend(db.bundles(&run.id)?.into_iter().filter_map(|b| b.trashed_at));
        }
        Ok(all)
    }

    /// Puts items of a cleaning back, to their old places or into a folder that the user chose. Never overwrites.
    pub fn restore(&self, run: &str, positions: &BTreeSet<u32>, to: Option<&Path>) -> Result<Vec<Returned>, EngineError> {
        let _job = self.start_job()?;
        let (items, bundles) = {
            let db = self.db();
            if db.unfinished()?.is_some() {
                return Err(EngineError::Unfinished);
            }
            (db.items(run)?, db.bundles(run)?)
        };
        if items.is_empty() {
            return Err(EngineError::NoRecord);
        }
        let mut results = Vec::new();
        for mut item in items.into_iter().filter(|i| positions.contains(&i.position)) {
            let stray = is_stray(&item);
            let now_at = now_at(&item, &bundles);
            let result = match now_at {
                Some(place) => self.restore_one(&item, &place, stray, to),
                None => Err(Problem::NotFound.into()),
            };
            if result.is_ok() {
                item.state = ItemState::Restored;
                item.new_place = None;
                self.db().save_items(run, [&item])?;
            }
            results.push(Returned { position: item.position, result });
        }
        // Empty bundles have no use for the user.
        for b in bundles {
            let place = b.trashed_at.as_ref().unwrap_or(&b.staged_at);
            if let Ok((dir, name)) = holder(place)
                && dir.delete_empty_folder(name).is_ok()
                && b.trashed_at.is_some()
            {
                let _ = self.bin.forget(place);
            }
        }
        Ok(results)
    }

    fn restore_one(&self, item: &Item, place: &Path, stray: bool, to: Option<&Path>) -> Result<PathBuf, Reason> {
        let name = item.original.file_name().ok_or(Reason::UnclearName)?;
        let target = to.map_or_else(|| item.original.clone(), |folder| folder.join(name));
        let (dir, own) = holder(place)?;
        // For a file that another program had swapped in, there is no plan to compare with.
        let planned = if stray { dir.look(own)?.snapshot } else { item.snapshot };
        self.return_one(&dir, own, &planned, has_lasting_numbers(&dir) || stray, &target)?;
        if item.state != ItemState::Quarantined && item.new_place.is_some() {
            let _ = self.bin.forget(place);
        }
        Ok(target)
    }

    /// Moves one item to `target`, if it still is the expected one.
    pub(crate) fn return_one(&self, from: &Dir, name: &OsStr, planned: &Snapshot, lasting: bool, target: &Path) -> Result<(), Reason> {
        let now = from.look(name)?;
        if !is_still(&now, planned, lasting) {
            return Err(Reason::Changed);
        }
        let (Some(parent), Some(new_name)) = (target.parent(), target.file_name()) else { return Err(Reason::UnclearName) };
        let to = self.returnable(parent)?;
        let to = Dir::back(&to)?;
        from.move_to(name, &now.snapshot, &to, new_name)?;
        to.sync(false)?;
        Ok(())
    }

    /// Opens a folder to put something back. Missing folders are created, but only inside one that exists and is allowed.
    fn returnable(&self, path: &Path) -> Result<Returnable, Reason> {
        match self.policy.may_return(path) {
            Err(Reason::Problem(Problem::NotFound)) => {
                let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return Err(Reason::UnclearName) };
                let above = self.returnable(parent)?;
                match Dir::back(&above)?.create(name) {
                    Ok(_) | Err(Problem::Exists) => {}
                    Err(e) => return Err(e.into()),
                }
                self.policy.may_return(path)
            }
            other => other,
        }
    }

    pub fn trash(&self) -> Result<Vec<Trashed>, EngineError> {
        Ok(self.bin.list()?)
    }

    /// Puts any item of the Trash back, also from other apps, where the system tells its old place.
    pub fn restore_from_trash(&self, item: &Trashed, to: Option<&Path>) -> Result<PathBuf, EngineError> {
        let _job = self.start_job()?;
        self.check_in_trash(item)?;
        let target = match (to, &item.from) {
            (Some(folder), from) => folder.join(from.as_ref().unwrap_or(&item.place).file_name().unwrap_or_default()),
            (None, Some(from)) => from.clone(),
            (None, None) => return Err(Problem::NotFound.into()),
        };
        let (dir, name) = holder(&item.place)?;
        let now = dir.look(name)?.snapshot;
        self.return_one(&dir, name, &now, true, &target)?;
        let _ = self.bin.forget(&item.place);
        Ok(target)
    }

    /// Deletes chosen items of the Trash for good. Returns how many could not be deleted completely.
    pub fn delete_from_trash(&self, items: &[Trashed], _confirmed: Confirmation) -> Result<usize, EngineError> {
        let _job = self.start_job()?;
        let mut failed = 0;
        for item in items {
            self.check_in_trash(item)?;
            let (dir, name) = holder(&item.place)?;
            match dir.delete_all(name) {
                Ok(()) => {
                    let _ = self.bin.forget(&item.place);
                }
                Err(_) => failed += 1,
            }
        }
        Ok(failed)
    }

    /// The list could be old, or not from the Trash at all.
    fn check_in_trash(&self, item: &Trashed) -> Result<(), EngineError> {
        if self.bin.list()?.iter().any(|t| t.place == item.place && t.from == item.from) { Ok(()) } else { Err(Problem::NotFound.into()) }
    }

    /// Deletes the files of a cleaning that stayed in the quarantine. Returns how many are gone.
    pub fn delete_quarantined(&self, run: &str, _confirmed: Confirmation) -> Result<usize, EngineError> {
        let _job = self.start_job()?;
        let items = self.db().items(run)?;
        let mut done = 0;
        for mut item in items.into_iter().filter(|i| i.state == ItemState::Quarantined) {
            let Some(place) = item.new_place.clone() else { continue };
            let (dir, name) = holder(&place)?;
            let now = dir.look(name)?;
            if is_still(&now, &item.snapshot, has_lasting_numbers(&dir)) && dir.delete_file(name, &now.snapshot).is_ok() {
                item.state = ItemState::Deleted;
                item.new_place = None;
                self.db().save_items(run, [&item])?;
                done += 1;
            }
        }
        for b in self.db().bundles(run)? {
            if let Ok((dir, name)) = holder(&b.staged_at) {
                let _ = dir.delete_empty_folder(name);
            }
        }
        Ok(done)
    }
}
