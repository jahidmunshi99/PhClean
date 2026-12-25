use super::{Bin, NotTrashed, Put, Trashed};
use crate::dir::Dir;
use phclean_platform::{Folder, Kind, Problem, Result, Snapshot};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

/// A Trash for tests: a folder in the marked test folder. It can refuse, like the real ones do.
pub struct MadeUpBin {
    pub folder: PathBuf,
    pub refuses: Arc<AtomicBool>,
    next: AtomicU32,
}

impl MadeUpBin {
    pub fn new(folder: PathBuf) -> MadeUpBin {
        MadeUpBin { folder, refuses: Arc::default(), next: AtomicU32::new(0) }
    }
}

#[allow(private_interfaces)]
impl Bin for MadeUpBin {
    fn put(&self, from: &Dir, name: &OsStr, planned: &Snapshot) -> Put {
        if self.refuses.load(Relaxed) {
            return Err(Problem::TrashUnavailable.into());
        }
        let bin = Dir::open_or_create(&self.folder)?;
        loop {
            // Like the real ones: the name in the Trash is not the old one, and the old path is kept beside it.
            let own = format!("$R{}", self.next.fetch_add(1, Relaxed));
            match bin.look(format!("$I{}", &own[2..]).as_ref()) {
                Err(Problem::NotFound) => {}
                _ => continue,
            }
            bin.write_new(format!("$I{}", &own[2..]).as_ref(), from.path().join(name).as_os_str().as_encoded_bytes())?;
            bin.sync(false)?;
            crate::fence::step();
            return match from.move_to(name, planned, &bin, own.as_ref()) {
                Ok(()) => {
                    bin.sync(false)?;
                    Ok(self.folder.join(own))
                }
                Err(problem @ Problem::SwappedAndKept) => Err(NotTrashed { problem, stray: Some(self.folder.join(own)) }),
                Err(e) => {
                    self.forget(&self.folder.join(own))?;
                    Err(e.into())
                }
            };
        }
    }

    fn list(&self) -> Result<Vec<Trashed>> {
        let folder = match Folder::open(&self.folder) {
            Err(Problem::NotFound) => return Ok(Vec::new()),
            other => other?,
        };
        let mut all = Vec::new();
        folder.entries(&mut |e| {
            if let Some(number) = e.name.to_str().and_then(|n| n.strip_prefix("$R")) {
                let from = super::read_small(&folder, format!("$I{number}").as_ref()).ok().and_then(|b| String::from_utf8(b).ok());
                let is_folder = e.meta.snapshot.kind == Kind::Folder;
                all.push(Trashed {
                    place: self.folder.join(&e.name),
                    from: from.map(PathBuf::from),
                    is_folder,
                    size: (!is_folder).then_some(e.meta.snapshot.size),
                    deleted_at: None,
                });
            }
            true
        })?;
        Ok(all)
    }

    fn forget(&self, place: &Path) -> Result<()> {
        let (bin, name) = super::holder(place)?;
        let note = name.to_string_lossy().replacen("$R", "$I", 1);
        let planned = bin.look(note.as_ref())?.snapshot;
        bin.delete_file(note.as_ref(), &planned)
    }
}
