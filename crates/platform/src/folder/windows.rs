use super::{Entry, Identity, Kind, Meta, Purpose, Snapshot};
use crate::{Problem, Reach, Result, VolumeFacts};
use std::ffi::{OsStr, OsString, c_void};
use std::mem::{offset_of, size_of, zeroed};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Component, Path, PathBuf, Prefix};
use windows::Wdk::Foundation::OBJECT_ATTRIBUTES;
use windows::Wdk::Storage::FileSystem::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::IO::IO_STATUS_BLOCK;
use windows::core::{PCWSTR, PWSTR};

pub struct Folder {
    handle: OwnedHandle,
    reach: Reach,
}

pub fn raw(handle: &OwnedHandle) -> HANDLE {
    HANDLE(handle.as_raw_handle())
}

pub fn problem(code: u32) -> Problem {
    match WIN32_ERROR(code) {
        ERROR_REPARSE_POINT_ENCOUNTERED | ERROR_CANT_ACCESS_FILE | ERROR_STOPPED_ON_SYMLINK => Problem::Link,
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND | ERROR_DELETE_PENDING => Problem::NotFound,
        ERROR_ALREADY_EXISTS | ERROR_FILE_EXISTS => Problem::Exists,
        ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION | ERROR_USER_MAPPED_FILE => Problem::InUse,
        ERROR_ACCESS_DENIED => Problem::AccessDenied,
        ERROR_NOT_SAME_DEVICE => Problem::OtherVolume,
        ERROR_INVALID_NAME | ERROR_FILENAME_EXCED_RANGE => Problem::InvalidName,
        _ => Problem::System(code.into()),
    }
}

pub fn status(s: NTSTATUS) -> Result<()> {
    if s.is_ok() { Ok(()) } else { Err(problem(unsafe { RtlNtStatusToDosError(s) })) }
}

/// The name in the system's form. Refuses everything that is not exactly one plain name.
pub fn wide_name(name: &OsStr) -> Result<Vec<u16>> {
    let wide: Vec<u16> = name.encode_wide().collect();
    let bad = |c: &u16| *c == 0 || *c == b'\\' as u16 || *c == b'/' as u16 || *c == b':' as u16;
    if wide.is_empty() || wide.len() > 255 || wide.iter().any(bad) || name == "." || name == ".." {
        return Err(Problem::InvalidName);
    }
    Ok(wide)
}

/// Opens one name relative to an open folder. `FILE_OPEN_REPARSE_POINT` opens a link itself, never its target.
pub fn open_name(
    parent: HANDLE,
    name: &OsStr,
    access: FILE_ACCESS_RIGHTS,
    disposition: NTCREATEFILE_CREATE_DISPOSITION,
    options: NTCREATEFILE_CREATE_OPTIONS,
    attributes: OBJECT_ATTRIBUTE_FLAGS,
) -> Result<OwnedHandle> {
    let mut wide = wide_name(name)?;
    let bytes = (wide.len() * 2) as u16;
    let text = UNICODE_STRING { Length: bytes, MaximumLength: bytes, Buffer: PWSTR(wide.as_mut_ptr()) };
    let object = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        RootDirectory: parent,
        ObjectName: &text,
        Attributes: attributes,
        ..Default::default()
    };
    let mut handle = HANDLE::default();
    let mut io: IO_STATUS_BLOCK = unsafe { zeroed() };
    status(unsafe {
        NtCreateFile(
            &mut handle,
            access | SYNCHRONIZE,
            &object,
            &mut io,
            None,
            FILE_ATTRIBUTE_NORMAL,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            disposition,
            options | FILE_SYNCHRONOUS_IO_NONALERT,
            None,
            0,
        )
    })?;
    Ok(unsafe { OwnedHandle::from_raw_handle(handle.0) })
}

pub fn info<T>(handle: HANDLE, class: FILE_INFO_BY_HANDLE_CLASS) -> Result<T> {
    let mut value: T = unsafe { zeroed() };
    match unsafe { GetFileInformationByHandleEx(handle, class, &mut value as *mut T as *mut c_void, size_of::<T>() as u32) } {
        Ok(()) => Ok(value),
        Err(e) => Err(from_core(e)),
    }
}

/// Links, junctions and mount points have this bit. Cloud, compression and similar tags do not.
pub fn leads_elsewhere(attributes: u32, tag: u32) -> bool {
    attributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 && tag & 0x2000_0000 != 0
}

/// What the volume answers when it does not know a kind of question. FAT32 and exFAT do that often.
const UNKNOWN: Problem = Problem::System(ERROR_INVALID_PARAMETER.0 as i64);

fn tag(handle: HANDLE) -> Result<FILE_ATTRIBUTE_TAG_INFO> {
    match info(handle, FileAttributeTagInfo) {
        Err(UNKNOWN) => {
            // These volumes have no links. If one ever reports a link here, it counts as one.
            let basic: FILE_BASIC_INFO = info(handle, FileBasicInfo)?;
            Ok(FILE_ATTRIBUTE_TAG_INFO { FileAttributes: basic.FileAttributes, ReparseTag: u32::MAX })
        }
        other => other,
    }
}

/// Reads everything about an open item.
pub fn stamp(handle: HANDLE) -> Result<Meta> {
    let identity = match info::<FILE_ID_INFO>(handle, FileIdInfo) {
        Ok(id) => Identity { volume: id.VolumeSerialNumber, number: u128::from_le_bytes(id.FileId.Identifier) },
        // FAT32 and exFAT know only the older, shorter number.
        Err(_) => {
            let mut old = BY_HANDLE_FILE_INFORMATION::default();
            // SAFETY: the handle is open and the structure lives through the call.
            unsafe { GetFileInformationByHandle(handle, &mut old) }.map_err(from_core)?;
            Identity { volume: old.dwVolumeSerialNumber.into(), number: (old.nFileIndexHigh as u128) << 32 | old.nFileIndexLow as u128 }
        }
    };
    let tag = tag(handle)?;
    let basic: FILE_BASIC_INFO = info(handle, FileBasicInfo)?;
    let standard: FILE_STANDARD_INFO = info(handle, FileStandardInfo)?;
    Ok(Meta {
        snapshot: Snapshot { identity, size: standard.EndOfFile as u64, modified: nanos(basic.LastWriteTime), kind: kind(tag.FileAttributes, tag.ReparseTag) },
        on_disk: standard.AllocationSize as u64,
        accessed: nanos(basic.LastAccessTime),
        links: standard.NumberOfLinks,
        cloud_only: cloud_only(tag.FileAttributes),
        mine: true,
    })
}

fn kind(attributes: u32, tag: u32) -> Kind {
    if leads_elsewhere(attributes, tag) {
        Kind::Link
    } else if attributes & FILE_ATTRIBUTE_DIRECTORY.0 != 0 {
        Kind::Folder
    } else if attributes & FILE_ATTRIBUTE_DEVICE.0 != 0 {
        Kind::Other
    } else {
        Kind::File
    }
}

fn cloud_only(attributes: u32) -> bool {
    attributes & (FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0 | FILE_ATTRIBUTE_RECALL_ON_OPEN.0 | FILE_ATTRIBUTE_OFFLINE.0) != 0
}

/// Windows counts steps of 100 nanoseconds since 1601.
fn nanos(time: i64) -> i64 {
    time.saturating_sub(116_444_736_000_000_000).saturating_mul(100)
}

fn from_core(e: windows::core::Error) -> Problem {
    problem((e.code().0 & 0xffff) as u32)
}

const LIST: FILE_ACCESS_RIGHTS = FILE_ACCESS_RIGHTS(FILE_LIST_DIRECTORY.0 | FILE_TRAVERSE.0 | FILE_READ_ATTRIBUTES.0);
/// FILE_READ_ONLY_VOLUME in winnt.h.
const READ_ONLY_VOLUME: u32 = 0x0008_0000;
const RECEIVE: FILE_ACCESS_RIGHTS = FILE_ACCESS_RIGHTS(LIST.0 | FILE_ADD_FILE.0 | FILE_ADD_SUBDIRECTORY.0);

impl Folder {
    /// The root folder of the drive or share, its path, and the names that follow.
    pub(super) fn root(path: &Path) -> Result<(Folder, PathBuf, Vec<OsString>)> {
        let mut parts = path.components();
        let (root, shown) = match parts.next() {
            Some(Component::Prefix(p)) => match p.kind() {
                Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => (format!(r"\\?\{}:\", letter as char), format!(r"{}:\", letter as char)),
                Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => {
                    let text = |s: &OsStr| s.to_str().map(str::to_owned).ok_or(Problem::InvalidName);
                    let name = format!(r"\\{}\{}\", text(server)?, text(share)?);
                    (name.clone(), name)
                }
                _ => return Err(Problem::InvalidName),
            },
            _ => return Err(Problem::InvalidName),
        };
        if parts.next() != Some(Component::RootDir) {
            return Err(Problem::InvalidName);
        }
        let names = parts.map(|p| if let Component::Normal(n) = p { Ok(n.to_owned()) } else { Err(Problem::InvalidName) }).collect::<Result<_>>()?;
        let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
        let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
        // SAFETY: the name ends with a zero and lives through both calls. The new handle has one owner.
        unsafe {
            let handle = CreateFileW(PCWSTR(wide.as_ptr()), LIST.0, share, None, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, None).map_err(from_core)?;
            let reach = match GetDriveTypeW(PCWSTR(wide.as_ptr())) {
                2 | 3 | 6 => Reach::Local, // removable, fixed, memory
                4 => Reach::Network,
                _ => Reach::Unknown,
            };
            Ok((Folder { handle: OwnedHandle::from_raw_handle(handle.0), reach }, shown.into(), names))
        }
    }

    pub fn handle(&self) -> HANDLE {
        raw(&self.handle)
    }

    /// Opens a folder inside this one. Mounted volumes are links on Windows and are always refused.
    pub fn enter(&self, name: &OsStr, purpose: Purpose, _other_volume: bool) -> Result<Folder> {
        let options = FILE_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT;
        let open = |access| open_name(self.handle(), name, access, FILE_OPEN, options, OBJ_CASE_INSENSITIVE);
        self.wrap(match purpose {
            Purpose::Look => open(LIST)?,
            // Moving an item into a folder needs the right to add to it.
            Purpose::Receive => match open(RECEIVE) {
                Err(Problem::AccessDenied) => open(LIST)?,
                other => other?,
            },
        })
    }

    /// Takes over the handle of an open folder in this one, if it is not a link.
    pub fn wrap(&self, handle: OwnedHandle) -> Result<Folder> {
        let tag = tag(raw(&handle))?;
        match kind(tag.FileAttributes, tag.ReparseTag) {
            Kind::Folder => Ok(Folder { handle, reach: self.reach }),
            Kind::Link => Err(Problem::Link),
            _ => Err(Problem::InvalidName),
        }
    }

    pub fn identity(&self) -> Result<Identity> {
        Ok(stamp(self.handle())?.snapshot.identity)
    }

    /// Reads what a name stands for, without following it.
    pub fn look(&self, name: &OsStr) -> Result<Meta> {
        let handle = open_name(self.handle(), name, FILE_READ_ATTRIBUTES, FILE_OPEN, FILE_OPEN_REPARSE_POINT, OBJ_CASE_INSENSITIVE)?;
        stamp(raw(&handle))
    }

    pub(super) fn open_to_read(&self, name: &OsStr) -> Result<(std::fs::File, Meta)> {
        let options = FILE_OPEN_REPARSE_POINT | FILE_NON_DIRECTORY_FILE | FILE_SEQUENTIAL_ONLY;
        let handle = open_name(self.handle(), name, FILE_GENERIC_READ, FILE_OPEN, options, OBJ_CASE_INSENSITIVE)?;
        let meta = stamp(raw(&handle))?;
        Ok((handle.into(), meta))
    }

    /// Windows itself refuses to move a file that is locked against it, so there is nothing to ask.
    pub fn is_locked(&self, _name: &OsStr) -> Result<bool> {
        Ok(false)
    }

    pub fn volume_facts(&self) -> Result<VolumeFacts> {
        let (mut flags, mut name) = (0, [0u16; 32]);
        // SAFETY: the handle is open and both results live through the call.
        unsafe { GetVolumeInformationByHandleW(self.handle(), None, None, None, Some(&mut flags), Some(&mut name)) }.map_err(from_core)?;
        let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
        Ok(VolumeFacts { reach: self.reach, read_only: flags & READ_ONLY_VOLUME != 0, file_system: String::from_utf16_lossy(&name[..end]) })
    }
}

impl Folder {
    /// Reads all entries with their details in few system calls. Stops when `each` returns false.
    pub fn entries(&self, each: &mut dyn FnMut(Entry) -> bool) -> Result<()> {
        match self.entries_as::<FILE_ID_EXTD_DIR_INFO>(each) {
            // FAT32 and exFAT know only the older list, with shorter numbers.
            Err(UNKNOWN) => self.entries_as::<FILE_ID_BOTH_DIR_INFO>(each),
            other => other,
        }
    }

    fn entries_as<T: Listed>(&self, each: &mut dyn FnMut(Entry) -> bool) -> Result<()> {
        use std::os::windows::ffi::OsStringExt;
        let mut buffer = vec![0u64; 16 * 1024]; // 128 KiB, aligned
        let size = (buffer.len() * 8) as u32;
        let volume = self.identity()?.volume;
        let mut class = T::RESTART;
        loop {
            match unsafe { GetFileInformationByHandleEx(self.handle(), class, buffer.as_mut_ptr().cast(), size) } {
                Ok(()) => {}
                Err(e) if e.code() == ERROR_NO_MORE_FILES.to_hresult() => return Ok(()),
                Err(e) => return Err(from_core(e)),
            }
            class = T::CLASS;
            let mut at = buffer.as_ptr() as *const u8;
            loop {
                let (d, name) = unsafe {
                    let d = (*(at as *const T)).details();
                    let text = std::slice::from_raw_parts(at.add(T::NAME) as *const u16, d.name_bytes as usize / 2);
                    (d, OsString::from_wide(text))
                };
                if name != "." && name != ".." {
                    let meta = Meta {
                        snapshot: Snapshot {
                            identity: Identity { volume, number: d.number },
                            size: d.size as u64,
                            modified: nanos(d.modified),
                            kind: kind(d.attributes, d.tag),
                        },
                        on_disk: d.on_disk as u64,
                        accessed: nanos(d.accessed),
                        links: 0,
                        cloud_only: cloud_only(d.attributes),
                        mine: true,
                    };
                    if !each(Entry { name, meta }) {
                        return Ok(());
                    }
                }
                if d.next == 0 {
                    break;
                }
                at = unsafe { at.add(d.next as usize) };
            }
        }
    }
}

struct Details {
    next: u32,
    name_bytes: u32,
    attributes: u32,
    tag: u32,
    size: i64,
    on_disk: i64,
    modified: i64,
    accessed: i64,
    number: u128,
}

/// One entry of a folder list, in the two forms that Windows offers.
trait Listed {
    const CLASS: FILE_INFO_BY_HANDLE_CLASS;
    /// The same, from the beginning. A handle remembers how far it was read.
    const RESTART: FILE_INFO_BY_HANDLE_CLASS;
    const NAME: usize;
    fn details(&self) -> Details;
}

impl Listed for FILE_ID_EXTD_DIR_INFO {
    const CLASS: FILE_INFO_BY_HANDLE_CLASS = FileIdExtdDirectoryInfo;
    const RESTART: FILE_INFO_BY_HANDLE_CLASS = FileIdExtdDirectoryRestartInfo;
    const NAME: usize = offset_of!(FILE_ID_EXTD_DIR_INFO, FileName);
    fn details(&self) -> Details {
        Details {
            next: self.NextEntryOffset,
            name_bytes: self.FileNameLength,
            attributes: self.FileAttributes,
            tag: self.ReparsePointTag,
            size: self.EndOfFile,
            on_disk: self.AllocationSize,
            modified: self.LastWriteTime,
            accessed: self.LastAccessTime,
            number: u128::from_le_bytes(self.FileId.Identifier),
        }
    }
}

impl Listed for FILE_ID_BOTH_DIR_INFO {
    const CLASS: FILE_INFO_BY_HANDLE_CLASS = FileIdBothDirectoryInfo;
    const RESTART: FILE_INFO_BY_HANDLE_CLASS = FileIdBothDirectoryRestartInfo;
    const NAME: usize = offset_of!(FILE_ID_BOTH_DIR_INFO, FileName);
    fn details(&self) -> Details {
        Details {
            next: self.NextEntryOffset,
            name_bytes: self.FileNameLength,
            attributes: self.FileAttributes,
            tag: self.EaSize, // holds the tag when the entry is a link
            size: self.EndOfFile,
            on_disk: self.AllocationSize,
            modified: self.LastWriteTime,
            accessed: self.LastAccessTime,
            number: self.FileId as u64 as u128,
        }
    }
}
