use phclean_platform::win::{open_name, problem, raw, stamp, status, wide_name};
use phclean_platform::{Folder, Kind, Meta, Problem, Result};
use std::ffi::{OsStr, c_void};
use std::mem::{offset_of, size_of, zeroed};
use std::os::windows::io::OwnedHandle;
use windows::Wdk::Storage::FileSystem::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::IO::IO_STATUS_BLOCK;

/// The handle stays on this item, whatever happens to its name.
pub struct Item {
    handle: OwnedHandle,
    meta: Meta,
}

impl Item {
    pub fn open(folder: &Folder, name: &OsStr) -> Result<Item> {
        let access = FILE_ACCESS_RIGHTS(DELETE.0 | FILE_READ_ATTRIBUTES.0);
        let handle = open_name(folder.handle(), name, access, FILE_OPEN, FILE_OPEN_REPARSE_POINT, OBJ_CASE_INSENSITIVE)?;
        let meta = stamp(raw(&handle))?;
        Ok(Item { handle, meta })
    }

    pub fn meta(&self) -> &Meta {
        &self.meta
    }

    pub fn now(&self) -> Result<Meta> {
        stamp(raw(&self.handle))
    }

    pub fn rename(&self, _from: &Folder, _name: &OsStr, to: &Folder, new_name: &OsStr) -> Result<()> {
        let wide = wide_name(new_name)?;
        let start = offset_of!(FILE_RENAME_INFORMATION, FileName);
        let length = (start + wide.len() * 2).max(size_of::<FILE_RENAME_INFORMATION>());
        // u64 blocks give the alignment that the structure needs.
        let mut buffer = vec![0u64; length.div_ceil(8)];
        let info = buffer.as_mut_ptr() as *mut FILE_RENAME_INFORMATION;
        // SAFETY: the buffer is large enough for the structure and the name, and lives through the call.
        status(unsafe {
            let mut io: IO_STATUS_BLOCK = zeroed();
            (*info).Anonymous.ReplaceIfExists = 0;
            (*info).RootDirectory = to.handle();
            (*info).FileNameLength = (wide.len() * 2) as u32;
            std::ptr::copy_nonoverlapping(wide.as_ptr(), (info as *mut u8).add(start) as *mut u16, wide.len());
            NtSetInformationFile(raw(&self.handle), &mut io, info as *const c_void, length as u32, FileRenameInformation)
        })
    }
}

const NEW_FOLDER: FILE_ACCESS_RIGHTS =
    FILE_ACCESS_RIGHTS(FILE_LIST_DIRECTORY.0 | FILE_TRAVERSE.0 | FILE_READ_ATTRIBUTES.0 | FILE_ADD_FILE.0 | FILE_ADD_SUBDIRECTORY.0);

pub fn create(folder: &Folder, name: &OsStr) -> Result<Folder> {
    let options = FILE_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT;
    folder.wrap(open_name(folder.handle(), name, NEW_FOLDER, FILE_CREATE, options, OBJ_CASE_INSENSITIVE)?)
}

pub fn new_file(folder: &Folder, name: &OsStr) -> Result<std::fs::File> {
    let options = FILE_NON_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT;
    Ok(open_name(folder.handle(), name, FILE_GENERIC_WRITE, FILE_CREATE, options, OBJ_CASE_INSENSITIVE)?.into())
}

/// Folders of the user are open only for reading. Windows writes moves in their order, so the folder that receives is enough.
pub fn sync(folder: &Folder, _whole_disk: bool) -> Result<()> {
    // SAFETY: the handle is open.
    match unsafe { FlushFileBuffers(folder.handle()) }.map_err(|e| problem((e.code().0 & 0xffff) as u32)) {
        Err(Problem::AccessDenied) => Ok(()),
        other => other,
    }
}

pub fn delete(folder: &Folder, name: &OsStr, now: &Meta) -> Result<()> {
    let item = Item::open(folder, name)?;
    if item.meta.snapshot.identity != now.snapshot.identity || (item.meta.snapshot.kind == Kind::Folder) != (now.snapshot.kind == Kind::Folder) {
        return Err(Problem::Changed);
    }
    let flags = FILE_DISPOSITION_FLAG_DELETE.0 | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS.0 | FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE.0;
    let new = FILE_DISPOSITION_INFO_EX { Flags: FILE_DISPOSITION_INFO_EX_FLAGS(flags) };
    let old = FILE_DISPOSITION_INFO { DeleteFile: 1 };
    // SAFETY: both structures live through their call and have the size that is given.
    unsafe {
        let handle = raw(&item.handle);
        SetFileInformationByHandle(handle, FileDispositionInfoEx, (&raw const new).cast(), size_of_val(&new) as u32)
            // FAT volumes know only the older form.
            .or_else(|_| SetFileInformationByHandle(handle, FileDispositionInfo, (&raw const old).cast(), size_of_val(&old) as u32))
    }
    .map_err(|e| problem((e.code().0 & 0xffff) as u32))
}
