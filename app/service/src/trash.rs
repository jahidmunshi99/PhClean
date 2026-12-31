//! The Trash, places to leave alone, and what PhClean may see and keeps.

use crate::convert::grouped;
use crate::types::*;
use crate::{App, lock};
use phclean_clean::trash::Trashed;
use phclean_clean::{Confirmation, EngineError};
use phclean_core::tree::{display, display_path};
use phclean_platform::{Base, Folder, Problem};
use std::path::{Path, PathBuf};

const KINDS: [&str; 3] = ["path", "keep", "name"];

/// `.iso`, `iso` and `*.iso` all mean the pattern `*.iso`.
fn file_type(text: &str) -> Reply<PathBuf> {
    let text = text.trim().trim_start_matches('*').trim_start_matches('.').to_lowercase();
    let good =
        (1..=20).contains(&text.chars().count()) && text.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_alphanumeric() || "-_+~".contains(c)));
    if good { Ok(format!("*.{text}").into()) } else { Err(Failure::new("FILE_TYPE")) }
}

/// The only addresses in the program.
const PAGES: [(&str, &str); 3] = [
    ("releases", "https://github.com/jahidmunshi99/PhClean/releases"),
    ("source", "https://github.com/jahidmunshi99/PhClean"),
    ("problems", "https://github.com/jahidmunshi99/PhClean/issues"),
];

impl App {
    pub fn get_trash(&self) -> Reply<TrashList> {
        let engine = &self.shared.engine;
        let mine = engine.trashed_bundles()?;
        let mut all = engine.trash()?;
        all.sort_by_key(|t| std::cmp::Reverse((t.deleted_at, t.size)));
        // The size of a folder is not always known. For those that PhClean moved, the history knows it.
        let own_size = |t: &Trashed| t.size.or_else(|| mine.contains(&t.place).then(|| folder_size(&t.place)));
        let lines: Vec<TrashLine> = all
            .iter()
            .enumerate()
            .map(|(id, t)| {
                let cleaning = mine.contains(&t.place);
                let named = t.from.as_deref().unwrap_or(&t.place);
                TrashLine {
                    id: id as u32,
                    name: named.file_name().map(display).unwrap_or_default(),
                    // The staging folder means nothing to the user.
                    from: t.from.as_deref().filter(|_| !cleaning).and_then(Path::parent).map(display_path),
                    folder: t.is_folder,
                    bytes: own_size(t),
                    deleted_at: t.deleted_at,
                    cleaning,
                }
            })
            .collect();
        lock(&self.shared.session).trash = all;
        Ok(TrashList { bytes: lines.iter().filter_map(|l| l.bytes).sum(), lines })
    }

    fn trashed(&self, items: &[u32]) -> Reply<Vec<Trashed>> {
        let all = lock(&self.shared.session).trash.clone();
        if items.is_empty() {
            return Ok(all);
        }
        items.iter().map(|&i| all.get(i as usize).cloned().ok_or(Failure::new("UNKNOWN_ITEM"))).collect()
    }

    /// Puts items back to their old places. Never overwrites.
    pub fn restore_from_trash(&self, args: Items) -> Reply<Restored> {
        self.may_change()?;
        if args.items.is_empty() {
            return Err(Failure::new("NOTHING_CHOSEN"));
        }
        let mine = self.shared.engine.trashed_bundles()?;
        let (mut returned, mut stayed) = (0, Vec::new());
        for item in self.trashed(&args.items)? {
            if mine.contains(&item.place) {
                // The history knows the old place of each file in it.
                return Err(Failure::new("USE_HISTORY"));
            }
            match self.shared.engine.restore_from_trash(&item, None) {
                Ok(_) => returned += 1,
                Err(EngineError::Busy) => return Err(Failure::new("BUSY")),
                Err(e) => stayed.push(crate::convert::why_code(&Failure::from(e).code)),
            }
        }
        Ok(Restored { returned, stayed: grouped(stayed.into_iter()) })
    }

    /// Deletes for good, after the user agreed in a dialog of the system. An empty list means the whole Trash.
    pub fn delete_from_trash(&self, args: Items) -> Reply<Deleted> {
        self.may_change()?;
        let items = self.trashed(&args.items)?;
        if items.is_empty() {
            return Err(Failure::new("NOTHING_CHOSEN"));
        }
        let count = items.len();
        let question = if count == 1 { "Permanently delete 1 item?".into() } else { format!("Permanently delete {count} items?") };
        if !self.shared.desktop.confirm_deletion(&question, "They are deleted from the Trash. You cannot undo this, and PhClean cannot put them back.") {
            return Ok(Deleted { agreed: false, failed: 0 });
        }
        let failed = self.shared.engine.delete_from_trash(&items, Confirmation::from_system_dialog())? as u32;
        Ok(Deleted { agreed: true, failed })
    }

    fn all_exclusions(&self) -> Reply<Vec<(&'static str, PathBuf)>> {
        let db = self.shared.engine.db();
        let mut all = Vec::new();
        for kind in KINDS {
            all.extend(db.exclusions(kind).map_err(EngineError::from)?.into_iter().map(|p| (kind, p)));
        }
        Ok(all)
    }

    pub fn get_exclusions(&self) -> Reply<Vec<Exclusion>> {
        let all = self.all_exclusions()?.into_iter().enumerate();
        Ok(all
            .map(|(id, (kind, p))| Exclusion {
                id: id as u32,
                kind: kind.into(),
                value: display_path(&p),
                found: kind == "name" || p.symlink_metadata().is_ok(),
            })
            .collect())
    }

    pub fn add_exclusion(&self, args: AddExclusion) -> Reply<Vec<Exclusion>> {
        let kind = KINDS.into_iter().find(|k| *k == args.kind).ok_or(Failure::new("BAD_INPUT"))?;
        let start = &self.shared.engine.places().home;
        if kind == "name" {
            return self.exclude(kind, &file_type(args.file_type.as_deref().unwrap_or_default())?);
        }
        let path = match &args.item {
            Some(item) => Some(self.path_of(item)?),
            None if args.file => self.shared.desktop.choose_file(start),
            None => self.shared.desktop.choose_folder(start),
        };
        match path {
            Some(path) => self.exclude(kind, &self.allowed_choice(path)?),
            None => self.get_exclusions(),
        }
    }

    fn exclude(&self, kind: &str, value: &Path) -> Reply<Vec<Exclusion>> {
        self.shared.engine.db().add_exclusion(kind, value).map_err(EngineError::from)?;
        // A preview that is open could still hold files from this place.
        *lock(&self.shared.plan) = None;
        self.get_exclusions()
    }

    pub fn remove_exclusion(&self, args: RemoveExclusion) -> Reply<Vec<Exclusion>> {
        let all = self.all_exclusions()?;
        let (kind, path) = all.get(args.id as usize).ok_or(Failure::new("UNKNOWN_ITEM"))?;
        self.shared.engine.db().remove_exclusion(kind, path).map_err(EngineError::from)?;
        self.get_exclusions()
    }

    /// Tests by reading. There is no other honest way to know.
    pub fn get_access(&self) -> Reply<Vec<Access>> {
        let places = self.shared.engine.places();
        let one = |place: &str, path: &Path| {
            let state = match Folder::open(path).and_then(|f| f.entries(&mut |_| false)) {
                Ok(()) => "open",
                Err(Problem::NotFound) => "missing",
                Err(_) => "closed",
            };
            Access { place: place.into(), path: display_path(path), state: state.into() }
        };
        let mut all = vec![one("home", &places.home)];
        all.extend(places.personal.iter().map(|p| one("personal", p)));
        all.extend([Base::Cache, Base::Caches, Base::LocalAppData].iter().filter_map(|&b| places.base(b)).map(|p| one("caches", p)));
        all.extend(places.base(Base::Temp).map(|p| one("temporary", p)));
        all.extend(places.system.iter().map(|p| one("system", p)));
        Ok(all.into_iter().filter(|a| a.state != "missing").collect())
    }

    pub fn open_privacy_settings(&self) -> Reply<()> {
        if self.shared.desktop.open_privacy_settings() { Ok(()) } else { Err(Failure::new("NOT_SHOWN")) }
    }

    /// PhClean itself connects to nothing. The browser of the user opens the page.
    pub fn open_page(&self, args: OpenPage) -> Reply<()> {
        let address = PAGES.iter().find(|(name, _)| *name == args.page).ok_or(Failure::new("BAD_INPUT"))?.1;
        if self.shared.desktop.open_page(address) { Ok(()) } else { Err(Failure::new("NOT_SHOWN")) }
    }

    pub fn get_stored(&self) -> Reply<Stored> {
        let (engine, session) = (&self.shared.engine, lock(&self.shared.session));
        let trees = session.quick.iter().map(|q| q.quick.scan.tree.memory()).chain(session.deep.iter().map(|d| d.scan.tree.memory()));
        let scan = trees.sum::<usize>() as u64;
        drop(session);
        let runs = engine.db().runs().map_err(EngineError::from)?;
        let mut can_return = 0;
        for run in &runs {
            can_return += engine.can_return(&run.id)?.len() as u32;
        }
        let history = std::fs::metadata(engine.places().own.join("phclean.db")).map_or(0, |m| m.len());
        Ok(Stored { scan, history, cleanings: runs.len() as u32, can_return })
    }

    /// Moves files that an earlier cleaning had set aside, but without a record, to the Trash. Returns how many folders are left.
    pub fn trash_leftovers(&self) -> Reply<u32> {
        self.may_change()?;
        Ok(self.shared.engine.trash_leftovers()? as u32)
    }

    /// Forgets all results of this session.
    pub fn forget_scan(&self) -> Reply<()> {
        if self.shared.job.is_busy() {
            return Err(Failure::new("BUSY"));
        }
        let mut session = lock(&self.shared.session);
        (session.quick, session.deep) = (None, None);
        *lock(&self.shared.plan) = None;
        Ok(())
    }

    /// Deletes the records of all cleanings, except those whose files are still in a PhClean folder.
    pub fn clear_history(&self) -> Reply<Vec<Run>> {
        if self.shared.is_cleaning() {
            return Err(Failure::new("BUSY"));
        }
        self.shared.engine.forget_history()?;
        self.get_history()
    }

    /// The technical log as the user would save it.
    pub fn get_log(&self) -> Reply<Log> {
        Ok(Log { text: self.shared.engine.log_text()? })
    }

    pub fn clear_log(&self) -> Reply<Log> {
        self.shared.engine.db().clear_log(None).map_err(EngineError::from)?;
        self.get_log()
    }
}

/// Reads the sizes in one folder of PhClean in the Trash.
fn folder_size(path: &Path) -> u64 {
    let mut sum = 0;
    if let Ok(folder) = Folder::open(path) {
        let _ = folder.entries(&mut |e| {
            sum += e.meta.on_disk;
            true
        });
    }
    sum
}
