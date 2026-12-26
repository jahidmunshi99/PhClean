use std::collections::BTreeMap;
use std::path::PathBuf;

/// Folders that cleaning rules may start from. A rule never names a drive or a full path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Base {
    Home,
    // Windows
    LocalAppData,
    LocalLowAppData,
    RoamingAppData,
    // macOS
    Caches,
    Logs,
    Containers,
    // Linux
    Cache,
    State,
    Config,
    VarTmp,
    // All systems
    Temp,
}

/// Where this system keeps things for this user. Reported by the system, not guessed from names where it can be asked.
#[derive(Clone, Debug)]
pub struct Places {
    /// `/`, or the drive that holds Windows. Tests use a made-up system in a marked folder.
    pub root: PathBuf,
    pub home: PathBuf,
    pub bases: BTreeMap<Base, PathBuf>,
    /// Documents, Desktop, Downloads, Pictures, Music, Videos and cloud folders.
    pub personal: Vec<PathBuf>,
    /// Downloads, once more. The suggestion which duplicate to keep needs it.
    pub downloads: Vec<PathBuf>,
    /// Folders of Windows and of installed programs. Empty on other systems, where the policy knows them by name.
    pub system: Vec<PathBuf>,
    /// Programs that belong to this user only. They are inside the home folder.
    pub programs: Vec<PathBuf>,
    /// PhClean's own folder.
    pub own: PathBuf,
}

const PERSONAL: [&str; 9] = ["Documents", "Desktop", "Downloads", "Pictures", "Music", "Videos", "Movies", "Public", "Templates"];

impl Places {
    /// Asks the system. `None` if it does not even name a home folder.
    pub fn of_this_user() -> Option<Places> {
        let mut places = system()?;
        // The usual names stay protected, even if the user moved the real folders elsewhere.
        places.personal.extend(PERSONAL.iter().map(|n| places.home.join(n)));
        places.downloads.push(places.home.join("Downloads"));
        for list in [&mut places.personal, &mut places.downloads] {
            list.sort();
            list.dedup();
        }
        Some(places)
    }

    pub fn base(&self, base: Base) -> Option<&PathBuf> {
        self.bases.get(&base)
    }
}

#[cfg(windows)]
fn system() -> Option<Places> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::*;
    use windows::core::GUID;
    let ask = |id: &GUID| -> Option<PathBuf> {
        // SAFETY: Windows allocates the text, and it is freed after the copy.
        unsafe {
            let text = SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY, None).ok()?;
            let path = text.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(text.0 as *const _));
            path.filter(|p| p.is_absolute())
        }
    };
    let all = |ids: &[GUID]| ids.iter().filter_map(ask).collect::<Vec<_>>();
    let home = ask(&FOLDERID_Profile)?;
    let local = ask(&FOLDERID_LocalAppData)?;
    let windows = ask(&FOLDERID_Windows)?;
    let mut personal = all(&[
        FOLDERID_Documents,
        FOLDERID_Desktop,
        FOLDERID_Downloads,
        FOLDERID_Pictures,
        FOLDERID_Music,
        FOLDERID_Videos,
        FOLDERID_SkyDrive,
        FOLDERID_SavedGames,
        FOLDERID_Contacts,
        FOLDERID_Favorites,
        FOLDERID_Links,
    ]);
    personal.extend(["OneDrive", "OneDriveConsumer", "OneDriveCommercial"].iter().filter_map(std::env::var_os).map(PathBuf::from).filter(|p| p.is_absolute()));
    let mut bases = BTreeMap::from([(Base::Home, home.clone()), (Base::LocalAppData, local.clone()), (Base::Temp, local.join("Temp"))]);
    bases.extend(ask(&FOLDERID_LocalAppDataLow).map(|p| (Base::LocalLowAppData, p)));
    bases.extend(ask(&FOLDERID_RoamingAppData).map(|p| (Base::RoamingAppData, p)));
    Some(Places {
        root: windows.ancestors().last()?.to_path_buf(),
        bases,
        personal,
        downloads: all(&[FOLDERID_Downloads]),
        system: all(&[
            FOLDERID_Windows,
            FOLDERID_ProgramFiles,
            FOLDERID_ProgramFilesX64,
            FOLDERID_ProgramFilesX86,
            FOLDERID_ProgramData,
            FOLDERID_Public,
        ]),
        programs: all(&[FOLDERID_UserProgramFiles]),
        // Windows installs the program into "PhClean" beside it, and removes that folder with the program.
        own: local.join("PhClean Data"),
        home,
    })
}

#[cfg(target_os = "macos")]
fn system() -> Option<Places> {
    let home = std::env::home_dir().filter(|h| h.is_absolute())?;
    let library = home.join("Library");
    let mut bases = BTreeMap::from([
        (Base::Home, home.clone()),
        (Base::Caches, library.join("Caches")),
        (Base::Logs, library.join("Logs")),
        (Base::Containers, library.join("Containers")),
    ]);
    bases.extend(user_temp().map(|t| (Base::Temp, t)));
    Some(Places {
        root: "/".into(),
        bases,
        personal: vec![library.join("Mobile Documents"), library.join("CloudStorage")],
        downloads: Vec::new(),
        system: Vec::new(),
        programs: Vec::new(),
        own: library.join("Application Support/PhClean"),
        home,
    })
}

/// The user's own temporary folder. Asked from the system, because TMPDIR can be set to anything.
#[cfg(target_os = "macos")]
fn user_temp() -> Option<PathBuf> {
    use std::ffi::{OsStr, c_char, c_int};
    use std::os::unix::ffi::OsStrExt;
    const USER_TEMP_DIR: c_int = 65537;
    unsafe extern "C" {
        fn confstr(name: c_int, buffer: *mut c_char, size: usize) -> usize;
    }
    let mut buffer = [0u8; 1024];
    // SAFETY: the size is the real size of the buffer.
    let n = unsafe { confstr(USER_TEMP_DIR, buffer.as_mut_ptr().cast(), buffer.len()) };
    if n == 0 || n > buffer.len() {
        return None;
    }
    // /var is a link to /private/var. PhClean follows no links, so it needs the real place.
    std::fs::canonicalize(OsStr::from_bytes(&buffer[..n - 1])).ok()
}

#[cfg(target_os = "linux")]
fn system() -> Option<Places> {
    let home = std::env::home_dir().filter(|h| h.is_absolute())?;
    let xdg = |name: &str, usual: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(usual));
    let config = xdg("XDG_CONFIG_HOME", ".config");
    let named = std::fs::read_to_string(config.join("user-dirs.dirs")).unwrap_or_default();
    let personal = user_dirs(&named, &home);
    Some(Places {
        root: "/".into(),
        bases: BTreeMap::from([
            (Base::Home, home.clone()),
            (Base::Cache, xdg("XDG_CACHE_HOME", ".cache")),
            (Base::State, xdg("XDG_STATE_HOME", ".local/state")),
            (Base::Config, config),
            (Base::Temp, "/tmp".into()),
            (Base::VarTmp, "/var/tmp".into()),
        ]),
        downloads: personal.iter().filter(|(k, _)| k == "XDG_DOWNLOAD_DIR").map(|(_, p)| p.clone()).collect(),
        personal: personal.into_iter().map(|(_, p)| p).collect(),
        system: Vec::new(),
        programs: Vec::new(),
        own: xdg("XDG_DATA_HOME", ".local/share").join("phclean"),
        home,
    })
}

/// Reads the file in which Linux desktops name the personal folders. A folder set to the home folder itself means "none".
#[cfg(any(target_os = "linux", all(unix, test)))]
fn user_dirs(text: &str, home: &std::path::Path) -> Vec<(String, PathBuf)> {
    text.lines()
        .filter_map(|line| {
            let (key, value) = line.trim().split_once('=')?;
            let value = value.trim().strip_prefix('"')?.strip_suffix('"')?.replace("\\\"", "\"");
            let path = match value.strip_prefix("$HOME") {
                Some(rest) => home.join(rest.trim_start_matches('/')),
                None => PathBuf::from(value),
            };
            (key.starts_with("XDG_") && path.is_absolute() && path != home).then(|| (key.to_owned(), path))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_computer_names_its_places() {
        let p = Places::of_this_user().unwrap();
        assert!(p.home.is_absolute() && p.own.starts_with(&p.home));
        assert!(p.bases.contains_key(&Base::Temp));
        assert!(p.personal.contains(&p.home.join("Documents")));
        // The policy trusts no home folder that holds a part of the system, and then nothing can be cleaned.
        assert!(p.system.iter().all(|s| !s.starts_with(&p.home)), "{:?}", p.system);
    }

    #[cfg(unix)]
    #[test]
    fn reads_moved_personal_folders() {
        let text = "# comment\nXDG_DOWNLOAD_DIR=\"/data/Heruntergeladen\"\nXDG_MUSIC_DIR=\"$HOME/Musik\"\nXDG_DESKTOP_DIR=\"$HOME/\"\nbroken\nXDG_X=y\n";
        let found = user_dirs(text, std::path::Path::new("/home/me"));
        assert_eq!(found, [("XDG_DOWNLOAD_DIR".into(), "/data/Heruntergeladen".into()), ("XDG_MUSIC_DIR".into(), "/home/me/Musik".into())]);
    }
}
