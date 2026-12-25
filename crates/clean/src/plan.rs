//! What would be removed, and why. Nothing moves without a plan that the user has seen.

use crate::engine::{Engine, EngineError};
use phclean_core::duplicates::Duplicates;
use phclean_core::rules::QuickScan;
use phclean_core::scan::Scan;
use phclean_core::tree::Id;
use phclean_platform::Snapshot;
use phclean_safety::{Method, Reason, Tool};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// What the user picked. Only numbers of items from a scan, never paths.
pub enum Selection<'a> {
    Rules { quick: &'a QuickScan, items: &'a HashSet<Id> },
    Duplicates { scan: &'a Scan, found: &'a Duplicates, remove: &'a HashSet<Id> },
    LargeFiles { scan: &'a Scan, items: &'a HashSet<Id> },
}

/// What happens if the Trash does not take the files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfRefused {
    PutBack,
    /// Only if the user agreed: they stay in PhClean's own folder.
    Quarantine,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PlanError {
    #[error("nothing is selected")]
    Empty,
    #[error("an item is not part of this scan or cannot be selected")]
    UnknownItem,
    /// DUP-09
    #[error("at least one copy of each file must stay")]
    NoCopyStays,
    #[error("duplicates and large files can only go to the Trash")]
    TrashOnly,
    #[error("the scan was stopped before it was complete")]
    Unfinished,
    #[error("this plan is no longer valid. Please check the list again")]
    NotValid,
    #[error("permanent deletion was not confirmed")]
    NotConfirmed,
}

#[derive(Clone, Debug)]
pub struct PlanItem {
    pub path: PathBuf,
    pub snapshot: Snapshot,
    /// What removing it frees at most.
    pub frees: u64,
    pub rule: Option<String>,
    /// The verdict of the policy. Refused items are shown with the reason and stay.
    pub refused: Option<Reason>,
    pub(crate) tool: usize,
    /// For duplicates: the copy that stays.
    pub kept: Option<(PathBuf, Snapshot)>,
}

pub(crate) struct Plan {
    pub id: u64,
    pub made: Instant,
    pub method: Method,
    pub tool: &'static str,
    pub scanned: u64,
    pub tools: Vec<Tool>,
    pub items: Vec<PlanItem>,
}

/// The preview.
#[derive(Clone, Debug)]
pub struct PlanView {
    pub id: u64,
    pub method: Method,
    pub items: Vec<PlanItem>,
}

impl PlanView {
    pub fn allowed(&self) -> impl Iterator<Item = &PlanItem> {
        self.items.iter().filter(|i| i.refused.is_none())
    }
    /// "Up to": files can share their storage with others.
    pub fn up_to(&self) -> u64 {
        self.allowed().map(|i| i.frees).sum()
    }
}

impl Engine {
    /// Makes a plan and asks the policy about every item. The newest plan replaces the one before.
    pub fn create_plan(&self, selection: Selection, method: Method) -> Result<PlanView, EngineError> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let (scan, tool) = match &selection {
            Selection::Rules { quick, .. } => (&quick.scan, "cache"),
            Selection::Duplicates { scan, .. } => (*scan, "duplicates"),
            Selection::LargeFiles { scan, .. } => (*scan, "large files"),
        };
        if scan.cancelled {
            return Err(PlanError::Unfinished.into());
        }
        if method == Method::Delete && !matches!(selection, Selection::Rules { .. }) {
            return Err(PlanError::TrashOnly.into());
        }
        let (tools, mut items, asked) = match selection {
            Selection::Rules { quick, items } => from_rules(quick, items),
            Selection::Duplicates { scan, found, remove } => from_duplicates(scan, found, remove)?,
            Selection::LargeFiles { scan, items } => from_files(scan, items),
        };
        if items.is_empty() {
            return Err(PlanError::Empty.into());
        }
        if items.len() != asked {
            return Err(PlanError::UnknownItem.into());
        }
        items.sort_by(|a, b| (a.tool, a.path.parent(), &a.path).cmp(&(b.tool, b.path.parent(), &b.path)));
        for same in items.chunk_by_mut(|a, b| (a.tool, a.path.parent()) == (b.tool, b.path.parent())) {
            let parent = same[0].path.parent().unwrap_or(Path::new("")).to_path_buf();
            match self.policy.place(&parent, &tools[same[0].tool]) {
                Err(reason) => same.iter_mut().for_each(|i| i.refused = Some(reason.clone())),
                Ok(mut place) => {
                    for i in same {
                        i.refused = place.judge(i.path.file_name().unwrap_or_default(), &i.snapshot, method).err();
                    }
                }
            }
        }
        let id = NEXT.fetch_add(1, Relaxed);
        let view = PlanView { id, method, items: items.clone() };
        *self.plan() = Some(Plan { id, made: Instant::now(), method, tool, scanned: scan.tree.len() as u64, tools, items });
        Ok(view)
    }

    /// A new scan makes the old plan worthless.
    pub fn scan_started(&self) {
        *self.plan() = None;
    }

    /// Takes the plan out, so that it can run only once.
    pub(crate) fn take_plan(&self, id: u64) -> Result<Plan, PlanError> {
        let mut plan = self.plan();
        match &*plan {
            Some(p) if p.id == id => {}
            _ => return Err(PlanError::NotValid),
        }
        plan.take().filter(|p| p.made.elapsed() < self.expiry).ok_or(PlanError::NotValid)
    }
}

type Built = (Vec<Tool>, Vec<PlanItem>, usize);

fn item(scan: &Scan, id: Id, tool: usize) -> PlanItem {
    let t = &scan.tree;
    let frees = if t.is_another_name(id) { 0 } else { t.on_disk(id) };
    PlanItem { path: t.path(id), snapshot: t.snapshot(id), frees, rule: None, refused: None, tool, kept: None }
}

fn from_rules(quick: &QuickScan, selected: &HashSet<Id>) -> Built {
    let (mut tools, mut items) = (Vec::new(), Vec::new());
    for found in &quick.found {
        let scope = &found.spot.scope;
        for &id in found.items.iter().filter(|i| selected.contains(i)) {
            items.push(PlanItem { rule: Some(scope.rule.clone()), ..item(&quick.scan, id, tools.len()) });
        }
        tools.push(Tool::Rule(scope.clone()));
    }
    (tools, items, selected.len())
}

fn from_files(scan: &Scan, selected: &HashSet<Id>) -> Built {
    let items = selected.iter().filter(|&&i| scan.tree.ids().contains(&i)).map(|&i| item(scan, i, 0)).collect();
    (vec![Tool::Picked], items, selected.len())
}

fn from_duplicates(scan: &Scan, found: &Duplicates, remove: &HashSet<Id>) -> Result<Built, PlanError> {
    let mut items = Vec::new();
    for group in &found.groups {
        if !group.copies.iter().any(|c| remove.contains(&c.id)) {
            continue;
        }
        // The suggested copy is the first one.
        let kept = group.copies.iter().find(|c| !remove.contains(&c.id)).ok_or(PlanError::NoCopyStays)?;
        for c in group.copies.iter().filter(|c| remove.contains(&c.id)) {
            let mut i = item(scan, c.id, 0);
            i.kept = Some((kept.path.clone(), scan.tree.snapshot(kept.id)));
            if c.names > 1 {
                i.frees = 0;
            }
            items.push(i);
        }
    }
    Ok((vec![Tool::Picked], items, remove.len()))
}
