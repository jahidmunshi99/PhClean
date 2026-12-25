//! The Trash of each system. Every call either moves the item to the Trash or leaves it where it is.

use crate::dir::{Dir, has_lasting_numbers, is_still};
use phclean_platform::{Folder, Problem, Result, Snapshot};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

#[cfg(debug_assertions)]
mod made_up;
#[cfg(debug_assertions)]
pub use made_up::MadeUpBin;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::SystemBin;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::SystemBin;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::SystemBin;

/// One item in the Trash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trashed {
    /// Where it is now.
    pub place: PathBuf,
    /// Where it came from. macOS does not tell this to other apps.
    pub from: Option<PathBuf>,
    pub is_folder: bool,
    /// Unknown for folders where the system does not keep it.
    pub size: Option<u64>,
    /// Seconds since 1970.
    pub deleted_at: Option<i64>,
}

/// Why the Trash did not take an item. It is still at its place, except when a different file was swapped in and could not go back.
#[derive(Debug, PartialEq, Eq)]
pub struct NotTrashed {
    pub problem: Problem,
    /// Where the different file is now.
    pub stray: Option<PathBuf>,
}

impl From<Problem> for NotTrashed {
    fn from(problem: Problem) -> NotTrashed {
        NotTrashed { problem, stray: None }
    }
}

pub type Put = std::result::Result<PathBuf, NotTrashed>;

/// `Dir` is not public, so nobody outside this package can call or write one.
#[allow(private_interfaces)]
pub trait Bin: Send + Sync {
    /// Moves an item to the Trash and returns its new place.
    fn put(&self, from: &Dir, name: &OsStr, planned: &Snapshot) -> Put;
    fn list(&self) -> Result<Vec<Trashed>>;
    /// Removes the note about an item that has left the Trash.
    fn forget(&self, place: &Path) -> Result<()>;
}

/// The item and the open Trash folder that holds it.
pub(crate) fn holder(place: &Path) -> Result<(Dir<'static>, &OsStr)> {
    let (Some(parent), Some(name)) = (place.parent(), place.file_name()) else { return Err(Problem::InvalidName) };
    Ok((Dir::open(parent)?, name))
}

/// Systems that move by path could take a file that was swapped at the last moment. The numbers show it.
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn check_arrival(from: &Dir, name: &OsStr, planned: &Snapshot, place: PathBuf) -> Put {
    let (dir, new_name) = holder(&place)?;
    let now = dir.look(new_name)?;
    if is_still(&now, planned, has_lasting_numbers(&dir)) {
        return Ok(place);
    }
    match dir.move_to(new_name, &now.snapshot, from, name) {
        Ok(()) => Err(Problem::SwappedAndPutBack.into()),
        Err(_) => Err(NotTrashed { problem: Problem::SwappedAndKept, stray: Some(place) }),
    }
}

/// Reads one small file completely.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn read_small(folder: &Folder, name: &OsStr) -> Result<Vec<u8>> {
    use std::io::Read;
    let mut content = Vec::new();
    folder.open_file(name)?.0.take(64 * 1024).read_to_end(&mut content)?;
    Ok(content)
}
