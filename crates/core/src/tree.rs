//! All items of a scan in one compact list: 64 bytes for each, plus its name.

use phclean_platform::{Identity, Kind, Meta, Problem, Snapshot};
use std::borrow::Cow;
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// Position of an item in the tree. The interface gets these numbers, never a path to act on.
pub type Id = u32;

const CLOUD_ONLY: u8 = 1;
const NOT_MINE: u8 = 2;
/// More than one name, or the system did not say.
const MAYBE_LINKED: u8 = 4;
const ANOTHER_NAME: u8 = 8;

struct Node {
    size: u64,
    on_disk: u64,
    modified: i64,
    accessed: i64,
    /// In two halves, because one u128 would make every item 80 bytes long.
    number: [u64; 2],
    parent: Id,
    name: u32,
    name_length: u16,
    kind: Kind,
    flags: u8,
}

const _: () = assert!(size_of::<Node>() == 64);

pub struct Root {
    pub path: PathBuf,
    pub id: Id,
    pub volume: u64,
}

/// Small files that were only counted, because the scan found too many.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rest {
    pub files: u64,
    pub size: u64,
    pub on_disk: u64,
}

#[derive(Default)]
pub struct Tree {
    nodes: Vec<Node>,
    names: Vec<u8>,
    roots: Vec<Root>,
    unreadable: HashMap<Id, Problem>,
    rest: HashMap<Id, Rest>,
}

impl Tree {
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn ids(&self) -> std::ops::Range<Id> {
        0..self.nodes.len() as Id
    }

    pub fn roots(&self) -> &[Root] {
        &self.roots
    }

    fn node(&self, id: Id) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn kind(&self, id: Id) -> Kind {
        self.node(id).kind
    }
    pub fn size(&self, id: Id) -> u64 {
        self.node(id).size
    }
    pub fn on_disk(&self, id: Id) -> u64 {
        self.node(id).on_disk
    }
    pub fn modified(&self, id: Id) -> i64 {
        self.node(id).modified
    }
    pub fn accessed(&self, id: Id) -> i64 {
        self.node(id).accessed
    }
    pub fn is_cloud_only(&self, id: Id) -> bool {
        self.node(id).flags & CLOUD_ONLY != 0
    }
    pub fn is_mine(&self, id: Id) -> bool {
        self.node(id).flags & NOT_MINE == 0
    }
    /// True if the same file was already counted under another name.
    pub fn is_another_name(&self, id: Id) -> bool {
        self.node(id).flags & ANOTHER_NAME != 0
    }

    /// `None` for a root.
    pub fn parent(&self, id: Id) -> Option<Id> {
        let parent = self.node(id).parent;
        (parent != id).then_some(parent)
    }

    pub fn root(&self, mut id: Id) -> &Root {
        while let Some(parent) = self.parent(id) {
            id = parent;
        }
        // Every root node was added together with its entry.
        &self.roots[self.roots.partition_point(|r| r.id <= id) - 1]
    }

    pub fn name(&self, id: Id) -> Cow<'_, OsStr> {
        let n = self.node(id);
        let bytes = &self.names[n.name as usize..n.name as usize + n.name_length as usize];
        decode(bytes)
    }

    pub fn path(&self, id: Id) -> PathBuf {
        let mut names = Vec::new();
        let mut at = id;
        while let Some(parent) = self.parent(at) {
            names.push(self.name(at).into_owned());
            at = parent;
        }
        let mut path = self.root(at).path.clone();
        path.extend(names.iter().rev());
        path
    }

    pub fn snapshot(&self, id: Id) -> Snapshot {
        let n = self.node(id);
        let number = (n.number[1] as u128) << 64 | n.number[0] as u128;
        Snapshot { identity: Identity { volume: self.root(id).volume, number }, size: n.size, modified: n.modified, kind: n.kind }
    }

    /// Folders whose content is not or not completely known. They are never shown as empty.
    pub fn unreadable(&self) -> &HashMap<Id, Problem> {
        &self.unreadable
    }

    pub fn rest(&self, id: Id) -> Option<Rest> {
        self.rest.get(&id).copied()
    }

    pub fn memory(&self) -> usize {
        self.nodes.capacity() * size_of::<Node>() + self.names.capacity()
    }

    pub(crate) fn add_root(&mut self, path: &Path, meta: &Meta) -> Id {
        let id = self.nodes.len() as Id;
        self.push(id, OsStr::new(""), meta);
        self.roots.push(Root { path: path.to_path_buf(), id, volume: meta.snapshot.identity.volume });
        id
    }

    pub(crate) fn add(&mut self, parent: Id, name: &OsStr, meta: &Meta) -> Id {
        self.push(parent, name, meta)
    }

    /// False if there is no room for more names or items.
    pub(crate) fn has_room(&self) -> bool {
        self.names.len() < u32::MAX as usize - 70_000 && self.nodes.len() < u32::MAX as usize - 1
    }

    pub(crate) fn add_rest(&mut self, parent: Id, meta: &Meta) {
        let rest = self.rest.entry(parent).or_default();
        rest.files += 1;
        rest.size += meta.snapshot.size;
        rest.on_disk += meta.on_disk;
    }

    pub(crate) fn set_unreadable(&mut self, id: Id, problem: Problem) {
        self.unreadable.insert(id, problem);
    }

    fn push(&mut self, parent: Id, name: &OsStr, meta: &Meta) -> Id {
        let bytes = name.as_encoded_bytes();
        let (start, id) = (self.names.len() as u32, self.nodes.len() as Id);
        self.names.extend_from_slice(bytes);
        let s = &meta.snapshot;
        let mut flags = 0;
        for (is, flag) in [(meta.cloud_only, CLOUD_ONLY), (!meta.mine, NOT_MINE), (meta.links != 1, MAYBE_LINKED)] {
            flags |= if is { flag } else { 0 };
        }
        self.nodes.push(Node {
            size: s.size,
            on_disk: meta.on_disk,
            modified: s.modified,
            accessed: meta.accessed,
            number: [s.identity.number as u64, (s.identity.number >> 64) as u64],
            parent,
            name: start,
            name_length: bytes.len() as u16,
            kind: s.kind,
            flags,
        });
        id
    }

    /// Finds files with several names. The first path in alphabetical order counts, the others are marked.
    pub(crate) fn mark_other_names(&mut self) {
        let mut linked: Vec<(u64, [u64; 2], Id)> =
            self.ids().filter(|&i| self.node(i).kind == Kind::File && self.node(i).flags & MAYBE_LINKED != 0).map(|i| (0, self.node(i).number, i)).collect();
        for entry in &mut linked {
            entry.0 = self.root(entry.2).volume;
        }
        linked.sort_unstable();
        for same in linked.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)).filter(|c| c.len() > 1) {
            let first = same.iter().map(|e| e.2).min_by_key(|&i| self.path(i));
            for (_, _, id) in same.iter().filter(|e| Some(e.2) != first) {
                self.nodes[*id as usize].flags |= ANOTHER_NAME;
            }
        }
    }
}

#[cfg(unix)]
fn decode(bytes: &[u8]) -> Cow<'_, OsStr> {
    Cow::Borrowed(std::os::unix::ffi::OsStrExt::from_bytes(bytes))
}

/// Windows names are lists of 16-bit numbers. Rust keeps them as UTF-8, in which a broken pair takes three bytes.
#[cfg(windows)]
fn decode(bytes: &[u8]) -> Cow<'_, OsStr> {
    use std::os::windows::ffi::OsStringExt;
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Cow::Borrowed(OsStr::new(text));
    }
    let mut wide = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let [first, ..] = *rest {
        let length = match first {
            0..0x80 => 1,
            0x80..0xe0 => 2,
            0xe0..0xf0 => 3,
            _ => 4,
        };
        let (one, more) = rest.split_at(length.min(rest.len()));
        match (std::str::from_utf8(one), one) {
            (Ok(text), _) => wide.extend(text.encode_utf16()),
            (Err(_), &[a, b, c]) => wide.push((a as u16 & 0xf) << 12 | (b as u16 & 0x3f) << 6 | c as u16 & 0x3f),
            _ => wide.push(0xfffd),
        }
        rest = more;
    }
    Cow::Owned(OsString::from_wide(&wide))
}

/// A readable version for the screen. Never used to find a file.
pub fn display(name: &OsStr) -> String {
    // Letters that change the direction of the text could hide the real ending of a name.
    name.to_string_lossy()
        .chars()
        .map(|c| {
            if c.is_control() || "\u{61c}\u{200e}\u{200f}\u{2028}\u{2029}\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\u{2066}\u{2067}\u{2068}\u{2069}".contains(c) {
                '\u{fffd}'
            } else {
                c
            }
        })
        .collect()
}

/// The same for a whole path.
pub fn display_path(path: &Path) -> String {
    display(&OsString::from(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tricky_letters_are_made_visible() {
        assert_eq!(display(OsStr::new("photo\u{202e}gpj.exe")), "photo\u{fffd}gpj.exe");
        assert_eq!(display(OsStr::new("a\nb ü 漢")), "a\u{fffd}b ü 漢");
    }

    #[test]
    fn every_name_survives_the_store() {
        #[cfg(unix)]
        let odd: OsString = std::os::unix::ffi::OsStringExt::from_vec(vec![b'a', 0xff, 0xc3, b'b']);
        #[cfg(windows)]
        let odd: OsString = std::os::windows::ffi::OsStringExt::from_wide(&[0x61, 0xd800, 0x62, 0xdc00, 0xd83d, 0xde00, 0xfc]);
        for name in [odd, "ü 漢字 😀".into()] {
            assert_eq!(decode(name.as_encoded_bytes()), name);
        }
    }
}
