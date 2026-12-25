//! Trash specification 1.0: https://specifications.freedesktop.org/trash/1.0

use crate::folder::{Folder, Kind, Refusal, move_checked};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

type Any = Box<dyn std::error::Error>;

pub struct Trash {
    pub root: PathBuf,
    /// The top folder of the volume. Places are stored relative to it. None in the home Trash.
    top: Option<PathBuf>,
}

#[derive(Debug)]
pub struct Trashed {
    pub name: OsString,
    pub place: PathBuf,
    pub date: String,
}

impl Trash {
    pub fn home(data_home: &Path) -> Result<Trash, Any> {
        let root = data_home.join("Trash");
        prepare(&root)?;
        Ok(Trash { root, top: None })
    }

    /// The Trash for a volume. `.Trash` is used only if it is a real folder with the sticky bit.
    pub fn volume(top: &Path, user: u32) -> Result<Trash, Any> {
        let shared = top.join(".Trash");
        let root = match fs::symlink_metadata(&shared) {
            Ok(m) if m.is_dir() && m.mode() & 0o1000 != 0 => shared.join(user.to_string()),
            _ => top.join(format!(".Trash-{user}")),
        };
        prepare(&root)?;
        Ok(Trash { root, top: Some(top.to_path_buf()) })
    }

    pub fn put(&self, path: &Path) -> Result<OsString, Any> {
        let (parent, name) = (path.parent().ok_or("no parent")?, path.file_name().ok_or("no name")?);
        let from = Folder::open(parent)?;
        let stamp = from.item(name)?.stamp();
        let files = Folder::open(&self.root.join("files"))?;
        let stored = match &self.top {
            Some(top) => path.strip_prefix(top)?,
            None => path,
        };
        let text = format!("[Trash Info]\nPath={}\nDeletionDate={}\n", encode(stored), now());
        for n in 0..10_000 {
            let mut own = short(name);
            if n > 0 {
                own.push(format!(".{n}"));
            }
            // The info file comes first and reserves the name.
            let info = self.info(&own);
            match fs::File::options().write(true).create_new(true).mode(0o600).open(&info) {
                Ok(mut f) => {
                    f.write_all(text.as_bytes())?;
                    f.sync_all()?;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
            match move_checked(&from, name, &stamp, &files, &own) {
                Ok(()) => return Ok(own),
                Err(e) => {
                    fs::remove_file(&info)?;
                    if e != Refusal::Exists {
                        return Err(e.into());
                    }
                }
            }
        }
        Err("no free name".into())
    }

    pub fn list(&self) -> Result<Vec<Trashed>, Any> {
        let mut all = Vec::new();
        for entry in fs::read_dir(self.root.join("info"))? {
            let file = entry?.path();
            let (Some(name), Some("trashinfo")) = (file.file_stem(), file.extension().and_then(OsStr::to_str)) else { continue };
            let text = fs::read_to_string(&file)?;
            let value = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)).map(str::to_owned);
            let (Some(place), Some(date)) = (value("Path="), value("DeletionDate=")) else { continue };
            let place = PathBuf::from(decode(&place));
            // An entry must not lead out of its volume.
            if place.components().any(|c| matches!(c, std::path::Component::ParentDir)) || (self.top.is_some() && place.is_absolute()) {
                continue;
            }
            let place = match &self.top {
                Some(top) => top.join(place),
                None => place,
            };
            all.push(Trashed { name: name.to_owned(), place, date });
        }
        Ok(all)
    }

    /// Puts an item back. Never overwrites, and follows no link on the way.
    pub fn restore(&self, item: &Trashed) -> Result<(), Any> {
        let files = Folder::open(&self.root.join("files"))?;
        let (parent, name) = (item.place.parent().ok_or("no parent")?, item.place.file_name().ok_or("no name")?);
        let stamp = files.item(&item.name)?.stamp();
        move_checked(&files, &item.name, &stamp, &Folder::open(parent)?, name)?;
        fs::remove_file(self.info(&item.name))?;
        Ok(())
    }

    fn info(&self, name: &OsStr) -> PathBuf {
        let mut file = name.to_owned();
        file.push(".trashinfo");
        self.root.join("info").join(file)
    }
}

fn prepare(root: &Path) -> Result<(), Any> {
    for folder in [root.to_path_buf(), root.join("files"), root.join("info")] {
        if let Err(e) = fs::DirBuilder::new().mode(0o700).recursive(folder == root).create(&folder)
            && e.kind() != std::io::ErrorKind::AlreadyExists
        {
            return Err(e.into());
        }
        let (parent, name) = (folder.parent().ok_or("no parent")?, folder.file_name().ok_or("no name")?);
        if Folder::open(parent)?.item(name)?.stamp().kind != Kind::Folder {
            return Err("the Trash folder is a link".into());
        }
    }
    Ok(())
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

/// The specification asks for local time. The test uses UTC, because the standard library has no time zones.
fn now() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
    let (days, rest) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}", rest / 3600, rest / 60 % 60, rest % 60)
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
    }
}
