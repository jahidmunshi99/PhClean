use phclean_platform::unix::{plain, problem};
use phclean_platform::{Folder, Kind, Meta, Purpose, Result};
use rustix::fs::{AtFlags, Mode, OFlags, RenameFlags};
use std::ffi::OsStr;

/// There is no handle for the item itself, so this is what was read before the move.
pub struct Item(Meta);

impl Item {
    pub fn open(folder: &Folder, name: &OsStr) -> Result<Item> {
        Ok(Item(folder.look(name)?))
    }
    pub fn meta(&self) -> &Meta {
        &self.0
    }
    pub fn now(&self) -> Result<Meta> {
        Ok(self.0)
    }
    pub fn rename(&self, from: &Folder, name: &OsStr, to: &Folder, new_name: &OsStr) -> Result<()> {
        rustix::fs::renameat_with(from, plain(name)?, to, plain(new_name)?, RenameFlags::NOREPLACE).map_err(problem)
    }
}

pub fn create(folder: &Folder, name: &OsStr) -> Result<Folder> {
    rustix::fs::mkdirat(folder, plain(name)?, Mode::RWXU).map_err(problem)?;
    folder.enter(name, Purpose::Receive, false)
}

pub fn new_file(folder: &Folder, name: &OsStr) -> Result<std::fs::File> {
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    Ok(rustix::fs::openat(folder, plain(name)?, flags, Mode::RUSR | Mode::WUSR).map_err(problem)?.into())
}

pub fn sync(folder: &Folder, _whole_disk: bool) -> Result<()> {
    #[cfg(target_os = "macos")]
    if _whole_disk && rustix::fs::fcntl_fullfsync(folder).is_ok() {
        return Ok(());
    }
    rustix::fs::fsync(folder).map_err(problem)
}

pub fn delete(folder: &Folder, name: &OsStr, now: &Meta) -> Result<()> {
    let flags = if now.snapshot.kind == Kind::Folder { AtFlags::REMOVEDIR } else { AtFlags::empty() };
    rustix::fs::unlinkat(folder, plain(name)?, flags).map_err(problem)
}
