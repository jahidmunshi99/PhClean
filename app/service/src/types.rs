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

/// Which files this version of PhClean works with.
enum Mode {
    /// Made-up files.
    Practice,
    /// Real files, but nothing can be moved or removed.
    Look,
    Real,
}

struct Overview {
    /// `windows`, `macos` or `linux`.
    pub system: String,
    pub mode: Mode,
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
    /// The last deep scan looked here. Without an earlier scan, this is the home folder.
    pub usual: bool,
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

struct Copies {
    /// Position in the list of groups.
    pub id: u32,
    pub name: String,
    pub kind: String,
    pub copies: u32,
    /// Of one copy.
    pub size: u64,
    /// What removing all copies but one frees at most.
    pub bytes: u64,
    /// Copies that can be removed while the suggested one stays.
    pub removable: Vec<u32>,
}

struct GetDuplicates {
    pub scan: u64,
    /// `size`, `name` or `copies`
    pub sort: String,
    /// One of the kinds of `get_storage`, or empty for all.
    #[serde(default)]
    pub kind: String,
    pub offset: u32,
    pub limit: u32,
}

struct Duplicates {
    pub finished_at: i64,
    pub total: u32,
    /// Of all groups of this kind.
    pub bytes: u64,
    pub groups: Vec<Copies>,
    pub cloud_only: u64,
    pub changed: u64,
}

struct GetCopies {
    pub scan: u64,
    pub group: u32,
}

struct Copy {
    pub file: FileLine,
    /// More than one name leads to this file. Removing one name frees nothing.
    pub names: u32,
}

struct CopyGroup {
    pub id: u32,
    pub size: u64,
    /// Why the first copy is suggested to stay: `marked`, `protected`, `not_in_downloads`, `older`, `shorter_path` or `alphabet`.
    pub why: String,
    pub copies: Vec<Copy>,
}

struct GetScan {
    pub scan: u64,
}

struct KindTotal {
    pub kind: String,
    pub bytes: u64,
    pub files: u64,
}

struct FolderLine {
    pub id: u32,
    pub path: String,
    pub bytes: u64,
}

struct Storage {
    pub finished_at: i64,
    pub places: Vec<String>,
    pub bytes: u64,
    pub files: u64,
    /// Folders that could not be read. If this is not 0, the real size is larger.
    pub unknown: u64,
    /// Folders in `unknown` that are only deeper than the scan was asked to go.
    pub too_deep: u64,
    pub kinds: Vec<KindTotal>,
    pub folders: Vec<FolderLine>,
    pub duplicates: bool,
}

struct GetFolder {
    pub scan: u64,
    /// Nothing means the place where the scan began.
    pub folder: Option<u32>,
}

struct Area {
    pub id: u32,
    pub name: String,
    pub folder: bool,
    pub bytes: u64,
    pub files: u64,
    pub modified: i64,
    /// Only a part could be read, so the real size is larger.
    pub partly: bool,
}

struct Step {
    pub id: u32,
    pub name: String,
}

struct FolderView {
    pub id: Option<u32>,
    /// From the start of the scan to this folder.
    pub steps: Vec<Step>,
    pub bytes: u64,
    pub files: u64,
    pub partly: bool,
    pub areas: Vec<Area>,
    pub other_bytes: u64,
    pub other_items: u64,
}

struct GetLargest {
    pub scan: u64,
    pub min_size: u64,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub search: String,
    /// `size`, `name` or `modified`
    pub sort: String,
    pub offset: u32,
    pub limit: u32,
}

/// One file or folder of the last deep scan.
struct ScanItem {
    pub scan: u64,
    pub item: u32,
}

struct FilePreview {
    /// `text`, `picture` or `facts`
    pub kind: String,
    pub text: String,
    /// There is more in the file.
    pub cut: bool,
    /// For a picture: its type, such as `image/png`, and its content as Base64.
    pub media: String,
    pub data: String,
}

struct TrashLine {
    pub id: u32,
    pub name: String,
    pub from: Option<String>,
    pub folder: bool,
    pub bytes: Option<u64>,
    pub deleted_at: Option<i64>,
    /// Holds the files of one cleaning by PhClean.
    pub cleaning: bool,
}

struct TrashList {
    pub bytes: u64,
    pub lines: Vec<TrashLine>,
}

struct Items {
    /// Empty means everything.
    pub items: Vec<u32>,
}

struct Deleted {
    /// The user agreed in the dialog of the system.
    pub agreed: bool,
    pub failed: u32,
}

struct Exclusion {
    pub id: u32,
    /// `path`: left alone completely. `name`: a type of file that is left alone. `keep`: its copies always stay.
    pub kind: String,
    pub value: String,
    /// It exists right now.
    pub found: bool,
}

struct AddExclusion {
    pub kind: String,
    /// Asks for a file instead of a folder.
    #[serde(default)]
    pub file: bool,
    /// An item of the last deep scan. Without it, the dialog of the system asks.
    pub item: Option<ScanItem>,
    /// For the kind `name`: the ending of the files, such as `iso`.
    #[serde(default)]
    pub file_type: Option<String>,
}

struct RemoveExclusion {
    pub id: u32,
}

struct Access {
    /// `home`, `personal`, `caches`, `temporary` or `system`
    pub place: String,
    pub path: String,
    /// `open`, `closed` or `missing`
    pub state: String,
}

struct Stored {
    /// Results in memory, until PhClean closes.
    pub scan: u64,
    pub history: u64,
    pub cleanings: u32,
    pub can_return: u32,
}

/// Codes and numbers for a report about a problem. Never contains a name or a path.
struct Log {
    pub text: String,
}

struct SaveReport {
    /// `history`, `storage`, `duplicates` or `log`
    pub what: String,
    /// `csv` or `json`. A log is always text.
    pub format: String,
    /// Replaces the home folder by `~`.
    pub hide: bool,
}

/// Names one of the fixed pages of PhClean on the internet. The interface cannot give an address.
struct OpenPage {
    pub page: String,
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
