//! Where the space went. Uses the tree of the scan, so all screens agree.

use crate::tree::{Id, Tree};
use phclean_platform::Kind;
use std::ops::AddAssign;

/// Areas for one folder at most. The interface cannot show more in a useful way.
pub const MOST_AREAS: usize = 2_000;
pub const LARGE: u64 = 100 * 1000 * 1000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Total {
    pub on_disk: u64,
    pub size: u64,
    pub files: u64,
    /// Folders in it that could not be read. If this is not 0, the real size is larger.
    pub unknown: u64,
}

impl AddAssign for Total {
    fn add_assign(&mut self, other: Total) {
        self.on_disk += other.on_disk;
        self.size += other.size;
        self.files += other.files;
        self.unknown += other.unknown;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub id: Id,
    pub total: Total,
}

/// The content of one folder, the largest first.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Areas {
    pub areas: Vec<Area>,
    /// "Other, N items": everything that is too small for an own area.
    pub other: Total,
    pub other_items: u64,
}

pub struct Analysis<'a> {
    tree: &'a Tree,
    totals: Vec<Total>,
    /// All items, sorted by their parent, and where the children of each item begin.
    children: Vec<Id>,
    starts: Vec<u32>,
}

impl<'a> Analysis<'a> {
    pub fn new(tree: &'a Tree) -> Analysis<'a> {
        let mut totals = vec![Total::default(); tree.len()];
        let mut starts = vec![0u32; tree.len() + 1];
        // Parents always have smaller numbers than their children.
        for id in tree.ids().rev() {
            let own = &mut totals[id as usize];
            if tree.kind(id) != Kind::Folder && !tree.is_another_name(id) {
                *own += Total { on_disk: tree.on_disk(id), size: tree.size(id), files: u64::from(tree.kind(id) == Kind::File), unknown: 0 };
            }
            if let Some(rest) = tree.rest(id) {
                *own += Total { on_disk: rest.on_disk, size: rest.size, files: rest.files, unknown: 0 };
            }
            if tree.unreadable().contains_key(&id) {
                own.unknown += 1;
            }
            let own = *own;
            if let Some(parent) = tree.parent(id) {
                totals[parent as usize] += own;
                starts[parent as usize + 1] += 1;
            }
        }
        for i in 1..starts.len() {
            starts[i] += starts[i - 1];
        }
        let mut next = starts.clone();
        let mut children = vec![0; tree.len() - tree.roots().len()];
        for id in tree.ids() {
            if let Some(parent) = tree.parent(id) {
                let at = &mut next[parent as usize];
                children[*at as usize] = id;
                *at += 1;
            }
        }
        Analysis { tree, totals, children, starts }
    }

    pub fn total(&self, id: Id) -> Total {
        self.totals[id as usize]
    }

    fn children(&self, id: Id) -> &[Id] {
        &self.children[self.starts[id as usize] as usize..self.starts[id as usize + 1] as usize]
    }

    pub fn folder(&self, id: Id, most: usize) -> Areas {
        let mut areas: Vec<Area> = self.children(id).iter().map(|&id| Area { id, total: self.total(id) }).collect();
        areas.sort_by(|a, b| b.total.on_disk.cmp(&a.total.on_disk).then_with(|| self.tree.name(a.id).cmp(&self.tree.name(b.id))));
        let mut small = areas.split_off(areas.len().min(most.min(MOST_AREAS)));
        // Something unknown is never hidden among the small ones.
        areas.extend(small.extract_if(.., |a| a.total.unknown > 0));
        let mut found = Areas { areas, other: Total::default(), other_items: small.len() as u64 };
        for a in small {
            found.other += a.total;
        }
        if let Some(rest) = self.tree.rest(id) {
            found.other += Total { on_disk: rest.on_disk, size: rest.size, files: rest.files, unknown: 0 };
            found.other_items += rest.files;
        }
        found
    }

    fn largest(&self, mut ids: Vec<Id>, most: usize) -> Vec<Id> {
        ids.sort_by_key(|&i| (std::cmp::Reverse(self.total(i).on_disk), i));
        ids.truncate(most);
        ids
    }

    /// Large files. That alone never makes them junk.
    pub fn largest_files(&self, min_size: u64, most: usize) -> Vec<Id> {
        let t = self.tree;
        self.largest(t.ids().filter(|&i| t.kind(i) == Kind::File && !t.is_another_name(i) && t.size(i).max(t.on_disk(i)) >= min_size).collect(), most)
    }

    /// Large folders, without parents that only repeat one of their children.
    pub fn largest_folders(&self, most: usize) -> Vec<Id> {
        let repeats = |id: Id| {
            let own = self.total(id).on_disk;
            self.children(id).iter().any(|&c| self.tree.kind(c) == Kind::Folder && self.total(c).on_disk >= own - own / 20)
        };
        let folders = self.tree.ids().filter(|&i| self.tree.kind(i) == Kind::Folder && self.tree.parent(i).is_some());
        self.largest(folders.filter(|&i| self.total(i).on_disk > 0 && !repeats(i)).collect(), most)
    }

    pub fn types(&self) -> Vec<(FileType, Total)> {
        let mut all: Vec<(FileType, Total)> = FileType::ALL.iter().map(|&t| (t, Total::default())).collect();
        for id in self.tree.ids().filter(|&i| self.tree.kind(i) == Kind::File && !self.tree.is_another_name(i)) {
            all[FileType::of(&self.tree.name(id).to_string_lossy()) as usize].1 += self.total(id);
        }
        all.sort_by_key(|(_, t)| std::cmp::Reverse(t.on_disk));
        all
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileType {
    Document,
    Image,
    Video,
    Audio,
    Archive,
    App,
    Code,
    Other,
}

impl FileType {
    pub const ALL: [FileType; 8] = {
        use FileType::*;
        [Document, Image, Video, Audio, Archive, App, Code, Other]
    };

    /// By the ending of the name, for a rough overview only.
    pub fn of(name: &str) -> FileType {
        let ending = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
        match ending.as_str() {
            "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "xls" | "xlsx" | "ods" | "csv" | "ppt" | "pptx" | "odp" | "epub" | "pages" | "numbers"
            | "key" => FileType::Document,
            "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "heic" | "heif" | "avif" | "svg" | "raw" | "cr2" | "cr3" | "nef" | "arw"
            | "dng" | "psd" => FileType::Image,
            "mp4" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "m4v" | "mpg" | "mpeg" | "mts" => FileType::Video,
            "mp3" | "flac" | "wav" | "aac" | "m4a" | "ogg" | "opus" | "wma" | "aiff" => FileType::Audio,
            "zip" | "7z" | "rar" | "tar" | "gz" | "bz2" | "xz" | "zst" | "tgz" | "iso" | "img" | "cab" => FileType::Archive,
            "exe" | "msi" | "msix" | "dll" | "dmg" | "pkg" | "app" | "deb" | "rpm" | "appimage" | "flatpak" | "snap" | "so" | "dylib" | "apk" => FileType::App,
            "rs" | "c" | "h" | "cpp" | "hpp" | "cs" | "java" | "kt" | "js" | "mjs" | "ts" | "tsx" | "jsx" | "py" | "rb" | "go" | "php" | "swift" | "html"
            | "css" | "json" | "xml" | "yaml" | "yml" | "toml" | "sql" | "sh" | "ps1" => FileType::Code,
            _ => FileType::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_by_ending() {
        let all = ["a.PDF", "a.b.jpg", "a.mp4", "a.mp3", "a.zip", "a.exe", "a.rs", "rs"].map(FileType::of);
        assert_eq!(all, FileType::ALL);
    }
}
