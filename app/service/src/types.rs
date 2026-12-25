//! What the interface sends and receives. `cargo test -p phclean-service` writes the same types for TypeScript.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

macro_rules! types {
    ($($(#[$meta:meta])* $kind:ident $name:ident $body:tt)*) => {
        $(#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
        #[serde(rename_all = "snake_case", deny_unknown_fields)]
        #[ts(export, export_to = "types.ts")]
        $(#[$meta])*
        pub $kind $name $body)*
    };
}

types! {
/// Why something did not work. The words come from the translations, by `code`.
struct Failure {
    pub code: String,
    /// For details and reports. Never contains a path.
    pub detail: String,
}

struct Drive {
    pub id: u32,
    pub name: String,
    pub file_system: String,
    pub total: u64,
    pub free: u64,
    /// The drive that holds the user's own folder.
    pub home: bool,
}

struct Overview {
    /// `windows`, `macos` or `linux`.
    pub system: String,
    /// All files are made up.
    pub practice: bool,
    pub administrator: bool,
    pub version: String,
    pub drives: Vec<Drive>,
    pub last: Option<Summary>,
    pub last_cleaning: Option<Run>,
    pub recovery: Option<Recovery>,
    /// The saved records were damaged and kept beside new ones.
    pub damaged: bool,
    /// Files that an earlier cleaning had set aside, but without a record.
    pub leftovers: u32,
    pub quick: Option<u64>,
    pub deep: Option<u64>,
}

struct Summary {
    pub finished_at: i64,
    pub kind: String,
    pub junk: u64,
    pub caches: u64,
    pub duplicates: u64,
    pub unknown_folders: u64,
}

struct Recovery {
    pub run: String,
    pub started_at: i64,
    pub at_place: u32,
    pub set_aside: u32,
    pub finished: u32,
    pub unknown: u32,
}

enum Kind { Quick, Deep, Clean, Restore }

enum JobState { Running, Paused, Stopping, Done, Stopped, Failed }

enum PartState { Waiting, Running, Done }

struct Part {
    pub name: String,
    pub state: PartState,
}

struct Job {
    pub id: u64,
    pub kind: Kind,
    pub state: JobState,
    /// `places`, `duplicates`, `files`
    pub stage: String,
    pub files: u64,
    pub folders: u64,
    pub bytes: u64,
    /// Files of the whole job, if that is known.
    pub total: Option<u64>,
    pub parts: Vec<Part>,
    pub seconds: u64,
    /// The scan or the cleaning that came out of it.
    pub scan: Option<u64>,
    pub run: Option<String>,
    pub failure: Option<Failure>,
}

enum Group { Temporary, Caches, Developer }

struct StartScan {
    pub kind: Kind,
    /// Quick scan: what to look for.
    #[serde(default)]
    pub groups: Vec<Group>,
    /// Deep scan: numbers of places from `get_places`.
    #[serde(default)]
    pub places: Vec<u32>,
    #[serde(default)]
    pub duplicates: bool,
}

struct ScanPlace {
    pub id: u32,
    pub path: String,
    /// `home`, `drive` or `chosen`
    pub kind: String,
}

/// A reason with the name of a program, where that helps.
struct Why {
    pub code: String,
    pub reason: String,
    pub name: Option<String>,
}

/// One line of the Clean up page: everything that one rule found.
struct Row {
    pub id: u32,
    pub rule: String,
    pub name: String,
    pub category: String,
    /// `safe`, `review`, `restricted` or `protected`
    pub class: String,
    pub reason: String,
    pub effect: String,
    pub files: u32,
    pub bytes: u64,
    /// Used so recently that they stay.
    pub recent: u64,
    pub unreadable: u64,
    pub locked: Option<Why>,
}

struct Candidates {
    pub scan: u64,
    pub finished_at: i64,
    pub rows: Vec<Row>,
    /// Places that could not be opened.
    pub missing: u32,
}

struct FileLine {
    /// Number in the scan, or the position in a plan or a cleaning.
    pub id: u32,
    pub name: String,
    pub folder: String,
    pub bytes: u64,
    /// Seconds since 1970.
    pub modified: i64,
    pub category: Option<String>,
    pub state: Option<String>,
    pub why: Option<Why>,
    pub can_return: bool,
}

struct Page {
    pub total: u32,
    pub lines: Vec<FileLine>,
}

struct GetFiles {
    pub scan: u64,
    pub row: u32,
    pub offset: u32,
    pub limit: u32,
}

enum Tool { Rules, Duplicates, LargeFiles }

enum Method { Trash, Delete }

struct CreatePlan {
    pub scan: u64,
    pub tool: Tool,
    /// Rows of the Clean up page.
    #[serde(default)]
    pub rows: Vec<u32>,
    /// Single files that the user left out of these rows.
    #[serde(default)]
    pub without: Vec<u32>,
    /// Single files for the other tools.
    #[serde(default)]
    pub items: Vec<u32>,
    pub method: Method,
}

struct PlanLine {
    pub name: String,
    pub class: String,
    pub files: u32,
    pub bytes: u64,
    /// Files of this line that stay.
    pub refused: u32,
}

struct Refusals {
    pub why: Why,
    pub files: u32,
}

struct Plan {
    pub id: u64,
    pub method: Method,
    pub files: u32,
    /// At most this much space gets free.
    pub bytes: u64,
    pub lines: Vec<PlanLine>,
    pub refused: Vec<Refusals>,
    /// Permanent deletion is possible for everything in this plan.
    pub can_delete: bool,
    pub minutes: u32,
}

struct GetPlan {
    pub plan: u64,
    #[serde(default)]
    pub search: String,
    pub offset: u32,
    pub limit: u32,
}

struct ExecutePlan {
    pub plan: u64,
    /// If the Trash refuses: set the files aside instead of putting them back.
    #[serde(default)]
    pub set_aside: bool,
}

struct Run {
    pub id: String,
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub tool: String,
    pub method: Method,
    /// `running`, `done`, `stopped`, `returned` or `recovered`
    pub state: String,
    pub cleaned: u64,
    pub skipped: u64,
    pub failed: u64,
    pub bytes: u64,
    /// Measured change of the free space.
    pub free_change: Option<i64>,
    /// Files that can still be put back. Only known for a single run.
    pub can_return: Option<u32>,
    /// Files in the PhClean folder on their drive, because the Trash did not take them. Only known for a single run.
    pub set_aside: Option<u32>,
    pub stayed: Vec<Refusals>,
}

struct GetRun {
    pub run: String,
}

struct GetRunFiles {
    pub run: String,
    #[serde(default)]
    pub search: String,
    /// Only files that did not leave their place.
    #[serde(default)]
    pub stayed: bool,
    pub offset: u32,
    pub limit: u32,
}

struct RestoreItems {
    pub run: String,
    /// Positions in the cleaning. Empty means everything that can be put back.
    #[serde(default)]
    pub positions: Vec<u32>,
}

struct Restored {
    pub returned: u32,
    pub stayed: Vec<Refusals>,
}

enum Decision { PutBack, Finish }

struct ResolveRecovery {
    pub decision: Decision,
}

struct SetSetting {
    pub key: String,
    pub value: String,
}

struct Settings {
    pub values: std::collections::BTreeMap<String, String>,
}
}

pub type Reply<T> = std::result::Result<T, Failure>;

impl Failure {
    pub fn new(code: &str) -> Failure {
        Failure { code: code.into(), detail: String::new() }
    }
}
