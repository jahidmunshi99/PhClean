use super::{Kind, Refusal, Result, Stamp};
use rustix::fd::{AsFd, OwnedFd};
use rustix::fs::{AtFlags, FileType, Mode, OFlags, RenameFlags};
use rustix::io::Errno;
use std::ffi::OsStr;
use std::path::{Component, Path};

pub struct Folder {
    pub fd: OwnedFd,
}

pub struct Item(Stamp);

impl Item {
    pub fn stamp(&self) -> Stamp {
        self.0
    }

    /// There is no handle for the item itself, so this is what was read before the move.
    pub fn stamp_now(&self) -> Result<Stamp> {
        Ok(self.0)
    }
}

fn refusal(e: Errno) -> Refusal {
    match e {
        Errno::LOOP => Refusal::Link,
        Errno::NOENT => Refusal::NotFound,
        Errno::EXIST | Errno::NOTEMPTY => Refusal::Exists,
        Errno::ACCESS | Errno::PERM => Refusal::Access,
        Errno::NOTSUP => Refusal::NoSafeMove,
        Errno::XDEV => Refusal::OtherVolume,
        Errno::BUSY | Errno::TXTBSY => Refusal::InUse,
        Errno::INVAL | Errno::NAMETOOLONG | Errno::ILSEQ => Refusal::Name,
        other => Refusal::System(other.raw_os_error().into()),
    }
}

/// Only one plain name is accepted, so the system has no path to walk.
fn plain(name: &OsStr) -> Result<&OsStr> {
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(only)), None) if only == name => Ok(name),
        _ => Err(Refusal::Name),
    }
}

const FOLDER: OFlags = OFlags::RDONLY.union(OFlags::DIRECTORY).union(OFlags::NOFOLLOW).union(OFlags::CLOEXEC);

impl Folder {
    /// Opens an absolute path one folder at a time.
    pub fn open(path: &Path) -> Result<Folder> {
        let mut parts = path.components();
        if parts.next() != Some(Component::RootDir) {
            return Err(Refusal::Name);
        }
        let mut folder = Folder { fd: rustix::fs::open("/", FOLDER, Mode::empty()).map_err(refusal)? };
        for part in parts {
            let Component::Normal(name) = part else { return Err(Refusal::Name) };
            folder = folder.enter(name, true)?;
        }
        Ok(folder)
    }

    /// Opens a folder inside this one. Another volume counts as a refusal.
    pub fn child(&self, name: &OsStr) -> Result<Folder> {
        self.enter(name, false)
    }

    #[cfg(target_os = "linux")]
    fn enter(&self, name: &OsStr, other_volume: bool) -> Result<Folder> {
        use rustix::fs::ResolveFlags;
        let mut how = ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS;
        if !other_volume {
            how |= ResolveFlags::NO_XDEV;
        }
        let open = |flags| rustix::fs::openat2(&self.fd, plain(name)?, flags, Mode::empty(), how).map_err(|e| self.explain(name, e));
        match open(FOLDER) {
            // Some folders may be passed but not listed, for example the shared Trash folder of a volume.
            Err(Refusal::Access) => Ok(Folder { fd: open(FOLDER | OFlags::PATH)? }),
            other => Ok(Folder { fd: other? }),
        }
    }

    #[cfg(target_os = "macos")]
    fn enter(&self, name: &OsStr, other_volume: bool) -> Result<Folder> {
        let open = |flags| rustix::fs::openat(&self.fd, plain(name)?, flags, Mode::empty()).map_err(|e| self.explain(name, e));
        // Some folders may be passed but not listed, for example the shared Trash folder of a volume.
        const SEARCH: OFlags = OFlags::from_bits_retain(0x4000_0000);
        let fd = match open(FOLDER) {
            Err(Refusal::Access) => open(FOLDER.difference(OFlags::RDONLY) | SEARCH)?,
            other => other?,
        };
        let folder = Folder { fd };
        if !other_volume && folder.volume()? != self.volume()? {
            return Err(Refusal::OtherVolume);
        }
        Ok(folder)
    }

    /// Systems disagree about the error for "a link where a folder was expected".
    fn explain(&self, name: &OsStr, e: Errno) -> Refusal {
        match (e, self.item(name)) {
            (Errno::NOTDIR, Ok(item)) if item.0.kind == Kind::Link => Refusal::Link,
            _ => refusal(e),
        }
    }

    #[cfg(target_os = "macos")]
    fn volume(&self) -> Result<u64> {
        Ok(rustix::fs::fstat(&self.fd).map_err(refusal)?.st_dev as u64)
    }

    /// Waits until the names in this folder are safe from a power cut.
    pub fn sync(&self) -> Result<()> {
        #[cfg(target_os = "macos")]
        if rustix::fs::fcntl_fullfsync(&self.fd).is_ok() {
            return Ok(());
        }
        rustix::fs::fsync(&self.fd).map_err(refusal)
    }

    pub fn create_child(&self, name: &OsStr) -> Result<Folder> {
        rustix::fs::mkdirat(&self.fd, plain(name)?, Mode::RWXU).map_err(refusal)?;
        self.child(name)
    }

    /// Reads what a name stands for, without following it.
    pub fn item(&self, name: &OsStr) -> Result<Item> {
        let s = rustix::fs::statat(&self.fd, plain(name)?, AtFlags::SYMLINK_NOFOLLOW).map_err(refusal)?;
        Ok(Item(Stamp {
            volume: s.st_dev as u64,
            number: s.st_ino as u128,
            size: s.st_size as u64,
            modified: s.st_mtime as i128 * 1_000_000_000 + s.st_mtime_nsec as i128,
            kind: match FileType::from_raw_mode(s.st_mode as _) {
                FileType::RegularFile => Kind::File,
                FileType::Directory => Kind::Folder,
                FileType::Symlink => Kind::Link,
                _ => Kind::Other,
            },
        }))
    }

    /// Renames inside one volume and never overwrites.
    pub fn rename(&self, name: &OsStr, _item: &Item, to: &Folder, new_name: &OsStr) -> Result<()> {
        rustix::fs::renameat_with(self.fd.as_fd(), plain(name)?, to.fd.as_fd(), plain(new_name)?, RenameFlags::NOREPLACE).map_err(refusal)
    }
}

#[cfg(target_os = "linux")]
impl Folder {
    /// Reads all entries with their details. Stops when `each` returns false.
    pub fn entries(&self, each: &mut dyn FnMut(crate::tree::Entry) -> bool) -> Result<()> {
        use std::os::unix::ffi::OsStrExt;
        let mut buffer = Vec::with_capacity(64 * 1024);
        let fd = self.fresh()?;
        let mut list = rustix::fs::RawDir::new(&fd, buffer.spare_capacity_mut());
        while let Some(entry) = list.next() {
            let entry = entry.map_err(refusal)?;
            let name = OsStr::from_bytes(entry.file_name().to_bytes());
            if crate::tree::is_dots(name) {
                continue;
            }
            let Ok(s) = rustix::fs::statat(&self.fd, entry.file_name(), AtFlags::SYMLINK_NOFOLLOW) else { continue };
            let go_on = each(crate::tree::Entry {
                name: name.to_owned(),
                kind: match FileType::from_raw_mode(s.st_mode) {
                    FileType::RegularFile => Kind::File,
                    FileType::Directory => Kind::Folder,
                    FileType::Symlink => Kind::Link,
                    _ => Kind::Other,
                },
                size: s.st_size as u64,
                on_disk: s.st_blocks as u64 * 512,
                modified: s.st_mtime,
                number: s.st_ino,
                cloud_only: false,
            });
            if !go_on {
                break;
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod bulk {
    use std::ffi::{c_int, c_void};

    #[repr(C)]
    pub struct AttrList {
        pub count: u16,
        pub reserved: u16,
        pub common: u32,
        pub volume: u32,
        pub dir: u32,
        pub file: u32,
        pub fork: u32,
    }

    pub const RETURNED: u32 = 0x8000_0000;
    pub const NAME: u32 = 0x0000_0001;
    pub const TYPE: u32 = 0x0000_0008;
    pub const MODIFIED: u32 = 0x0000_0400;
    pub const FLAGS: u32 = 0x0004_0000;
    pub const FILE_ID: u32 = 0x0200_0000;
    pub const ERROR: u32 = 0x2000_0000;
    pub const ALLOCATED: u32 = 0x0000_0004;
    pub const LENGTH: u32 = 0x0000_0200;
    pub const DATALESS: u32 = 0x4000_0000;

    unsafe extern "C" {
        pub fn getattrlistbulk(fd: c_int, list: *mut AttrList, buffer: *mut c_void, size: usize, options: u64) -> c_int;
    }
}

#[cfg(target_os = "macos")]
impl Folder {
    /// Reads all entries with their details in few system calls. Stops when `each` returns false.
    pub fn entries(&self, each: &mut dyn FnMut(crate::tree::Entry) -> bool) -> Result<()> {
        use bulk::*;
        use rustix::fd::AsRawFd;
        use std::os::unix::ffi::OsStrExt;
        let mut want = AttrList {
            count: 5,
            reserved: 0,
            common: RETURNED | NAME | TYPE | MODIFIED | FLAGS | FILE_ID | ERROR,
            volume: 0,
            dir: 0,
            file: ALLOCATED | LENGTH,
            fork: 0,
        };
        let fd = self.fresh()?;
        let mut buffer = vec![0u8; 128 * 1024];
        loop {
            let n = unsafe { getattrlistbulk(fd.as_raw_fd(), &mut want, buffer.as_mut_ptr().cast(), buffer.len(), 0) };
            if n < 0 {
                return Err(std::io::Error::last_os_error().raw_os_error().map_or(Refusal::System(0), |c| refusal(Errno::from_raw_os_error(c))));
            }
            if n == 0 {
                return Ok(());
            }
            let mut start = 0;
            for _ in 0..n {
                let u32_at = |i: usize| u32::from_ne_bytes(buffer[i..i + 4].try_into().unwrap());
                let u64_at = |i: usize| u64::from_ne_bytes(buffer[i..i + 8].try_into().unwrap());
                let length = u32_at(start) as usize;
                let (common, file) = (u32_at(start + 4), u32_at(start + 16));
                let mut at = start + 24;
                let mut take = |size: usize| {
                    at += size;
                    at - size
                };
                // The order of the fields is fixed by the system.
                let error = if common & ERROR != 0 { u32_at(take(4)) } else { 0 };
                let mut entry =
                    crate::tree::Entry { name: Default::default(), kind: Kind::Other, size: 0, on_disk: 0, modified: 0, number: 0, cloud_only: false };
                if common & NAME != 0 {
                    let i = take(8);
                    let from = i + u32_at(i) as i32 as usize;
                    let to = from + u32_at(i + 4) as usize - 1; // without the final zero
                    entry.name = OsStr::from_bytes(&buffer[from..to]).to_owned();
                }
                if common & TYPE != 0 {
                    entry.kind = match u32_at(take(4)) {
                        1 => Kind::File,
                        2 => Kind::Folder,
                        5 => Kind::Link,
                        _ => Kind::Other,
                    };
                }
                if common & MODIFIED != 0 {
                    entry.modified = u64_at(take(16)) as i64;
                }
                if common & FLAGS != 0 {
                    entry.cloud_only = u32_at(take(4)) & DATALESS != 0;
                }
                if common & FILE_ID != 0 {
                    entry.number = u64_at(take(8));
                }
                if file & ALLOCATED != 0 {
                    entry.on_disk = u64_at(take(8));
                }
                if file & LENGTH != 0 {
                    entry.size = u64_at(take(8));
                }
                start += length;
                if error == 0 && !each(entry) {
                    return Ok(());
                }
            }
        }
    }
}

impl Folder {
    /// Opens the same folder again for reading its list.
    /// Btrfs lists only what was there when a handle was opened, and a handle remembers how far it has read.
    fn fresh(&self) -> Result<OwnedFd> {
        rustix::fs::openat(&self.fd, ".", OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC, Mode::empty()).map_err(refusal)
    }
}
