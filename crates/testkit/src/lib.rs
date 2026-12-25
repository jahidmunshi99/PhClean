//! The marked folder. Every test works only inside one.

#![allow(clippy::disallowed_methods)]

mod world;

pub use world::{World, age, meta, snapshot};

use std::fs;
use std::io::{Error, Result};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MARKER: &str = ".phclean-made-up-files";
const PREFIX: &str = "phclean-test-";

pub struct Area {
    root: PathBuf,
    keep: bool,
}

impl Area {
    /// Creates a new empty folder with a marker file below `base`, or below the temporary folder.
    pub fn new(base: Option<&Path>) -> Result<Area> {
        let base = base.map(Path::to_path_buf).unwrap_or_else(std::env::temp_dir);
        let base = plain(fs::canonicalize(base)?);
        static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let count = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed); // some clocks are too slow for parallel tests
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = base.join(format!("{PREFIX}{}-{nanos:x}-{count}", std::process::id()));
        fs::create_dir(&root)?; // fails if it exists
        fs::write(root.join(MARKER), "Made-up files of a PhClean test. Safe to delete.\n")?;
        Ok(Area { root, keep: false })
    }

    /// Uses an area that another run created, for example the parent of a crash test.
    pub fn existing(root: &Path) -> Result<Area> {
        let area = Area { root: plain(fs::canonicalize(root)?), keep: true };
        area.guard(&area.root)?;
        Ok(area)
    }

    /// Leaves the files for another run.
    pub fn keep(mut self) {
        self.keep = true;
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The path of `name` in the area. Refuses anything that would leave it.
    pub fn path(&self, name: impl AsRef<Path>) -> Result<PathBuf> {
        // Rebuilt from its parts, because shell calls on Windows accept only "\".
        let path: PathBuf = self.root.join(name).components().collect();
        self.guard(&path)?;
        Ok(path)
    }

    /// Refuses a path outside the area, a path with "..", and an area without its marker.
    pub fn guard(&self, path: &Path) -> Result<()> {
        let refuse = |why: &str| Err(Error::other(format!("refused, {why}: {}", path.display())));
        let named = self.root.file_name().is_some_and(|n| n.to_string_lossy().starts_with(PREFIX));
        if !named || !fs::symlink_metadata(self.root.join(MARKER)).is_ok_and(|m| m.is_file()) {
            return refuse("the test area has no marker");
        }
        if !path.starts_with(&self.root) {
            return refuse("outside the test area");
        }
        if path.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir)) {
            return refuse("the path is not plain");
        }
        Ok(())
    }

    pub fn dir(&self, name: impl AsRef<Path>) -> Result<PathBuf> {
        let path = self.path(name)?;
        fs::create_dir_all(&path)?;
        Ok(path)
    }

    pub fn file(&self, name: impl AsRef<Path>, content: &[u8]) -> Result<PathBuf> {
        let path = self.path(name)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, content)?;
        Ok(path)
    }
}

impl Drop for Area {
    fn drop(&mut self) {
        // remove_dir_all does not follow links.
        if !self.keep && self.guard(&self.root).is_ok() && fs::remove_dir_all(&self.root).is_err() {
            eprintln!("could not remove {}", self.root.display());
        }
    }
}

/// Removes the `\\?\` that Windows adds, because shell calls do not accept it.
fn plain(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(short) => match short.strip_prefix("UNC") {
            Some(share) => PathBuf::from(format!(r"\{share}")),
            None => PathBuf::from(short),
        },
        _ => path,
    }
}

/// Creates a link to a folder: a junction on Windows, which needs no special right, otherwise a symbolic link.
pub fn link_dir(target: &Path, link: &Path) -> Result<()> {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    {
        // Fixed command with two paths of the test area.
        let done = std::process::Command::new("cmd").args(["/D", "/C", "mklink", "/J"]).arg(link).arg(target).output()?;
        if done.status.success() { Ok(()) } else { Err(Error::other(String::from_utf8_lossy(&done.stderr).into_owned())) }
    }
}

pub fn link_file(target: &Path, link: &Path) -> Result<()> {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    return std::os::windows::fs::symlink_file(target, link);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_everything_outside() {
        let area = Area::new(None).unwrap();
        assert!(area.path("a/b").is_ok());
        assert!(area.path("../x").is_err());
        assert!(area.guard(Path::new("/")).is_err());
        assert!(area.guard(area.root().parent().unwrap()).is_err());
        assert!(area.path(std::env::temp_dir().join("other")).is_err());
        fs::remove_file(area.root().join(MARKER)).unwrap();
        assert!(area.path("a").is_err(), "no marker");
        fs::write(area.root().join(MARKER), "").unwrap();
    }

    #[test]
    fn removes_a_link_but_not_its_target() {
        let outside = Area::new(None).unwrap();
        let precious = outside.file("keep.txt", b"keep").unwrap();
        let area = Area::new(None).unwrap();
        link_dir(outside.root(), &area.path("link").unwrap()).unwrap();
        let root = area.root().to_path_buf();
        drop(area);
        assert!(!root.exists());
        assert!(precious.exists());
    }
}
