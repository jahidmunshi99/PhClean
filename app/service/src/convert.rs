//! From the types of the engine to those of the interface.

use crate::types::{FileLine, Method, Refusals, Run, Why};
use phclean_clean::Record;
use phclean_core::tree::{display, display_path};
use phclean_safety::{Class, Reason};
use std::path::Path;

pub fn class(c: Class) -> &'static str {
    match c {
        Class::Safe => "safe",
        Class::Review => "review",
        Class::Restricted => "restricted",
        Class::Protected => "protected",
    }
}

/// Programs often have a short name that nobody knows.
fn program(name: &str) -> String {
    let name = name.trim_end_matches(".exe");
    let known = match name.to_lowercase().as_str() {
        "msedge" | "microsoft-edge" => "Microsoft Edge",
        "chrome" | "google-chrome" => "Google Chrome",
        "firefox" => "Firefox",
        "code" => "Visual Studio Code",
        _ => name,
    };
    known.to_owned()
}

pub fn why(r: &Reason) -> Why {
    let name = match r {
        Reason::Running(name) => Some(program(name)),
        _ => None,
    };
    // The name of the variant is the key of its translation.
    let reason = format!("{r:?}").split(['(', ' ']).next().unwrap_or_default().to_owned();
    Why { code: r.code().into(), reason, name }
}

/// For records of the history, which keep only the code.
pub fn why_code(code: &str) -> Why {
    Why { code: code.into(), reason: String::new(), name: None }
}

/// Counts equal reasons together, the most frequent first.
pub fn grouped(all: impl Iterator<Item = Why>) -> Vec<Refusals> {
    let mut groups: Vec<Refusals> = Vec::new();
    for why in all {
        match groups.iter_mut().find(|g| g.why == why) {
            Some(g) => g.files += 1,
            None => groups.push(Refusals { why, files: 1 }),
        }
    }
    groups.sort_by_key(|g| std::cmp::Reverse(g.files));
    groups
}

pub fn line(id: u32, path: &Path, bytes: u64, modified: i64) -> FileLine {
    FileLine {
        id,
        name: path.file_name().map(display).unwrap_or_default(),
        folder: path.parent().map(display_path).unwrap_or_default(),
        bytes,
        modified: modified / 1_000_000_000,
        category: None,
        state: None,
        why: None,
        can_return: false,
    }
}

pub fn run(r: Record) -> Run {
    Run {
        id: r.id,
        started_at: r.started_at,
        finished_at: r.finished_at,
        tool: r.tool,
        method: if r.method == "trash" { Method::Trash } else { Method::Delete },
        state: r.state.name().into(),
        cleaned: r.cleaned,
        skipped: r.skipped,
        failed: r.failed,
        bytes: r.cleaned_bytes,
        free_change: r.free_change,
        can_return: None,
        set_aside: None,
        stayed: Vec::new(),
    }
}

/// One page of a long list. The interface can never ask for everything at once.
pub fn page<T>(all: impl Iterator<Item = T>, offset: u32, limit: u32) -> Vec<T> {
    all.skip(offset as usize).take(limit.min(500) as usize).collect()
}
