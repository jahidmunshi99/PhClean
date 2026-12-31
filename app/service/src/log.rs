//! Lines for the technical log: codes, numbers and names of rules. Never a file, a folder, a user or a computer.

use crate::types::{Failure, Mode};
use phclean_clean::{Engine, Item, Record};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::{Mutex, Once, PoisonError};

/// Where the program itself failed last: a source file of PhClean and a line in it.
static FAULT: Mutex<Option<String>> = Mutex::new(None);

/// Remembers the place of a fault. What the fault says is left out, because it could name a file.
pub fn watch_faults() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let usual = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |fault| {
            let place = fault.location().map(|l| format!("{}:{}", l.file().rsplit(['/', '\\']).next().unwrap_or_default(), l.line()));
            *FAULT.lock().unwrap_or_else(PoisonError::into_inner) = place;
            usual(fault);
        }));
    });
}

pub fn started(engine: &Engine, mode: Mode) -> String {
    let mut line = format!("start: version {}, {} {}, {mode:?}", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH);
    // Asked first and alone: the other answers need the records too.
    let damaged = engine.db().damaged.is_some();
    let states = [
        (engine.policy().is_administrator(), "administrator"),
        (damaged, "records were damaged"),
        (matches!(engine.unfinished(), Ok(Some(_))), "a cleaning was interrupted"),
        (engine.unrecorded().is_ok_and(|l| !l.is_empty()), "files without a record"),
    ];
    for (_, text) in states.iter().filter(|s| s.0) {
        let _ = write!(line, ", {text}");
    }
    line
}

/// The details of a failure are left out, except the number that the system gave.
pub fn failed(what: &str, failure: &Failure) -> String {
    let mut line = format!("{what}: {}", failure.code);
    if let Some(number) = failure.detail.strip_prefix("the system reported error ").and_then(|n| n.parse::<i64>().ok()) {
        let _ = write!(line, ", system error {number}");
    }
    if failure.code == "INTERNAL"
        && let Some(place) = FAULT.lock().unwrap_or_else(PoisonError::into_inner).take()
    {
        let _ = write!(line, ", at {place}");
    }
    line
}

/// Codes with their numbers, such as `ACCESS_DENIED 12, IN_USE 3`.
pub fn counted<'a>(codes: impl Iterator<Item = &'a str>) -> String {
    let mut all = BTreeMap::<&str, u64>::new();
    for code in codes {
        *all.entry(code).or_default() += 1;
    }
    if all.is_empty() { "no problems".into() } else { all.into_iter().map(|(code, n)| format!("{code} {n}")).collect::<Vec<_>>().join(", ") }
}

/// One line for the whole run, and one for each rule that left something behind.
pub fn cleaned(record: &Record, items: &[Item]) -> Vec<String> {
    let Record { tool, method, cleaned, skipped, failed, .. } = record;
    let mut lines = vec![format!("cleaning: {tool}, {method}, {}, cleaned {cleaned}, left {skipped}, failed {failed}", record.state.name())];
    let mut rules = BTreeMap::<&str, Vec<&str>>::new();
    for item in items {
        if let Some(code) = &item.error {
            rules.entry(item.rule.as_deref().unwrap_or("picked files")).or_default().push(code);
        }
    }
    lines.extend(rules.into_iter().map(|(rule, codes)| format!("cleaning: {rule}: {}", counted(codes.into_iter()))));
    lines
}
