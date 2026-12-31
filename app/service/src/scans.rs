//! Overview, scans and what they found.

use crate::convert::{class, line, page, run, why};
use crate::jobs::{Outcome, Piece, Running};
use crate::types::*;
use crate::{App, Shared, lock};
use phclean_clean::ScanSummary;
use phclean_core::duplicates::{self, Duplicates, Options, USUAL_MINIMUM};
use phclean_core::rules::{Category, QuickScan, Rule, quick_scan};
use phclean_core::scan::{Exclusions, Scan, scan};
use phclean_core::tree::{Id, display_path};
use phclean_platform::{Problem, volume_of, volumes};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// The results of this session. They are only in memory.
#[derive(Default)]
pub struct Session {
    pub quick: Option<Arc<Quick>>,
    pub deep: Option<Arc<Deep>>,
    /// Where a deep scan can look, with the kind of place: `home`, `drive`, or `chosen` in the dialog of the system.
    pub places: Vec<(PathBuf, &'static str)>,
    /// Where the last deep scan looked.
    pub usual: Vec<PathBuf>,
    /// The Trash as the interface saw it last.
    pub trash: Vec<phclean_clean::trash::Trashed>,
}

impl Session {
    pub fn add(&mut self, path: PathBuf, kind: &'static str) {
        if !self.places.iter().any(|(p, _)| *p == path) {
            self.places.push((path, kind));
        }
    }
}

pub struct Quick {
    pub finished_at: i64,
    /// The rules that were asked. `Found::rule` counts in this list.
    pub rules: Vec<Rule>,
    pub quick: QuickScan,
}

pub struct Deep {
    pub finished_at: i64,
    pub scan: Scan,
    pub duplicates: Option<Duplicates>,
    /// Items that a cleaning took away after the scan.
    pub gone: Mutex<HashSet<Id>>,
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

pub fn category(c: Category) -> String {
    serde_json::to_value(c).ok().and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default()
}

fn group(c: Category) -> Group {
    match c {
        Category::Temporary | Category::Thumbnails | Category::CrashReports | Category::Logs => Group::Temporary,
        Category::BrowserCache | Category::AppCache => Group::Caches,
        Category::DeveloperCache => Group::Developer,
    }
}

impl Quick {
    /// The places of one row that can be cleaned right now.
    pub fn open(&self, row: u32) -> impl Iterator<Item = &phclean_core::rules::Found> {
        self.quick.found.iter().filter(move |f| f.rule == row as usize && f.refused.is_none())
    }

    fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        for (id, rule) in self.rules.iter().enumerate() {
            let found: Vec<_> = self.quick.found.iter().filter(|f| f.rule == id).collect();
            if found.is_empty() {
                continue;
            }
            let locked = found.iter().find_map(|f| f.refused.as_ref());
            // A row is locked only if nothing in it can be cleaned.
            let all_locked = found.iter().all(|f| f.refused.is_some());
            let counted: Vec<_> = found.iter().filter(|f| all_locked || f.refused.is_none()).collect();
            rows.push(Row {
                id: id as u32,
                rule: rule.id.clone(),
                name: rule.name.clone(),
                category: category(rule.category),
                class: class(rule.class).into(),
                reason: rule.reason.clone(),
                effect: rule.effect.clone(),
                files: counted.iter().map(|f| f.items.len() as u32).sum(),
                bytes: counted.iter().map(|f| f.on_disk).sum(),
                recent: found.iter().map(|f| f.recent).sum(),
                unreadable: found.iter().map(|f| f.unreadable).sum(),
                locked: locked.filter(|_| all_locked).map(why),
            });
        }
        rows.sort_by_key(|r| std::cmp::Reverse(r.bytes));
        rows
    }
}

impl Shared {
    pub(crate) fn exclusions(&self) -> Reply<Exclusions> {
        let db = self.engine.db();
        let paths = db.exclusions("path").map_err(phclean_clean::EngineError::from)?;
        let names = db.exclusions("name").map_err(phclean_clean::EngineError::from)?;
        Ok(Exclusions::new(paths, names.into_iter().map(|n| n.to_string_lossy().into_owned())))
    }

    fn quick(&self, job: &Running, rules: Vec<Rule>) -> Reply<Outcome> {
        let places = self.engine.places();
        let pieces = rules.iter().map(|r| Piece { name: r.name.clone(), folders: r.places(places).into_iter().map(|s| s.scope.folder).collect() });
        job.pieces(pieces.filter(|p| !p.folders.is_empty()).collect());
        let asked: Vec<&Rule> = rules.iter().collect();
        let quick = quick_scan(&asked, places, self.engine.policy(), &self.exclusions()?, &job.control);
        if quick.scan.cancelled {
            return Ok(Outcome::Scan(None));
        }
        let id = quick.scan.id;
        let quick = Quick { finished_at: now(), rules, quick };
        self.save(ScanSummary { kind: "quick".into(), ..self.sums(&quick) })?;
        lock(&self.session).quick = Some(Arc::new(quick));
        Ok(Outcome::Scan(Some(id)))
    }

    fn sums(&self, quick: &Quick) -> ScanSummary {
        let mut s = ScanSummary { finished_at: quick.finished_at, unknown_folders: quick.quick.scan.missing.len() as u64, ..ScanSummary::default() };
        for f in &quick.quick.found {
            s.unknown_folders += f.unreadable;
            match group(quick.rules[f.rule].category) {
                Group::Temporary => s.junk_bytes += f.on_disk,
                _ => s.cache_bytes += f.on_disk,
            }
        }
        s
    }

    fn save(&self, s: ScanSummary) -> Reply<()> {
        Ok(self.engine.db().save_summary(&s).map_err(phclean_clean::EngineError::from)?)
    }

    fn deep(&self, job: &Running, places: Vec<PathBuf>, search: bool) -> Reply<Outcome> {
        job.pieces(places.iter().map(|p| Piece { name: display_path(p), folders: vec![p.clone()] }).collect());
        let levels = self.engine.db().setting("scan_depth").ok().flatten().and_then(|v| v.parse().ok());
        let scan = scan(&places, &self.exclusions()?.up_to(levels), &job.control);
        if scan.cancelled {
            return Ok(Outcome::Scan(None));
        }
        let mut found = None;
        if search {
            job.stage("duplicates");
            let setting = |key| self.engine.db().setting(key).ok().flatten();
            let min_size = setting("duplicate_min_size").and_then(|v| v.parse().ok()).unwrap_or(USUAL_MINIMUM);
            let readers = places.iter().filter_map(|p| volume_of(p)).map(|v| v.workers()).min().unwrap_or(1);
            let keep = self.engine.db().exclusions("keep").map_err(phclean_clean::EngineError::from)?;
            let options = Options { min_size, readers, always_keep: keep, passing: self.engine.places().downloads.clone() };
            let all = duplicates::find(&scan.tree, self.engine.policy(), &options, &job.control);
            if all.cancelled {
                return Ok(Outcome::Scan(None));
            }
            found = Some(all);
        }
        let id = scan.id;
        // Folders that the user did not want to see are not a gap.
        let unknown = scan.tree.unreadable().values().filter(|p| **p != Problem::TooDeep).count();
        let old = self.engine.db().last_summary().ok().flatten().unwrap_or_default();
        let duplicate_bytes = found.as_ref().map_or(old.duplicate_bytes, |d| d.groups.iter().map(|g| g.up_to()).sum());
        self.save(ScanSummary { kind: "deep".into(), finished_at: now(), duplicate_bytes, unknown_folders: unknown as u64, ..old })?;
        lock(&self.session).deep = Some(Arc::new(Deep { finished_at: now(), scan, duplicates: found, gone: Mutex::default() }));
        Ok(Outcome::Scan(Some(id)))
    }

    pub(crate) fn quick_of(&self, scan: u64) -> Reply<Arc<Quick>> {
        lock(&self.session).quick.clone().filter(|q| q.quick.scan.id == scan).ok_or(Failure::new("OLD_SCAN"))
    }

    pub(crate) fn deep_of(&self, scan: u64) -> Reply<Arc<Deep>> {
        lock(&self.session).deep.clone().filter(|d| d.scan.id == scan).ok_or(Failure::new("OLD_SCAN"))
    }
}

impl App {
    pub fn get_overview(&self) -> Reply<Overview> {
        let engine = &self.shared.engine;
        let home = volume_of(&engine.places().home).map(|v| v.place);
        let mut drives: Vec<Drive> = volumes()
            .into_iter()
            .filter(|v| v.is_for_people() || Some(&v.place) == home.as_ref())
            .enumerate()
            .map(|(id, v)| Drive {
                id: id as u32,
                name: display_path(&v.place),
                file_system: v.file_system.clone(),
                total: v.total,
                free: v.available,
                home: Some(&v.place) == home.as_ref(),
            })
            .collect();
        let mode = self.computer.mode();
        // The practice files are on one drive. The others would only confuse.
        drives.retain(|d| d.home || mode != Mode::Practice);
        let recovery = engine.unfinished()?.map(|u| Recovery {
            run: u.record.id,
            started_at: u.record.started_at,
            at_place: u.at_place as u32,
            set_aside: u.staged as u32,
            finished: u.finished as u32,
            unknown: u.unknown as u32,
        });
        let (last, last_cleaning, damaged) = {
            let db = engine.db();
            let last = db.last_summary().map_err(phclean_clean::EngineError::from)?;
            let runs = db.runs().map_err(phclean_clean::EngineError::from)?;
            (last, runs.into_iter().find(|r| r.finished_at.is_some()), db.damaged.is_some())
        };
        let leftovers = engine.unrecorded()?.len() as u32;
        let session = lock(&self.shared.session);
        Ok(Overview {
            system: std::env::consts::OS.into(),
            mode,
            // The policy decides, so the interface can never say something else than the engine does.
            administrator: self.shared.engine.policy().is_administrator(),
            version: env!("CARGO_PKG_VERSION").into(),
            drives,
            last: last.map(|s| Summary {
                finished_at: s.finished_at,
                kind: s.kind,
                junk: s.junk_bytes,
                caches: s.cache_bytes,
                duplicates: s.duplicate_bytes,
                unknown_folders: s.unknown_folders,
            }),
            last_cleaning: last_cleaning.map(run),
            recovery,
            damaged,
            leftovers,
            quick: session.quick.as_ref().map(|q| q.quick.scan.id),
            deep: session.deep.as_ref().map(|d| d.scan.id),
        })
    }

    /// Numbers stay the same as long as the program runs, also if a drive is unplugged.
    fn know_places(&self, session: &mut Session) {
        if session.places.is_empty() {
            session.places.push((self.shared.engine.places().home.clone(), "home"));
            session.usual = self.shared.engine.db().places().unwrap_or_default();
            // A drive that is not connected now stays remembered, but cannot be chosen.
            session.usual.retain(|p| p.is_dir());
        }
        if self.computer.mode() != Mode::Practice {
            for drive in volumes().into_iter().filter(|v| v.is_for_people()) {
                session.add(drive.place, "drive");
            }
        }
        for place in session.usual.clone() {
            session.add(place, "chosen");
        }
    }

    pub fn get_places(&self) -> Reply<Vec<ScanPlace>> {
        let mut session = lock(&self.shared.session);
        self.know_places(&mut session);
        let usual = |p: &PathBuf, kind: &str| if session.usual.is_empty() { kind == "home" } else { session.usual.contains(p) };
        let place = |(id, (p, kind)): (usize, &(PathBuf, &'static str))| ScanPlace {
            id: id as u32,
            path: display_path(p),
            kind: (*kind).into(),
            usual: usual(p, kind),
        };
        Ok(session.places.iter().enumerate().map(place).collect())
    }

    pub fn start_scan(&self, args: StartScan) -> Reply<Job> {
        let shared = &self.shared;
        let forget = |s: &Shared| {
            s.engine.scan_started();
            *lock(&s.plan) = None;
        };
        match args.kind {
            Kind::Quick => {
                let rules: Vec<Rule> = shared.rules.iter().filter(|r| args.groups.contains(&group(r.category))).cloned().collect();
                if rules.is_empty() {
                    return Err(Failure::new("NOTHING_CHOSEN"));
                }
                shared.start(Kind::Quick, None, move |s, job| {
                    forget(s);
                    s.quick(job, rules)
                })
            }
            Kind::Deep => {
                let mut session = lock(&shared.session);
                self.know_places(&mut session);
                let places: Option<Vec<PathBuf>> = args.places.iter().map(|&i| session.places.get(i as usize).map(|p| p.0.clone())).collect();
                drop(session);
                let places = places.ok_or(Failure::new("UNKNOWN_ITEM"))?;
                if places.is_empty() {
                    return Err(Failure::new("NOTHING_CHOSEN"));
                }
                let looked = places.clone();
                let job = shared.start(Kind::Deep, None, move |s, job| {
                    forget(s);
                    s.deep(job, places, args.duplicates)
                })?;
                // The next scan starts with the same choice. Not knowing it is no reason to stop.
                let _ = shared.engine.db().set_places(&looked);
                lock(&shared.session).usual = looked;
                Ok(job)
            }
            _ => Err(Failure::new("BAD_INPUT")),
        }
    }

    /// What the last quick scan of this session found.
    pub fn get_candidates(&self) -> Reply<Option<Candidates>> {
        let Some(q) = lock(&self.shared.session).quick.clone() else { return Ok(None) };
        Ok(Some(Candidates { scan: q.quick.scan.id, finished_at: q.finished_at, rows: q.rows(), missing: q.quick.scan.missing.len() as u32 }))
    }

    pub fn get_files(&self, args: GetFiles) -> Reply<Page> {
        let q = self.shared.quick_of(args.scan)?;
        let tree = &q.quick.scan.tree;
        let mut ids: Vec<Id> = q.open(args.row).flat_map(|f| f.items.iter().copied()).collect();
        ids.sort_by_key(|&i| (std::cmp::Reverse(tree.on_disk(i)), i));
        let lines = page(ids.iter().map(|&i| line(i, &tree.path(i), tree.on_disk(i), tree.modified(i))), args.offset, args.limit);
        Ok(Page { total: ids.len() as u32, lines })
    }
}
