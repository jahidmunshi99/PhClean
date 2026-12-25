//! P4-09: files whose content is only in the cloud are recognized without downloading them.
//! Uses a made-up cloud provider on Windows, so no account is needed.

use crate::report::Report;
use std::path::Path;

type Any = Box<dyn std::error::Error>;

#[cfg(windows)]
pub fn run(at: Option<&Path>, title: &str) -> Result<bool, Any> {
    use crate::area::Area;
    use crate::folder::{Folder, Kind};
    use std::ffi::c_void;
    use windows::Win32::Storage::CloudFilters::*;
    use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL, FILE_BASIC_INFO};
    use windows::core::{GUID, HSTRING, PCWSTR, w};
    let mut report = Report::new(format!("P4-09 Files that are only in the cloud, {title}"));
    let area = Area::new(at)?;
    let root = area.dir("Made-up Drive")?;
    let path = HSTRING::from(root.as_path());
    unsafe {
        let registration = CF_SYNC_REGISTRATION {
            StructSize: size_of::<CF_SYNC_REGISTRATION>() as u32,
            ProviderName: w!("PhClean test"),
            ProviderVersion: w!("1"),
            ProviderId: GUID::from_u128(0x7d0b5b1e_9d1c_4c55_9d6f_0a3f0a5e7c11),
            ..Default::default()
        };
        let policies = CF_SYNC_POLICIES {
            StructSize: size_of::<CF_SYNC_POLICIES>() as u32,
            Hydration: CF_HYDRATION_POLICY { Primary: CF_HYDRATION_POLICY_FULL, ..Default::default() },
            Population: CF_POPULATION_POLICY { Primary: CF_POPULATION_POLICY_ALWAYS_FULL, ..Default::default() },
            ..Default::default()
        };
        CfRegisterSyncRoot(&path, &registration, &policies, CF_REGISTER_FLAG_NONE).map_err(|e| format!("register: {e}"))?;
        let id = b"made up";
        let time = 133_000_000_000_000_000;
        let entry = |name: PCWSTR, size: i64, attributes: u32| CF_PLACEHOLDER_CREATE_INFO {
            RelativeFileName: name,
            FsMetadata: CF_FS_METADATA {
                BasicInfo: FILE_BASIC_INFO { CreationTime: time, LastAccessTime: time, LastWriteTime: time, ChangeTime: time, FileAttributes: attributes },
                FileSize: size,
            },
            FileIdentity: id.as_ptr() as *const c_void,
            FileIdentityLength: id.len() as u32,
            Flags: CF_PLACEHOLDER_CREATE_FLAG_MARK_IN_SYNC,
            ..Default::default()
        };
        let mut file = [entry(w!("cloud-only.bin"), 5_000_000, FILE_ATTRIBUTE_NORMAL.0)];
        CfCreatePlaceholders(&path, &mut file, CF_CREATE_FLAG_NONE, None).map_err(|e| format!("make a cloud-only file: {e}"))?;
        let mut folder = [entry(w!("cloud folder"), 0, FILE_ATTRIBUTE_DIRECTORY.0)];
        folder[0].Flags |= CF_PLACEHOLDER_CREATE_FLAG_DISABLE_ON_DEMAND_POPULATION;
        let made = CfCreatePlaceholders(&path, &mut folder, CF_CREATE_FLAG_NONE, None);
        report.note("Make a cloud folder", format!("{made:?}"));
    }
    std::fs::write(root.join("local.txt"), b"here")?;

    let folder = Folder::open(&root);
    report.check(folder.is_ok(), "Enter the cloud folder itself", format!("{:?}", folder.as_ref().map(|_| "opened")));
    let mut seen = Vec::new();
    folder?.entries(&mut |e| {
        seen.push((e.name.to_string_lossy().into_owned(), e.kind, e.cloud_only, e.size, e.on_disk));
        true
    })?;
    let find = |name: &str| seen.iter().find(|s| s.0 == name).cloned();
    let cloud = find("cloud-only.bin");
    report.check(
        cloud.as_ref().is_some_and(|c| c.2 && c.1 == Kind::File && c.4 == 0),
        "Cloud-only file",
        format!("{cloud:?} (name, kind, cloud only, size, size on disk)"),
    );
    let local = find("local.txt");
    report.check(local.as_ref().is_some_and(|c| !c.2), "Normal file beside it", format!("{local:?}"));
    let inner = Folder::open(&root)?.child("cloud folder".as_ref());
    report.check(
        inner.is_ok(),
        "Enter a folder that belongs to the cloud",
        format!("{:?}, listed as {:?}", inner.map(|_| "opened"), find("cloud folder").map(|f| f.1)),
    );
    let strict = Folder::open(&root)?.child_dont_reparse("cloud folder".as_ref()).map(|_| "opened");
    report.note("The same with OBJ_DONT_REPARSE", format!("{strict:?}"));
    unsafe { CfUnregisterSyncRoot(&path)? };
    report.not_run("Real OneDrive and Dropbox", "needs an account and a client. Both use this Windows function");
    Ok(report.finish())
}

#[cfg(target_os = "macos")]
pub fn run(_at: Option<&Path>, title: &str) -> Result<bool, Any> {
    unsafe extern "C" {
        fn setiopolicy_np(kind: i32, scope: i32, policy: i32) -> i32;
        fn getiopolicy_np(kind: i32, scope: i32) -> i32;
    }
    let mut report = Report::new(format!("P4-09 Files that are only in the cloud, {title}"));
    // IOPOL_TYPE_VFS_MATERIALIZE_DATALESS_FILES, IOPOL_SCOPE_THREAD, IOPOL_MATERIALIZE_DATALESS_FILES_OFF
    let (set, now) = unsafe { (setiopolicy_np(3, 1, 1), getiopolicy_np(3, 1)) };
    report.check(set == 0 && now == 1, "Downloads can be switched off for a scan thread", format!("set: {set}, now: {now}"));
    report.not_run("A real iCloud file", "needs an account. Only the system can create such a file");
    Ok(report.finish())
}

#[cfg(target_os = "linux")]
pub fn run(_at: Option<&Path>, title: &str) -> Result<bool, Any> {
    let mut report = Report::new(format!("P4-09 Files that are only in the cloud, {title}"));
    report.not_run("Linux", "OneDrive, iCloud and Dropbox offer no cloud-only files for Linux. Network mounts are already left out by their type");
    Ok(report.finish())
}
