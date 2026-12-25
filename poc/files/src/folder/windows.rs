use super::{Kind, Refusal, Result, Stamp};
use std::ffi::{OsStr, c_void};
use std::mem::{offset_of, size_of, zeroed};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Component, Path, Prefix};
use windows::Wdk::Foundation::OBJECT_ATTRIBUTES;
use windows::Wdk::Storage::FileSystem::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::IO::IO_STATUS_BLOCK;
use windows::core::{PCWSTR, PWSTR};

pub struct Folder {
    handle: OwnedHandle,
}

pub struct Item {
    handle: OwnedHandle,
    stamp: Stamp,
}

impl Item {
    pub fn stamp(&self) -> Stamp {
        self.stamp
    }

    /// Reads it again through the open handle, which stays on the item when it moves.
    pub fn stamp_now(&self) -> Result<Stamp> {
        stamp(raw(&self.handle))
    }
}

pub fn raw(handle: &OwnedHandle) -> HANDLE {
    HANDLE(handle.as_raw_handle())
}

fn refusal(code: u32) -> Refusal {
    match WIN32_ERROR(code) {
        ERROR_REPARSE_POINT_ENCOUNTERED | ERROR_CANT_ACCESS_FILE | ERROR_STOPPED_ON_SYMLINK => Refusal::Link,
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND | ERROR_DELETE_PENDING => Refusal::NotFound,
        ERROR_ALREADY_EXISTS | ERROR_FILE_EXISTS => Refusal::Exists,
        ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION | ERROR_USER_MAPPED_FILE => Refusal::InUse,
        ERROR_ACCESS_DENIED => Refusal::Access,
        ERROR_NOT_SAME_DEVICE => Refusal::OtherVolume,
        ERROR_INVALID_NAME | ERROR_FILENAME_EXCED_RANGE => Refusal::Name,
        _ => Refusal::System(code.into()),
    }
}

fn status(s: NTSTATUS) -> Result<()> {
    if s.is_ok() { Ok(()) } else { Err(refusal(unsafe { RtlNtStatusToDosError(s) })) }
}

fn plain(name: &OsStr) -> Result<Vec<u16>> {
    let wide: Vec<u16> = name.encode_wide().collect();
    let bad = |c: &u16| *c == 0 || *c == b'\\' as u16 || *c == b'/' as u16 || *c == b':' as u16;
    if wide.is_empty() || wide.len() > 255 || wide.iter().any(bad) || name == "." || name == ".." {
        return Err(Refusal::Name);
    }
    Ok(wide)
}

/// Opens one name relative to an open folder. `FILE_OPEN_REPARSE_POINT` opens a link itself, never its target.
fn open_name(
    parent: HANDLE,
    name: &OsStr,
    access: FILE_ACCESS_RIGHTS,
    disposition: NTCREATEFILE_CREATE_DISPOSITION,
    options: NTCREATEFILE_CREATE_OPTIONS,
    attributes: OBJECT_ATTRIBUTE_FLAGS,
) -> Result<OwnedHandle> {
    let mut wide = plain(name)?;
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
        Err(e) => Err(refusal((e.code().0 & 0xffff) as u32)),
    }
}

/// Links, junctions and mount points have this bit. Cloud, compression and similar tags do not.
pub fn leads_elsewhere(attributes: u32, tag: u32) -> bool {
    attributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 && tag & 0x2000_0000 != 0
}

fn stamp(handle: HANDLE) -> Result<Stamp> {
    let (volume, number) = match info::<FILE_ID_INFO>(handle, FileIdInfo) {
        Ok(id) => (id.VolumeSerialNumber, u128::from_le_bytes(id.FileId.Identifier)),
        // FAT32 and exFAT know only the older, shorter number.
        Err(_) => {
            let mut old = BY_HANDLE_FILE_INFORMATION::default();
            unsafe { GetFileInformationByHandle(handle, &mut old) }.map_err(|e| refusal((e.code().0 & 0xffff) as u32))?;
            (old.dwVolumeSerialNumber.into(), (old.nFileIndexHigh as u128) << 32 | old.nFileIndexLow as u128)
        }
    };
    let tag: FILE_ATTRIBUTE_TAG_INFO = info(handle, FileAttributeTagInfo)?;
    let basic: FILE_BASIC_INFO = info(handle, FileBasicInfo)?;
    let standard: FILE_STANDARD_INFO = info(handle, FileStandardInfo)?;
    Ok(Stamp {
        volume,
        number,
        size: standard.EndOfFile as u64,
        modified: basic.LastWriteTime as i128,
        kind: if leads_elsewhere(tag.FileAttributes, tag.ReparseTag) {
            Kind::Link
        } else if tag.FileAttributes & FILE_ATTRIBUTE_DIRECTORY.0 != 0 {
            Kind::Folder
        } else {
            Kind::File
        },
    })
}

const LIST: FILE_ACCESS_RIGHTS = FILE_ACCESS_RIGHTS(FILE_LIST_DIRECTORY.0 | FILE_TRAVERSE.0 | FILE_READ_ATTRIBUTES.0);

impl Folder {
    /// Opens an absolute path one folder at a time, from the root of the drive or share.
    pub fn open(path: &Path) -> Result<Folder> {
        let mut parts = path.components();
        let root = match parts.next() {
            Some(Component::Prefix(p)) => match p.kind() {
                Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => format!(r"\\?\{}:\", letter as char),
                Prefix::UNC(server, share) => format!(r"\\{}\{}\", server.to_string_lossy(), share.to_string_lossy()),
                _ => return Err(Refusal::Name),
            },
            _ => return Err(Refusal::Name),
        };
        let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
        let share = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
        let handle = unsafe { CreateFileW(PCWSTR(wide.as_ptr()), LIST.0, share, None, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, None) }
            .map_err(|e| refusal((e.code().0 & 0xffff) as u32))?;
        let mut folder = Folder { handle: unsafe { OwnedHandle::from_raw_handle(handle.0) } };
        for part in parts {
            match part {
                Component::RootDir => {}
                Component::Normal(name) => folder = folder.child(name)?,
                _ => return Err(Refusal::Name),
            }
        }
        Ok(folder)
    }

    pub fn handle(&self) -> HANDLE {
        raw(&self.handle)
    }

    pub fn child(&self, name: &OsStr) -> Result<Folder> {
        self.enter(name, FILE_OPEN)
    }

    /// Waits until the names in this folder are safe from a power cut.
    pub fn sync(&self) -> Result<()> {
        unsafe { FlushFileBuffers(self.handle()) }.map_err(|e| refusal((e.code().0 & 0xffff) as u32))
    }

    pub fn create_child(&self, name: &OsStr) -> Result<Folder> {
        self.enter(name, FILE_CREATE)
    }

    fn enter(&self, name: &OsStr, disposition: NTCREATEFILE_CREATE_DISPOSITION) -> Result<Folder> {
        // Adding files to a folder is part of a move into it.
        let options = FILE_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT;
        let write = FILE_ACCESS_RIGHTS(LIST.0 | FILE_ADD_FILE.0 | FILE_ADD_SUBDIRECTORY.0);
        let handle = match open_name(self.handle(), name, write, disposition, options, OBJ_CASE_INSENSITIVE) {
            Err(Refusal::Access) if disposition == FILE_OPEN => open_name(self.handle(), name, LIST, disposition, options, OBJ_CASE_INSENSITIVE)?,
            other => other?,
        };
        let tag: FILE_ATTRIBUTE_TAG_INFO = info(raw(&handle), FileAttributeTagInfo)?;
        if leads_elsewhere(tag.FileAttributes, tag.ReparseTag) {
            return Err(Refusal::Link);
        }
        Ok(Folder { handle })
    }

    /// The same with `OBJ_DONT_REPARSE`, whose behavior is not well documented.
    pub fn child_dont_reparse(&self, name: &OsStr) -> Result<Folder> {
        let handle = open_name(self.handle(), name, LIST, FILE_OPEN, FILE_DIRECTORY_FILE, OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE)?;
        Ok(Folder { handle })
    }

    /// Opens an item with the right to move it. The handle stays on this item, whatever happens to its name.
    pub fn item(&self, name: &OsStr) -> Result<Item> {
        let access = FILE_ACCESS_RIGHTS(DELETE.0 | FILE_READ_ATTRIBUTES.0);
        let handle = open_name(self.handle(), name, access, FILE_OPEN, FILE_OPEN_REPARSE_POINT, OBJ_CASE_INSENSITIVE)?;
        let stamp = stamp(raw(&handle))?;
        Ok(Item { handle, stamp })
    }

    /// Renames the open item inside one volume and never overwrites.
    pub fn rename(&self, _name: &OsStr, item: &Item, to: &Folder, new_name: &OsStr) -> Result<()> {
        let wide = plain(new_name)?;
        let start = offset_of!(FILE_RENAME_INFORMATION, FileName);
        let length = (start + wide.len() * 2).max(size_of::<FILE_RENAME_INFORMATION>());
        // u64 blocks give the alignment that the structure needs.
        let mut buffer = vec![0u64; length.div_ceil(8)];
        let info = buffer.as_mut_ptr() as *mut FILE_RENAME_INFORMATION;
        let mut io: IO_STATUS_BLOCK = unsafe { zeroed() };
        status(unsafe {
            (*info).Anonymous.ReplaceIfExists = 0;
            (*info).RootDirectory = to.handle();
            (*info).FileNameLength = (wide.len() * 2) as u32;
            std::ptr::copy_nonoverlapping(wide.as_ptr(), (info as *mut u8).add(start) as *mut u16, wide.len());
            NtSetInformationFile(raw(&item.handle), &mut io, info as *const c_void, length as u32, FileRenameInformation)
        })
    }
}

impl Folder {
    /// Reads all entries with their details in few system calls. Stops when `each` returns false.
    pub fn entries(&self, each: &mut dyn FnMut(crate::tree::Entry) -> bool) -> Result<()> {
        use std::os::windows::ffi::OsStringExt;
        let mut buffer = vec![0u64; 16 * 1024]; // 128 KiB, aligned
        let size = (buffer.len() * 8) as u32;
        loop {
            match unsafe { GetFileInformationByHandleEx(self.handle(), FileIdExtdDirectoryInfo, buffer.as_mut_ptr().cast(), size) } {
                Ok(()) => {}
                Err(e) if e.code() == ERROR_NO_MORE_FILES.to_hresult() => return Ok(()),
                Err(e) => return Err(refusal((e.code().0 & 0xffff) as u32)),
            }
            let mut at = buffer.as_ptr() as *const u8;
            loop {
                let (e, name) = unsafe {
                    let e = &*(at as *const FILE_ID_EXTD_DIR_INFO);
                    let text = at.add(offset_of!(FILE_ID_EXTD_DIR_INFO, FileName)) as *const u16;
                    (e, std::ffi::OsString::from_wide(std::slice::from_raw_parts(text, e.FileNameLength as usize / 2)))
                };
                if !crate::tree::is_dots(&name) {
                    let go_on = each(crate::tree::Entry {
                        name,
                        kind: if leads_elsewhere(e.FileAttributes, e.ReparsePointTag) {
                            Kind::Link
                        } else if e.FileAttributes & FILE_ATTRIBUTE_DIRECTORY.0 != 0 {
                            Kind::Folder
                        } else {
                            Kind::File
                        },
                        size: e.EndOfFile as u64,
                        on_disk: e.AllocationSize as u64,
                        modified: e.LastWriteTime,
                        number: u64::from_le_bytes(e.FileId.Identifier[..8].try_into().unwrap()),
                        cloud_only: e.FileAttributes & (FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0 | FILE_ATTRIBUTE_RECALL_ON_OPEN.0 | FILE_ATTRIBUTE_OFFLINE.0)
                            != 0,
                    });
                    if !go_on {
                        return Ok(());
                    }
                }
                if e.NextEntryOffset == 0 {
                    break;
                }
                at = unsafe { at.add(e.NextEntryOffset as usize) };
            }
        }
    }
}
