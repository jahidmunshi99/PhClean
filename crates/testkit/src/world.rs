use crate::Area;
use phclean_platform::{Base, Folder, Meta, Places, Snapshot};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// A whole made-up computer in a marked folder: system folders, two people, caches and personal files.
pub struct World {
    pub area: Area,
    pub places: Places,
}

impl Default for World {
    fn default() -> World {
        World::new()
    }
}

impl World {
    pub fn new() -> World {
        World::at(None)
    }

    /// `base` is a folder on another volume, or none for the temporary folder.
    pub fn at(base: Option<&Path>) -> World {
        World::of(Area::new(base).expect("test area"))
    }

    /// The same made-up computer again, for a program that a test has started. Nothing is removed at the end.
    pub fn again(root: &Path) -> World {
        World::of(Area::existing(root).expect("test area"))
    }

    fn of(area: Area) -> World {
        let root = area.dir("computer").unwrap();
        let people = root.join(if cfg!(target_os = "linux") { "home" } else { "Users" });
        let home = people.join("me");
        let (bases, system, own): (Vec<(Base, PathBuf)>, Vec<PathBuf>, PathBuf) = if cfg!(windows) {
            let data = home.join("AppData");
            let bases = vec![
                (Base::LocalAppData, data.join("Local")),
                (Base::LocalLowAppData, data.join("LocalLow")),
                (Base::RoamingAppData, data.join("Roaming")),
                (Base::Temp, data.join("Local").join("Temp")),
            ];
            let system = ["Windows", "Program Files", "Program Files (x86)", "ProgramData"].map(|n| root.join(n)).to_vec();
            (bases, system, data.join("Local").join("PhClean Data"))
        } else if cfg!(target_os = "macos") {
            let library = home.join("Library");
            let bases = vec![
                (Base::Caches, library.join("Caches")),
                (Base::Logs, library.join("Logs")),
                (Base::Containers, library.join("Containers")),
                (Base::Temp, root.join("private/var/folders/ab/cd/T")),
            ];
            (bases, vec![], library.join("Application Support/PhClean"))
        } else {
            let bases = vec![
                (Base::Cache, home.join(".cache")),
                (Base::State, home.join(".local/state")),
                (Base::Config, home.join(".config")),
                (Base::Temp, root.join("tmp")),
                (Base::VarTmp, root.join("var/tmp")),
            ];
            (bases, vec![], home.join(".local/share/phclean"))
        };
        let mut bases: BTreeMap<Base, PathBuf> = bases.into_iter().collect();
        bases.insert(Base::Home, home.clone());
        let personal = ["Documents", "Desktop", "Downloads", "Pictures"].map(|n| home.join(n)).to_vec();
        for folder in bases.values().chain(&personal).chain(&system).chain([&own, &people.join("other")]) {
            area.dir(folder).unwrap();
        }
        let programs = vec![home.join("My programs")];
        let places = Places { root, downloads: vec![home.join("Downloads")], home, bases, personal, system, programs, own };
        World { area, places }
    }

    /// A folder that a cleaning rule could name: the first cache folder of this system.
    pub fn cache(&self) -> PathBuf {
        let base = if cfg!(windows) {
            Base::LocalAppData
        } else if cfg!(target_os = "macos") {
            Base::Caches
        } else {
            Base::Cache
        };
        self.places.bases[&base].clone()
    }

    pub fn home(&self, name: &str) -> PathBuf {
        self.places.home.join(name)
    }

    /// Creates a file and its folders. `path` can be absolute, but must be inside the area.
    pub fn file(&self, path: impl AsRef<Path>, content: &[u8]) -> PathBuf {
        self.area.file(path, content).unwrap()
    }

    /// Creates a file that was last used `days` ago.
    pub fn old_file(&self, path: impl AsRef<Path>, content: &[u8], days: u64) -> PathBuf {
        let path = self.file(path, content);
        age(&path, days);
        path
    }
}

/// Sets the times of a file back.
pub fn age(path: &Path, days: u64) {
    let then = SystemTime::now() - Duration::from_secs(days * 86_400);
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_times(std::fs::FileTimes::new().set_accessed(then).set_modified(then)).unwrap();
}

pub fn meta(path: &Path) -> Meta {
    Folder::open(path.parent().unwrap()).unwrap().look(path.file_name().unwrap()).unwrap()
}

/// What a scan would have written down about this item.
pub fn snapshot(path: &Path) -> Snapshot {
    meta(path).snapshot
}
