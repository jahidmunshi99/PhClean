//! Windows looks for libraries and programs beside the running program first. PhClean from the ZIP often runs in "Downloads",
//! where any website can put a file with the name of a part of Windows. So PhClean says where the parts of Windows are.

use std::path::PathBuf;
use windows::Win32::System::LibraryLoader::{LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories};
use windows::Win32::System::SystemInformation::GetSystemWindowsDirectoryW;

/// From now on, a library without a full path comes from the folder of Windows only. The first thing the program does.
/// The libraries that Windows loads before that are covered by a flag of the linker, see `app/src-tauri/build.rs`.
pub fn only_system_libraries() {
    // SAFETY: no pointers. If Windows refuses, the usual order stays.
    let _ = unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) };
}

/// The full path of a program of Windows, such as `explorer.exe` or `System32\rundll32.exe`.
pub fn windows_program(name: &str) -> Option<PathBuf> {
    let mut text = [0u16; 260];
    // SAFETY: Windows writes at most the length of the array and returns the length of the text.
    let length = unsafe { GetSystemWindowsDirectoryW(Some(&mut text)) } as usize;
    let folder = PathBuf::from(String::from_utf16(text.get(..length)?).ok()?);
    Some(folder.join(name)).filter(|p| length > 0 && p.is_absolute() && p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_of_windows_have_a_full_path() {
        for name in ["explorer.exe", "System32\\rundll32.exe"] {
            let path = windows_program(name).unwrap();
            assert!(path.is_absolute() && path.ends_with(name), "{path:?}");
        }
        assert_eq!(windows_program("no such program.exe"), None);
    }
}
