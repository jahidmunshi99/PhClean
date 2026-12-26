//! Trash specification 1.0: https://specifications.freedesktop.org/trash/1.0

use super::{Bin, NotTrashed, Put, Trashed, read_small};
use crate::dir::Dir;
use crate::engine::top_of_volume;
use crate::time;
use phclean_platform::{Folder, Kind, Places, Problem, Result, Snapshot, volumes};
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

pub struct SystemBin {
    home: PathBuf,
    user: u32,
    /// Top folders of the other volumes. Tests name them, otherwise the system is asked.
    tops: Option<Vec<PathBuf>>,
}

impl SystemBin {
    pub fn new(places: &Places) -> SystemBin {
        // PhClean's own folder is in the same data folder as the Trash.
        let data = places.own.parent().unwrap_or(&places.home);
        SystemBin { home: data.join("Trash"), user: rustix::process::geteuid().as_raw(), tops: None }
    }

    pub fn with_volumes(mut self, tops: Vec<PathBuf>) -> SystemBin {
        self.tops = Some(tops);
        self
    }

    /// The Trash for a volume other than the one of the home folder. `.Trash` is used only if it is a real folder with the sticky bit.
    fn on_volume(&self, top: &Path) -> PathBuf {
        let shared = top.join(".Trash");
        match std::fs::symlink_metadata(&shared) {
            Ok(m) if m.is_dir() && m.mode() & 0o1000 != 0 => shared.join(self.user.to_string()),
            _ => top.join(format!(".Trash-{}", self.user)),
        }
    }

    /// The Trash folder for items of this folder, and the top of the volume if it is not the home Trash.
    fn root_for(&self, from: &Dir) -> Result<(PathBuf, Option<PathBuf>)> {
        let volume = from.identity()?.volume;
        if Dir::open_or_create(&self.home)?.identity()?.volume == volume {
            return Ok((self.home.clone(), None));
        }
        let top = top_of_volume(from.path(), volume)?;
        Ok((self.on_volume(&top), Some(top)))
    }

    fn read(&self, root: &Path, top: Option<&Path>, all: &mut Vec<Trashed>) -> Result<()> {
        let open = |name: &str| Folder::open(root)?.child(OsStr::new(name));
        let (info, files) = match (open("info"), open("files")) {
            (Err(Problem::NotFound), _) | (_, Err(Problem::NotFound)) => return Ok(()),
            (info, files) => (info?, files?),
        };
        info.entries(&mut |e| {
            let Some(name) = e.name.as_bytes().strip_suffix(b".trashinfo").map(OsStr::from_bytes) else { return true };
            let Ok(item) = files.look(name) else { return true };
            let text = read_small(&info, &e.name).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
            let value = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)).map(str::to_owned);
            let from = value("Path=").map(|p| PathBuf::from(decode(&p))).filter(|p| {
                // An entry must not lead out of its volume.
                !p.components().any(|c| matches!(c, Component::ParentDir)) && p.is_absolute() == top.is_none()
            });
            let is_folder = item.snapshot.kind == Kind::Folder;
            all.push(Trashed {
                place: root.join("files").join(name),
                from: from.map(|p| top.map_or(p.clone(), |t| t.join(p))),
                is_folder,
                size: (!is_folder).then_some(item.snapshot.size),
                deleted_at: value("DeletionDate=").and_then(|d| from_date(&d)),
            });
            true
        })
    }
}

#[allow(private_interfaces)]
impl Bin for SystemBin {
    fn put(&self, from: &Dir, name: &OsStr, planned: &Snapshot) -> Put {
        let (root, top) = self.root_for(from)?;
        let trash = Dir::open_or_create(&root).map_err(|_| Problem::TrashUnavailable)?;
        if !Folder::open(root.parent().unwrap_or(&root))?.look(root.file_name().unwrap_or_default())?.mine {
            return Err(Problem::TrashUnavailable.into());
        }
        let ready = |name: &str| Dir::open_or_create(&trash.path().join(name)).map_err(|_| Problem::TrashUnavailable);
        let (info, files) = (ready("info")?, ready("files")?);
        let path = from.path().join(name);
        let stored = match &top {
            Some(top) => path.strip_prefix(top).map_err(|_| Problem::InvalidName)?,
            None => &path,
        };
        let d = time::local(time::seconds());
        let date = format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", d.year, d.month, d.day, d.hour, d.minute, d.second);
        let text = format!("[Trash Info]\nPath={}\nDeletionDate={date}\n", encode(stored));
        for n in 0..10_000 {
            let mut own = short(name);
            if n > 0 {
                own.push(format!(".{n}"));
            }
            // The info file comes first and reserves the name.
            match info.write_new(&info_name(&own), text.as_bytes()) {
                Err(Problem::Exists) => continue,
                other => other?,
            }
            info.sync(false)?;
            crate::fence::step();
            match from.move_to(name, planned, &files, &own) {
                Ok(()) => {
                    files.sync(false)?;
                    return Ok(root.join("files").join(own));
                }
                // It keeps its note, so that every Trash window shows it.
                Err(problem @ Problem::SwappedAndKept) => return Err(NotTrashed { problem, stray: Some(root.join("files").join(own)) }),
                Err(e) => {
                    self.forget(&root.join("files").join(&own))?;
                    match e {
                        Problem::Exists => {}
                        Problem::OtherVolume => return Err(Problem::TrashUnavailable.into()),
                        e => return Err(e.into()),
                    }
                }
            }
        }
        Err(Problem::TrashUnavailable.into())
    }

    fn list(&self) -> Result<Vec<Trashed>> {
        let mut all = Vec::new();
        self.read(&self.home, None, &mut all)?;
        let tops = self.tops.clone().unwrap_or_else(|| volumes().into_iter().map(|v| v.place).collect());
        for top in tops {
            // A volume without a readable Trash has nothing to show.
            let _ = self.read(&self.on_volume(&top), Some(&top), &mut all);
        }
        Ok(all)
    }

    fn forget(&self, place: &Path) -> Result<()> {
        let (Some(root), Some(name)) = (place.parent().and_then(Path::parent), place.file_name()) else { return Err(Problem::InvalidName) };
        let info = Dir::open(&root.join("info"))?;
        let note = info_name(name);
        let planned = info.look(&note)?.snapshot;
        info.delete_file(&note, &planned)
    }
}

fn info_name(name: &OsStr) -> OsString {
    let mut file = name.to_owned();
    file.push(".trashinfo");
    file
}

/// Leaves room for ".9999" and ".trashinfo" within 255 bytes.
fn short(name: &OsStr) -> OsString {
    let bytes = name.as_bytes();
    if bytes.len() <= 240 {
        return name.to_owned();
    }
    let mut end = 240;
    while end > 0 && bytes[end] & 0xc0 == 0x80 {
        end -= 1;
    }
    OsString::from_vec(bytes[..end].to_vec())
}

fn encode(path: &Path) -> String {
    let keep = |b: u8| b.is_ascii_alphanumeric() || b"/-_.~".contains(&b);
    path.as_os_str().as_bytes().iter().map(|&b| if keep(b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn decode(text: &str) -> OsString {
    let bytes = text.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < bytes.len() {
        let hex = |b: u8| (b as char).to_digit(16);
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(a), Some(b)) = (hex(bytes[i + 1]), hex(bytes[i + 2]))
        {
            out.push((a * 16 + b) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    OsString::from_vec(out)
}

/// Reads the local date of the specification.
fn from_date(text: &str) -> Option<i64> {
    let mut n = text.trim().split(['-', 'T', ':']).map(|p| p.get(..2.max(p.len())).and_then(|p| p.parse::<i64>().ok()));
    let mut next = || n.next().flatten();
    let (y, m, d, h, min, s) = (next()?, next()?, next()?, next()?, next()?, next()?);
    let is_time = (0..24).contains(&h) && (0..60).contains(&min) && (0..=60).contains(&s);
    if !(1970..=9999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) || !is_time {
        return None;
    }
    // A date to days: https://howardhinnant.github.io/date_algorithms.html#days_from_civil
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some(time::from_local(days * 86_400 + h * 3600 + min * 60 + s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_signs_survive() {
        for name in ["/a b/ü%41.txt", "/new\nline", "/end%", "/%zz"] {
            assert_eq!(decode(&encode(Path::new(name))), OsString::from(name));
        }
    }

    #[test]
    fn long_names_are_cut_between_letters() {
        assert_eq!(short(OsStr::new(&"é".repeat(127))).to_str().unwrap().chars().count(), 120);
        assert_eq!(short(OsStr::new(&format!("a{}", "é".repeat(127)))).len(), 239);
        assert_eq!(short(OsStr::new(&"a".repeat(240))).len(), 240);
    }

    #[test]
    fn a_shared_trash_must_be_a_real_folder_with_the_sticky_bit() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let area = phclean_testkit::Area::new(None).unwrap();
        let top = area.dir("top").unwrap();
        let bin = SystemBin { home: top.join("home"), user: 7, tops: None };
        let (shared, own) = (top.join(".Trash"), top.join(".Trash-7"));
        assert_eq!(bin.on_volume(&top), own);
        std::fs::create_dir(&shared).unwrap();
        let mode = |m| std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(m)).unwrap();
        mode(0o777);
        assert_eq!(bin.on_volume(&top), own);
        mode(0o1777);
        assert_eq!(bin.on_volume(&top), shared.join("7"));
        let real = top.join("real");
        std::fs::rename(&shared, &real).unwrap();
        symlink(&real, &shared).unwrap();
        assert_eq!(bin.on_volume(&top), own);
    }

    #[test]
    fn dates_of_other_programs() {
        let now = 1_798_199_999;
        let d = time::local(now);
        let text = format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", d.year, d.month, d.day, d.hour, d.minute, d.second);
        assert_eq!(from_date(&text), Some(now));
        for (text, seconds) in [("2000-01-31T00:00:00", 949_276_800), ("2000-02-29T01:02:03", 951_786_123), ("2000-03-01T00:00:00", 951_868_800)] {
            assert_eq!(from_date(text), Some(time::from_local(seconds)), "{text}");
        }
        for bad in ["", "yesterday", "2026-13-01T00:00:00", "2026-12-25", "2026-12-25T9223372036854775807:00:00", "2026-12-25T24:00:00", "2026-12-25T10:60:00"]
        {
            assert_eq!(from_date(bad), None, "{bad}");
        }
    }
}
