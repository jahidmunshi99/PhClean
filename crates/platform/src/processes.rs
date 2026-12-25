use crate::Identity;
use std::collections::HashSet;

/// The names of all programs that ran at one moment.
#[derive(Clone, Debug, Default)]
pub struct Running {
    names: HashSet<String>,
}

impl Running {
    pub fn now() -> Running {
        use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
        // No answer leaves the list empty.
        let Ok(mut system) = System::new() else { return Running::default() };
        system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_exe(UpdateKind::Always));
        let mut names = HashSet::new();
        for p in system.processes().values() {
            names.insert(p.name().to_string_lossy().to_lowercase());
            // Linux cuts the first name after 15 letters.
            if let Some(file) = p.exe().and_then(|e| e.file_name()) {
                names.insert(file.to_string_lossy().to_lowercase());
            }
        }
        Running { names }
    }

    /// For tests.
    pub fn made_up(names: &[&str]) -> Running {
        Running { names: names.iter().map(|n| n.to_lowercase()).collect() }
    }

    pub fn has(&self, name: &str) -> bool {
        self.names.contains(&name.to_lowercase())
    }

    /// An empty list means that the system gave no answer. This program itself always runs.
    pub fn is_known(&self) -> bool {
        !self.names.is_empty()
    }
}

/// Files that the user's other programs have open. `None` where the system offers no such list.
pub fn open_files() -> Option<HashSet<Identity>> {
    #[cfg(target_os = "linux")]
    {
        let mut open = HashSet::new();
        let own = std::process::id().to_string();
        for process in std::fs::read_dir("/proc").ok()?.flatten() {
            let name = process.file_name();
            if name == *own || !name.as_encoded_bytes().iter().all(u8::is_ascii_digit) {
                continue;
            }
            // Other people's programs refuse this.
            let Ok(files) = std::fs::read_dir(process.path().join("fd")) else { continue };
            for file in files.flatten() {
                if let Ok(s) = rustix::fs::stat(file.path()) {
                    open.insert(Identity { volume: s.st_dev, number: s.st_ino.into() });
                }
            }
        }
        Some(open)
    }
    #[cfg(not(target_os = "linux"))]
    None
}

/// True if PhClean itself runs with administrator rights. It then only looks and never cleans.
pub fn is_administrator() -> bool {
    #[cfg(unix)]
    return rustix::process::geteuid().is_root();
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{CloseHandle, HANDLE};
        use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
        use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
        let mut token = HANDLE::default();
        let (mut answer, mut size) = (TOKEN_ELEVATION::default(), 0);
        // SAFETY: the token is open between the two calls, and the structure has the size that is given.
        unsafe {
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
                return true; // no answer counts as yes
            }
            let asked =
                GetTokenInformation(token, TokenElevation, Some((&mut answer as *mut TOKEN_ELEVATION).cast()), size_of::<TOKEN_ELEVATION>() as u32, &mut size);
            let _ = CloseHandle(token);
            asked.is_err() || answer.TokenIsElevated != 0
        }
    }
}
