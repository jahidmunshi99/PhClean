use super::{Bin, Trashed, check_arrival};
use crate::dir::Dir;
use objc2::rc::Retained;
use objc2_foundation::{NSFileManager, NSString, NSURL};
use phclean_platform::{Folder, Kind, Places, Problem, Result, Snapshot, volumes};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub struct SystemBin {
    home: PathBuf,
}

impl SystemBin {
    pub fn new(places: &Places) -> SystemBin {
        SystemBin { home: places.home.join(".Trash") }
    }
}

#[allow(private_interfaces)]
impl Bin for SystemBin {
    fn put(&self, from: &Dir, name: &OsStr, planned: &Snapshot) -> Result<PathBuf> {
        let path = from.path().join(name);
        crate::fence::check(&path)?;
        if from.look(name)?.snapshot != *planned {
            return Err(Problem::Changed);
        }
        let url = NSURL::fileURLWithPath(&NSString::from_str(path.to_str().ok_or(Problem::InvalidName)?));
        let mut place: Option<Retained<NSURL>> = None;
        NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&url, Some(&mut place)).map_err(|_| Problem::TrashUnavailable)?;
        let place = place.and_then(|u| u.path()).ok_or(Problem::System(0))?;
        check_arrival(from, name, planned, place.to_string().into())
    }

    /// macOS protects the Trash. Without permission, the answer is `AccessDenied` and the app offers to open the Finder.
    fn list(&self) -> Result<Vec<Trashed>> {
        let mut all = Vec::new();
        let mut read = |path: &Path| -> Result<()> {
            Folder::open(path)?.entries(&mut |e| {
                if e.name != ".DS_Store" {
                    let is_folder = e.meta.snapshot.kind == Kind::Folder;
                    all.push(Trashed {
                        place: path.join(&e.name),
                        from: None,
                        is_folder,
                        size: (!is_folder).then_some(e.meta.snapshot.size),
                        deleted_at: None,
                    });
                }
                true
            })
        };
        match read(&self.home) {
            Ok(()) | Err(Problem::NotFound) => {}
            Err(e) => return Err(e),
        }
        let user = rustix::process::geteuid().as_raw().to_string();
        for v in volumes().iter().filter(|v| v.place.starts_with("/Volumes")) {
            // A volume without a readable Trash has nothing to show.
            let _ = read(&v.place.join(".Trashes").join(&user));
        }
        Ok(all)
    }

    /// The Finder's note about the old place is not reachable for other apps. It does no harm.
    fn forget(&self, _place: &Path) -> Result<()> {
        Ok(())
    }
}
