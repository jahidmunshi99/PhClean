//! Every built-in rule with files that must match and files that must not.
#![allow(clippy::disallowed_methods)]

use phclean_core::rules::*;
use phclean_core::scan::{Control, Exclusions};
use phclean_platform::Base;
use phclean_safety::{Class, Policy, Reason};
use phclean_testkit::*;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Rule, files that must match, files that must not. Each path starts with the name of its base folder.
type Case = (&'static str, &'static [&'static str], &'static [&'static str]);

#[cfg(target_os = "linux")]
const CASES: &[Case] = &[
    (
        "linux.chrome.cache",
        &[
            "Cache:google-chrome/Default/Cache/Cache_Data/f_1",
            "Cache:google-chrome/Profile 2/Code Cache/js/a",
            "Home:.var/app/com.google.Chrome/cache/google-chrome/Default/Cache/Cache_Data/f_1",
        ],
        &[
            "Cache:google-chrome/Default/other/a",
            "Cache:google-chrome/Crashpad/Cache/a",
            "Config:google-chrome/Default/Cookies",
            "Home:.var/app/com.google.Chrome/config/google-chrome/Default/Cache/a",
        ],
    ),
    ("linux.edge.cache", &["Cache:microsoft-edge/Default/Cache/a"], &["Config:microsoft-edge/Default/History"]),
    (
        "linux.firefox.cache",
        &[
            "Cache:mozilla/firefox/ab.default-release/cache2/entries/A",
            "Cache:mozilla/firefox/ab.default/startupCache/s",
            "Home:snap/firefox/common/.cache/mozilla/firefox/ab.default/cache2/entries/A",
            "Home:.var/app/org.mozilla.firefox/cache/mozilla/firefox/ab.default/startupCache/s",
        ],
        &[
            "Home:snap/firefox/common/.mozilla/firefox/ab.default/cache2/A",
            "Home:snap/firefox/common/.cache/other/a",
            "Home:.var/app/org.mozilla.firefox/data/a",
            "Config:mozilla/firefox/ab.default/key4.db",
            "Cache:mozilla/firefox/ab.default/safebrowsing/x",
            "Cache:mozilla/firefox/noprofile/cache2/x",
        ],
    ),
    ("linux.thumbnails", &["Cache:thumbnails/large/a.png"], &["Cache:thumbnails/large/a.txt", "Cache:other/a.png"]),
    ("linux.temp", &["Temp:old", "Temp:a/b/old", "VarTmp:older"], &["Temp:new", "VarTmp:old", "Home:old"]),
    ("linux.vscode.cache", &["Config:Code/CachedData/abc/x.code"], &["Config:Code/User/settings.json", "Config:Code/Backups/x"]),
    ("linux.vscode.logs", &["Config:Code/logs/1/main.log"], &["Config:Code/logs/1/new.log", "Config:Code/logs/1/notes.txt"]),
    ("linux.npm.cache", &["Home:.npm/_cacache/content-v2/x"], &["Home:.npm/_logs/x", "Home:.npmrc"]),
    ("linux.pip.cache", &["Cache:pip/http-v2/a/b", "Cache:pip/http/a"], &["Cache:pip/wheels/own.whl", "Cache:pip/http/new"]),
    ("linux.cargo.cache", &["Home:.cargo/registry/cache/index/a-1.crate"], &["Home:.cargo/credentials.toml", "Home:.cargo/bin/x"]),
    (
        "linux.gradle.cache",
        &["Home:.gradle/caches/modules-2/files-2.1/g/older"],
        &["Home:.gradle/gradle.properties", "Home:.gradle/caches/modules-2/files-2.1/g/old"],
    ),
];

#[cfg(target_os = "macos")]
const CASES: &[Case] = &[
    (
        "mac.chrome.cache",
        &["Caches:Google/Chrome/Default/Cache/Cache_Data/f_1", "Caches:Google/Chrome/Profile 2/Code Cache/js/a"],
        &["Caches:Google/Chrome/Default/other/a", "Home:Library/Application Support/Google/Chrome/Default/Cookies"],
    ),
    ("mac.edge.cache", &["Caches:Microsoft Edge/Default/Cache/a"], &["Home:Library/Application Support/Microsoft Edge/Default/History"]),
    (
        "mac.firefox.cache",
        &["Caches:Firefox/Profiles/ab.default-release/cache2/entries/A", "Caches:Firefox/Profiles/ab.default/startupCache/s"],
        &["Home:Library/Application Support/Firefox/Profiles/ab.default/key4.db", "Caches:Firefox/Profiles/noprofile/cache2/x"],
    ),
    (
        "mac.safari.cache",
        &["Containers:com.apple.Safari/Data/Library/Caches/com.apple.Safari/WebKitCache/x"],
        &["Containers:com.apple.Safari/Data/Library/Safari/History.db", "Containers:com.apple.mail/Data/Library/Caches/x"],
    ),
    ("mac.temp", &["Temp:old", "Temp:a/b/old"], &["Temp:new", "Home:old"]),
    ("mac.crash-reports", &["Logs:DiagnosticReports/A.ips", "Logs:DiagnosticReports/Retired/A.crash"], &["Logs:DiagnosticReports/notes.txt", "Logs:A.ips"]),
    ("mac.vscode.cache", &["Home:Library/Application Support/Code/CachedData/abc/x"], &["Home:Library/Application Support/Code/User/settings.json"]),
    ("mac.vscode.logs", &["Home:Library/Application Support/Code/logs/1/main.log"], &["Home:Library/Application Support/Code/logs/1/new.log"]),
    ("mac.npm.cache", &["Home:.npm/_cacache/content-v2/x"], &["Home:.npm/_logs/x", "Home:.npmrc"]),
    ("mac.pip.cache", &["Caches:pip/http-v2/a/b", "Caches:pip/http/a"], &["Caches:pip/wheels/own.whl"]),
    ("mac.cargo.cache", &["Home:.cargo/registry/cache/index/a-1.crate"], &["Home:.cargo/credentials.toml"]),
    ("mac.gradle.cache", &["Home:.gradle/caches/modules-2/files-2.1/g/older"], &["Home:.gradle/caches/modules-2/files-2.1/g/old"]),
];

#[cfg(windows)]
const CASES: &[Case] = &[
    (
        "win.chrome.cache",
        &[
            "LocalAppData:Google/Chrome/User Data/Default/Cache/Cache_Data/f_1",
            "LocalAppData:Google/Chrome/User Data/Default/Code Cache/js/a",
            "LocalAppData:Google/Chrome/User Data/Default/GPUCache/a",
        ],
        &[
            "LocalAppData:Google/Chrome/User Data/Default/Preferences",
            "LocalAppData:Google/Chrome/User Data/Default/Network/Cookies",
            // No proof that this is a profile.
            "LocalAppData:Google/Chrome/User Data/Profile 9/Cache/a",
        ],
    ),
    (
        "win.edge.cache",
        &["LocalAppData:Microsoft/Edge/User Data/Default/Cache/a"],
        &["LocalAppData:Microsoft/Edge/User Data/Default/Preferences", "LocalAppData:Microsoft/Edge/User Data/Default/History"],
    ),
    (
        "win.firefox.cache",
        &["LocalAppData:Mozilla/Firefox/Profiles/ab.default/cache2/entries/A", "LocalAppData:Mozilla/Firefox/Profiles/ab.default/startupCache/s"],
        &["RoamingAppData:Mozilla/Firefox/Profiles/ab.default/key4.db", "LocalAppData:Mozilla/Firefox/Profiles/noprofile/cache2/x"],
    ),
    ("win.thumbnails", &["LocalAppData:Microsoft/Windows/Explorer/thumbcache_96.db"], &["LocalAppData:Microsoft/Windows/Explorer/iconcache_16.db"]),
    ("win.temp", &["Temp:old", "Temp:a/b/old"], &["Temp:new", "Home:old"]),
    ("win.crash-dumps", &["LocalAppData:CrashDumps/a.exe.1.dmp"], &["LocalAppData:CrashDumps/notes.txt", "LocalAppData:a.dmp"]),
    ("win.vscode.cache", &["RoamingAppData:Code/CachedData/abc/x"], &["RoamingAppData:Code/User/settings.json"]),
    ("win.vscode.logs", &["RoamingAppData:Code/logs/1/main.log"], &["RoamingAppData:Code/logs/1/new.log"]),
    ("win.npm.cache", &["LocalAppData:npm-cache/_cacache/content-v2/x"], &["LocalAppData:npm-cache/_logs/x", "Home:.npmrc"]),
    ("win.pip.cache", &["LocalAppData:pip/Cache/http-v2/a/b", "LocalAppData:pip/Cache/http/a"], &["LocalAppData:pip/Cache/wheels/own.whl"]),
    ("win.cargo.cache", &["Home:.cargo/registry/cache/index/a-1.crate"], &["Home:.cargo/credentials.toml"]),
    ("win.gradle.cache", &["Home:.gradle/caches/modules-2/files-2.1/g/older"], &["Home:.gradle/caches/modules-2/files-2.1/g/old"]),
];

fn place(world: &World, text: &str) -> PathBuf {
    let (base, path) = text.split_once(':').unwrap();
    let base = match base {
        "Home" => Base::Home,
        "LocalAppData" => Base::LocalAppData,
        "RoamingAppData" => Base::RoamingAppData,
        "Caches" => Base::Caches,
        "Logs" => Base::Logs,
        "Containers" => Base::Containers,
        "Cache" => Base::Cache,
        "Config" => Base::Config,
        "Temp" => Base::Temp,
        "VarTmp" => Base::VarTmp,
        other => panic!("{other}"),
    };
    world.places.bases[&base].join(path).components().collect()
}

fn make(world: &World, text: &str) -> PathBuf {
    let days = match text.rsplit('/').next().unwrap() {
        n if n.contains("new") => 0,
        n if n.ends_with("older") => 40,
        _ => 20,
    };
    world.old_file(place(world, text), b"0123456789", days)
}

#[test]
fn each_rule_finds_exactly_its_files() {
    let rules = built_in().unwrap();
    let tested: BTreeSet<_> = CASES.iter().map(|c| c.0).collect();
    assert_eq!(tested, rules.iter().map(|r| r.id.as_str()).collect(), "every rule needs a test");
    // One computer with all files, so that a rule also proves that it leaves the files of the others alone.
    let world = World::new();
    for (_, yes, no) in CASES {
        for text in yes.iter().chain(*no) {
            make(&world, text);
        }
    }
    let policy = Policy::new(&world.places, false).with_running(&["x"]);
    for (id, yes, _) in CASES {
        let rule = rules.iter().find(|r| r.id == *id).unwrap();
        let quick = quick_scan(&[rule], &world.places, &policy, &Exclusions::default(), &Control::default());
        let mut found = BTreeSet::new();
        for f in &quick.found {
            // Chrome's unproven profile on Windows is refused, not empty.
            assert!(matches!(f.refused, None | Some(Reason::LayoutUnknown)), "{id}: {:?}", f.refused);
            if f.refused.is_none() {
                assert_eq!(f.on_disk, f.items.iter().map(|&i| quick.scan.tree.on_disk(i)).sum::<u64>());
                assert_eq!(f.size, 10 * f.items.len() as u64);
                found.extend(f.items.iter().map(|&i| quick.scan.tree.path(i)));
            }
        }
        assert_eq!(found, yes.iter().map(|t| place(&world, t)).collect(), "{id}");
    }
}

/// These passed `tools/test/real-apps.py` with the real app: clean, start again, nothing lost. Only then may a rule be SAFE.
const PROVEN: &[&str] = &[
    "mac.chrome.cache",
    "mac.edge.cache",
    "mac.firefox.cache",
    "mac.safari.cache",
    "mac.vscode.cache",
    "linux.chrome.cache",
    "linux.edge.cache",
    "linux.firefox.cache",
    "linux.vscode.cache",
    "win.chrome.cache",
    "win.edge.cache",
    "win.firefox.cache",
    "win.vscode.cache",
];

#[test]
fn the_rules_of_all_systems_are_valid() {
    let mut ids = BTreeSet::new();
    for (prefix, folder, files) in [("win.", "windows", WINDOWS), ("mac.", "macos", MACOS), ("linux.", "linux", LINUX)] {
        for (name, text) in files {
            let rule = Rule::parse(name, text).unwrap();
            assert!(rule.id.starts_with(prefix) && ids.insert(rule.id.clone()), "{}", rule.id);
            assert_eq!(rule.on_by_default, rule.category != Category::DeveloperCache, "{}", rule.id);
            let class = if PROVEN.contains(&&*rule.id) { Class::Safe } else { Class::Review };
            assert_eq!(rule.class, class, "{}", rule.id);
        }
        let on_disk = std::fs::read_dir(format!("{}/../../rules/{folder}", env!("CARGO_MANIFEST_DIR"))).unwrap().count();
        assert_eq!(on_disk, files.len(), "a rule file of {folder} is not built in");
    }
}

#[test]
fn bad_rules_are_refused() {
    let good = "[rule]\nid='a'\nname='A'\ncategory='logs'\nclass='SAFE'\nreason='r'\neffect='e'\nsource='https://x'\n[[location]]\nbase='Home'\npath='a/b'\n";
    assert!(Rule::parse("x", good).is_ok());
    let temporary = good.replace("base='Home'\npath='a/b'", "base='Temp'\npath=''");
    assert!(Rule::parse("x", &format!("{temporary}min_age_hours=24\n")).is_ok());
    assert!(Rule::parse("x", &format!("{temporary}min_age_hours=23\n")).is_err());
    for (from, to) in [
        ("path='a/b'", "path=''"),
        ("path='a/b'", "path='../x'"),
        ("path='a/b'", "path='/etc'"),
        ("path='a/b'", "path='a//b'"),
        ("path='a/b'", "path='a/*'"),
        ("path='a/b'", "path='C:/x'"),
        ("path='a/b'", "path='a\\b'"),
        ("path='a/b'", "path='{user}/b'"),
        ("path='a/b'", "path='{profile}/b'"),
        ("path='a/b'", "path='a/{profile}'\nprofile=['*']"),
        ("path='a/b'", "path='{profile}/{profile}/b'\nprofile=['*']"),
        ("path='a/b'", "path='a/b'\nprofile=['*']"),
        ("base='Home'", "base='C:'"),
        ("base='Home'\npath='a/b'", "base='Temp'\npath=''"),
        ("class='SAFE'", "class='RESTRICTED'"),
        ("class='SAFE'", "class='safe'"),
        ("source='https://x'", "source='me'"),
        ("reason='r'", "reason=' '"),
        ("name='A'", "name='A'\nextra=1"),
        ("category='logs'", "category='junk'"),
        ("[[location]]\nbase='Home'\npath='a/b'\n", ""),
    ] {
        let bad = good.replace(from, to);
        assert_ne!(bad, good, "{to}");
        assert!(Rule::parse("x", &bad).is_err(), "{to}");
    }
}

#[test]
fn a_rule_stops_for_running_programs_and_personal_data() {
    let world = World::new();
    let rules = built_in().unwrap();
    let chrome = rules.iter().find(|r| r.id.ends_with(".chrome.cache")).unwrap();
    let cache = place(&world, CASES[0].1[0]);
    make(&world, CASES[0].1[0]);
    if cfg!(windows) {
        make(&world, "LocalAppData:Google/Chrome/User Data/Default/Preferences");
    }
    let look = |policy: &Policy| quick_scan(&[chrome], &world.places, policy, &Exclusions::default(), &Control::default()).found.remove(0).refused;
    assert_eq!(look(&Policy::new(&world.places, false).with_running(&["x"])), None);
    let open = Policy::new(&world.places, false).with_running(&["chrome", "chrome.exe", "Google Chrome"]);
    assert!(matches!(look(&open), Some(Reason::Running(_))));
    world.file(cache.with_file_name("Login Data"), b"x");
    assert_eq!(look(&Policy::new(&world.places, false).with_running(&["x"])), Some(Reason::SensitiveName));
}

#[test]
fn exclusions_apply_to_rules() {
    let world = World::new();
    let file = make(&world, "Temp:a/b/old");
    make(&world, "Temp:old");
    make(&world, "Temp:new");
    let rules = built_in().unwrap();
    let temp = rules.iter().find(|r| r.id.ends_with(".temp")).unwrap();
    let policy = Policy::new(&world.places, false).with_running(&["x"]);
    let except = Exclusions::new([file.parent().unwrap().to_path_buf()], []);
    let quick = quick_scan(&[temp], &world.places, &policy, &except, &Control::default());
    assert_eq!(quick.found.iter().map(|f| f.items.len()).sum::<usize>(), 1);
    assert_eq!(quick.found.iter().map(|f| f.recent).sum::<u64>(), 1, "new files are counted and stay");
}

/// SAF-01: every kind of look leaves each file, its content and its times as they were.
#[test]
fn looking_changes_nothing() {
    use phclean_core::duplicates::{Options, find};
    use phclean_core::scan::scan;
    let world = World::new();
    for n in ["Pictures/a", "Pictures/b", "Downloads/c"] {
        world.old_file(world.home(n), b"the same", 40);
    }
    make(&world, "Temp:old");
    fn all(folder: &std::path::Path, found: &mut Vec<(PathBuf, Vec<u8>, std::time::SystemTime, bool)>) {
        for e in std::fs::read_dir(folder).unwrap() {
            let e = e.unwrap();
            // Asks the item itself. The listing of a folder on Windows can hold older times.
            let m = std::fs::metadata(e.path()).unwrap();
            found.push((e.path(), if m.is_file() { std::fs::read(e.path()).unwrap() } else { vec![] }, m.modified().unwrap(), m.permissions().readonly()));
            if m.is_dir() {
                all(&e.path(), found);
            }
        }
        found.sort();
    }
    let look = || {
        let mut found = Vec::new();
        all(&world.places.root, &mut found);
        found
    };
    let before = look();
    let policy = Policy::new(&world.places, false).with_running(&["x"]);
    let rules = built_in().unwrap();
    let quick = quick_scan(&rules.iter().collect::<Vec<_>>(), &world.places, &policy, &Exclusions::default(), &Control::default());
    // Reading the files above made them "just used" for the rules, so only the look counts here, not what is found.
    assert!(quick.scan.tree.len() > 1);
    let deep = scan(std::slice::from_ref(&world.places.home), &Exclusions::default(), &Control::default());
    let options = Options { min_size: 1, readers: 2, always_keep: vec![], passing: vec![] };
    assert_eq!(find(&deep.tree, &policy, &options, &Control::default()).groups.len(), 1);
    assert_eq!(look(), before);
}
