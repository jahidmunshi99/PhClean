//! The practice computer: a marked temporary folder full of made-up files, with its own Trash.
//!
//! Until Phase 7 this is the only computer that the app can open. No code here knows the real folders of the user, and
//! `phclean-clean` refuses to move anything outside a marked folder in this kind of build.

#[cfg(not(debug_assertions))]
compile_error!("PhClean works only with made-up files before Phase 7. Please build with --profile checked instead of --release.");

use crate::types::Failure;
use phclean_clean::Engine;
use phclean_clean::trash::MadeUpBin;
use phclean_platform::Base;
use phclean_safety::Policy;
use phclean_testkit::World;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub struct Practice {
    world: World,
    refuses: Arc<AtomicBool>,
}

/// Folder, ending of the names, number of files, kilobytes of each file, days since the last use.
type Some = (Base, &'static str, &'static str, u32, u32, u64);

#[cfg(windows)]
const OPEN_PROGRAM: &str = "msedge.exe";
#[cfg(target_os = "macos")]
const OPEN_PROGRAM: &str = "Microsoft Edge";
#[cfg(target_os = "linux")]
const OPEN_PROGRAM: &str = "msedge";

#[cfg(windows)]
const FILES: &[Some] = &[
    (Base::Temp, "installer", "tmp", 140, 260, 20),
    (Base::Temp, "today", "tmp", 12, 90, 0),
    (Base::LocalAppData, "Google/Chrome/User Data/Default/Cache/Cache_Data", "bin", 420, 90, 20),
    (Base::LocalAppData, "Google/Chrome/User Data/Default/Code Cache/js", "bin", 90, 60, 20),
    (Base::LocalAppData, "Microsoft/Edge/User Data/Default/Cache/Cache_Data", "bin", 160, 80, 20),
    (Base::LocalAppData, "Mozilla/Firefox/Profiles/ab12.default-release/cache2/entries", "bin", 120, 70, 20),
    (Base::LocalAppData, "CrashDumps", "dmp", 6, 2200, 40),
    (Base::RoamingAppData, "Code/CachedData/4f1c", "code", 40, 210, 20),
    (Base::RoamingAppData, "Code/logs/20261120", "log", 25, 30, 20),
    (Base::LocalAppData, "npm-cache/_cacache/content-v2", "bin", 200, 70, 20),
    (Base::LocalAppData, "pip/Cache/http-v2/a", "bin", 60, 180, 20),
];
#[cfg(target_os = "macos")]
const FILES: &[Some] = &[
    (Base::Temp, "installer", "tmp", 140, 260, 20),
    (Base::Temp, "today", "tmp", 12, 90, 0),
    (Base::Caches, "Google/Chrome/Default/Cache/Cache_Data", "bin", 420, 90, 20),
    (Base::Caches, "Google/Chrome/Default/Code Cache/js", "bin", 90, 60, 20),
    (Base::Caches, "Microsoft Edge/Default/Cache/Cache_Data", "bin", 160, 80, 20),
    (Base::Caches, "Firefox/Profiles/ab12.default-release/cache2/entries", "bin", 120, 70, 20),
    (Base::Logs, "DiagnosticReports", "ips", 30, 400, 40),
    (Base::Home, "Library/Application Support/Code/CachedData/4f1c", "code", 40, 210, 20),
    (Base::Home, "Library/Application Support/Code/logs/20261120", "log", 25, 30, 20),
    (Base::Home, ".npm/_cacache/content-v2", "bin", 200, 70, 20),
    (Base::Caches, "pip/http-v2/a", "bin", 60, 180, 20),
];
#[cfg(target_os = "linux")]
const FILES: &[Some] = &[
    (Base::Temp, "installer", "tmp", 140, 260, 20),
    (Base::Temp, "today", "tmp", 12, 90, 0),
    (Base::Cache, "google-chrome/Default/Cache/Cache_Data", "bin", 420, 90, 20),
    (Base::Cache, "google-chrome/Default/Code Cache/js", "bin", 90, 60, 20),
    (Base::Cache, "microsoft-edge/Default/Cache/Cache_Data", "bin", 160, 80, 20),
    (Base::Cache, "mozilla/firefox/ab12.default-release/cache2/entries", "bin", 120, 70, 20),
    (Base::Cache, "thumbnails/large", "png", 220, 40, 20),
    (Base::Config, "Code/CachedData/4f1c", "code", 40, 210, 20),
    (Base::Config, "Code/logs/20261120", "log", 25, 30, 20),
    (Base::Home, ".npm/_cacache/content-v2", "bin", 200, 70, 20),
    (Base::Cache, "pip/http-v2/a", "bin", 60, 180, 20),
];

/// Personal files, some of them in several places.
const PERSONAL: &[(&str, u32)] = &[
    ("Videos/Birthday.mp4", 24_000),
    ("Videos/Holiday 2025.mp4", 31_000),
    ("Pictures/Beach.jpg", 3_400),
    ("Pictures/Backup/Beach.jpg", 3_400),
    ("Downloads/Beach (1).jpg", 3_400),
    ("Pictures/Mountain.jpg", 2_900),
    ("Downloads/Mountain.jpg", 2_900),
    ("Documents/Report.pdf", 1_700),
    ("Documents/Old/Report.pdf", 1_700),
    ("Downloads/Setup files.zip", 12_000),
    ("Music/Song.flac", 9_000),
    ("Documents/Letter.txt", 4),
];

impl Practice {
    /// A new practice computer. `share` makes it smaller for tests: 1 is the full size, 10 a tenth of the files.
    pub fn new(share: u32) -> Practice {
        let practice = Practice { world: World::new(), refuses: Arc::default() };
        practice.fill(share.max(1));
        practice
    }

    /// The one that an earlier run left behind, for tests of the recovery.
    pub fn again(root: &Path) -> Practice {
        Practice { world: World::again(root), refuses: Arc::default() }
    }

    pub fn root(&self) -> &Path {
        self.world.area.root()
    }

    pub fn home(&self) -> &Path {
        &self.world.places.home
    }

    /// Makes the made-up Trash refuse everything, like a real one that is switched off.
    pub fn trash_refuses(&self, refuses: bool) {
        self.refuses.store(refuses, std::sync::atomic::Ordering::Relaxed);
    }

    fn fill(&self, share: u32) {
        let w = &self.world;
        for &(base, folder, ending, count, size, days) in FILES {
            let folder: PathBuf = w.places.bases[&base].join(folder);
            for n in 0..count.div_ceil(share) {
                w.old_file(folder.join(format!("{n:04}.{ending}")), &content(size, folder.as_os_str().len() as u32 * 1000 + n), days);
            }
        }
        if cfg!(windows) {
            let local = &w.places.bases[&Base::LocalAppData];
            for size in [96, 256, 1024] {
                w.old_file(local.join(format!("Microsoft/Windows/Explorer/thumbcache_{size}.db")), &content(4 * size, size), 20);
            }
            // Browsers keep their settings beside the cache. The rules look for them.
            for browser in ["Google/Chrome", "Microsoft/Edge"] {
                w.old_file(local.join(browser).join("User Data/Default/Preferences"), b"{}", 1);
            }
        }
        for &(name, size) in PERSONAL {
            // Files with the same size are copies.
            w.old_file(w.home(name), &personal(name, size), 90);
        }
    }

    pub(crate) fn engine(&self) -> Result<Engine, Failure> {
        let places = self.world.places.clone();
        let policy = Policy::new(&places, false).with_running(&[OPEN_PROGRAM]);
        let mut bin = MadeUpBin::new(self.root().join("made-up trash"));
        bin.refuses = self.refuses.clone();
        Ok(Engine::open(places, policy, Box::new(bin))?)
    }
}

/// Drawings and a letter, so that the previews have something to show. Whatever follows the end of a picture is ignored.
fn personal(name: &str, size: u32) -> Vec<u8> {
    let mut bytes = content(size, size);
    let start: &[u8] = if name.contains("Beach") {
        include_bytes!("../assets/beach.png")
    } else if name.contains("Mountain") {
        include_bytes!("../assets/mountain.png")
    } else if name.ends_with(".txt") {
        return b"Dear reader,\n\nthis letter is made up. PhClean wrote it for its practice computer.\n".repeat(40);
    } else {
        return bytes;
    };
    bytes[..start.len()].copy_from_slice(start);
    bytes
}

/// Different bytes for each `seed`, so that only wanted copies are equal.
fn content(kilobytes: u32, seed: u32) -> Vec<u8> {
    let mut x = seed.wrapping_mul(2_654_435_761) | 1;
    let mut bytes = Vec::with_capacity(kilobytes as usize * 1024);
    for _ in 0..kilobytes * 256 {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    bytes
}
