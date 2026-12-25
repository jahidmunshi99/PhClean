use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::core::{GUID, HRESULT, HSTRING, Interface, PCWSTR, PWSTR, Ref, Result, implement};

pub fn start() -> Result<()> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).ok() }
}

fn item(path: &Path) -> Result<IShellItem> {
    unsafe { SHCreateItemFromParsingName(&HSTRING::from(path), None) }
}

fn text(p: PWSTR) -> String {
    let s = unsafe { p.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(p.0 as *const _)) };
    s
}

pub fn path_of(item: &IShellItem) -> Result<PathBuf> {
    Ok(text(unsafe { item.GetDisplayName(SIGDN_FILESYSPATH)? }).into())
}

fn bin() -> Result<IShellItem> {
    unsafe { SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None) }
}

/// The call that Phase 1 chose. "Recycle or fail" is what it should do.
pub fn recycle_item(path: &Path, flags: u32) -> Result<PathBuf> {
    let parent = item(path.parent().ok_or(E_INVALIDARG)?)?;
    let source: ITransferSource = unsafe { parent.BindToHandler(None, &BHID_Transfer)? };
    let new = unsafe { source.RecycleItem(&item(path)?, &bin()?, flags)? };
    path_of(&new)
}

/// The usual call for deleting to the bin. The sink stops it when Windows says that it would delete for good.
/// Without `guard`, it shows what Windows does by itself.
pub fn file_operation(path: &Path, guard: bool) -> Result<PathBuf> {
    unsafe {
        let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        op.SetOperationFlags(FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOFX_RECYCLEONDELETE | FOFX_EARLYFAILURE)?;
        let seen = Arc::new(Mutex::new(Seen::default()));
        let sink: IFileOperationProgressSink = Sink { seen: seen.clone(), guard }.into();
        op.DeleteItem(&item(path)?, &sink)?;
        let done = op.PerformOperations();
        let seen = seen.lock().unwrap();
        if seen.stopped {
            return Err(windows::core::Error::new(E_ABORT, "stopped, Windows would delete it for good"));
        }
        done?;
        if op.GetAnyOperationsAborted()?.as_bool() {
            return Err(E_ABORT.into());
        }
        seen.result.ok()?;
        match &seen.place {
            Some(place) => Ok(place.clone()),
            None => Err(windows::core::Error::new(E_FAIL, "deleted, and Windows named no new place")),
        }
    }
}

#[derive(Default)]
struct Seen {
    stopped: bool,
    result: HRESULT,
    place: Option<PathBuf>,
}

#[implement(IFileOperationProgressSink)]
struct Sink {
    seen: Arc<Mutex<Seen>>,
    guard: bool,
}

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Sink_Impl {
    fn StartOperations(&self) -> Result<()> {
        Ok(())
    }
    fn FinishOperations(&self, _: HRESULT) -> Result<()> {
        Ok(())
    }
    fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn PostRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Result<()> {
        Ok(())
    }
    fn PreMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn PostMoveItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Result<()> {
        Ok(())
    }
    fn PreCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn PostCopyItem(&self, _: u32, _: Ref<IShellItem>, _: Ref<IShellItem>, _: &PCWSTR, _: HRESULT, _: Ref<IShellItem>) -> Result<()> {
        Ok(())
    }
    fn PreDeleteItem(&self, flags: u32, _: Ref<IShellItem>) -> Result<()> {
        if self.guard && flags & TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 == 0 {
            self.seen.lock().unwrap().stopped = true;
            return Err(E_ABORT.into());
        }
        Ok(())
    }
    fn PostDeleteItem(&self, _: u32, _: Ref<IShellItem>, result: HRESULT, new: Ref<IShellItem>) -> Result<()> {
        let mut seen = self.seen.lock().unwrap();
        seen.result = result;
        seen.place = new.as_ref().and_then(|i| path_of(i).ok());
        Ok(())
    }
    fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Ok(())
    }
    fn PostNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR, _: &PCWSTR, _: u32, _: HRESULT, _: Ref<IShellItem>) -> Result<()> {
        Ok(())
    }
    fn UpdateProgress(&self, _: u32, _: u32) -> Result<()> {
        Ok(())
    }
    fn ResetTimer(&self) -> Result<()> {
        Ok(())
    }
    fn PauseTimer(&self) -> Result<()> {
        Ok(())
    }
    fn ResumeTimer(&self) -> Result<()> {
        Ok(())
    }
}

pub struct Trashed {
    pub item: IShellItem,
    /// The folder it came from.
    pub from: String,
    pub name: String,
    pub now_at: PathBuf,
}

/// Everything in the bin of this user, on all drives.
pub fn list() -> Result<Vec<Trashed>> {
    const DELETED_FROM: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x9b174b33_40ff_11d2_a27e_00c04fc30871), pid: 2 };
    let mut all = Vec::new();
    unsafe {
        let items: IEnumShellItems = bin()?.BindToHandler(None, &BHID_EnumItems)?;
        loop {
            let mut next = [None];
            let mut n = 0;
            let _ = items.Next(&mut next, Some(&mut n));
            let Some(item) = next[0].take() else { return Ok(all) };
            let from = item.cast::<IShellItem2>()?.GetString(&DELETED_FROM).map(text).unwrap_or_default();
            all.push(Trashed { from, name: text(item.GetDisplayName(SIGDN_NORMALDISPLAY)?), now_at: path_of(&item)?, item });
        }
    }
}

/// Moves an item from the bin to a folder. Windows then also forgets its entry.
pub fn restore(entry: &Trashed, folder: &Path, name: &str) -> Result<()> {
    unsafe {
        let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        // Without "replace" and without questions, an existing file makes Windows choose. The caller checks first.
        op.SetOperationFlags(FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOFX_EARLYFAILURE)?;
        op.MoveItem(&entry.item, &item(folder)?, &HSTRING::from(name), None)?;
        op.PerformOperations()
    }
}
