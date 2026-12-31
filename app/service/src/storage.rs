//! What a deep scan knows: duplicates, the map, large files.

use crate::clean::fits;
use crate::convert::{line, page, why};
use crate::scans::Deep;
use crate::types::*;
use crate::{App, lock};
use phclean_clean::{EngineError, save_report};
use phclean_core::analysis::{Analysis, FileType, MOST_AREAS};
use phclean_core::duplicates::{self as dup, Keep};
use phclean_core::export::{Table, path_cell};
use phclean_core::preview::{Preview, preview};
use phclean_core::tree::{Id, Tree, display, display_path};
use phclean_platform::Kind as Node;
use phclean_platform::Problem;
use phclean_safety::{Method as How, Tool as Picked};
use std::cmp::Reverse;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

fn kind_name(t: FileType) -> &'static str {
    match t {
        FileType::Document => "document",
        FileType::Image => "image",
        FileType::Video => "video",
        FileType::Audio => "audio",
        FileType::Archive => "archive",
        FileType::App => "app",
        FileType::Code => "code",
        FileType::Other => "other",
    }
}

fn kind_of(name: &str) -> &'static str {
    kind_name(FileType::of(name))
}

fn keep_name(k: Keep) -> &'static str {
    match k {
        Keep::Marked => "marked",
        Keep::Protected => "protected",
        Keep::NotInDownloads => "not_in_downloads",
        Keep::Older => "older",
        Keep::ShorterPath => "shorter_path",
        Keep::Alphabet => "alphabet",
    }
}

/// Nothing if a cleaning left only one copy.
fn copies(id: usize, g: &dup::Group, gone: &HashSet<Id>) -> Option<Copies> {
    let there: Vec<&dup::Copy> = g.copies.iter().filter(|c| !gone.contains(&c.id)).collect();
    if there.len() < 2 {
        return None;
    }
    let removable: Vec<Id> = there.iter().skip(1).filter(|c| c.refused.is_none() && c.names <= 1).map(|c| c.id).collect();
    let name = there.first().and_then(|c| c.path.file_name()).map(display).unwrap_or_default();
    Some(Copies {
        id: id as u32,
        kind: kind_of(&name).into(),
        name,
        copies: there.len() as u32,
        size: g.size,
        bytes: g.size * removable.len() as u64,
        removable,
    })
}

/// The interface could send any number.
fn check(tree: &Tree, id: Id) -> Reply<Id> {
    if tree.ids().contains(&id) { Ok(id) } else { Err(Failure::new("UNKNOWN_ITEM")) }
}

fn name_of(tree: &Tree, id: Id) -> String {
    if tree.parent(id).is_none() { display_path(&tree.path(id)) } else { display(&tree.name(id)) }
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let n = part.iter().fold(0u32, |n, &b| n << 8 | u32::from(b)) << (8 * (3 - part.len()));
        for at in 0..4 {
            text.push(if at <= part.len() { LETTERS[(n >> (18 - 6 * at)) as usize & 63] as char } else { '=' });
        }
    }
    text
}

impl App {
    /// The path of one item of a deep scan. It never leaves the engine.
    pub(crate) fn path_of(&self, item: &ScanItem) -> Reply<PathBuf> {
        let deep = self.shared.deep_of(item.scan)?;
        let id = check(&deep.scan.tree, item.item)?;
        Ok(deep.scan.tree.path(id))
    }

    pub fn get_duplicates(&self, args: GetDuplicates) -> Reply<Duplicates> {
        let deep = self.shared.deep_of(args.scan)?;
        let found = deep.duplicates.as_ref().ok_or(Failure::new("NOT_SEARCHED"))?;
        let gone = lock(&deep.gone);
        let mut all: Vec<Copies> =
            found.groups.iter().enumerate().filter_map(|(id, g)| copies(id, g, &gone)).filter(|c| args.kind.is_empty() || c.kind == args.kind).collect();
        match args.sort.as_str() {
            "name" => all.sort_by_cached_key(|c| c.name.to_lowercase()),
            "copies" => all.sort_by_key(|c| (Reverse(c.copies), Reverse(c.bytes))),
            _ => all.sort_by_key(|c| Reverse(c.bytes)),
        }
        Ok(Duplicates {
            finished_at: deep.finished_at,
            total: all.len() as u32,
            bytes: all.iter().map(|c| c.bytes).sum(),
            cloud_only: found.skipped.cloud_only,
            changed: found.skipped.changed,
            groups: page(all.into_iter(), args.offset, args.limit),
        })
    }

    pub fn get_copies(&self, args: GetCopies) -> Reply<CopyGroup> {
        let deep = self.shared.deep_of(args.scan)?;
        let found = deep.duplicates.as_ref().ok_or(Failure::new("NOT_SEARCHED"))?;
        let g = found.groups.get(args.group as usize).ok_or(Failure::new("UNKNOWN_ITEM"))?;
        let gone = lock(&deep.gone);
        let copy = |c: &dup::Copy| Copy {
            file: FileLine { why: c.refused.as_ref().map(why), ..line(c.id, &c.path, g.size, deep.scan.tree.modified(c.id)) },
            names: c.names,
        };
        Ok(CopyGroup {
            id: args.group,
            size: g.size,
            why: keep_name(g.why).into(),
            copies: g.copies.iter().filter(|c| !gone.contains(&c.id)).map(copy).collect(),
        })
    }

    pub fn get_storage(&self, args: GetScan) -> Reply<Storage> {
        let deep = self.shared.deep_of(args.scan)?;
        let tree = &deep.scan.tree;
        let all = Analysis::new(tree);
        let sum = tree.roots().iter().map(|r| all.total(r.id));
        let (bytes, files, unknown) = sum.fold((0, 0, 0), |s, t| (s.0 + t.on_disk, s.1 + t.files, s.2 + t.unknown));
        Ok(Storage {
            finished_at: deep.finished_at,
            places: tree.roots().iter().map(|r| display_path(&r.path)).collect(),
            bytes,
            files,
            unknown,
            too_deep: tree.unreadable().values().filter(|p| **p == Problem::TooDeep).count() as u64,
            kinds: all
                .types()
                .into_iter()
                .filter(|(_, t)| t.files > 0)
                .map(|(k, t)| KindTotal { kind: kind_name(k).into(), bytes: t.on_disk, files: t.files })
                .collect(),
            folders: all.largest_folders(8).into_iter().map(|id| FolderLine { id, path: display_path(&tree.path(id)), bytes: all.total(id).on_disk }).collect(),
            duplicates: deep.duplicates.is_some(),
        })
    }

    pub fn get_folder(&self, args: GetFolder) -> Reply<FolderView> {
        let deep = self.shared.deep_of(args.scan)?;
        let tree = &deep.scan.tree;
        let all = Analysis::new(tree);
        let area = |id: Id| {
            let total = all.total(id);
            Area {
                id,
                name: name_of(tree, id),
                folder: tree.kind(id) == Node::Folder,
                bytes: total.on_disk,
                files: total.files,
                modified: tree.modified(id) / 1_000_000_000,
                partly: total.unknown > 0,
            }
        };
        let start = match (args.folder, tree.roots()) {
            (Some(id), _) => Some(check(tree, id)?),
            (None, [only]) => Some(only.id),
            _ => None,
        };
        let Some(id) = start else {
            let areas: Vec<Area> = tree.roots().iter().map(|r| area(r.id)).collect();
            let (bytes, files) = (areas.iter().map(|a| a.bytes).sum(), areas.iter().map(|a| a.files).sum());
            return Ok(FolderView { id: None, steps: Vec::new(), bytes, files, partly: areas.iter().any(|a| a.partly), areas, other_bytes: 0, other_items: 0 });
        };
        if tree.kind(id) != Node::Folder {
            return Err(Failure::new("UNKNOWN_ITEM"));
        }
        let mut steps: Vec<Step> = std::iter::successors(Some(id), |&i| tree.parent(i)).map(|id| Step { id, name: name_of(tree, id) }).collect();
        steps.reverse();
        let (found, total) = (all.folder(id, MOST_AREAS), all.total(id));
        Ok(FolderView {
            id: Some(id),
            steps,
            bytes: total.on_disk,
            files: total.files,
            partly: total.unknown > 0,
            areas: found.areas.iter().map(|a| area(a.id)).collect(),
            other_bytes: found.other.on_disk,
            other_items: found.other_items,
        })
    }

    pub fn get_largest(&self, args: GetLargest) -> Reply<Page> {
        let deep = self.shared.deep_of(args.scan)?;
        let tree = &deep.scan.tree;
        let mut ids = Analysis::new(tree).largest_files(args.min_size, usize::MAX);
        ids.retain(|i| !lock(&deep.gone).contains(i));
        let mut all: Vec<FileLine> = ids.into_iter().map(|id| line(id, &tree.path(id), tree.on_disk(id), tree.modified(id))).collect();
        let search = args.search.to_lowercase();
        all.retain(|l| fits(l, &search) && (args.kind.is_empty() || kind_of(&l.name) == args.kind));
        match args.sort.as_str() {
            "name" => all.sort_by_cached_key(|l| l.name.to_lowercase()),
            "modified" => all.sort_by_key(|l| l.modified),
            _ => {}
        }
        let total = all.len() as u32;
        let mut lines = page(all.into_iter(), args.offset, args.limit);
        for l in &mut lines {
            l.category = Some(kind_of(&l.name).into());
            // Only files in the user's own folders can be picked. The policy says it again before every cleaning.
            l.why = self.shared.engine.policy().judge(&tree.path(l.id), &tree.snapshot(l.id), &Picked::Picked, How::Trash).err().map(|r| why(&r));
        }
        Ok(Page { total, lines })
    }

    pub fn get_preview(&self, args: ScanItem) -> Reply<FilePreview> {
        let shown = preview(&self.path_of(&args)?).map_err(EngineError::from)?;
        let empty = FilePreview { kind: "facts".into(), text: String::new(), cut: false, media: String::new(), data: String::new() };
        Ok(match shown {
            Preview::Text { text, cut } => FilePreview { kind: "text".into(), text, cut, ..empty },
            Preview::Picture { kind, bytes } => FilePreview { kind: "picture".into(), media: kind.into(), data: base64(&bytes), ..empty },
            Preview::Facts => empty,
        })
    }

    pub fn show_in_folder(&self, args: ScanItem) -> Reply<()> {
        if self.shared.desktop.show(&self.path_of(&args)?) { Ok(()) } else { Err(Failure::new("NOT_SHOWN")) }
    }

    /// In the practice version, only made-up folders can be chosen.
    pub(crate) fn allowed_choice(&self, path: PathBuf) -> Reply<PathBuf> {
        #[cfg(debug_assertions)]
        if let crate::Computer::Practice(practice) = &self.computer {
            let real = path.canonicalize().map_err(|e| EngineError::from(Problem::from(e)))?;
            let area = practice.root().canonicalize().map_err(|e| EngineError::from(Problem::from(e)))?;
            return if real.starts_with(area) { Ok(path) } else { Err(Failure::new("ONLY_PRACTICE")) };
        }
        Ok(path)
    }

    /// Opens the folder dialog. Returns the new list of places, also if the user chose nothing.
    pub fn choose_folder(&self) -> Reply<Vec<ScanPlace>> {
        if let Some(folder) = self.shared.desktop.choose_folder(&self.shared.engine.places().home) {
            let folder = self.allowed_choice(folder)?;
            // The numbers of the drives come first.
            self.get_places()?;
            lock(&self.shared.session).add(folder, "chosen");
        }
        self.get_places()
    }

    /// Saves a report where the user chooses. `false` means that the user chose nothing.
    pub fn save_report(&self, args: SaveReport) -> Reply<bool> {
        let deep = || -> Reply<Arc<Deep>> { lock(&self.shared.session).deep.clone().ok_or(Failure::new("OLD_SCAN")) };
        let home = args.hide.then_some(self.shared.engine.places().home.as_path());
        if args.what == "log" {
            let text = self.shared.engine.log_text()?;
            return self.write_report("phclean-log.txt", &text);
        }
        let table = match args.what.as_str() {
            "history" => self.shared.engine.history_report(args.hide)?,
            "storage" => {
                let deep = deep()?;
                let (tree, all) = (&deep.scan.tree, Analysis::new(&deep.scan.tree));
                let folders = tree.ids().filter(|&i| tree.kind(i) == Node::Folder);
                let rows = folders
                    .map(|i| (i, all.total(i)))
                    .map(|(i, t)| vec![path_cell(&tree.path(i), home), t.on_disk.into(), t.size.into(), t.files.into(), t.unknown.into()]);
                Table { columns: vec!["folder", "size_on_disk", "size", "files", "unreadable_folders"], rows: rows.collect() }
            }
            "duplicates" => {
                let deep = deep()?;
                let found = deep.duplicates.as_ref().ok_or(Failure::new("NOT_SEARCHED"))?;
                let hash = |g: &dup::Group| g.hash.iter().map(|b| format!("{b:02x}")).collect::<String>();
                let rows = found.groups.iter().enumerate();
                let rows = rows.flat_map(|(n, g)| {
                    g.copies.iter().map(move |c| vec![(n as u64 + 1).into(), path_cell(&c.path, home), g.size.into(), hash(g).as_str().into()])
                });
                Table { columns: vec!["group", "path", "size", "hash"], rows: rows.collect() }
            }
            _ => return Err(Failure::new("BAD_INPUT")),
        };
        let text = match args.format.as_str() {
            "csv" => table.to_csv(),
            "json" => table.to_json(),
            _ => return Err(Failure::new("BAD_INPUT")),
        };
        self.write_report(&format!("phclean-{}.{}", args.what, args.format), &text)
    }

    fn write_report(&self, name: &str, text: &str) -> Reply<bool> {
        let Some(path) = self.shared.desktop.save_as(name) else { return Ok(false) };
        save_report(&path, text)?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::base64;

    #[test]
    fn base64_as_in_the_standard() {
        for (from, to) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(from.as_bytes()), to);
        }
        assert_eq!(base64(&[251, 255, 254]), "+//+");
    }
}
