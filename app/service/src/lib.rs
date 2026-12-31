//! Everything the interface can ask for. The window (`app/src-tauri`) only passes these commands on.
//!
//! The interface sends numbers of items, never paths. Design: docs/architecture/DATA_MODEL.md
#![forbid(unsafe_code)]

mod clean;
mod computer;
mod convert;
pub mod desktop;
mod jobs;
mod log;
#[cfg(debug_assertions)]
mod practice;
mod running;
mod scans;
mod storage;
mod trash;
pub mod types;

pub use computer::Computer;
use desktop::Desktop;
use jobs::Slot;
use phclean_clean::{Engine, EngineError, PlanError, PlanView};
use phclean_core::rules::{Rule, built_in};
#[cfg(debug_assertions)]
pub use practice::Practice;
pub use running::Running;
use scans::Session;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::{Arc, Mutex, MutexGuard};
use types::{Failure, Reply};

pub(crate) struct Shared {
    engine: Engine,
    rules: Vec<Rule>,
    session: Mutex<Session>,
    job: Slot,
    plan: Mutex<Option<Arc<PlanView>>>,
    /// The scan and the items of the plan, if they come from a deep scan.
    planned: Mutex<Option<(u64, Vec<u32>)>>,
    desktop: Box<dyn Desktop>,
}

/// The app without its window. There is one for each running PhClean.
pub struct App {
    pub(crate) shared: Arc<Shared>,
    /// Holds the made-up files, if there are any. They are removed when the app ends.
    pub computer: Computer,
}

pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Commands that only the window can answer.
pub const WINDOW_COMMANDS: &[&str] = &["close_app"];

macro_rules! commands {
    ($($name:ident($($args:ty)?)),* $(,)?) => {
        /// The complete list. The window grants exactly these to the interface.
        pub const COMMANDS: &[&str] = &[$(stringify!($name)),*];

        impl App {
            /// Checks the input and runs one command.
            pub fn call(&self, name: &str, args: Value) -> Reply<Value> {
                // The name in the log comes from this list, never from the interface.
                let (known, answer) = match name {
                    $(stringify!($name) => (stringify!($name), (|| answer(self.$name($(read::<$args>(args)?)?)?))()),)*
                    _ => ("unknown command", Err(Failure::new("UNKNOWN_COMMAND"))),
                };
                if let Err(failure) = &answer {
                    self.shared.engine.note(&log::failed(known, failure));
                }
                answer
            }
        }
    };
}

commands! {
    get_overview(),
    get_places(),
    start_scan(types::StartScan),
    get_job(),
    pause_job(),
    resume_job(),
    cancel_job(),
    get_candidates(),
    get_files(types::GetFiles),
    create_plan(types::CreatePlan),
    get_plan(types::GetPlan),
    execute_plan(types::ExecutePlan),
    get_history(),
    get_run(types::GetRun),
    get_run_files(types::GetRunFiles),
    restore_items(types::RestoreItems),
    resolve_recovery(types::ResolveRecovery),
    get_settings(),
    set_setting(types::SetSetting),
    get_duplicates(types::GetDuplicates),
    get_copies(types::GetCopies),
    get_storage(types::GetScan),
    get_folder(types::GetFolder),
    get_largest(types::GetLargest),
    get_preview(types::ScanItem),
    show_in_folder(types::ScanItem),
    choose_folder(),
    get_trash(),
    restore_from_trash(types::Items),
    delete_from_trash(types::Items),
    get_exclusions(),
    add_exclusion(types::AddExclusion),
    remove_exclusion(types::RemoveExclusion),
    get_access(),
    open_privacy_settings(),
    open_page(types::OpenPage),
    get_stored(),
    forget_scan(),
    clear_history(),
    get_log(),
    clear_log(),
    trash_leftovers(),
    save_report(types::SaveReport),
}

fn read<T: DeserializeOwned>(args: Value) -> Reply<T> {
    serde_json::from_value(args).map_err(|e| Failure { code: "BAD_INPUT".into(), detail: e.to_string() })
}

fn answer(value: impl Serialize) -> Reply<Value> {
    serde_json::to_value(value).map_err(|e| Failure { code: "INTERNAL".into(), detail: e.to_string() })
}

impl App {
    pub fn open(computer: impl Into<Computer>, desktop: Box<dyn Desktop>) -> Reply<App> {
        let computer = computer.into();
        let engine = computer.engine()?;
        let rules = built_in().map_err(|e| Failure { code: "INTERNAL".into(), detail: e.to_string() })?;
        // A failure here only means that old records stay a little longer.
        let _ = engine.tidy_history();
        let _ = engine.tidy_log();
        engine.note(&log::started(&engine, computer.mode()));
        log::watch_faults();
        let shared = Shared { engine, rules, session: Mutex::default(), job: Slot::default(), plan: Mutex::default(), planned: Mutex::default(), desktop };
        Ok(App { shared: Arc::new(shared), computer })
    }

    /// For tests.
    #[cfg(debug_assertions)]
    pub fn practice(&self) -> &Practice {
        match &self.computer {
            Computer::Practice(p) => p,
            Computer::Look(_) => panic!("this app looks at real files"),
        }
    }

    /// The version that only looks says so before it tries. Without this, the fence would refuse each file.
    pub(crate) fn may_change(&self) -> Reply<()> {
        if self.computer.mode() == types::Mode::Look { Err(Failure::new("ONLY_LOOKS")) } else { Ok(()) }
    }
}

impl From<EngineError> for Failure {
    fn from(e: EngineError) -> Failure {
        let code = match &e {
            EngineError::AlreadyOpen => "ALREADY_OPEN",
            EngineError::Unfinished => "UNFINISHED",
            EngineError::Leftovers => "LEFTOVERS",
            EngineError::Busy => "BUSY",
            EngineError::NoRecord => "NO_RECORD",
            EngineError::Setting => "SETTING",
            EngineError::Journal(_) => "JOURNAL",
            EngineError::Problem(p) => p.code(),
            EngineError::Refused(r) => r.code(),
            EngineError::Plan(p) => match p {
                PlanError::Empty => "PLAN_EMPTY",
                PlanError::UnknownItem => "UNKNOWN_ITEM",
                PlanError::NoCopyStays => "NO_COPY_STAYS",
                PlanError::TrashOnly => "TRASH_ONLY",
                PlanError::Unfinished => "SCAN_UNFINISHED",
                PlanError::NotValid => "PLAN_NOT_VALID",
                PlanError::NotConfirmed => "NOT_CONFIRMED",
            },
        };
        Failure { code: code.into(), detail: e.to_string() }
    }
}
