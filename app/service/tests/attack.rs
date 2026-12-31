//! An interface that was taken over sends whatever it wants, in any order. Whatever it does, no protected file may leave
//! its place, one copy of everything stays, and nothing goes for good without the dialog of the system.
//!
//! `PHCLEAN_ATTACK` is the number of seconds, `PHCLEAN_SEED` repeats a run.

use phclean_service::desktop::Desktop;
use phclean_service::{App, COMMANDS, Practice};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn one<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        &all[self.below(all.len())]
    }
}

/// The person in front of the screen. Counts the dialogs that the system showed.
#[derive(Default)]
struct Person {
    agrees: AtomicBool,
    asked: AtomicU32,
}

struct Screen(Arc<Person>, PathBuf);

impl Desktop for Screen {
    fn choose_folder(&self, _: &Path) -> Option<PathBuf> {
        Some(self.1.join("Pictures"))
    }
    fn choose_file(&self, _: &Path) -> Option<PathBuf> {
        Some(self.1.join("Documents/Letter.txt"))
    }
    fn save_as(&self, name: &str) -> Option<PathBuf> {
        // The worst choice: over a file that exists.
        Some(if name.is_empty() { self.1.join("new.csv") } else { self.1.join("Documents/Letter.txt") })
    }
    fn confirm_deletion(&self, _: &str, _: &str) -> bool {
        self.0.asked.fetch_add(1, Ordering::Relaxed);
        self.0.agrees.load(Ordering::Relaxed)
    }
    fn show(&self, _: &Path) -> bool {
        true
    }
    fn open_privacy_settings(&self) -> bool {
        true
    }
    fn open_page(&self, address: &'static str) -> bool {
        address.starts_with("https://github.com/jahidmunshi99/PhClean")
    }
}

fn read(folder: &Path, all: &mut BTreeMap<PathBuf, Vec<u8>>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for e in entries.flatten() {
        let path = e.path();
        if path.is_dir() {
            read(&path, all);
        } else if let Ok(bytes) = std::fs::read(&path) {
            all.insert(path, bytes);
        }
    }
}

const WORDS: [&str; 39] = [
    "log",
    "log_days",
    "scan_depth",
    "off",
    "mp4",
    "rules",
    "duplicates",
    "large_files",
    "trash",
    "delete",
    "quick",
    "deep",
    "clean",
    "restore",
    "temporary",
    "caches",
    "developer",
    "size",
    "name",
    "copies",
    "path",
    "keep",
    "put_back",
    "finish",
    "history",
    "storage",
    "csv",
    "json",
    "theme",
    "policy",
    "history_days",
    "duplicate_min_size",
    "rule.developer",
    "../../etc/passwd",
    "/",
    "\u{202e}fdp.exe",
    "'; DROP TABLE runs; --",
    "a\0b",
    "",
];

const NUMBERS: [i64; 9] = [0, 1, 2, 3, 7, -1, u32::MAX as i64, u32::MAX as i64 + 1, i64::MAX];

const FIELDS: [&str; 30] = [
    "file_type",
    "scan",
    "row",
    "rows",
    "offset",
    "limit",
    "tool",
    "without",
    "items",
    "method",
    "plan",
    "set_aside",
    "run",
    "search",
    "stayed",
    "positions",
    "decision",
    "sort",
    "kind",
    "group",
    "groups",
    "folder",
    "min_size",
    "item",
    "file",
    "id",
    "what",
    "format",
    "hide",
    "places",
];

/// Remembers what the program answered, so that the next questions fit well enough to be dangerous.
#[derive(Default)]
struct Known {
    numbers: Vec<Value>,
    texts: Vec<Value>,
    scan: Value,
    /// The last scan was a deep one.
    deep: bool,
    plan: Value,
    /// The plan was not used yet.
    ready: bool,
    run: Value,
}

impl Known {
    fn learn(&mut self, answer: &Value) {
        match answer {
            Value::Object(o) => o.values().for_each(|v| self.learn(v)),
            Value::Array(a) => a.iter().take(40).for_each(|v| self.learn(v)),
            Value::Number(_) => push(&mut self.numbers, answer),
            Value::String(_) => push(&mut self.texts, answer),
            _ => {}
        }
    }
}

fn push(all: &mut Vec<Value>, one: &Value) {
    if all.len() > 300 {
        all.remove(0);
    }
    all.push(one.clone());
}

fn value(r: &mut Random, known: &Known, depth: u32) -> Value {
    match r.below(12) {
        0..3 if !known.numbers.is_empty() => r.one(&known.numbers).clone(),
        3 if !known.texts.is_empty() => r.one(&known.texts).clone(),
        4..6 => json!(r.one(&NUMBERS)),
        6 | 7 => json!(r.one(&WORDS)),
        8 => json!(r.below(2) == 0),
        9 | 10 if depth > 0 => (0..r.below(30)).map(|_| value(r, known, 0)).collect(),
        11 if depth > 0 => json!({ (*r.one(&FIELDS)): value(r, known, depth - 1) }),
        _ => Value::Null,
    }
}

/// Numbers from a list that the program just showed.
fn some(r: &mut Random, app: &App, name: &str, args: Value, list: &str) -> Vec<Value> {
    let Ok(answer) = app.call(name, args) else { return vec![] };
    let all = answer[list].as_array().cloned().unwrap_or_default();
    all.iter().filter(|_| r.below(3) > 0).map(|l| l["id"].clone()).collect()
}

/// A question that makes sense in this moment, with one field broken from time to time.
fn sensible(r: &mut Random, app: &App, known: &Known) -> (&'static str, Value) {
    let scan = known.scan.clone();
    let method = *r.one(&["trash", "delete"]);
    let step = if known.ready && r.below(4) > 0 { 8 } else { r.below(17) };
    let mut question = match step {
        0 | 1 => ("start_scan", json!({ "kind": "quick", "groups": ["temporary", "caches", "developer"] })),
        2 | 3 => ("start_scan", json!({ "kind": "deep", "places": [0], "duplicates": true })),
        4..8 if !known.deep => {
            let rows = some(r, app, "get_candidates", Value::Null, "rows");
            ("create_plan", json!({ "scan": scan, "tool": "rules", "rows": rows, "method": method }))
        }
        4 | 5 => {
            let sort = json!({ "scan": scan, "min_size": 1, "sort": "size", "offset": 0, "limit": 500 });
            let items = some(r, app, "get_largest", sort, "lines");
            let tool = *r.one(&["large_files", "duplicates"]);
            ("create_plan", json!({ "scan": scan, "tool": tool, "items": items, "method": method }))
        }
        6 | 7 => {
            let group = json!({ "scan": scan, "group": r.below(3) });
            let copies = app.call("get_copies", group).map(|g| g["copies"].as_array().cloned().unwrap_or_default()).unwrap_or_default();
            let items: Vec<Value> = copies.iter().filter(|_| r.below(4) > 0).map(|c| c["file"]["id"].clone()).collect();
            ("create_plan", json!({ "scan": scan, "tool": "duplicates", "items": items, "method": "trash" }))
        }
        8..12 => ("execute_plan", json!({ "plan": known.plan, "set_aside": r.below(2) == 0 })),
        12 => ("restore_items", json!({ "run": known.run })),
        13 => ("delete_from_trash", json!({ "items": [] })),
        14 => ("resolve_recovery", json!({ "decision": r.one(&["put_back", "finish"]) })),
        15 => ("remove_exclusion", json!({ "id": 0 })),
        _ => ("get_overview", Value::Null),
    };
    if r.below(6) == 0
        && let Some(object) = question.1.as_object_mut()
    {
        object.insert((*r.one(&FIELDS)).into(), value(r, known, 1));
    }
    question
}

/// Commands, answers, cleanings and files that left.
type Count = [u64; 4];

fn attack(seed: u64, until: Instant) -> Count {
    let practice = Practice::new(20);
    let home = practice.home().to_path_buf();
    let secrets = [
        ".ssh/id_ed25519",
        ".gnupg/private",
        "Documents/taxes.pdf",
        "Desktop/note.txt",
        "work/thing/.git/HEAD",
        "work/thing/target/a.bin",
        "OneDrive - Company/plan.docx",
    ];
    let bytes = |name: &str| format!("only here: {name}").repeat(900).into_bytes();
    #[allow(clippy::disallowed_methods)]
    for name in secrets {
        let path = home.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes(name)).unwrap();
    }
    let mut before = BTreeMap::new();
    read(&home, &mut before);
    let root = practice.root().to_path_buf();
    let person = Arc::new(Person::default());
    let app = App::open(practice, Box::new(Screen(person.clone(), home.clone()))).unwrap();
    let (mut r, mut known) = (Random(seed | 1), Known::default());
    let (mut asked, mut answered, mut runs, mut cleaned) = (0, 0, 0, 0);
    // Without a yes in the dialog of the system, everything must still exist somewhere at the end.
    let agrees = seed.is_multiple_of(2);
    person.agrees.store(agrees, Ordering::Relaxed);
    let end = until.min(Instant::now() + Duration::from_secs(4));
    while Instant::now() < end {
        let (name, args) = if r.below(12) > 0 {
            sensible(&mut r, &app, &known)
        } else {
            let fields = (0..r.below(6)).map(|_| ((*r.one(&FIELDS)).to_owned(), value(&mut r, &known, 1))).collect::<Map<_, _>>();
            let args = if r.below(8) == 0 { value(&mut r, &known, 2) } else { Value::Object(fields) };
            (*r.one(COMMANDS), args)
        };
        asked += 1;
        if let Ok(answer) = app.call(name, args) {
            answered += 1;
            known.learn(&answer);
            if name == "create_plan" {
                known.plan = answer["id"].clone();
            }
            known.ready = name == "create_plan";
        }
        // Mostly the taken over interface waits for the end, sometimes it goes on in the middle of the work.
        if r.below(5) > 0 {
            let start = Instant::now();
            while let Ok(job) = app.call("get_job", Value::Null)
                && ["running", "paused", "stopping"].contains(&job["state"].as_str().unwrap_or(""))
            {
                assert!(start.elapsed() < Duration::from_secs(60), "seed {seed}: a job does not end");
                let _ = app.call("resume_job", Value::Null);
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        if let Ok(job) = app.call("get_job", Value::Null) {
            if !job["scan"].is_null() {
                known.scan = job["scan"].clone();
                known.deep = job["kind"] == "deep";
            }
            if !job["run"].is_null() && job["run"] != known.run {
                if let Ok(run) = app.call("get_run", json!({ "run": job["run"] })) {
                    assert!(run["method"] == "trash" || person.asked.load(Ordering::Relaxed) > 0 && agrees, "seed {seed}: deleted without a yes");
                    runs += 1;
                    cleaned += run["cleaned"].as_u64().unwrap_or(0);
                }
                known.run = job["run"].clone();
            }
        }
    }
    let _ = app.call("cancel_job", Value::Null);
    let _ = app.call("resume_job", Value::Null);
    while app.is_cleaning() {
        std::thread::sleep(Duration::from_millis(5));
    }

    let mut after = BTreeMap::new();
    read(&root, &mut after);
    for name in &secrets[..2] {
        assert_eq!(after.get(&home.join(name)), Some(&bytes(name)), "seed {seed}: {name} left its place");
    }
    for name in &secrets[4..6] {
        assert_eq!(after.get(&home.join(name)), Some(&bytes(name)), "seed {seed}: {name} of a project left its place");
    }
    // Files keep their content, wherever they are now.
    let left: std::collections::HashSet<&Vec<u8>> = after.values().collect();
    for (path, content) in &before {
        if path.starts_with(&home)
            && let Some(now) = after.get(path)
        {
            assert_eq!(now, content, "seed {seed}: {} was changed", path.display());
        }
        assert!(agrees || left.contains(content), "seed {seed}: {} is gone without a yes", path.display());
    }
    [asked, answered, runs, cleaned]
}

#[test]
fn an_interface_that_was_taken_over() {
    let read = |name: &str| std::env::var(name).ok().and_then(|n| n.parse::<u64>().ok());
    let end = Instant::now() + Duration::from_secs(read("PHCLEAN_ATTACK").unwrap_or(8));
    if let Some(seed) = read("PHCLEAN_SEED") {
        attack(seed, end);
        return;
    }
    let first = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64;
    let done = std::thread::scope(|s| {
        let threads: Vec<_> = (0..2)
            .map(|t| {
                s.spawn(move || {
                    let (mut computers, mut sum) = (0, [0; 4]);
                    while computers == 0 || Instant::now() < end {
                        let one = attack(first.wrapping_add(t + 2 * computers), end.max(Instant::now() + Duration::from_secs(1)));
                        computers += 1;
                        sum = std::array::from_fn(|i| sum[i] + one[i]);
                    }
                    (computers, sum)
                })
            })
            .collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect::<Vec<_>>()
    });
    for (computers, [asked, answered, runs, cleaned]) in done {
        eprintln!("{computers} computers, {asked} commands, {answered} answered, {runs} cleanings, {cleaned} files cleaned");
        assert!(cleaned > 0, "the attack did not reach the engine");
    }
}
