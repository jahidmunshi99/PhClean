//! Random folders, files, links and rules against a second, much simpler reading of the written policy. Whatever the
//! policy allows, the simple reading must allow too.
//!
//! `PHCLEAN_MODEL` is the number of made-up computers.
#![allow(clippy::disallowed_methods)]

use phclean_platform::Base;
use phclean_safety::*;
use phclean_testkit::*;
use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::{Config, TestRunner};
use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Names that matter to the policy, and some that do not. Some appear in an unusual spelling.
const NAMES: &[&str] = &[
    "a",
    "b",
    "Cache",
    "cache2",
    "Code Cache",
    "GPUCache",
    "app",
    "work",
    ".git",
    "Cargo.toml",
    "x.sln",
    ".ssh",
    ".SSH",
    ".gnupg",
    "Documents",
    "documents",
    "Desktop",
    "Pictures",
    "Dropbox",
    "OneDrive - X",
    ".Trash",
    "$RECYCLE.BIN",
    ".phclean-staging-9",
    "Cookies",
    "History-wal",
    "Login Data",
    "google-chrome",
    "Default",
    "mozilla",
    "firefox",
    ".mozilla",
    "snap",
    "common",
    ".cache",
    "Library",
    "Keychains",
    "Caches",
    "Application Support",
    "Google",
    "Chrome",
    "AppData",
    "Local",
    "Roaming",
    "Microsoft",
    "Protect",
    "User Data",
    "Mozilla",
    "My programs",
    ".var",
    ".config",
    ".local",
    "share",
    "keyrings",
    "bin",
    "PhClean",
    "phclean",
    "PhClean Data",
    "Mobile Documents",
    "Photos.photoslibrary",
];

/// Written down again by hand from docs/architecture/CLEANING_SAFETY_POLICY.md: starts of paths, from the home folder.
const CLOSED: &[&str] = if cfg!(windows) {
    &[
        "my programs",
        "appdata/local/programs",
        "appdata/local/phclean",
        "appdata/local/phclean data",
        "appdata/local/microsoft/protect",
        "appdata/roaming/microsoft/protect",
        "appdata/roaming/mozilla",
    ]
} else if cfg!(target_os = "macos") {
    &["my programs", "applications", "library/keychains", "library/application support/google/chrome", "library/application support/phclean"]
} else {
    &["my programs", ".local/bin", ".var/app", "snap", ".local/share/keyrings", ".local/share/phclean", ".mozilla", ".config/google-chrome", ".config/mozilla"]
};
/// Starts of paths where apps keep their data. Picked files never come from there, or from any other hidden folder.
const APPS: &[&str] = if cfg!(windows) {
    &["appdata"]
} else if cfg!(target_os = "macos") {
    &["library"]
} else {
    &[]
};
const NEVER: &[&str] = &[".ssh", ".gnupg", "keychains", "keyrings", ".trash", "$recycle.bin", ".phclean-staging-9"];
const PERSONAL: &[&str] = &["documents", "desktop", "downloads", "pictures", "dropbox", "onedrive - x"];
const MARKERS: &[&str] = &[".git", "cargo.toml", "x.sln"];
const PRIVATE: &[&str] = &["cookies", "history-wal", "login data"];

/// The folder of a file as names in small letters, from the home folder.
fn plain(path: &Path, home: &Path) -> Option<Vec<String>> {
    Some(path.strip_prefix(home).ok()?.iter().map(|n| n.to_string_lossy().to_lowercase()).collect())
}

/// The first protected start of a path that holds or is this path.
fn closed(names: &[String]) -> Option<&'static str> {
    CLOSED.iter().copied().find(|c| c.split('/').zip(names).filter(|(a, b)| a == b).count() == c.split('/').count())
}

fn has_marker(folder: &Path) -> bool {
    std::fs::read_dir(folder).is_ok_and(|all| all.flatten().any(|e| MARKERS.contains(&e.file_name().to_string_lossy().to_lowercase().as_str())))
}

/// Why the simple reading is against moving this file, if it is.
fn against(world: &World, file: &Path, tool: &Tool, method: Method) -> Option<String> {
    let (home, folder) = (&world.places.home, file.parent().unwrap());
    let links = file.ancestors().take_while(|a| a.starts_with(&world.places.root)).any(|a| a.symlink_metadata().is_ok_and(|m| m.is_symlink()));
    if links {
        return Some("a link is on the way".into());
    }
    let names = plain(file, home)?;
    if let Some(n) = names.iter().find(|n| NEVER.contains(&n.as_str())) {
        return Some(format!("{n} is never touched"));
    }
    let up_to = |end: &Path| folder.ancestors().take_while(|a| *a != home).any(|a| (a == end || end.starts_with(a) || end == home) && has_marker(a));
    match tool {
        Tool::Picked => {
            if let Some(c) = closed(&names) {
                return Some(format!("{c} is closed"));
            }
            let temporary = [Base::Temp, Base::VarTmp].iter().filter_map(|b| world.places.base(*b)).any(|t| file.starts_with(t));
            if names.iter().any(|n| n.ends_with(".photoslibrary")) {
                return Some("part of a library".into());
            }
            if !temporary && (names[0].starts_with('.') || APPS.contains(&names[0].as_str())) {
                return Some("data of an app".into());
            }
            if method == Method::Delete {
                return Some("picked files only go to the Trash".into());
            }
            up_to(home).then(|| "a project".into())
        }
        Tool::Rule(scope) => {
            let start = plain(&scope.folder, home)?;
            if !file.starts_with(&scope.folder) {
                return Some("outside its rule".into());
            }
            if PERSONAL.contains(&start.first().map_or("", |s| s)) || PERSONAL.contains(&names[0].as_str()) {
                return Some("personal".into());
            }
            let cache = |n: &String| ["cache", "code cache", "gpucache", "cache2", "startupcache"].contains(&n.as_str());
            if let Some(c) = closed(&names) {
                let below = start.len() > c.split('/').count();
                let browser = c.contains("chrome") || c.contains("mozilla");
                let packed = cfg!(target_os = "linux") && ["snap", ".var/app"].contains(&c) && start.contains(&".cache".into()) && start.iter().any(cache);
                let proven = !scope.requires.is_empty() || packed;
                if !(below && (browser && start.last().is_some_and(cache) || packed) && proven && !scope.not_running.is_empty()) {
                    return Some(format!("{c} is closed"));
                }
            }
            if start.is_empty() || CLOSED.iter().chain(PERSONAL).any(|c| c.split('/').count() > start.len() && c.split('/').zip(&start).all(|(a, b)| a == b)) {
                return Some("the rule is too wide".into());
            }
            if names[start.len() - 1..].iter().any(|n| PRIVATE.contains(&n.as_str())) {
                return Some("a private name".into());
            }
            if scope.class >= Class::Restricted || method == Method::Delete && scope.class != Class::Safe {
                return Some("its class".into());
            }
            scope.folder.ancestors().skip(1).take_while(|a| *a != home).any(has_marker).then(|| "a project".into())
        }
    }
}

#[test]
fn whatever_is_allowed_is_allowed_twice() {
    let names = |n| prop::collection::vec(select(NAMES), n);
    let place = || prop_oneof![3 => Just(""), 1 => Just("*cache"), 1 => Just("*temp"), 1 => Just("*browser")];
    let file = (place(), names(1..6));
    let tool = (0..7usize, select(vec![Class::Safe, Class::Review, Class::Restricted, Class::Protected]), any::<bool>(), any::<bool>());
    let made = (prop::collection::vec(file, 1..12), prop::option::of((0..12usize, 0..12usize)), prop::collection::vec((tool, any::<bool>()), 1..12));
    let (allowed, refused) = (Cell::new(0), Cell::new(0));
    let cases = std::env::var("PHCLEAN_MODEL").ok().and_then(|n| n.parse().ok()).unwrap_or(300);
    let result = TestRunner::new(Config { cases, failure_persistence: None, ..Config::default() }).run(&made, |(files, link, tools)| {
        let world = World::new();
        let browser = if cfg!(windows) {
            "AppData/Local/Google/Chrome/User Data/Default"
        } else if cfg!(target_os = "macos") {
            "Library/Application Support/Google/Chrome/Default"
        } else {
            ".config/google-chrome/Default"
        };
        let mut all: Vec<PathBuf> = Vec::new();
        for (place, names) in &files {
            let start = match *place {
                "*cache" => world.cache(),
                "*temp" => world.places.base(Base::Temp).unwrap().clone(),
                "*browser" => world.home(browser).components().collect(),
                _ => world.places.home.clone(),
            };
            let path = names.iter().fold(start, |p, n| p.join(n)).join("file");
            // A name can be a file here and a folder there.
            if path.parent().unwrap().ancestors().all(|a| !a.is_file()) && world.area.file(&path, b"x").is_ok() {
                all.push(path);
            }
        }
        if let Some((from, to)) = link
            && let (Some(from), Some(to)) = (all.get(from), all.get(to))
        {
            let target = from.parent().unwrap().to_path_buf();
            let _ = link_dir(&target, &to.parent().unwrap().join("link"));
            all.push(to.parent().unwrap().join("link").join("file"));
        }
        let policy = Policy::new(&world.places, false).with_running(&["something"]);
        for ((up, class, proven, closed), delete) in tools {
            let method = if delete { Method::Delete } else { Method::Trash };
            for file in all.iter().filter(|f| f.is_file()) {
                let folder = file.ancestors().nth(up).filter(|f| f.starts_with(&world.places.root)).unwrap_or(&world.places.home).to_path_buf();
                let requires = if proven { vec![folder.file_name().unwrap().to_string_lossy().into_owned()] } else { vec![] };
                let not_running = if closed { vec!["browser".to_owned()] } else { vec![] };
                let scope = Scope { rule: "model".into(), folder, class, not_running, min_age: Duration::ZERO, requires };
                let tool = if up == 0 { Tool::Picked } else { Tool::Rule(scope) };
                if policy.judge(file, &snapshot(&std::fs::canonicalize(file).unwrap()), &tool, method).is_ok() {
                    allowed.set(allowed.get() + 1);
                    let second = against(&world, file, &tool, method);
                    prop_assert!(second.is_none(), "{} was allowed, but {}. {tool:?} {method:?}", file.display(), second.unwrap());
                } else {
                    refused.set(refused.get() + 1);
                }
            }
        }
        Ok(())
    });
    eprintln!("{} allowed, {} refused", allowed.get(), refused.get());
    result.unwrap();
    assert!(allowed.get() > cases, "the test hardly ever got a yes");
}
