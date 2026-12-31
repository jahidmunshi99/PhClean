//! Plans, cleaning, history and settings.

use crate::convert::{class, grouped, line, page, run, why, why_code};
use crate::jobs::Outcome;
use crate::types::*;
use crate::{App, lock};
use phclean_clean::{self as engine, Confirmation, EngineError, IfRefused, Item, ItemState, Selection};
use phclean_core::tree::Id;
use phclean_safety::{Class, Method as How};
use std::collections::HashSet;
use std::sync::Arc;

/// Settings that the interface may read.
const SETTINGS: [&str; 11] = [
    "log_days",
    "scan_depth",
    "theme",
    "first_method",
    "welcome",
    "rows",
    "language",
    "history_days",
    "duplicate_min_size",
    "large_file_size",
    "rule.developer",
];

fn stayed(i: &Item) -> bool {
    matches!(i.state, ItemState::Skipped | ItemState::Failed | ItemState::Returned | ItemState::Unknown)
}

pub(crate) fn fits(line: &FileLine, search: &str) -> bool {
    search.is_empty() || format!("{}/{}", line.folder, line.name).to_lowercase().contains(search)
}

impl App {
    fn category_name(&self, rule: Option<&str>) -> Option<String> {
        self.shared.rules.iter().find(|r| Some(r.id.as_str()) == rule).map(|r| r.name.clone())
    }

    /// Checks every selected file again and shows what would happen. Changes nothing.
    pub fn create_plan(&self, args: CreatePlan) -> Reply<Plan> {
        let s = &self.shared;
        let excluded = s.exclusions()?;
        let method = if args.method == Method::Trash { How::Trash } else { How::Delete };
        let view = match args.tool {
            Tool::Rules => {
                let q = s.quick_of(args.scan)?;
                let without: HashSet<Id> = args.without.iter().copied().collect();
                let tree = &q.quick.scan.tree;
                let items: HashSet<Id> =
                    args.rows.iter().flat_map(|&r| q.open(r)).flat_map(|f| f.items.iter().copied()).filter(|i| !without.contains(i)).collect();
                let items = items.into_iter().filter(|&i| !excluded.covers(&tree.path(i))).collect();
                s.engine.create_plan(Selection::Rules { quick: &q.quick, items: &items }, method)?
            }
            Tool::Duplicates => {
                let d = s.deep_of(args.scan)?;
                let found = d.duplicates.as_ref().ok_or(Failure::new("OLD_SCAN"))?;
                let remove = args.items.iter().copied().collect();
                s.engine.create_plan(Selection::Duplicates { scan: &d.scan, found, remove: &remove }, method)?
            }
            Tool::LargeFiles => {
                let d = s.deep_of(args.scan)?;
                let items = args.items.iter().copied().collect();
                s.engine.create_plan(Selection::LargeFiles { scan: &d.scan, items: &items }, method)?
            }
        };
        let class_of = |rule: Option<&str>| s.rules.iter().find(|r| Some(r.id.as_str()) == rule).map_or(Class::Review, |r| r.class);
        let mut lines: Vec<(Option<&str>, PlanLine)> = Vec::new();
        for i in &view.items {
            let rule = i.rule.as_deref();
            let at = lines.iter().position(|(r, _)| *r == rule).unwrap_or_else(|| {
                let name = self.category_name(rule).unwrap_or_default();
                lines.push((rule, PlanLine { name, class: class(class_of(rule)).into(), files: 0, bytes: 0, refused: 0 }));
                lines.len() - 1
            });
            let line = &mut lines[at].1;
            if i.refused.is_some() {
                line.refused += 1;
            } else {
                line.files += 1;
                line.bytes += i.frees;
            }
        }
        let can_delete = args.tool == Tool::Rules && lines.iter().all(|(r, _)| class_of(*r) == Class::Safe);
        let mut lines: Vec<PlanLine> = lines.into_iter().map(|l| l.1).collect();
        lines.sort_by_key(|l| std::cmp::Reverse(l.bytes));
        let plan = Plan {
            id: view.id,
            method: args.method,
            files: view.allowed().count() as u32,
            bytes: view.up_to(),
            lines,
            refused: grouped(view.items.iter().filter_map(|i| i.refused.as_ref()).map(why)),
            can_delete,
            minutes: 15,
        };
        *lock(&s.planned) = (args.tool != Tool::Rules).then_some((args.scan, args.items));
        *lock(&s.plan) = Some(Arc::new(view));
        Ok(plan)
    }

    pub fn get_plan(&self, args: GetPlan) -> Reply<Page> {
        let view = lock(&self.shared.plan).clone().filter(|p| p.id == args.plan).ok_or(Failure::new("PLAN_NOT_VALID"))?;
        let search = args.search.to_lowercase();
        let all: Vec<FileLine> = view
            .items
            .iter()
            .enumerate()
            .map(|(n, i)| FileLine {
                category: self.category_name(i.rule.as_deref()),
                why: i.refused.as_ref().map(why),
                ..line(n as u32, &i.path, i.frees, i.snapshot.modified)
            })
            .filter(|l| fits(l, &search))
            .collect();
        Ok(Page { total: all.len() as u32, lines: page(all.into_iter(), args.offset, args.limit) })
    }

    /// Runs the plan that the user has seen and confirmed. Each plan runs only once.
    pub fn execute_plan(&self, args: ExecutePlan) -> Reply<Job> {
        self.may_change()?;
        let view = lock(&self.shared.plan).clone().filter(|p| p.id == args.plan).ok_or(Failure::new("PLAN_NOT_VALID"))?;
        let mut confirmed = None;
        if view.method == How::Delete {
            let files = view.allowed().count();
            let question = if files == 1 { "Permanently delete 1 file?".into() } else { format!("Permanently delete {files} files?") };
            if !self
                .shared
                .desktop
                .confirm_deletion(&question, "They are caches that their apps make again. You cannot undo this, and PhClean cannot put them back.")
            {
                return Err(Failure::new("NOT_CONFIRMED"));
            }
            confirmed = Some(Confirmation::from_system_dialog());
        }
        let if_refused = if args.set_aside { IfRefused::Quarantine } else { IfRefused::PutBack };
        let total = view.allowed().count() as u64;
        let planned = lock(&self.shared.planned).clone();
        let rules = planned.is_none();
        let job = self.shared.start(Kind::Clean, Some(total), move |s, job| {
            job.stage("files");
            let result = s.engine.execute(args.plan, confirmed, if_refused, &job.control)?;
            // The lists of the deep scan stay useful without the files that left.
            if let Some((scan, items)) = planned
                && let Ok(deep) = s.deep_of(scan)
            {
                let left = items.into_iter().filter(|&i| deep.scan.tree.path(i).symlink_metadata().is_err());
                lock(&deep.gone).extend(left);
            }
            Ok(Outcome::Run(result.record.id))
        })?;
        *lock(&self.shared.plan) = None;
        // The files of these results are no longer where the scan saw them.
        if rules {
            lock(&self.shared.session).quick = None;
        }
        Ok(job)
    }

    pub fn get_history(&self) -> Reply<Vec<Run>> {
        let runs = self.shared.engine.db().runs().map_err(EngineError::from)?;
        Ok(runs.into_iter().map(run).collect())
    }

    fn items(&self, id: &str) -> Reply<(engine::Record, Vec<Item>)> {
        let db = self.shared.engine.db();
        let record = db.runs().map_err(EngineError::from)?.into_iter().find(|r| r.id == id).ok_or(Failure::new("NO_RECORD"))?;
        let items = db.items(id).map_err(EngineError::from)?;
        Ok((record, items))
    }

    pub fn get_run(&self, args: GetRun) -> Reply<Run> {
        let (record, items) = self.items(&args.run)?;
        let left = items.iter().filter(|i| stayed(i)).map(|i| why_code(i.error.as_deref().unwrap_or("STOPPED")));
        let can_return = self.shared.engine.can_return(&args.run)?.len() as u32;
        let set_aside = items.iter().filter(|i| i.state == ItemState::Quarantined).count() as u32;
        Ok(Run { stayed: grouped(left), can_return: Some(can_return), set_aside: Some(set_aside), ..run(record) })
    }

    pub fn get_run_files(&self, args: GetRunFiles) -> Reply<Page> {
        let (_, items) = self.items(&args.run)?;
        let there = self.shared.engine.can_return(&args.run)?;
        let search = args.search.to_lowercase();
        let all: Vec<FileLine> = items
            .iter()
            .filter(|i| !args.stayed || stayed(i))
            .map(|i| FileLine {
                category: self.category_name(i.rule.as_deref()),
                state: Some(i.state.name().into()),
                why: i.error.as_deref().map(why_code),
                can_return: there.contains(&i.position),
                ..line(i.position, &i.original, i.on_disk, i.snapshot.modified)
            })
            .filter(|l| fits(l, &search))
            .collect();
        Ok(Page { total: all.len() as u32, lines: page(all.into_iter(), args.offset, args.limit) })
    }

    /// Puts files back to their old places. Never overwrites.
    pub fn restore_items(&self, args: RestoreItems) -> Reply<Restored> {
        self.may_change()?;
        if self.shared.is_cleaning() {
            return Err(Failure::new("BUSY"));
        }
        let all = args.positions.is_empty();
        let mut wanted = self.shared.engine.can_return(&args.run)?;
        wanted.retain(|p| all || args.positions.contains(p));
        if wanted.is_empty() {
            return Err(Failure::new("NOTHING_CHOSEN"));
        }
        let results = self.shared.engine.restore(&args.run, &wanted, None)?;
        let returned = results.iter().filter(|r| r.result.is_ok()).count() as u32;
        Ok(Restored { returned, stayed: grouped(results.iter().filter_map(|r| r.result.as_ref().err()).map(why)) })
    }

    /// Decides what happens to a cleaning that was interrupted.
    pub fn resolve_recovery(&self, args: ResolveRecovery) -> Reply<Run> {
        self.may_change()?;
        let decision = match args.decision {
            Decision::PutBack => engine::Decision::PutBack,
            Decision::Finish => engine::Decision::Finish,
        };
        let result = self.shared.engine.resolve(decision)?;
        self.get_run(GetRun { run: result.record.id })
    }

    pub fn get_settings(&self) -> Reply<Settings> {
        let db = self.shared.engine.db();
        let mut values = std::collections::BTreeMap::new();
        for key in SETTINGS {
            if let Some(value) = db.setting(key).map_err(EngineError::from)? {
                values.insert(key.to_owned(), value);
            }
        }
        Ok(Settings { values })
    }

    pub fn set_setting(&self, args: SetSetting) -> Reply<Settings> {
        self.shared.engine.set_setting(&args.key, &args.value)?;
        self.get_settings()
    }
}
