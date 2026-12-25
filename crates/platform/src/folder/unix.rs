// The types of these fields differ between systems.
#![allow(clippy::unnecessary_cast)]

use super::{Entry, Identity, Kind, Meta, Purpose, Snapshot, is_plain_name};
use crate::{Problem, Reach, Result, VolumeFacts};
use rustix::fd::{AsFd, BorrowedFd, OwnedFd};
use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use rustix::io::Errno;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

pub struct Folder {
    fd: OwnedFd,
}

impl AsFd for Folder {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }
}

pub fn problem(e: Errno) -> Problem {
    match e {
        Errno::LOOP => Problem::Link,
        Errno::NOENT => Problem::NotFound,
        Errno::EXIST | Errno::NOTEMPTY => Problem::Exists,
        Errno::ACCESS | Errno::PERM | Errno::ROFS => Problem::AccessDenied,
        Errno::NOTSUP => Problem::NoSafeMove,
        Errno::XDEV => Problem::OtherVolume,
        Errno::BUSY | Errno::TXTBSY => Problem::InUse,
        Errno::NOSPC | Errno::DQUOT => Problem::DiskFull,
        Errno::INVAL | Errno::NAMETOOLONG | Errno::ILSEQ => Problem::InvalidName,
        other => Problem::System(other.raw_os_error().into()),
    }
}

pub fn plain(name: &OsStr) -> Result<&OsStr> {
    if is_plain_name(name) { Ok(name) } else { Err(Problem::InvalidName) }
}

const FOLDER: OFlags = OFlags::RDONLY.union(OFlags::DIRECTORY).union(OFlags::NOFOLLOW).union(OFlags::CLOEXEC);

fn meta(s: &rustix::fs::Stat) -> Meta {
    let nanos = |seconds: i64, part: i64| seconds.saturating_mul(1_000_000_000).saturating_add(part);
    #[cfg(target_os = "macos")]
    let cloud_only = s.st_flags & DATALESS != 0;
    #[cfg(not(target_os = "macos"))]
    let cloud_only = false;
    Meta {
        snapshot: Snapshot {
            identity: Identity { volume: s.st_dev as u64, number: s.st_ino as u128 },
            size: s.st_size as u64,
            modified: nanos(s.st_mtime, s.st_mtime_nsec as i64),
            kind: match FileType::from_raw_mode(s.st_mode as _) {
                FileType::RegularFile => Kind::File,
                FileType::Directory => Kind::Folder,
                FileType::Symlink => Kind::Link,
                _ => Kind::Other,
            },
        },
        on_disk: s.st_blocks as u64 * 512,
        accessed: nanos(s.st_atime, s.st_atime_nsec as i64),
        links: s.st_nlink as u32,
        cloud_only,
        mine: s.st_uid == rustix::process::geteuid().as_raw(),
    }
}

impl Folder {
    /// The root folder, its path, and the names that follow.
    pub(super) fn root(path: &Path) -> Result<(Folder, PathBuf, Vec<OsString>)> {
        let mut parts = path.components();
        if parts.next() != Some(Component::RootDir) {
            return Err(Problem::InvalidName);
        }
        let names = parts.map(|p| if let Component::Normal(n) = p { Ok(n.to_owned()) } else { Err(Problem::InvalidName) }).collect::<Result<_>>()?;
        Ok((Folder { fd: rustix::fs::open("/", FOLDER, Mode::empty()).map_err(problem)? }, PathBuf::from("/"), names))
    }

    #[cfg(target_os = "linux")]
    pub fn enter(&self, name: &OsStr, _: Purpose, other_volume: bool) -> Result<Folder> {
        use rustix::fs::ResolveFlags;
        let mut how = ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS;
        if !other_volume {
            how |= ResolveFlags::NO_XDEV;
        }
        let open = |flags| rustix::fs::openat2(&self.fd, plain(name)?, flags, Mode::empty(), how).map_err(|e| self.explain(name, e));
        match open(FOLDER) {
            // Some folders may be passed but not listed, for example the shared Trash folder of a volume.
            Err(Problem::AccessDenied) => Ok(Folder { fd: open(FOLDER | OFlags::PATH)? }),
            other => Ok(Folder { fd: other? }),
        }
    }

    #[cfg(target_os = "macos")]
    pub fn enter(&self, name: &OsStr, _: Purpose, other_volume: bool) -> Result<Folder> {
        // O_SEARCH: some folders may be passed but not listed, for example the shared Trash folder of a volume.
        const SEARCH: OFlags = OFlags::from_bits_retain(0x4000_0000);
        let open = |flags| rustix::fs::openat(&self.fd, plain(name)?, flags, Mode::empty()).map_err(|e| self.explain(name, e));
        let fd = match open(FOLDER) {
            Err(Problem::AccessDenied) => open(FOLDER | SEARCH)?,
            other => other?,
        };
        let folder = Folder { fd };
        if !other_volume && folder.identity()?.volume != self.identity()?.volume {
            return Err(Problem::OtherVolume);
        }
        Ok(folder)
    }

    /// Systems disagree about the error for "a link where a folder was expected".
    fn explain(&self, name: &OsStr, e: Errno) -> Problem {
        match (e, self.look(name)) {
            (Errno::NOTDIR, Ok(m)) if m.snapshot.kind == Kind::Link => Problem::Link,
            _ => problem(e),
        }
    }

    pub fn identity(&self) -> Result<Identity> {
        Ok(meta(&rustix::fs::fstat(&self.fd).map_err(problem)?).snapshot.identity)
    }

    /// Reads what a name stands for, without following or opening it.
    pub fn look(&self, name: &OsStr) -> Result<Meta> {
        rustix::fs::statat(&self.fd, plain(name)?, AtFlags::SYMLINK_NOFOLLOW).map(|s| meta(&s)).map_err(problem)
    }

    pub(super) fn open_to_read(&self, name: &OsStr) -> Result<(std::fs::File, Meta)> {
        // NONBLOCK: if the name now belongs to a pipe, opening must not wait.
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
        let fd = rustix::fs::openat(&self.fd, plain(name)?, flags, Mode::empty()).map_err(problem)?;
        let meta = meta(&rustix::fs::fstat(&fd).map_err(problem)?);
        Ok((fd.into(), meta))
    }

    /// True if another program holds a lock on this file.
    pub fn is_locked(&self, name: &OsStr) -> Result<bool> {
        use rustix::fs::{FlockOperation, flock};
        let (file, _) = self.open_file(name)?;
        match flock(&file, FlockOperation::NonBlockingLockExclusive) {
            Ok(()) => Ok(false), // released when the file closes
            Err(Errno::WOULDBLOCK) => Ok(true),
            Err(e) => Err(problem(e)),
        }
    }

    #[cfg(target_os = "linux")]
    pub fn volume_facts(&self) -> Result<VolumeFacts> {
        let kind = rustix::fs::fstatfs(&self.fd).map_err(problem)?.f_type as u64 & 0xffff_ffff;
        let read_only = rustix::fs::fstatvfs(&self.fd).map_err(problem)?.f_flag.contains(rustix::fs::StatVfsMountFlags::RDONLY);
        // Numbers from linux/magic.h.
        let (reach, name) = match kind {
            0x6969 => (Reach::Network, "nfs"),
            0x517b | 0xff53_4d42 | 0xfe53_4d42 => (Reach::Network, "smb"),
            0x0102_1997 => (Reach::Network, "9p"),
            0x00c3_6400 => (Reach::Network, "ceph"),
            0x5346_414f | 0x6b41_4653 => (Reach::Network, "afs"),
            0x7375_7245 => (Reach::Network, "coda"),
            0x0bd0_0bd0 => (Reach::Network, "lustre"),
            0x6573_5546 => (Reach::Unknown, "fuse"), // a program decides what is behind it
            0xef53 => (Reach::Local, "ext4"),
            0x9123_683e => (Reach::Local, "btrfs"),
            0x5846_5342 => (Reach::Local, "xfs"),
            0x0102_1994 => (Reach::Local, "tmpfs"),
            0x794c_7630 => (Reach::Local, "overlay"),
            0x4d44 => (Reach::Local, "vfat"),
            0x2011_bab0 => (Reach::Local, "exfat"),
            0xf2f5_2010 => (Reach::Local, "f2fs"),
            0x2fc1_2fc1 => (Reach::Local, "zfs"),
            0x7366_746e | 0x5346_544e => (Reach::Local, "ntfs"),
            0xca45_1a4e => (Reach::Local, "bcachefs"),
            _ => (Reach::Unknown, "unknown"),
        };
        Ok(VolumeFacts { reach, read_only, file_system: name.into() })
    }

    #[cfg(target_os = "macos")]
    pub fn volume_facts(&self) -> Result<VolumeFacts> {
        const READ_ONLY: u32 = 0x1;
        const LOCAL: u32 = 0x1000;
        let s = rustix::fs::fstatfs(&self.fd).map_err(problem)?;
        let name = s.f_fstypename.iter().take_while(|c| **c != 0).map(|c| *c as u8 as char).collect();
        let reach = if s.f_flags & LOCAL != 0 { Reach::Local } else { Reach::Network };
        Ok(VolumeFacts { reach, read_only: s.f_flags & READ_ONLY != 0, file_system: name })
    }

    /// Opens the same folder again for reading its list.
    /// Btrfs lists only what was there when a handle was opened, and a handle remembers how far it has read.
    fn fresh(&self) -> Result<OwnedFd> {
        rustix::fs::openat(&self.fd, ".", FOLDER, Mode::empty()).map_err(problem)
    }
}

#[cfg(target_os = "linux")]
impl Folder {
    /// Reads all entries with their details. Stops when `each` returns false.
    pub fn entries(&self, each: &mut dyn FnMut(Entry) -> bool) -> Result<()> {
        let mut buffer = Vec::with_capacity(64 * 1024);
        let fd = self.fresh()?;
        let mut list = rustix::fs::RawDir::new(&fd, buffer.spare_capacity_mut());
        while let Some(entry) = list.next() {
            let entry = entry.map_err(problem)?;
            let name = OsStr::from_bytes(entry.file_name().to_bytes());
            if name == "." || name == ".." {
                continue;
            }
            // Gone since the list was read.
            let Ok(s) = rustix::fs::statat(&self.fd, entry.file_name(), AtFlags::SYMLINK_NOFOLLOW) else { continue };
            if !each(Entry { name: name.to_owned(), meta: meta(&s) }) {
                break;
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
const DATALESS: u32 = 0x4000_0000;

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
    pub const DEVICE: u32 = 0x0000_0002;
    pub const TYPE: u32 = 0x0000_0008;
    pub const MODIFIED: u32 = 0x0000_0400;
    pub const ACCESSED: u32 = 0x0000_1000;
    pub const OWNER: u32 = 0x0000_8000;
    pub const FLAGS: u32 = 0x0004_0000;
    pub const FILE_ID: u32 = 0x0200_0000;
    pub const ERROR: u32 = 0x2000_0000;
    pub const LINKS: u32 = 0x0000_0001;
    pub const ALLOCATED: u32 = 0x0000_0004;
    pub const LENGTH: u32 = 0x0000_0200;

    unsafe extern "C" {
        pub fn getattrlistbulk(fd: c_int, list: *mut AttrList, buffer: *mut c_void, size: usize, options: u64) -> c_int;
    }
}

#[cfg(target_os = "macos")]
impl Folder {
    /// Reads all entries with their details in few system calls. Stops when `each` returns false.
    pub fn entries(&self, each: &mut dyn FnMut(Entry) -> bool) -> Result<()> {
        use bulk::*;
        use rustix::fd::AsRawFd;
        let mut want = AttrList {
            count: 5,
            reserved: 0,
            common: RETURNED | NAME | DEVICE | TYPE | MODIFIED | ACCESSED | OWNER | FLAGS | FILE_ID | ERROR,
            volume: 0,
            dir: 0,
            file: LINKS | ALLOCATED | LENGTH,
            fork: 0,
        };
        let me = rustix::process::geteuid().as_raw();
        let fd = self.fresh()?;
        let mut buffer = vec![0u8; 128 * 1024];
        loop {
            // SAFETY: the list and the buffer live longer than the call, and the size is the real size of the buffer.
            let n = unsafe { getattrlistbulk(fd.as_raw_fd(), &mut want, buffer.as_mut_ptr().cast(), buffer.len(), 0) };
            if n < 0 {
                return Err(std::io::Error::last_os_error().raw_os_error().map_or(Problem::System(0), |c| problem(Errno::from_raw_os_error(c))));
            }
            if n == 0 {
                return Ok(());
            }
            let mut start = 0;
            for _ in 0..n {
                let u32_at = |i: usize| u32::from_ne_bytes(buffer[i..i + 4].try_into().unwrap());
                let u64_at = |i: usize| u64::from_ne_bytes(buffer[i..i + 8].try_into().unwrap());
                let nanos_at = |i: usize| (u64_at(i) as i64).saturating_mul(1_000_000_000).saturating_add(u64_at(i + 8) as i64);
                let length = u32_at(start) as usize;
                let (common, file) = (u32_at(start + 4), u32_at(start + 16));
                let mut at = start + 24;
                let mut take = |size: usize| {
                    at += size;
                    at - size
                };
                // The order of the fields is fixed by the system.
                let error = if common & ERROR != 0 { u32_at(take(4)) } else { 0 };
                let mut name = OsString::new();
                let mut m = Meta {
                    snapshot: Snapshot { identity: Identity { volume: 0, number: 0 }, size: 0, modified: 0, kind: Kind::Other },
                    on_disk: 0,
                    accessed: 0,
                    links: 0,
                    cloud_only: false,
                    mine: true,
                };
                if common & NAME != 0 {
                    let i = take(8);
                    let from = (i as i64 + u32_at(i) as i32 as i64) as usize;
                    let to = from + u32_at(i + 4) as usize - 1; // without the final zero
                    name = OsStr::from_bytes(&buffer[from..to]).to_owned();
                }
                if common & DEVICE != 0 {
                    m.snapshot.identity.volume = u32_at(take(4)) as i32 as u64;
                }
                if common & TYPE != 0 {
                    m.snapshot.kind = match u32_at(take(4)) {
                        1 => Kind::File,
                        2 => Kind::Folder,
                        5 => Kind::Link,
                        _ => Kind::Other,
                    };
                }
                if common & MODIFIED != 0 {
                    m.snapshot.modified = nanos_at(take(16));
                }
                if common & ACCESSED != 0 {
                    m.accessed = nanos_at(take(16));
                }
                if common & OWNER != 0 {
                    m.mine = u32_at(take(4)) == me;
                }
                if common & FLAGS != 0 {
                    m.cloud_only = u32_at(take(4)) & DATALESS != 0;
                }
                if common & FILE_ID != 0 {
                    m.snapshot.identity.number = u64_at(take(8)) as u128;
                }
                if file & LINKS != 0 {
                    m.links = u32_at(take(4));
                }
                if file & ALLOCATED != 0 {
                    m.on_disk = u64_at(take(8));
                }
                if file & LENGTH != 0 {
                    m.snapshot.size = u64_at(take(8));
                }
                start += length;
                if error == 0 && !each(Entry { name, meta: m }) {
                    return Ok(());
                }
            }
        }
    }
}
