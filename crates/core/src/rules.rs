//! Cleaning rules. A file becomes a candidate only when a named rule explains why.

use crate::matches;
use crate::scan::{Control, Exclusions, Scan, scan};
use crate::tree::Id;
use phclean_platform::{Base, Folder, Kind, Places, Problem};
use phclean_safety::{Class, Policy, Reason, Scope, is_sensitive};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

macro_rules! rules {
    ($system:literal: $($name:literal)*) => { &[$(($name, include_str!(concat!("../../../rules/", $system, "/", $name, ".toml")))),*] };
}

/// The rules of all three systems are part of the program. Nothing is downloaded.
pub const WINDOWS: &[(&str, &str)] =
    rules!("windows": "cargo" "chrome" "crash-dumps" "edge" "firefox" "gradle" "npm" "pip" "temp" "thumbnails" "vscode-cache" "vscode-logs");
pub const MACOS: &[(&str, &str)] =
    rules!("macos": "cargo" "chrome" "crash-reports" "edge" "firefox" "gradle" "npm" "pip" "safari" "temp" "vscode-cache" "vscode-logs");
pub const LINUX: &[(&str, &str)] = rules!("linux": "cargo" "chrome" "edge" "firefox" "gradle" "npm" "pip" "temp" "thumbnails" "vscode-cache" "vscode-logs");

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    BrowserCache,
    AppCache,
    Thumbnails,
    Temporary,
    CrashReports,
    Logs,
    DeveloperCache,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    rule: Head,
    #[serde(default)]
    location: Vec<Location>,
    #[serde(default)]
    conditions: Conditions,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Head {
    id: String,
    name: String,
    category: Category,
    class: String,
    reason: String,
    effect: String,
    source: String,
    /// False for groups that the user has to switch on.
    #[serde(default = "yes")]
    default: bool,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Location {
    base: String,
    path: String,
    /// Patterns for the one level that `{profile}` stands for.
    #[serde(default)]
    profile: Vec<String>,
    #[serde(default)]
    requires: Vec<String>,
    /// Patterns for file names. Empty means all files.
    #[serde(default)]
    files: Vec<String>,
    /// Longer than the condition of the rule.
    #[serde(default)]
    min_age_hours: u64,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Conditions {
    #[serde(default)]
    not_running: Vec<String>,
    #[serde(default)]
    min_age_hours: u64,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub category: Category,
    pub class: Class,
    pub reason: String,
    pub effect: String,
    pub source: String,
    /// Developer caches are off until the user switches them on.
    pub on_by_default: bool,
    locations: Vec<(Base, Location)>,
    not_running: Vec<String>,
    min_age: u64,
}

#[derive(Debug, thiserror::Error, PartialEq)]
#[error("rule {0}: {1}")]
pub struct RuleError(pub String, pub String);

impl Rule {
    /// Reads one rule and refuses everything that is not clearly right.
    pub fn parse(file: &str, text: &str) -> Result<Rule, RuleError> {
        let wrong = |why: String| RuleError(file.into(), why);
        let f: File = toml::from_str(text).map_err(|e| wrong(e.to_string()))?;
        let class = match f.rule.class.as_str() {
            "SAFE" => Class::Safe,
            "REVIEW" => Class::Review,
            other => return Err(wrong(format!("class {other:?}"))),
        };
        for (what, text) in [("id", &f.rule.id), ("name", &f.rule.name), ("reason", &f.rule.reason), ("effect", &f.rule.effect)] {
            if text.trim().is_empty() {
                return Err(wrong(format!("no {what}")));
            }
        }
        if !f.rule.source.starts_with("https://") {
            return Err(wrong("no source".into()));
        }
        if f.location.is_empty() {
            return Err(wrong("no location".into()));
        }
        let mut locations = Vec::new();
        for l in f.location {
            let base = base(&l.base).ok_or_else(|| wrong(format!("base {:?}", l.base)))?;
            // Only the temporary folders are disposable as a whole.
            if l.path.is_empty() && !matches!(base, Base::Temp | Base::VarTmp) {
                return Err(wrong("the location is a whole system folder".into()));
            }
            if !l.path.is_empty() {
                for part in l.path.split('/') {
                    if part.is_empty() || part == "." || part == ".." || part.contains(['*', '\\', ':', '?']) || part.contains('{') && part != "{profile}" {
                        return Err(wrong(format!("path {:?}", l.path)));
                    }
                }
            }
            if l.path.contains("{profile}") == l.profile.is_empty() || l.path.ends_with("{profile}") || l.path.matches("{profile}").count() > 1 {
                return Err(wrong("profile".into()));
            }
            if l.path.is_empty() && f.conditions.min_age_hours.max(l.min_age_hours) < 24 {
                return Err(wrong("temporary files need a minimum age".into()));
            }
            locations.push((base, l));
        }
        Ok(Rule {
            id: f.rule.id,
            name: f.rule.name,
            category: f.rule.category,
            class,
            reason: f.rule.reason,
            effect: f.rule.effect,
            source: f.rule.source,
            on_by_default: f.rule.default,
            locations,
            not_running: f.conditions.not_running,
            min_age: f.conditions.min_age_hours,
        })
    }

    /// The folders of this rule that exist on this computer. A layout that does not fit gives none.
    pub fn places(&self, places: &Places) -> Vec<Spot> {
        let mut found = Vec::new();
        for (base, l) in &self.locations {
            let Some(base) = places.base(*base) else { continue };
            for folder in expand(base, l) {
                let exists = Folder::open(&folder);
                if matches!(exists, Err(Problem::NotFound | Problem::InvalidName)) {
                    continue;
                }
                let scope = Scope {
                    rule: self.id.clone(),
                    folder,
                    class: self.class,
                    not_running: self.not_running.clone(),
                    min_age: Duration::from_secs(self.min_age.max(l.min_age_hours) * 3600),
                    requires: l.requires.clone(),
                };
                found.push(Spot { scope, files: l.files.clone() });
            }
        }
        found
    }
}

/// One real folder of a rule.
#[derive(Clone, Debug)]
pub struct Spot {
    pub scope: Scope,
    files: Vec<String>,
}

impl Spot {
    fn wants(&self, name: &str) -> bool {
        self.files.is_empty() || self.files.iter().any(|p| matches(p, name, true))
    }
}

fn base(name: &str) -> Option<Base> {
    Some(match name {
        "Home" => Base::Home,
        "LocalAppData" => Base::LocalAppData,
        "LocalLowAppData" => Base::LocalLowAppData,
        "RoamingAppData" => Base::RoamingAppData,
        "Caches" => Base::Caches,
        "Logs" => Base::Logs,
        "Containers" => Base::Containers,
        "Cache" => Base::Cache,
        "State" => Base::State,
        "Config" => Base::Config,
        "Temp" => Base::Temp,
        "VarTmp" => Base::VarTmp,
        _ => return None,
    })
}

/// Replaces `{profile}` by the folders that really exist.
fn expand(base: &Path, l: &Location) -> Vec<PathBuf> {
    let join = |to: &Path, text: &str| text.split('/').filter(|p| !p.is_empty()).fold(to.to_path_buf(), |path, part| path.join(part));
    let Some((before, after)) = l.path.split_once("{profile}") else { return vec![join(base, &l.path)] };
    let above = join(base, before);
    let mut names = Vec::new();
    if let Ok(folder) = Folder::open(&above) {
        let _ = folder.entries(&mut |e| {
            if e.meta.snapshot.kind == Kind::Folder && l.profile.iter().any(|p| matches(p, &e.name.to_string_lossy(), false)) {
                names.push(e.name);
            }
            true
        });
    }
    names.sort();
    names.iter().map(|n| join(&above.join(n), after)).collect()
}

/// The built-in rules of this system.
pub fn built_in() -> Result<Vec<Rule>, RuleError> {
    let files = if cfg!(windows) {
        WINDOWS
    } else if cfg!(target_os = "macos") {
        MACOS
    } else {
        LINUX
    };
    files.iter().map(|(name, text)| Rule::parse(name, text)).collect()
}

/// What one rule found in one folder.
pub struct Found {
    pub rule: usize,
    pub spot: Spot,
    /// Why nothing here can be cleaned right now, for example because the browser is open.
    pub refused: Option<Reason>,
    pub items: Vec<Id>,
    /// Size on disk of these items. Files with several names free nothing until all names are gone.
    pub on_disk: u64,
    pub size: u64,
    /// Left out because they were used recently.
    pub recent: u64,
    /// Folders below that could not be read. Their size is unknown.
    pub unreadable: u64,
}

pub struct QuickScan {
    pub scan: Scan,
    pub found: Vec<Found>,
}

/// Looks only at the places that the given rules name.
pub fn quick_scan(rules: &[&Rule], places: &Places, policy: &Policy, exclusions: &Exclusions, control: &Control) -> QuickScan {
    let spots: Vec<(usize, Spot)> = rules.iter().enumerate().flat_map(|(i, r)| r.places(places).into_iter().map(move |s| (i, s))).collect();
    let roots: Vec<PathBuf> = spots.iter().map(|(_, s)| s.scope.folder.clone()).collect();
    let scan = scan(&roots, exclusions, control);
    let mut by_root: BTreeMap<Id, Found> = BTreeMap::new();
    for (rule, spot) in spots {
        // A folder that is missing here was unreadable, excluded, or already belongs to another rule.
        let Some(root) = scan.tree.roots().iter().find(|r| r.path == spot.scope.folder && !by_root.contains_key(&r.id)) else { continue };
        let refused = policy.check_scope(&spot.scope).err();
        by_root.insert(root.id, Found { rule, spot, refused, items: Vec::new(), on_disk: 0, size: 0, recent: 0, unreadable: 0 });
    }
    let tree = &scan.tree;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as i64);
    for id in tree.ids() {
        let Some(found) = by_root.get_mut(&tree.root(id).id) else { continue };
        let name = tree.name(id);
        // One file with personal data stops the whole rule for this folder: the layout is not what the rule expects.
        if is_sensitive(&name) && tree.parent(id).is_some() {
            found.refused = Some(Reason::SensitiveName);
        }
        if tree.unreadable().contains_key(&id) {
            found.unreadable += 1;
        }
        if tree.kind(id) != Kind::File || tree.is_cloud_only(id) || !tree.is_mine(id) || !found.spot.wants(&name.to_string_lossy()) {
            continue;
        }
        let last = tree.modified(id).max(tree.accessed(id));
        if now.saturating_sub(last) < found.spot.scope.min_age.as_nanos() as i64 {
            found.recent += 1;
            continue;
        }
        found.items.push(id);
        if !tree.is_another_name(id) {
            found.on_disk += tree.on_disk(id);
            found.size += tree.size(id);
        }
    }
    QuickScan { found: by_root.into_values().collect(), scan }
}
