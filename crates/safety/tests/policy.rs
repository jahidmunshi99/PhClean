//! Every protected place, every refusal and every exception, on a made-up computer.
#![allow(clippy::disallowed_methods)]

use phclean_platform::Base;
use phclean_safety::*;
use phclean_testkit::*;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The written policy and the program must carry the same number. It is saved with each cleaning.
#[test]
fn the_number_of_the_policy_is_the_written_one() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/architecture/CLEANING_SAFETY_POLICY.md")).unwrap();
    assert!(text.contains(&format!("**Policy version:** {POLICY_VERSION} ")), "the number in the document differs from {POLICY_VERSION}");
}

fn rule(folder: &Path) -> Tool {
    Tool::Rule(scope(folder))
}

fn scope(folder: &Path) -> Scope {
    Scope { rule: "test".into(), folder: folder.into(), class: Class::Safe, not_running: vec![], min_age: Duration::ZERO, requires: vec![] }
}

fn verdict(policy: &Policy, path: &Path, tool: &Tool) -> Result<(), Reason> {
    policy.judge(path, &snapshot(path), tool, Method::Trash).map(drop)
}

struct Test {
    world: World,
    policy: Policy,
}

fn test() -> Test {
    let world = World::new();
    let policy = Policy::new(&world.places, false).with_running(&["something"]);
    Test { world, policy }
}

/// The browser profile of this system that also holds the cache on Windows.
fn chrome(world: &World) -> PathBuf {
    if cfg!(windows) {
        world.cache().join("Google/Chrome/User Data/Default")
    } else if cfg!(target_os = "macos") {
        world.home("Library/Application Support/Google/Chrome/Default")
    } else {
        world.home(".config/google-chrome/Default")
    }
    .components()
    .collect()
}

#[test]
fn a_cache_file_may_go() {
    let t = test();
    let folder = t.world.cache().join("app");
    let file = t.world.file(folder.join("deep/er/a"), b"x");
    let tool = rule(&folder);
    let allowed = t.policy.judge(&file, &snapshot(&file), &tool, Method::Trash).ok().unwrap();
    assert_eq!((allowed.path(), allowed.name(), allowed.method()), (file.as_path(), file.file_name().unwrap(), Method::Trash));
    assert_eq!(*allowed.snapshot(), snapshot(&file));
    assert!(allowed.folder().look(allowed.name()).is_ok());
    assert!(t.policy.judge(&file, &snapshot(&file), &tool, Method::Delete).is_ok());
    assert_eq!(t.policy.check_folder(&folder, &tool), Ok(()));
    assert_eq!(t.policy.check_folder(&t.world.places.own, &Tool::Picked), Err(Reason::PhClean));
}

#[test]
fn protected_places_refuse_every_tool() {
    let t = test();
    let (root, home) = (t.world.places.root.clone(), t.world.places.home.clone());
    let mut cases: Vec<(PathBuf, Reason)> = Vec::new();
    let mut add = |base: &Path, names: &[&str], reason: Reason| cases.extend(names.iter().map(|n| (base.join(n), reason.clone())));
    add(&home, &[".ssh", ".gnupg", "sub/.ssh", "Library/Keychains", ".local/share/keyrings", ".password-store"], Reason::Credentials);
    add(&home, &[".Trash", ".Trash-1000", "$RECYCLE.BIN"], Reason::Trash);
    add(&home, &[".phclean-staging-1"], Reason::PhClean);
    add(&t.world.places.programs[0], &["", "An app"], Reason::Programs);
    add(&t.world.places.own, &["", "staging"], Reason::PhClean);
    add(home.parent().unwrap(), &["other/Documents", "Shared"], Reason::OtherPerson);
    add(&chrome(&t.world), &["", "Cache", "Local Storage"], Reason::Profile);
    if cfg!(windows) {
        add(&root, &["Windows", "Windows/WinSxS", "Windows/Installer", "Windows/System32", "Windows/Temp"], Reason::System);
        add(&root, &["Program Files", "Program Files (x86)", "ProgramData", "Boot", "Recovery", "System Volume Information"], Reason::System);
        add(&home, &["AppData/Local/Programs", "AppData/Local/Microsoft/WindowsApps"], Reason::Programs);
        add(&home, &["AppData/Roaming/Microsoft/Protect", "AppData/Local/Microsoft/Credentials", "AppData/Roaming/Microsoft/Crypto"], Reason::Credentials);
        let profiles = ["AppData/Roaming/Mozilla/Firefox/Profiles/x", "AppData/Roaming/Thunderbird", "AppData/Local/Microsoft/Edge/User Data"];
        add(&home, &profiles, Reason::Profile);
    } else if cfg!(target_os = "macos") {
        add(&root, &["System", "usr", "usr/local", "bin", "sbin", "Library/Caches", "private/var/db", "private/var/folders/ab/cd/C", "opt"], Reason::System);
        add(&root, &["Applications/A.app"], Reason::Programs);
        add(&home, &["Applications"], Reason::Programs);
        let profiles =
            ["Library/Application Support/Firefox/Profiles/x", "Library/Safari", "Library/Mail", "Library/Containers/com.apple.Safari/Data/Library/Safari"];
        add(&home, &profiles, Reason::Profile);
    } else {
        add(&root, &["boot", "etc", "usr/share", "bin", "sbin", "lib", "lib64", "var/log", "dev", "proc", "sys", "run", "opt", "snap"], Reason::System);
        add(&home, &[".local/bin", ".var/app/x/cache", "snap/x", ".local/share/flatpak"], Reason::Programs);
        add(&home, &[".mozilla/firefox/x", ".config/mozilla/firefox/x", ".config/chromium", ".thunderbird/x"], Reason::Profile);
    }
    for (folder, reason) in cases {
        let folder: PathBuf = folder.components().collect();
        let file = t.world.file(folder.join("file.bin"), b"x");
        assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Err(reason.clone()), "picked {}", file.display());
        assert_eq!(verdict(&t.policy, &file, &rule(&folder)), Err(reason.clone()), "rule {}", file.display());
        assert_eq!(t.policy.check_scope(&scope(&folder)), Err(reason), "scope {}", folder.display());
    }
}

/// The places are protected before they exist, and also when the folder number is unknown: by their names, in any case.
#[test]
fn names_protect_without_numbers() {
    let t = test();
    let folder = if cfg!(windows) { "appdata/roaming/THUNDERBIRD" } else { ".SSH" };
    let file = t.world.file(t.world.places.home.join(folder).components().collect::<PathBuf>().join("a"), b"x");
    assert!(matches!(verdict(&t.policy, &file, &Tool::Picked), Err(Reason::Credentials | Reason::Profile)));
}

/// The number protects a folder even when its name says nothing.
#[test]
fn numbers_protect_moved_folders() {
    let world = World::new();
    let file = world.file(world.home("Documents/letter"), b"x");
    let policy = Policy::new(&world.places, false).with_running(&["x"]);
    let moved = world.cache().join("innocent");
    std::fs::rename(world.home("Documents"), &moved).unwrap();
    let file = moved.join(file.file_name().unwrap());
    assert_eq!(verdict(&policy, &file, &rule(&moved)), Err(Reason::Personal));
}

#[test]
fn a_linked_personal_folder_is_protected_at_its_real_place() {
    let world = World::new();
    let real = world.area.dir(world.places.root.join("data/papers")).unwrap();
    std::fs::remove_dir(world.home("Documents")).unwrap();
    link_dir(&real, &world.home("Documents")).unwrap();
    let policy = Policy::new(&world.places, false).with_running(&["x"]);
    let file = world.file(real.join("letter"), b"x");
    assert_eq!(verdict(&policy, &file, &rule(&real)), Err(Reason::Personal));
    // The way through the link itself is never taken.
    let through = world.home("Documents").join("letter");
    assert_eq!(policy.judge(&through, &snapshot(&file), &Tool::Picked, Method::Trash).err(), Some(Reason::Link));
}

#[test]
fn personal_places() {
    let t = test();
    for folder in ["Documents/taxes", "Desktop", "Downloads", "Pictures/2026", "OneDrive - Company/x", "Dropbox", "Google Drive"] {
        let folder: PathBuf = t.world.home(folder).components().collect();
        let file = t.world.file(folder.join("a.bin"), b"x");
        assert_eq!(verdict(&t.policy, &file, &rule(&folder)), Err(Reason::Personal), "{}", file.display());
        assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Ok(()), "{}", file.display());
        // D-7: only to the Trash.
        assert_eq!(t.policy.judge(&file, &snapshot(&file), &Tool::Picked, Method::Delete).err(), Some(Reason::NotForDeletion));
    }
}

/// Two equal files in the folders of apps are both needed: each app looks for its own.
#[test]
fn picked_files_never_come_from_the_folders_of_apps() {
    let t = test();
    let mut folders = vec![
        t.world.cache().join("app"),
        t.world.home(".vscode/extensions/x"),
        t.world.home(".config/app"),
        t.world.home(".wine/drive_c"),
        // Parts of one document or program, also in personal folders.
        t.world.home("Pictures/Photos Library.photoslibrary/originals/A"),
        t.world.home("stuff/Editor.APP/Contents"),
        t.world.home("Documents/Machine.utm/Data"),
    ];
    folders.extend(t.world.places.bases.iter().filter(|(b, _)| !matches!(b, Base::Home | Base::Temp | Base::VarTmp)).map(|(_, p)| p.join("app")));
    if cfg!(windows) {
        folders.push(t.world.home("AppData/Other"));
    }
    if cfg!(target_os = "macos") {
        folders.push(t.world.home("Library/Application Support/app"));
    }
    for folder in folders {
        let folder: PathBuf = folder.components().collect();
        let file = t.world.file(folder.join("data.bin"), b"x");
        assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Err(Reason::AppData), "{}", file.display());
        assert_eq!(t.policy.check_folder(&folder, &Tool::Picked), Err(Reason::AppData), "{}", folder.display());
    }
    // Files directly in the home folder that belong to programs.
    for name in [".bashrc", ".gitconfig", "NTUSER.DAT"] {
        let file = t.world.file(t.world.home(name), b"x");
        assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Err(Reason::AppData), "{name}");
    }
    // The same names elsewhere, and plain files, belong to the user.
    for name in ["film.mkv", "stuff/.hidden", "Documents/.old/letter", "stuff/app/a.bin"] {
        let file = t.world.file(t.world.home(name).components().collect::<PathBuf>(), b"x");
        assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Ok(()), "{name}");
    }
    let file = t.world.file(t.world.places.base(Base::Temp).unwrap().join("old").join("a"), b"x");
    assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Ok(()));
}

/// A cloud folder of a Mac is inside the Library. It is personal all the same.
#[test]
fn personal_folders_inside_the_folders_of_apps() {
    let world = World::new();
    let cloud = world.cache().join("cloud");
    let file = world.file(cloud.join("letter"), b"x");
    let mut places = world.places.clone();
    places.personal.push(cloud);
    assert_eq!(verdict(&Policy::new(&places, false).with_running(&["x"]), &file, &Tool::Picked), Ok(()));
}

#[test]
fn projects() {
    for marker in [
        ".git/HEAD",
        ".hg/x",
        ".svn/x",
        "package.json",
        "Cargo.toml",
        "pyproject.toml",
        "go.mod",
        "pom.xml",
        "build.gradle",
        "A.sln",
        "b.xcodeproj/x",
        "CMakeLists.txt",
    ] {
        let t = test();
        let project = t.world.home("work/thing");
        t.world.file(project.join(marker).components().collect::<PathBuf>(), b"x");
        let file = t.world.file(project.join("cache").join("sub").join("a"), b"x");
        assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Err(Reason::Project), "{marker}");
        assert_eq!(verdict(&t.policy, &file, &rule(&project.join("cache"))), Err(Reason::Project), "{marker}");
    }
}

#[test]
fn what_is_not_a_project() {
    let t = test();
    // Directly in the home folder.
    t.world.file(t.world.home("package.json"), b"{}");
    t.world.file(t.world.home(".git").join("HEAD"), b"x");
    // Copies of projects inside a cache.
    let cache = t.world.cache().join("downloads");
    t.world.file(cache.join("Cargo.toml"), b"");
    let file = t.world.file(cache.join("lib").join("a"), b"x");
    t.world.file(cache.join("lib").join("package.json"), b"x");
    assert_eq!(verdict(&t.policy, &file, &rule(&cache)), Ok(()));
    assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Err(Reason::AppData));
    // A name that is only the ending is not a project file.
    let file = t.world.file(t.world.home("plain").join(".sln"), b"x");
    assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Ok(()));
}

#[test]
fn temporary_folders_inside_protected_ones() {
    let t = test();
    for base in [Base::Temp, Base::VarTmp] {
        let Some(folder) = t.world.places.base(base) else { continue };
        let file = t.world.file(folder.join("old").join("a"), b"x");
        assert_eq!(verdict(&t.policy, &file, &rule(folder)), Ok(()), "{base:?}");
        let secret = t.world.file(folder.join(".gnupg").join("a"), b"x");
        assert_eq!(verdict(&t.policy, &secret, &rule(folder)), Err(Reason::Credentials));
    }
}

#[test]
fn rules_stay_in_their_place() {
    let t = test();
    let folder = t.world.cache().join("app");
    let file = t.world.file(t.world.cache().join("app2").join("a"), b"x");
    t.world.file(folder.join("a"), b"x");
    assert_eq!(verdict(&t.policy, &file, &rule(&folder)), Err(Reason::OutsideRule));
    // Folders that hold protected places are too wide.
    let mut wide = vec![t.world.places.home.clone()];
    if !cfg!(target_os = "linux") {
        wide.push(t.world.home(if cfg!(windows) { "AppData" } else { "Library" }));
        wide.push(t.world.cache().parent().unwrap().to_path_buf());
    } else {
        wide.push(t.world.home(".local"));
    }
    for folder in wide {
        assert_eq!(t.policy.check_scope(&scope(&folder)), Err(Reason::RuleTooWide), "{}", folder.display());
    }
    assert!(t.policy.check_scope(&scope(&t.world.places.root)).is_err());
}

#[test]
fn classes_and_methods() {
    let t = test();
    let folder = t.world.cache().join("app");
    let file = t.world.file(folder.join("a"), b"x");
    let judge = |class, method| {
        let tool = Tool::Rule(Scope { class, ..scope(&folder) });
        t.policy.judge(&file, &snapshot(&file), &tool, method).err()
    };
    assert_eq!(judge(Class::Safe, Method::Trash), None);
    assert_eq!(judge(Class::Safe, Method::Delete), None);
    assert_eq!(judge(Class::Review, Method::Trash), None);
    assert_eq!(judge(Class::Review, Method::Delete), Some(Reason::NotForDeletion));
    for method in [Method::Trash, Method::Delete] {
        assert_eq!(judge(Class::Restricted, method), Some(Reason::Class));
        assert_eq!(judge(Class::Protected, method), Some(Reason::Class));
    }
}

#[test]
fn the_exception_for_browser_caches() {
    let t = test();
    let profile = chrome(&t.world);
    t.world.file(profile.join("Preferences"), b"{}");
    let cookies = t.world.file(profile.join("Cookies"), b"x");
    let file = t.world.file(profile.join("Cache").join("Cache_Data").join("f_1"), b"x");
    let good = Scope { requires: vec!["Preferences".into()], not_running: vec!["chrome.exe".into()], ..scope(&profile.join("Cache")) };
    let judge = |policy: &Policy, scope: &Scope, path: &Path| verdict(policy, path, &Tool::Rule(scope.clone()));
    assert_eq!(judge(&t.policy, &good, &file), Ok(()));
    // 1. Only the exact cache folders.
    assert_eq!(judge(&t.policy, &Scope { folder: profile.clone(), ..good.clone() }, &file), Err(Reason::Profile));
    assert_eq!(judge(&t.policy, &Scope { folder: profile.join("Cache").join("Cache_Data"), ..good.clone() }, &file), Err(Reason::Profile));
    assert_eq!(judge(&t.policy, &good, &cookies), Err(Reason::OutsideRule));
    let storage = t.world.file(profile.join("Local Storage").join("x"), b"x");
    assert_eq!(judge(&t.policy, &Scope { folder: profile.join("Local Storage"), ..good.clone() }, &storage), Err(Reason::Profile));
    // 2. The browser must be closed, and the rule must say which browser that is.
    let open = Policy::new(&t.world.places, false).with_running(&["Chrome.EXE"]);
    assert_eq!(judge(&open, &good, &file), Err(Reason::Running("chrome.exe".into())));
    let blind = Policy::new(&t.world.places, false).with_running(&[]);
    assert_eq!(judge(&blind, &good, &file), Err(Reason::RunningUnknown));
    assert_eq!(judge(&t.policy, &Scope { not_running: vec![], ..good.clone() }, &file), Err(Reason::Profile));
    // 3. The layout must be proven.
    assert_eq!(judge(&t.policy, &Scope { requires: vec![], ..good.clone() }, &file), Err(Reason::Profile));
    assert_eq!(judge(&t.policy, &Scope { requires: vec!["prefs.js".into()], ..good.clone() }, &file), Err(Reason::LayoutUnknown));
    // 4. No file with a sensitive name.
    let hidden = t.world.file(profile.join("Cache").join("Login Data"), b"x");
    assert_eq!(judge(&t.policy, &good, &hidden), Err(Reason::SensitiveName));
    let below = t.world.file(profile.join("Cache").join("Sessions").join("x"), b"x");
    assert_eq!(judge(&t.policy, &good, &below), Err(Reason::SensitiveName));
    // Other tools have no exception.
    assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Err(Reason::Profile));
}

#[test]
fn only_unchanged_regular_files() {
    let t = test();
    let folder = t.world.cache().join("app");
    let tool = rule(&folder);
    let file = t.world.file(folder.join("a"), b"one");
    let planned = snapshot(&file);
    let judge = |path: &Path, planned: &phclean_platform::Snapshot| t.policy.judge(path, planned, &tool, Method::Trash).err();
    assert_eq!(judge(&file, &planned), None);

    age(&file, 3);
    assert_eq!(judge(&file, &planned), Some(Reason::Changed), "time");
    std::fs::write(&file, b"longer").unwrap();
    std::fs::File::options().write(true).open(&file).unwrap().set_modified(std::time::UNIX_EPOCH + Duration::from_nanos(planned.modified as u64)).unwrap();
    assert_eq!(judge(&file, &planned), Some(Reason::Changed), "size");
    let other = t.world.file(folder.join("b"), b"one");
    let mut fake = snapshot(&other);
    fake.identity = planned.identity;
    assert_eq!(judge(&other, &fake), Some(Reason::Changed), "identity");
    std::fs::remove_file(&file).unwrap();
    assert_eq!(judge(&file, &planned), Some(Reason::Problem(phclean_platform::Problem::NotFound)), "gone");

    let sub = t.world.area.dir(folder.join("sub")).unwrap();
    assert_eq!(judge(&sub, &snapshot(&sub)), Some(Reason::NotAFile));
    let link = folder.join("link");
    link_dir(&sub, &link).unwrap();
    assert_eq!(judge(&link, &snapshot(&link)), Some(Reason::Link));
    assert_eq!(judge(&link.join("a"), &planned), Some(Reason::Link));
    assert_eq!(judge(&folder.join(".trash"), &planned), Some(Reason::Trash));
    if cfg!(windows) {
        assert_eq!(judge(&folder.join("NUL"), &planned), Some(Reason::UnclearName));
        assert_eq!(judge(&folder.join("a. ").join("x"), &planned), Some(Reason::UnclearName));
    }
    #[cfg(unix)]
    {
        let socket = folder.join("s");
        let _s = std::os::unix::net::UnixListener::bind(std::env::temp_dir().join(format!("s{}", std::process::id())));
        let _ = std::fs::rename(std::env::temp_dir().join(format!("s{}", std::process::id())), &socket);
        assert_eq!(judge(&socket, &snapshot(&socket)), Some(Reason::NotAFile));
    }
}

#[test]
fn recent_open_and_locked_files_stay() {
    let t = test();
    let folder = t.world.places.base(Base::Temp).unwrap().clone();
    let tool = Tool::Rule(Scope { min_age: Duration::from_secs(7 * 86_400), ..scope(&folder) });
    let new = t.world.old_file(folder.join("new"), b"x", 6);
    let old = t.world.old_file(folder.join("old"), b"x", 8);
    let future = t.world.file(folder.join("future"), b"x");
    std::fs::File::options().write(true).open(&future).unwrap().set_modified(std::time::SystemTime::now() + Duration::from_secs(9 * 86_400)).unwrap();
    assert_eq!(verdict(&t.policy, &new, &tool), Err(Reason::Recent));
    assert_eq!(verdict(&t.policy, &old, &tool), Ok(()));
    assert_eq!(verdict(&t.policy, &future, &tool), Err(Reason::Recent));
    #[cfg(unix)]
    {
        let held = std::fs::File::open(&old).unwrap();
        held.lock().unwrap();
        assert_eq!(verdict(&t.policy, &old, &tool), Err(Reason::InUse));
        drop(held);
    }
    #[cfg(target_os = "linux")]
    {
        // Another program that has the file open, without a lock.
        let mut holder = std::process::Command::new("sleep").arg("60").stdin(std::fs::File::open(&old).unwrap()).spawn().unwrap();
        std::thread::sleep(Duration::from_millis(1100));
        assert_eq!(verdict(&t.policy, &old, &Tool::Picked), Err(Reason::InUse));
        holder.kill().unwrap();
        holder.wait().unwrap();
        std::thread::sleep(Duration::from_millis(1100));
        assert_eq!(verdict(&t.policy, &old, &Tool::Picked), Ok(()));
    }
}

/// A folder that passed the check is checked again when time has passed.
#[test]
fn an_old_check_is_repeated() {
    let t = test();
    let folder = t.world.home("stuff");
    let file = t.world.file(folder.join("a"), b"x");
    let planned = snapshot(&file);
    let mut place = t.policy.place(&folder, &Tool::Picked).ok().unwrap();
    assert!(place.judge("a".as_ref(), &planned, Method::Trash).is_ok());
    t.world.file(folder.join("Cargo.toml"), b"");
    std::thread::sleep(Duration::from_millis(1100));
    assert_eq!(place.judge("a".as_ref(), &planned, Method::Trash).err(), Some(Reason::Project));
}

#[test]
fn administrators_and_unknown_homes_get_nothing() {
    let world = World::new();
    let file = world.file(world.cache().join("app").join("a"), b"x");
    let admin = Policy::new(&world.places, true);
    assert!(admin.is_administrator() && !Policy::new(&world.places, false).is_administrator());
    assert_eq!(verdict(&admin, &file, &Tool::Picked), Err(Reason::Administrator));
    assert_eq!(admin.may_return(file.parent().unwrap()).err(), Some(Reason::Administrator));
    let mut places = world.places.clone();
    places.home = world.places.root.join("nobody");
    assert_eq!(verdict(&Policy::new(&places, false), &file, &Tool::Picked), Err(Reason::HomeUnknown));
    // A home folder that holds the system is a wrong answer.
    places.home = world.places.root.clone();
    assert_eq!(verdict(&Policy::new(&places, false), &file, &Tool::Picked), Err(Reason::HomeUnknown));
}

#[test]
fn putting_back() {
    let t = test();
    let ok = [t.world.home("Documents"), t.world.cache(), t.world.area.dir(chrome(&t.world).join("Cache").join("x")).unwrap()];
    for folder in ok {
        let back = t.policy.may_return(&folder).ok().unwrap();
        assert_eq!(back.path(), folder);
        assert!(back.folder().identity().is_ok());
    }
    t.world.area.dir(t.world.home(".ssh")).unwrap();
    assert_eq!(t.policy.may_return(&t.world.home(".ssh")).err(), Some(Reason::Credentials));
    assert_eq!(t.policy.may_return(&chrome(&t.world)).err(), Some(Reason::Profile));
    assert_eq!(t.policy.may_return(&t.world.places.own).err(), Some(Reason::PhClean));
    assert_eq!(t.policy.may_return(t.world.home("other").parent().unwrap().parent().unwrap()).err(), Some(Reason::OtherPerson));
    link_dir(&t.world.home("Documents"), &t.world.home("link")).unwrap();
    assert_eq!(t.policy.may_return(&t.world.home("link")).err(), Some(Reason::Link));
}

/// Only a cache folder inside the profile is an exception, not one that holds the profile.
#[cfg(target_os = "linux")]
#[test]
fn a_profile_below_a_folder_named_cache_stays_protected() {
    let mut world = World::new();
    let config = world.area.dir(world.home("Cache")).unwrap();
    world.places.bases.insert(Base::Config, config.clone());
    let profile = world.area.dir(config.join("google-chrome")).unwrap();
    let policy = Policy::new(&world.places, false).with_running(&[]);
    assert_eq!(policy.may_return(&profile).err(), Some(Reason::Profile));
}

#[test]
fn every_reason_has_a_sentence_and_a_known_code() {
    use phclean_platform::Problem;
    for (reason, code) in [
        (Reason::Changed, "CHANGED"),
        (Reason::Link, "LINK"),
        (Reason::CloudOnly, "CLOUD_ONLY"),
        (Reason::UnclearName, "INVALID_PATH"),
        (Reason::Running("x".into()), "IN_USE"),
        (Reason::System, "REFUSED"),
        (Reason::Problem(Problem::Exists), "EXISTS"),
    ] {
        assert_eq!(reason.code(), code);
    }
    let known = ["ACCESS_DENIED", "IN_USE", "NOT_FOUND", "CHANGED", "REFUSED", "LINK", "CLOUD_ONLY", "DISK_FULL", "IO", "INVALID_PATH"];
    for r in [
        Reason::Changed,
        Reason::Link,
        Reason::CloudOnly,
        Reason::UnclearName,
        Reason::InUse,
        Reason::Running("x".into()),
        Reason::Project,
        Reason::from(Problem::Link),
        Reason::from(Problem::Changed),
        Reason::from(Problem::CloudOnly),
        Reason::from(Problem::InUse),
        Reason::from(Problem::InvalidName),
        Reason::from(Problem::NotFound),
        Reason::from(Problem::AccessDenied),
        Reason::from(Problem::System(5)),
    ] {
        assert!(known.contains(&r.code()), "{r:?} {}", r.code());
        assert!(r.to_string().len() > 5 && !r.to_string().contains("Problem"), "{r}");
    }
}

/// Snap and Flatpak keep the profile of a browser beside its cache.
#[cfg(target_os = "linux")]
#[test]
fn only_the_browser_cache_of_a_packed_app_is_open() {
    let t = test();
    let of = |folder: PathBuf| Scope { not_running: vec!["firefox".into()], ..scope(&folder) };
    for cache in ["snap/firefox/common/.cache/mozilla/firefox/ab.x/cache2", ".var/app/org.mozilla.firefox/cache/mozilla/firefox/ab.x/cache2"] {
        let folder = t.world.home(cache);
        let file = t.world.file(folder.join("entries/A"), b"x");
        assert_eq!(verdict(&t.policy, &file, &Tool::Rule(of(folder.clone()))), Ok(()), "{cache}");
        assert_eq!(verdict(&t.policy, &file, &rule(&folder)), Err(Reason::Programs), "nobody asks if it runs");
        let above = folder.parent().unwrap().to_path_buf();
        assert_eq!(verdict(&t.policy, &file, &Tool::Rule(of(above))), Err(Reason::Programs), "too wide");
        assert_eq!(verdict(&t.policy, &file, &Tool::Picked), Err(Reason::Programs));
        assert!(t.policy.may_return(&folder.join("entries")).is_ok());
    }
    for other in [
        "snap/firefox/common/.mozilla/firefox/ab.x/cache2",
        "snap/firefox/12/.cache/cache2",
        "snap/firefox/common/cache2",
        ".var/app/org.mozilla.firefox/config/cache2",
        ".var/app/org.mozilla.firefox/data/Cache",
    ] {
        let folder = t.world.home(other);
        let file = t.world.file(folder.join("A"), b"x");
        assert_eq!(verdict(&t.policy, &file, &Tool::Rule(of(folder.clone()))), Err(Reason::Programs), "{other}");
        assert_eq!(t.policy.may_return(&folder).err(), Some(Reason::Programs), "{other}");
    }
}
