//! P4-10: where browsers keep their cache, and if they are running. Reads names and sizes, never contents.

use crate::report::Report;
use std::fs;
use std::path::{Path, PathBuf};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

type Any = Box<dyn std::error::Error>;

struct Browser {
    name: &'static str,
    /// Folders that can hold the profiles: a variable of the system and the path below it.
    profiles: &'static [(&'static str, &'static str)],
    /// Folder that holds the caches of these profiles.
    caches: (&'static str, &'static str),
    /// A file that every real profile has.
    proof: &'static str,
    /// Exact folder names inside the profile's cache folder.
    folders: &'static [&'static str],
    process: &'static str,
}

#[cfg(windows)]
const BROWSERS: &[Browser] = &[
    Browser {
        name: "Chrome",
        profiles: &[("LOCALAPPDATA", "Google/Chrome/User Data")],
        caches: ("LOCALAPPDATA", "Google/Chrome/User Data"),
        proof: "Preferences",
        folders: &["Cache", "Code Cache", "GPUCache"],
        process: "chrome.exe",
    },
    Browser {
        name: "Edge",
        profiles: &[("LOCALAPPDATA", "Microsoft/Edge/User Data")],
        caches: ("LOCALAPPDATA", "Microsoft/Edge/User Data"),
        proof: "Preferences",
        folders: &["Cache", "Code Cache", "GPUCache"],
        process: "msedge.exe",
    },
    Browser {
        name: "Firefox",
        profiles: &[("APPDATA", "Mozilla/Firefox/Profiles")],
        caches: ("LOCALAPPDATA", "Mozilla/Firefox/Profiles"),
        proof: "prefs.js",
        folders: &["cache2", "startupCache"],
        process: "firefox.exe",
    },
];
#[cfg(target_os = "macos")]
const BROWSERS: &[Browser] = &[
    Browser {
        name: "Chrome",
        profiles: &[("HOME", "Library/Application Support/Google/Chrome")],
        caches: ("HOME", "Library/Caches/Google/Chrome"),
        proof: "Preferences",
        folders: &["Cache", "Code Cache"],
        process: "Google Chrome",
    },
    Browser {
        name: "Edge",
        profiles: &[("HOME", "Library/Application Support/Microsoft Edge")],
        caches: ("HOME", "Library/Caches/Microsoft Edge"),
        proof: "Preferences",
        folders: &["Cache", "Code Cache"],
        process: "Microsoft Edge",
    },
    Browser {
        name: "Firefox",
        profiles: &[("HOME", "Library/Application Support/Firefox/Profiles")],
        caches: ("HOME", "Library/Caches/Firefox/Profiles"),
        proof: "prefs.js",
        folders: &["cache2", "startupCache"],
        process: "firefox",
    },
];
#[cfg(target_os = "linux")]
const BROWSERS: &[Browser] = &[
    Browser {
        name: "Chrome",
        profiles: &[("HOME", ".config/google-chrome")],
        caches: ("HOME", ".cache/google-chrome"),
        proof: "Preferences",
        folders: &["Cache", "Code Cache"],
        process: "chrome",
    },
    Browser {
        name: "Edge",
        profiles: &[("HOME", ".config/microsoft-edge")],
        caches: ("HOME", ".cache/microsoft-edge"),
        proof: "Preferences",
        folders: &["Cache", "Code Cache"],
        process: "msedge",
    },
    Browser {
        name: "Firefox",
        profiles: &[("HOME", ".config/mozilla/firefox"), ("HOME", ".mozilla/firefox")],
        caches: ("HOME", ".cache/mozilla/firefox"),
        proof: "prefs.js",
        folders: &["cache2", "startupCache"],
        process: "firefox",
    },
];

/// `expect` is "running" or "closed".
pub fn run(expect: &str, title: &str) -> Result<bool, Any> {
    let mut report = Report::new(format!("P4-10 Browsers, {expect}, {title}"));
    let mut system = System::new()?;
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    for b in BROWSERS {
        let running = system.processes().values().filter(|p| p.name().eq_ignore_ascii_case(b.process)).count();
        report.check((running > 0) == (expect == "running"), format!("{}: is it running?", b.name), format!("{running} processes named {:?}", b.process));
        let base = |(variable, path): (&str, &str)| -> PathBuf { Path::new(&std::env::var_os(variable).unwrap_or_default()).join(path) };
        let caches = base(b.caches);
        let mut real = Vec::new();
        for (variable, path) in b.profiles {
            let folder = base((*variable, *path));
            let names = || fs::read_dir(&folder).into_iter().flatten().flatten().map(|e| e.file_name());
            real.extend(names().filter(|n| folder.join(n).join(b.proof).is_file()));
            // The names help to find out what changed when a browser moves its folders. This runs on throwaway computers only.
            report.note(format!("{}: folders below {path}", b.name), format!("{:?}", names().filter(|n| folder.join(n).is_dir()).take(8).collect::<Vec<_>>()));
        }
        report.check(!real.is_empty(), format!("{}: profiles with {:?}", b.name, b.proof), real.len().to_string());
        for folder in b.folders {
            let (mut found, mut files) = (0, 0);
            for profile in &real {
                if let Some(n) = count(&caches.join(profile).join(folder)) {
                    found += 1;
                    files += n;
                }
            }
            let text = format!("in {found} of {} profiles, {files} files, below {}", real.len(), b.caches.1);
            // The first folder is the page cache, which must be there. The others may differ by version.
            if *folder == b.folders[0] {
                report.check(files > 0, format!("{}: {folder}", b.name), text)
            } else {
                report.note(format!("{}: {folder}", b.name), text)
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        let place = home.join("Library/Containers/com.apple.Safari/Data/Library/Caches/com.apple.Safari");
        report.note("Safari: cache folder", format!("{:?}", fs::read_dir(place).map(|l| l.count()).map_err(|e| e.kind())));
    }
    Ok(report.finish())
}

fn count(folder: &Path) -> Option<u64> {
    let mut n = 0;
    for e in fs::read_dir(folder).ok()?.flatten() {
        n += if e.file_type().is_ok_and(|t| t.is_dir()) { count(&e.path()).unwrap_or(0) } else { 1 };
    }
    Some(n)
}
