//! Exact duplicates. Two files count as the same only if every byte is the same.

use crate::scan::Control;
use crate::tree::{Id, Tree};
use phclean_platform::{Folder, Kind, Problem};
use phclean_safety::{Policy, Reason, Tool};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const END: u64 = 16 * 1024;
const BLOCK: usize = 1 << 20;
pub const USUAL_MINIMUM: u64 = 1 << 20;

pub struct Options {
    pub min_size: u64,
    /// Files that are read at the same time: up to 4 on an SSD, 1 on a hard disk.
    pub readers: usize,
    /// Files and folders that the user marked as "always keep".
    pub always_keep: Vec<PathBuf>,
    /// Downloads and temporary folders. Copies there are the last choice to keep.
    pub passing: Vec<PathBuf>,
}

/// Why this copy is suggested to stay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    Marked,
    Protected,
    NotInDownloads,
    Older,
    ShorterPath,
    Alphabet,
}

pub struct Copy {
    pub id: Id,
    pub path: PathBuf,
    /// Why this copy cannot be selected. `None` if it can.
    pub refused: Option<Reason>,
    /// This many names lead to the same file. Above 1, removing this name frees nothing.
    pub names: u32,
}

pub struct Group {
    pub hash: [u8; 32],
    pub size: u64,
    /// The suggested copy to keep comes first, then the order of the paths.
    pub copies: Vec<Copy>,
    pub why: Keep,
}

impl Group {
    /// What removing all copies but one would free at most.
    pub fn up_to(&self) -> u64 {
        self.size * self.copies.iter().skip(1).filter(|c| c.names <= 1 && c.refused.is_none()).count() as u64
    }
}

/// Files that were not compared, with the reason.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Skipped {
    pub small: u64,
    pub cloud_only: u64,
    /// Another name of a file that was compared.
    pub other_names: u64,
    pub changed: u64,
    pub unreadable: u64,
}

pub struct Duplicates {
    /// The largest possible gain first.
    pub groups: Vec<Group>,
    pub skipped: Skipped,
    pub cancelled: bool,
}

struct Hashed {
    hash: [u8; 32],
    names: u32,
}

pub fn find(tree: &Tree, policy: &Policy, options: &Options, control: &Control) -> Duplicates {
    let mut skipped = Skipped::default();
    let mut sizes: BTreeMap<u64, Vec<Id>> = BTreeMap::new();
    for id in tree.ids().filter(|&i| tree.kind(i) == Kind::File) {
        if tree.size(id) < options.min_size.max(1) {
            skipped.small += 1;
        } else if tree.is_cloud_only(id) {
            skipped.cloud_only += 1;
        } else if tree.is_another_name(id) {
            skipped.other_names += 1;
        } else {
            sizes.entry(tree.size(id)).or_default().push(id);
        }
    }
    let same_size: Vec<Vec<Id>> = sizes.into_values().filter(|ids| ids.len() > 1).collect();
    let same_ends = narrow(tree, &same_size, true, options, control, &mut skipped);
    // Small files were already read as a whole.
    let (done, open): (Vec<_>, Vec<_>) = same_ends.into_iter().partition(|(_, _, ids)| tree.size(ids[0].0) <= 2 * END);
    let open: Vec<Vec<Id>> = open.into_iter().map(|(_, _, ids)| ids.into_iter().map(|i| i.0).collect()).collect();
    let mut same = narrow(tree, &open, false, options, control, &mut skipped);
    same.extend(done);
    let mut groups: Vec<Group> = same.into_iter().map(|(hash, size, ids)| arrange(tree, policy, options, hash, size, ids)).collect();
    groups.sort_by(|a, b| b.up_to().cmp(&a.up_to()).then_with(|| a.copies[0].path.cmp(&b.copies[0].path)));
    // An unfinished search shows nothing, because its groups could miss copies.
    let cancelled = control.is_cancelled();
    Duplicates { groups: if cancelled { Vec::new() } else { groups }, skipped, cancelled }
}

type Same = ([u8; 32], u64, Vec<(Id, u32)>);

/// Hashes all files of the groups and splits each group by the result.
fn narrow(tree: &Tree, groups: &[Vec<Id>], ends: bool, options: &Options, control: &Control, skipped: &mut Skipped) -> Vec<Same> {
    let files: Vec<(usize, Id)> = groups.iter().enumerate().flat_map(|(g, ids)| ids.iter().map(move |&id| (g, id))).collect();
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::with_capacity(files.len()));
    std::thread::scope(|scope| {
        for _ in 0..options.readers.clamp(1, 4) {
            scope.spawn(|| {
                let mut buffer = vec![0; if ends { END as usize } else { BLOCK }];
                while control.go_on() {
                    let Some(&(group, id)) = files.get(next.fetch_add(1, Relaxed)) else { break };
                    let hashed = hash(tree, id, ends, &mut buffer, control);
                    results.lock().unwrap_or_else(|e| e.into_inner()).push((group, id, hashed));
                }
            });
        }
    });
    let mut same = HashMap::<_, Vec<(Id, u32)>>::new();
    for (group, id, hashed) in results.into_inner().unwrap_or_else(|e| e.into_inner()) {
        match hashed {
            Ok(h) => same.entry((group, h.hash)).or_default().push((id, h.names)),
            Err(Problem::Changed | Problem::NotFound | Problem::Link) => skipped.changed += 1,
            Err(Problem::CloudOnly) => skipped.cloud_only += 1,
            Err(_) => skipped.unreadable += 1,
        }
    }
    same.into_iter().filter(|(_, ids)| ids.len() > 1).map(|((_, hash), ids)| (hash, tree.size(ids[0].0), ids)).collect()
}

fn hash(tree: &Tree, id: Id, ends: bool, buffer: &mut [u8], control: &Control) -> Result<Hashed, Problem> {
    let path = tree.path(id);
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return Err(Problem::InvalidName) };
    let folder = Folder::open(parent)?;
    let (mut file, meta) = folder.open_file(name)?;
    if meta.snapshot != tree.snapshot(id) {
        return Err(Problem::Changed);
    }
    let size = meta.snapshot.size;
    let mut hasher = blake3::Hasher::new();
    if ends && size > 2 * END {
        file.read_exact(buffer)?;
        hasher.update(buffer);
        file.seek(SeekFrom::Start(size - END))?;
        file.read_exact(buffer)?;
        hasher.update(buffer);
    } else {
        let mut read = 0;
        loop {
            let n = fill(&mut file, buffer)?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
            read += n as u64;
            control.bytes.fetch_add(n as u64, Relaxed);
            if !control.go_on() {
                return Err(Problem::Changed);
            }
        }
        if read != size {
            return Err(Problem::Changed);
        }
    }
    // Written to while it was read?
    if folder.look(name)?.snapshot != meta.snapshot {
        return Err(Problem::Changed);
    }
    control.files.fetch_add(1, Relaxed);
    Ok(Hashed { hash: *hasher.finalize().as_bytes(), names: meta.links })
}

/// Reads until the buffer is full or the file ends.
fn fill(file: &mut File, buffer: &mut [u8]) -> std::io::Result<usize> {
    let mut n = 0;
    while n < buffer.len() {
        match file.read(&mut buffer[n..]) {
            Ok(0) => break,
            Ok(more) => n += more,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

/// Compares two open files byte by byte, from the beginning. The last check before a copy is removed.
pub fn same_content(a: &mut File, b: &mut File) -> std::io::Result<bool> {
    let (mut one, mut two) = (vec![0; BLOCK], vec![0; BLOCK]);
    a.seek(SeekFrom::Start(0))?;
    b.seek(SeekFrom::Start(0))?;
    loop {
        let (n, m) = (fill(a, &mut one)?, fill(b, &mut two)?);
        if one[..n] != two[..m] {
            return Ok(false);
        }
        if n == 0 {
            return Ok(true);
        }
    }
}

fn arrange(tree: &Tree, policy: &Policy, options: &Options, hash: [u8; 32], size: u64, ids: Vec<(Id, u32)>) -> Group {
    let mut copies: Vec<Copy> = ids
        .into_iter()
        .map(|(id, names)| {
            let path = tree.path(id);
            let parent = path.parent().unwrap_or(Path::new(""));
            let refused = if tree.is_mine(id) { policy.check_folder(parent, &Tool::Picked).err() } else { Some(Reason::OwnedByOther) };
            Copy { id, path, refused, names }
        })
        .collect();
    // Smaller is better, and the first difference decides.
    let rank = |c: &Copy| {
        (
            !options.always_keep.iter().any(|k| c.path.starts_with(k)),
            c.refused.is_none(),
            options.passing.iter().any(|p| c.path.starts_with(p)),
            tree.modified(c.id),
            c.path.as_os_str().len(),
        )
    };
    copies.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.path.cmp(&b.path)));
    let (first, second) = (rank(&copies[0]), rank(&copies[1]));
    let why = if first.0 != second.0 {
        Keep::Marked
    } else if first.1 != second.1 {
        Keep::Protected
    } else if first.2 != second.2 {
        Keep::NotInDownloads
    } else if first.3 != second.3 {
        Keep::Older
    } else if first.4 != second.4 {
        Keep::ShorterPath
    } else {
        Keep::Alphabet
    };
    Group { hash, size, copies, why }
}
