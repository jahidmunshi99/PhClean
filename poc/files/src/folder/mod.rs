//! Open folders and move items by handle, without ever following a link.

use std::ffi::OsStr;
use std::fmt;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
    /// A symbolic link, junction, mount point or anything else that leads somewhere else.
    Link,
    #[cfg_attr(windows, expect(dead_code))]
    Other,
}

/// What must stay the same between the scan and the move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub volume: u64,
    pub number: u128,
    pub size: u64,
    pub modified: i128,
    pub kind: Kind,
}

impl Stamp {
    pub fn same_item(&self, other: &Stamp) -> bool {
        self.volume == other.volume && self.number == other.number
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Link,
    NotFound,
    Changed,
    /// The move took a different item. It is back at its place.
    SwappedAndPutBack,
    /// The move took a different item, and its place is taken. It is still in the staging folder.
    SwappedAndKept,
    Exists,
    InUse,
    Access,
    OtherVolume,
    Name,
    /// The volume cannot move an item without the danger of overwriting another. Seen with exFAT on macOS.
    NoSafeMove,
    System(i64),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Refusal {}

pub type Result<T> = std::result::Result<T, Refusal>;

/// Moves `name` from one open folder into another, if it still is the item that was planned.
/// This is the design in docs/architecture/CLEANING_AND_TRASH.md.
pub fn move_checked(from: &Folder, name: &OsStr, planned: &Stamp, to: &Folder, new_name: &OsStr) -> Result<()> {
    let item = from.item(name)?;
    let now = item.stamp();
    if now.kind == Kind::Link || planned.kind == Kind::Link {
        return Err(Refusal::Link);
    }
    if now != *planned {
        return Err(Refusal::Changed);
    }
    from.rename(name, &item, to, new_name)?;
    let moved = to.item(new_name)?;
    // On FAT volumes a file gets a new number when it moves. There, Windows is asked again through the handle that moved.
    if moved.stamp().same_item(&item.stamp_now()?) {
        return Ok(());
    }
    match to.rename(new_name, &moved, from, name) {
        Ok(()) => Err(Refusal::SwappedAndPutBack),
        Err(_) => Err(Refusal::SwappedAndKept),
    }
}
