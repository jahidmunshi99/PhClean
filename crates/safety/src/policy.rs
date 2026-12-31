use crate::protected::{self, Guarded, words};
use crate::{Reason, is_sensitive, is_unclear};
use phclean_platform::{Base, Folder, Identity, Kind, Meta, Places, Purpose, Reach, Running, Snapshot, Step, open_files};
use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

type Result<T> = std::result::Result<T, Reason>;

/// A class is never enough to remove something. It can only forbid more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Class {
    Safe,
    Review,
    Restricted,
    Protected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Trash,
    /// Without a way back. Only for items of the class SAFE.
    Delete,
}

/// What one cleaning rule may touch at one place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    pub rule: String,
    /// Everything the rule may remove is below this folder.
    pub folder: PathBuf,
    pub class: Class,
    /// Programs that must be closed.
    pub not_running: Vec<String>,
    /// Time since the last use or change.
    pub min_age: Duration,
    /// Files beside `folder` that prove that the layout is the expected one.
    pub requires: Vec<String>,
}

/// Who asks. Each tool has its own limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tool {
    Rule(Scope),
    /// Duplicates and large files that the user picked one by one.
    Picked,
}

/// The only cache folders that a rule may touch inside a browser profile.
pub const CACHE_FOLDERS: [&str; 5] = ["Cache", "Code Cache", "GPUCache", "cache2", "startupCache"];

const MARKERS: [&str; 10] = [".git", ".hg", ".svn", "package.json", "Cargo.toml", "pyproject.toml", "go.mod", "pom.xml", "build.gradle", "CMakeLists.txt"];
const MARKER_ENDS: [&str; 2] = [".sln", ".xcodeproj"];

/// Folders that one app treats as a single document, a library or a program. A file taken out of one breaks it.
const PACKAGES: [&str; 20] = [
    ".app",
    ".appex",
    ".aplibrary",
    ".backupdb",
    ".band",
    ".bundle",
    ".fcpbundle",
    ".framework",
    ".imovielibrary",
    ".logicx",
    ".lrdata",
    ".musiclibrary",
    ".photoslibrary",
    ".plugin",
    ".pvm",
    ".sparsebundle",
    ".theater",
    ".tvlibrary",
    ".utm",
    ".vmwarevm",
];

/// How long an answer about folders and programs may be used again.
const FRESH: Duration = Duration::from_secs(1);

/// What programs do right now.
struct Now {
    at: Instant,
    running: Running,
    open: HashSet<Identity>,
}

pub struct Policy {
    administrator: bool,
    /// Without a readable home folder, nobody knows what to protect.
    home: Option<Guarded>,
    /// The folder that holds the home folders of all people.
    people: Option<Guarded>,
    /// Temporary folders. On macOS and Linux they are inside protected places.
    temporary: Vec<Guarded>,
    protected: Vec<Guarded>,
    personal: Vec<Guarded>,
    /// Folders where apps keep their settings and databases. Only cleaning rules may name places in them.
    of_apps: Vec<Guarded>,
    root: PathBuf,
    now: Mutex<Option<Arc<Now>>>,
    made_up: Option<Running>,
    projects: Mutex<HashMap<Identity, (Instant, bool)>>,
}

/// Proof that the policy allowed to remove one item now. Nothing outside this file can create one.
/// It holds the open folder that was checked, so the item is moved out of exactly this folder.
#[must_use]
pub struct Allowed {
    folder: Arc<Folder>,
    path: PathBuf,
    name: OsString,
    snapshot: Snapshot,
    method: Method,
}

impl Allowed {
    pub fn folder(&self) -> &Folder {
        &self.folder
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn name(&self) -> &OsStr {
        &self.name
    }
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }
    pub fn method(&self) -> Method {
        self.method
    }
}

/// Proof that an item may be put back into this open folder.
#[must_use]
pub struct Returnable {
    folder: Folder,
    path: PathBuf,
}

impl Returnable {
    pub fn folder(&self) -> &Folder {
        &self.folder
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// A folder that passed all checks that do not depend on the single item.
pub struct Place<'a> {
    policy: &'a Policy,
    tool: &'a Tool,
    path: PathBuf,
    folder: Arc<Folder>,
    checked: Instant,
}

impl Policy {
    /// With administrator rights PhClean only looks.
    pub fn is_administrator(&self) -> bool {
        self.administrator
    }

    /// `administrator` is the answer of `phclean_platform::is_administrator()`.
    pub fn new(places: &Places, administrator: bool) -> Policy {
        let real = Folder::open(&places.home).is_ok() && places.home.starts_with(&places.root) && places.home != places.root;
        let protected = protected::list(places);
        let home_words = words(&places.home);
        // A home folder that holds or is a protected place is a wrong answer of the system.
        let odd = protected.iter().any(|g| g.reason == Reason::System && g.is_below(&home_words));
        Policy {
            administrator,
            home: (real && !odd).then(|| Guarded::new(&places.home, Reason::Personal)),
            people: places.home.parent().filter(|p| *p != places.root).map(|p| Guarded::new(p, Reason::OtherPerson)),
            temporary: [Base::Temp, Base::VarTmp].iter().filter_map(|b| places.base(*b)).map(|p| Guarded::new(p, Reason::System)).collect(),
            protected,
            personal: places.personal.iter().map(|p| Guarded::new(p, Reason::Personal)).collect(),
            of_apps: places
                .bases
                .iter()
                .filter(|(b, _)| !matches!(b, Base::Home | Base::Temp | Base::VarTmp))
                .map(|(_, p)| p.clone())
                .chain(FOLDERS_OF_APPS.iter().map(|n| places.home.join(n)))
                .map(|p| Guarded::new(&p, Reason::AppData))
                .collect(),
            root: places.root.clone(),
            now: Mutex::new(None),
            made_up: None,
            projects: Mutex::new(HashMap::new()),
        }
    }

    /// For tests: programs that seem to run.
    pub fn with_running(mut self, names: &[&str]) -> Policy {
        self.made_up = Some(Running::made_up(names));
        self
    }

    /// Checks a folder for a tool. This is the first half of the decision.
    pub fn place<'a>(&'a self, path: &Path, tool: &'a Tool) -> Result<Place<'a>> {
        let folder = self.check(path, tool)?;
        Ok(Place { policy: self, tool, path: path.to_path_buf(), folder: Arc::new(folder), checked: Instant::now() })
    }

    /// The whole decision for one item. Several items of one folder are faster through `place`.
    pub fn judge(&self, path: &Path, planned: &Snapshot, tool: &Tool, method: Method) -> Result<Allowed> {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return Err(Reason::UnclearName) };
        self.place(parent, tool)?.judge(name, planned, method)
    }

    /// True if the items of this folder may be selected for this tool. For the preview.
    pub fn check_folder(&self, path: &Path, tool: &Tool) -> Result<()> {
        self.check(path, tool).map(drop)
    }

    /// Checks the folder of a rule: it must not be, contain or lie in a protected place.
    pub fn check_scope(&self, scope: &Scope) -> Result<()> {
        self.check(&scope.folder, &Tool::Rule(scope.clone())).map(drop)
    }

    /// Checks a folder that an item goes back to.
    pub fn may_return(&self, path: &Path) -> Result<Returnable> {
        let mut steps = self.open(path, Purpose::Receive)?;
        match self.reason_against(&steps) {
            None | Some((Reason::Personal, _)) => {}
            // Cache files came from here, and only cache files may go back.
            Some((Reason::Profile, at)) if steps[at + 1..].iter().any(|s| is_cache_folder(&s.path)) => {}
            Some((Reason::Programs, at)) if is_cache_of_packed_app(&steps[at..]) => {}
            Some((reason, _)) => return Err(reason),
        }
        let Some(last) = steps.pop() else { return Err(Reason::UnclearName) };
        self.check_volume(&last.folder)?;
        Ok(Returnable { folder: last.folder, path: last.path })
    }

    /// Opens every folder on the way, refusing links and unclear names.
    fn open(&self, path: &Path, purpose: Purpose) -> Result<Vec<Step>> {
        if self.administrator {
            return Err(Reason::Administrator);
        }
        if self.home.is_none() {
            return Err(Reason::HomeUnknown);
        }
        if path.iter().skip(if cfg!(windows) { 2 } else { 1 }).any(is_unclear) {
            return Err(Reason::UnclearName);
        }
        Ok(Folder::open_all(path, purpose)?)
    }

    fn check_volume(&self, folder: &Folder) -> Result<()> {
        let facts = folder.volume_facts()?;
        match facts.reach {
            Reach::Local => {}
            Reach::Network => return Err(Reason::NetworkVolume),
            Reach::Unknown => return Err(Reason::UnknownVolume),
        }
        if facts.read_only {
            return Err(Reason::ReadOnlyVolume);
        }
        if cfg!(target_os = "macos") && ["exfat", "msdos"].contains(&facts.file_system.as_str()) {
            return Err(Reason::UnsafeVolume);
        }
        Ok(())
    }

    fn check(&self, path: &Path, tool: &Tool) -> Result<Folder> {
        let mut steps = self.open(path, Purpose::Look)?;
        let against = self.reason_against(&steps);
        match tool {
            Tool::Picked => {
                if let Some((reason, _)) = against
                    && reason != Reason::Personal
                {
                    return Err(reason);
                }
                if self.is_data_of_app(&steps) {
                    return Err(Reason::AppData);
                }
                self.check_project(&steps)?;
            }
            Tool::Rule(scope) => {
                let Some(start) = steps.iter().position(|s| s.path == scope.folder) else { return Err(Reason::OutsideRule) };
                match against {
                    None => {}
                    Some((Reason::Profile, _)) if start > 0 && is_cache_folder(&scope.folder) => {
                        if scope.requires.is_empty() || scope.not_running.is_empty() {
                            return Err(Reason::Profile);
                        }
                    }
                    // The same for apps that Linux keeps together with their data in one folder.
                    Some((Reason::Programs, at)) if start > at && is_cache_of_packed_app(&steps[at..=start]) => {
                        if scope.not_running.is_empty() {
                            return Err(Reason::Programs);
                        }
                    }
                    Some((reason, _)) => return Err(reason),
                }
                let wide = words(&scope.folder);
                let mut kept = self.protected.iter().chain(&self.personal).chain(&self.home).chain(&self.people);
                if kept.any(|g| g.is_below(&wide)) {
                    return Err(Reason::RuleTooWide);
                }
                self.check_scope_now(scope, start.checked_sub(1).map(|i| &steps[i].folder))?;
                if steps[start..].iter().filter_map(|s| s.path.file_name()).any(is_sensitive) {
                    return Err(Reason::SensitiveName);
                }
                self.check_project(&steps[..start])?;
            }
        }
        let Some(last) = steps.pop() else { return Err(Reason::UnclearName) };
        self.check_volume(&last.folder)?;
        Ok(last.folder)
    }

    fn check_scope_now(&self, scope: &Scope, parent: Option<&Folder>) -> Result<()> {
        if scope.class >= Class::Restricted {
            return Err(Reason::Class);
        }
        for name in &scope.requires {
            let proof = parent.and_then(|p| p.look(OsStr::new(name)).ok());
            if !proof.is_some_and(|m| matches!(m.snapshot.kind, Kind::File | Kind::Folder)) {
                return Err(Reason::LayoutUnknown);
            }
        }
        if !scope.not_running.is_empty() {
            let now = self.now();
            if !now.running.is_known() {
                return Err(Reason::RunningUnknown);
            }
            if let Some(name) = scope.not_running.iter().find(|n| now.running.has(n)) {
                return Err(Reason::Running(name.clone()));
            }
        }
        Ok(())
    }

    /// Walks up from the innermost folder. The first place that decides wins, so a temporary folder inside
    /// a protected one stays usable. Returns the reason and the position of the protected folder.
    fn reason_against(&self, steps: &[Step]) -> Option<(Reason, usize)> {
        let mut personal = None;
        let mut names: Vec<String> = steps.last().map(|s| words(&s.path)).unwrap_or_default();
        for (i, step) in steps.iter().enumerate().rev() {
            if i + 1 < steps.len() {
                names.pop();
            }
            let is = |g: &Guarded| g.is(&names, step.identity);
            if let Some(reason) = step.path.file_name().and_then(protected::by_name) {
                return Some((reason, i));
            }
            if let Some(g) = self.protected.iter().find(|g| is(g)) {
                return Some((g.reason.clone(), i));
            }
            if self.personal.iter().any(is) {
                personal = Some((Reason::Personal, i));
            }
            if self.home.as_ref().is_some_and(is) {
                // Cloud folders have names like "OneDrive - Company" and are not always reported by the system.
                let first = steps.get(i + 1).and_then(|s| s.path.file_name());
                return personal.or_else(|| first.is_some_and(is_cloud_folder).then_some((Reason::Personal, i + 1)));
            }
            if self.temporary.iter().any(is) {
                return personal;
            }
            if self.people.as_ref().is_some_and(is) {
                return Some((Reason::OtherPerson, i));
            }
        }
        personal
    }

    /// True for a place where an app keeps its settings, databases or parts of itself. Two equal files there are not one too
    /// many: each app looks for its own. Personal and temporary folders inside such a place stay open, for example iCloud Drive.
    fn is_data_of_app(&self, steps: &[Step]) -> bool {
        if steps.iter().filter_map(|s| s.path.file_name()).any(is_package) {
            return true;
        }
        let mut names: Vec<String> = steps.last().map(|s| words(&s.path)).unwrap_or_default();
        for (i, step) in steps.iter().enumerate().rev() {
            if i + 1 < steps.len() {
                names.pop();
            }
            let is = |g: &Guarded| g.is(&names, step.identity);
            if self.personal.iter().chain(&self.temporary).any(is) {
                return false;
            }
            if self.of_apps.iter().any(is) {
                return true;
            }
            if self.home.as_ref().is_some_and(is) {
                return steps.get(i + 1).and_then(|s| s.path.file_name()).is_some_and(is_hidden);
            }
        }
        false
    }

    /// Looks for project files from the last folder up to the home folder. Files directly in the home folder do not count.
    fn check_project(&self, steps: &[Step]) -> Result<()> {
        for step in steps.iter().rev() {
            if step.path == self.root || self.home.as_ref().is_some_and(|h| h.is(&words(&step.path), step.identity)) {
                return Ok(());
            }
            let known = self.projects.lock().unwrap_or_else(|e| e.into_inner()).get(&step.identity).copied();
            let project = match known {
                Some((at, answer)) if at.elapsed() < FRESH => answer,
                _ => {
                    let answer = is_project(&step.folder)?;
                    let mut projects = self.projects.lock().unwrap_or_else(|e| e.into_inner());
                    projects.retain(|_, (at, _)| at.elapsed() < FRESH);
                    projects.insert(step.identity, (Instant::now(), answer));
                    answer
                }
            };
            if project {
                return Err(Reason::Project);
            }
        }
        Ok(())
    }

    fn now(&self) -> Arc<Now> {
        let mut now = self.now.lock().unwrap_or_else(|e| e.into_inner());
        match &*now {
            Some(n) if n.at.elapsed() < FRESH => n.clone(),
            _ => {
                let running = self.made_up.clone().unwrap_or_else(Running::now);
                let new = Arc::new(Now { running, open: open_files().unwrap_or_default(), at: Instant::now() });
                *now = Some(new.clone());
                new
            }
        }
    }
}

fn is_cache_folder(path: &Path) -> bool {
    path.file_name().is_some_and(|n| CACHE_FOLDERS.iter().any(|c| *c == n))
}

/// Snap and Flatpak give each app a folder of its own, which stays protected. Only a browser cache in the cache folder of
/// one app is open to its rule: `snap/<app>/common/.cache/…/cache2` and `.var/app/<app>/cache/…/cache2`.
/// `steps` starts with the protected folder.
fn is_cache_of_packed_app(steps: &[Step]) -> bool {
    let names: Vec<_> = steps.iter().filter_map(|s| s.path.file_name()?.to_str()).collect();
    let rest = match names[..] {
        ["snap", _, "common", ".cache", ref rest @ ..] | ["app", _, "cache", ref rest @ ..] => rest,
        _ => return false,
    };
    cfg!(target_os = "linux") && names.len() == steps.len() && rest.iter().any(|n| CACHE_FOLDERS.contains(n))
}

/// Folders in the home folder that belong to apps, whatever the system reports.
const FOLDERS_OF_APPS: &[&str] = if cfg!(windows) {
    &["AppData"]
} else if cfg!(target_os = "macos") {
    &["Library"]
} else {
    &[]
};

/// Directly in the home folder, such names belong to programs on every system: `.config`, `.vscode`, `.bashrc`, `NTUSER.DAT`.
fn is_hidden(name: &OsStr) -> bool {
    let name = name.to_string_lossy().to_lowercase();
    name.starts_with('.') || name.starts_with("ntuser.")
}

fn is_package(name: &OsStr) -> bool {
    let name = name.to_string_lossy().to_lowercase();
    PACKAGES.iter().any(|end| name.len() > end.len() && name.ends_with(end))
}

fn is_cloud_folder(name: &OsStr) -> bool {
    let name = name.to_string_lossy().to_lowercase();
    ["onedrive", "dropbox", "google drive", "icloud"].iter().any(|c| name.starts_with(c))
}

fn is_project(folder: &Folder) -> Result<bool> {
    if MARKERS.iter().any(|m| folder.look(OsStr::new(m)).is_ok()) {
        return Ok(true);
    }
    let mut found = false;
    let read = folder.entries(&mut |e| {
        let name = e.name.to_string_lossy().to_lowercase();
        found = MARKER_ENDS.iter().any(|end| name.len() > end.len() && name.ends_with(end));
        !found
    });
    match read {
        Ok(()) => Ok(found),
        // Folders above may be passed but not listed. They belong to the system then, not to a project.
        Err(phclean_platform::Problem::AccessDenied) => Ok(false),
        Err(e) => Err(e.into()),
    }
}

impl Place<'_> {
    /// The second half of the decision, for one item, immediately before it is moved.
    pub fn judge(&mut self, name: &OsStr, planned: &Snapshot, method: Method) -> Result<Allowed> {
        // The folder could have been moved to a protected place since it was opened.
        if self.checked.elapsed() > FRESH {
            self.folder = Arc::new(self.policy.check(&self.path, self.tool)?);
            self.checked = Instant::now();
        }
        if is_unclear(name) {
            return Err(Reason::UnclearName);
        }
        if let Some(reason) = protected::by_name(name) {
            return Err(reason);
        }
        let now = self.folder.look(name)?;
        match now.snapshot.kind {
            Kind::File => {}
            Kind::Link => return Err(Reason::Link),
            Kind::Folder | Kind::Other => return Err(Reason::NotAFile),
        }
        if now.snapshot != *planned {
            return Err(Reason::Changed);
        }
        if now.cloud_only {
            return Err(Reason::CloudOnly);
        }
        if !now.mine {
            return Err(Reason::OwnedByOther);
        }
        if self.policy.now().open.contains(&now.snapshot.identity) {
            return Err(Reason::InUse);
        }
        match self.tool {
            Tool::Picked if method == Method::Delete => return Err(Reason::NotForDeletion),
            Tool::Picked => {
                let home = self.policy.home.as_ref();
                if is_hidden(name) && home.is_some_and(|h| self.folder.identity().is_ok_and(|i| h.is(&words(&self.path), i))) {
                    return Err(Reason::AppData);
                }
            }
            Tool::Rule(scope) => self.judge_for_rule(name, &now, scope, method)?,
        }
        Ok(Allowed { folder: self.folder.clone(), path: self.path.join(name), name: name.to_owned(), snapshot: now.snapshot, method })
    }

    fn judge_for_rule(&self, name: &OsStr, now: &Meta, scope: &Scope, method: Method) -> Result<()> {
        if is_sensitive(name) {
            return Err(Reason::SensitiveName);
        }
        if method == Method::Delete && scope.class != Class::Safe {
            return Err(Reason::NotForDeletion);
        }
        if !is_old_enough(now, scope.min_age, SystemTime::now()) {
            return Err(Reason::Recent);
        }
        if self.folder.is_locked(name)? {
            return Err(Reason::InUse);
        }
        Ok(())
    }
}

/// Times in the future count as recent.
fn is_old_enough(meta: &Meta, min_age: Duration, now: SystemTime) -> bool {
    if min_age.is_zero() {
        return true;
    }
    let now = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as i128);
    let last = meta.snapshot.modified.max(meta.accessed) as i128;
    now - last >= min_age.as_nanos() as i128
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use phclean_testkit::World;

    /// Real folders of the system, only looked at.
    #[test]
    fn volumes_that_are_never_cleaned() {
        let world = World::new();
        let policy = Policy::new(&world.places, false);
        let check = |path: &str| policy.check_volume(&Folder::open(Path::new(path)).unwrap());
        assert_eq!(policy.check_volume(&Folder::open(&world.places.home).unwrap()), Ok(()));
        if cfg!(target_os = "linux") {
            assert_eq!(check("/proc"), Err(Reason::UnknownVolume));
        } else {
            // The system volume of a Mac is read-only.
            assert_eq!(check("/"), Err(Reason::ReadOnlyVolume));
        }
    }
}
