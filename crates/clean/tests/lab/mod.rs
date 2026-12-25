//! A made-up computer with an engine, shared by the tests of this package.
#![allow(dead_code, clippy::disallowed_methods)]

use phclean_clean::trash::Bin;
#[cfg(debug_assertions)]
use phclean_clean::trash::MadeUpBin;
use phclean_clean::*;
use phclean_core::duplicates::{self, Duplicates, Options};
use phclean_core::rules::{QuickScan, Rule, quick_scan};
use phclean_core::scan::{Control, Exclusions, Scan, scan};
use phclean_core::tree::Id;
use phclean_safety::{Method, Policy};
use phclean_testkit::World;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub struct Lab {
    pub world: World,
    pub engine: Engine,
    pub refuses: Arc<AtomicBool>,
}

/// A rule for the folder `App/Cache` in the usual cache place.
pub fn rule(class: &str) -> Rule {
    let base = if cfg!(windows) {
        "LocalAppData"
    } else if cfg!(target_os = "macos") {
        "Caches"
    } else {
        "Cache"
    };
    let text = format!(
        "[rule]\nid = \"test.app\"\nname = \"App\"\ncategory = \"app-cache\"\nclass = \"{class}\"\nreason = \"made up\"\neffect = \"none\"\nsource = \"https://example.com\"\n\n\
         [[location]]\nbase = \"{base}\"\npath = \"App/Cache\"\nfiles = [\"**\"]\n"
    );
    Rule::parse("test", &text).unwrap()
}

impl Lab {
    #[cfg(debug_assertions)]
    pub fn new() -> Lab {
        Lab::on(World::new())
    }

    #[cfg(debug_assertions)]
    pub fn on(world: World) -> Lab {
        let bin = MadeUpBin::new(world.area.path("trash").unwrap());
        let refuses = bin.refuses.clone();
        Lab { refuses, ..Lab::with(world, Box::new(bin)) }
    }

    pub fn with(world: World, bin: Box<dyn Bin>) -> Lab {
        let engine = Lab::engine(&world, bin).unwrap();
        Lab { world, engine, refuses: Arc::default() }
    }

    pub fn engine(world: &World, bin: Box<dyn Bin>) -> Result<Engine, EngineError> {
        let policy = Policy::new(&world.places, false).with_running(&[]);
        Engine::open(world.places.clone(), policy, bin)
    }

    pub fn refuse(&self, yes: bool) {
        self.refuses.store(yes, Relaxed);
    }

    /// Creates `App/Cache/<name>` with its name as content.
    pub fn cached(&self, name: &str) -> PathBuf {
        self.world.old_file(self.world.cache().join("App/Cache").join(name), name.as_bytes(), 9)
    }

    pub fn quick(&self, class: &str) -> QuickScan {
        self.engine.scan_started();
        quick_scan(&[&rule(class)], &self.world.places, &Policy::new(&self.world.places, false).with_running(&[]), &Exclusions::default(), &Control::default())
    }

    pub fn plan(&self, class: &str, method: Method) -> Result<PlanView, EngineError> {
        let quick = self.quick(class);
        let items: HashSet<Id> = quick.found.iter().flat_map(|f| f.items.clone()).collect();
        self.engine.create_plan(Selection::Rules { quick: &quick, items: &items }, method)
    }

    pub fn clean(&self) -> RunResult {
        let plan = self.plan("REVIEW", Method::Trash).unwrap();
        self.engine.execute(plan.id, None, IfRefused::PutBack, &Control::default()).unwrap()
    }

    pub fn duplicates(&self, folder: &Path) -> (Scan, Duplicates) {
        let scan = scan(&[folder.to_path_buf()], &Exclusions::default(), &Control::default());
        let policy = Policy::new(&self.world.places, false).with_running(&[]);
        let options = Options { min_size: 1, readers: 2, always_keep: vec![], passing: vec![] };
        let found = duplicates::find(&scan.tree, &policy, &options, &Control::default());
        (scan, found)
    }
}

pub fn all(result: &RunResult) -> BTreeSet<u32> {
    result.items.iter().map(|i| i.position).collect()
}

/// Every regular file below a folder with its content. PhClean's own open files count as empty, because Windows locks them.
pub fn files(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let Ok(list) = std::fs::read_dir(folder) else { return found };
    for e in list {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() {
            found.extend(files(&e.path()));
        } else {
            let own = e.file_name().to_string_lossy().starts_with("phclean");
            found.insert(e.path(), if own { Vec::new() } else { std::fs::read(e.path()).unwrap() });
        }
    }
    found
}

pub fn states(result: &RunResult) -> Vec<ItemState> {
    result.items.iter().map(|i| i.state).collect()
}
