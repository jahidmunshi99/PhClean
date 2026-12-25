use super::{Bin, Put, Trashed, check_arrival, read_small};
use crate::dir::Dir;
use phclean_platform::{Folder, Kind, Places, Problem, Result, Snapshot, volumes};
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::*;
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::UI::Shell::*;
use windows::core::{HSTRING, PWSTR};

pub struct SystemBin;

impl SystemBin {
    pub fn new(_: &Places) -> SystemBin {
        SystemBin
    }
}

/// "Recycle or fail". The better known IFileOperation deleted files for good in the tests of Phase 4 and is never used.
fn recycle(path: &Path) -> windows::core::Result<PathBuf> {
    // SAFETY: COM is started on this thread before the first call. All objects are released before the end of the thread.
    unsafe {
        // Already started is fine. A thread with the other model reports an error, and the calls below still work there.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let item = |p: &Path| -> windows::core::Result<IShellItem> { SHCreateItemFromParsingName(&HSTRING::from(p), None) };
        let source: ITransferSource = item(path.parent().ok_or(E_INVALIDARG)?)?.BindToHandler(None, &BHID_Transfer)?;
        let bin: IShellItem = SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None)?;
        let place = source.RecycleItem(&item(path)?, &bin, 0)?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let text = place.to_string();
        CoTaskMemFree(Some(place.0 as *const _));
        Ok(text?.into())
    }
}

/// The name of this user in the Trash folders of all drives.
fn user() -> windows::core::Result<String> {
    let mut token = HANDLE::default();
    // u64 blocks give the alignment that the structure needs.
    let mut buffer = [0u64; 32];
    let mut size = 0;
    // SAFETY: the token is open between the calls, the buffer has the size that is given, and the text is freed after the copy.
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        let asked = GetTokenInformation(token, TokenUser, Some(buffer.as_mut_ptr().cast()), size_of_val(&buffer) as u32, &mut size);
        let _ = CloseHandle(token);
        asked?;
        let mut text = PWSTR::null();
        ConvertSidToStringSidW((*(buffer.as_ptr() as *const TOKEN_USER)).User.Sid, &mut text)?;
        let result = text.to_string();
        LocalFree(Some(HLOCAL(text.0.cast())));
        Ok(result?)
    }
}

/// What Windows writes beside each recycled item: version, size, date and the old path.
fn read_note(bytes: &[u8]) -> Option<(u64, i64, PathBuf)> {
    let number = |at: usize| bytes.get(at..at + 8).and_then(|b| b.try_into().ok()).map(u64::from_le_bytes);
    let path = match number(0)? {
        1 => bytes.get(24..)?,
        2 => {
            let length = u32::from_le_bytes(bytes.get(24..28)?.try_into().ok()?) as usize;
            bytes.get(28..28 + length.checked_mul(2)?)?
        }
        _ => return None,
    };
    let wide: Vec<u16> = path.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|c| *c != 0).collect();
    let path = PathBuf::from(OsString::from_wide(&wide));
    let plain = path.is_absolute() && !path.components().any(|c| matches!(c, std::path::Component::ParentDir));
    plain.then_some((number(8)?, number(16)? as i64 / 10_000_000 - 11_644_473_600, path))
}

#[allow(private_interfaces)]
impl Bin for SystemBin {
    fn put(&self, from: &Dir, name: &OsStr, planned: &Snapshot) -> Put {
        let path = from.path().join(name);
        crate::fence::check(&path)?;
        if from.look(name)?.snapshot != *planned {
            return Err(Problem::Changed.into());
        }
        let place = recycle(&path).map_err(|e| match WIN32_ERROR((e.code().0 & 0xffff) as u32) {
            ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION => Problem::InUse,
            _ => Problem::TrashUnavailable,
        })?;
        check_arrival(from, name, planned, place)
    }

    fn list(&self) -> Result<Vec<Trashed>> {
        let user = user().map_err(|e| Problem::System(e.code().0.into()))?;
        let mut all = Vec::new();
        for v in volumes() {
            let path = v.place.join("$Recycle.Bin").join(&user);
            // A volume without a Trash has nothing to show.
            let Ok(folder) = Folder::open(&path) else { continue };
            folder.entries(&mut |e| {
                let Some(rest) = e.name.to_str().and_then(|n| n.strip_prefix("$R")) else { return true };
                let note = read_small(&folder, format!("$I{rest}").as_ref()).ok().and_then(|b| read_note(&b));
                let (size, date, from) = note.map_or((None, None, None), |(s, d, p)| (Some(s), Some(d), Some(p)));
                all.push(Trashed { place: path.join(&e.name), from, is_folder: e.meta.snapshot.kind == Kind::Folder, size, deleted_at: date });
                true
            })?;
        }
        Ok(all)
    }

    fn forget(&self, place: &Path) -> Result<()> {
        let (folder, name) = super::holder(place)?;
        let Some(rest) = name.to_str().and_then(|n| n.strip_prefix("$R")) else { return Err(Problem::InvalidName) };
        let note = format!("$I{rest}");
        let planned = folder.look(note.as_ref())?.snapshot;
        folder.delete_file(note.as_ref(), &planned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_of_windows() {
        let date = 1_798_199_999i64;
        let mut note = [2u64.to_le_bytes(), 5u64.to_le_bytes(), (((date + 11_644_473_600) * 10_000_000) as u64).to_le_bytes()].concat();
        let path = "C:\\Users\\me\\ü.txt\0";
        note.extend((path.encode_utf16().count() as u32).to_le_bytes());
        note.extend(path.encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(read_note(&note), Some((5, date, PathBuf::from("C:\\Users\\me\\ü.txt"))));
        assert_eq!(read_note(&note[..40]), None, "cut");
        assert_eq!(read_note(&[]), None);
        note[24] = 0xff;
        assert_eq!(read_note(&note), None, "wrong length");
    }
}
