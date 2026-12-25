//! Open folders one level at a time, without ever following a link.

use crate::{Problem, Result};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    File,
    Folder,
    /// A symbolic link, junction, mount point or anything else that leads somewhere else.
    Link,
    /// A device, socket or pipe.
    Other,
}

/// The system's own number for a file or folder. The volume number can change when the computer restarts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Identity {
    pub volume: u64,
    pub number: u128,
}

/// What must still be true when an item is removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub identity: Identity,
    pub size: u64,
    /// Nanoseconds since 1970.
    pub modified: i64,
    pub kind: Kind,
}

/// Everything PhClean reads about an item without opening its content.
#[derive(Clone, Copy, Debug)]
pub struct Meta {
    pub snapshot: Snapshot,
    /// Space it takes on the disk.
    pub on_disk: u64,
    /// Nanoseconds since 1970. Some systems update it rarely.
    pub accessed: i64,
    /// How many names this file has. 0 if the system did not say.
    pub links: u32,
    pub cloud_only: bool,
    /// False if the system says that another user owns it.
    pub mine: bool,
}

pub struct Entry {
    pub name: OsString,
    pub meta: Meta,
}

/// What an open folder will be used for. Only some systems make a difference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Look,
    /// Items will be moved into it.
    Receive,
}

/// One open folder on the way from the root to another.
pub struct Step {
    pub path: PathBuf,
    /// Of the handle, not of the path.
    pub identity: Identity,
    pub folder: Folder,
}

impl Folder {
    /// Opens an absolute path one folder at a time and keeps all of them open. The last one is the folder that was asked for.
    pub fn open_all(path: &Path, purpose: Purpose) -> Result<Vec<Step>> {
        let (folder, mut at, names) = Folder::root(path)?;
        let mut steps = vec![Step { path: at.clone(), identity: folder.identity()?, folder }];
        for name in names {
            let folder = steps[steps.len() - 1].folder.enter(&name, purpose, true)?;
            at.push(&name);
            steps.push(Step { path: at.clone(), identity: folder.identity()?, folder });
        }
        Ok(steps)
    }

    pub fn open(path: &Path) -> Result<Folder> {
        let (mut folder, _, names) = Folder::root(path)?;
        for name in names {
            folder = folder.enter(&name, Purpose::Look, true)?;
        }
        Ok(folder)
    }

    /// Opens a folder inside this one. A mounted volume is refused.
    pub fn child(&self, name: &OsStr) -> Result<Folder> {
        self.enter(name, Purpose::Look, false)
    }

    /// Opens a regular file for reading. Refuses links and files whose content is only in the cloud.
    pub fn open_file(&self, name: &OsStr) -> Result<(std::fs::File, Meta)> {
        let before = self.look(name)?;
        match before.snapshot.kind {
            Kind::File => {}
            Kind::Link => return Err(Problem::Link),
            _ => return Err(Problem::InvalidName),
        }
        if before.cloud_only {
            return Err(Problem::CloudOnly);
        }
        let (file, meta) = self.open_to_read(name)?;
        // The name could have been given to another item between the two calls.
        if meta.snapshot != before.snapshot { Err(Problem::Changed) } else { Ok((file, meta)) }
    }
}

/// Exactly one name, so that the system has no path to walk.
pub fn is_plain_name(name: &OsStr) -> bool {
    use std::path::Component;
    let mut parts = Path::new(name).components();
    matches!((parts.next(), parts.next()), (Some(Component::Normal(only)), None) if only == name) && !name.as_encoded_bytes().contains(&0)
}
