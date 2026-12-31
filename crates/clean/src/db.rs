//! The journal, the history and the settings, in one SQLite file that only the user can read.

use phclean_platform::{Identity, Kind, Snapshot};
use rusqlite::{Connection, OptionalExtension, Row, params};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

type Result<T> = rusqlite::Result<T>;

pub struct Db {
    db: Connection,
    /// The old file was damaged and is kept under this name.
    pub damaged: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    /// The program ended before the run did. Nothing else can be cleaned until this is resolved.
    Running,
    Done,
    /// Stopped by the user, or because another program swapped a file.
    Stopped,
    /// The Trash refused, and everything is back at its place.
    Returned,
    Recovered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemState {
    Planned,
    Skipped,
    Staged,
    Trashed,
    Deleted,
    Returned,
    Quarantined,
    Restored,
    Failed,
    /// After a crash: neither at its place nor in the Trash.
    Unknown,
}

macro_rules! names {
    ($type:ty: $($value:ident $name:literal)*) => {
        impl $type {
            pub fn name(self) -> &'static str {
                match self { $(Self::$value => $name),* }
            }
            fn from_name(name: &str) -> Option<Self> {
                match name { $($name => Some(Self::$value),)* _ => None }
            }
        }
        impl rusqlite::types::FromSql for $type {
            fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
                Self::from_name(value.as_str()?).ok_or(rusqlite::types::FromSqlError::InvalidType)
            }
        }
        impl rusqlite::ToSql for $type {
            fn to_sql(&self, to: rusqlite::types::Assign<'_>) -> Result<()> {
                self.name().to_sql(to)
            }
        }
    };
}

names!(RunState: Running "running" Done "done" Stopped "stopped" Returned "returned" Recovered "recovered");
names!(ItemState: Planned "planned" Skipped "skipped" Staged "staged" Trashed "trashed" Deleted "deleted" Returned "returned"
    Quarantined "quarantined" Restored "restored" Failed "failed" Unknown "unknown");

/// One line of the history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub id: String,
    /// Seconds since 1970.
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub tool: String,
    pub method: String,
    pub state: RunState,
    pub policy_version: u32,
    pub scanned: u64,
    pub cleaned: u64,
    pub skipped: u64,
    pub failed: u64,
    pub cleaned_bytes: u64,
    /// Measured change of the free space. Negative if other programs wrote more at the same time.
    pub free_change: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub position: u32,
    pub original: PathBuf,
    pub snapshot: Snapshot,
    pub on_disk: u64,
    pub rule: Option<String>,
    pub state: ItemState,
    /// Where a single item is now. Items of a bundle are in the bundle.
    pub new_place: Option<PathBuf>,
    /// The bundle and the name in it.
    pub bundle: Option<(u32, String)>,
    pub error: Option<String>,
}

/// A staging folder of a run. Each volume has its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bundle {
    pub number: u32,
    pub staged_at: PathBuf,
    /// In the Trash.
    pub trashed_at: Option<PathBuf>,
}

/// Totals of the last scan for the dashboard. Names of files are never kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScanSummary {
    pub finished_at: i64,
    pub kind: String,
    pub junk_bytes: u64,
    pub cache_bytes: u64,
    pub duplicate_bytes: u64,
    pub unknown_folders: u64,
}

/// About half a megabyte.
const MOST_LINES: i64 = 5000;

/// Each entry upgrades the database by one version. Entries are never changed, only added.
const UPGRADES: &[&str] = &[
    "
CREATE TABLE run (
  id TEXT PRIMARY KEY, started_at INTEGER NOT NULL, finished_at INTEGER, tool TEXT NOT NULL, method TEXT NOT NULL, state TEXT NOT NULL,
  policy_version INTEGER NOT NULL, scanned_count INTEGER NOT NULL, cleaned_count INTEGER NOT NULL DEFAULT 0, skipped_count INTEGER NOT NULL DEFAULT 0,
  failed_count INTEGER NOT NULL DEFAULT 0, cleaned_bytes INTEGER NOT NULL DEFAULT 0, measured_free_change INTEGER
) STRICT;
CREATE TABLE run_item (
  run_id TEXT NOT NULL REFERENCES run(id) ON DELETE CASCADE, position INTEGER NOT NULL, original_path BLOB NOT NULL, identity BLOB NOT NULL,
  size INTEGER NOT NULL, on_disk INTEGER NOT NULL, modified_at INTEGER NOT NULL, rule_id TEXT, state TEXT NOT NULL, new_place BLOB,
  bundle INTEGER, bundle_name TEXT, error_code TEXT, PRIMARY KEY (run_id, position)
) STRICT, WITHOUT ROWID;
CREATE TABLE bundle (
  run_id TEXT NOT NULL REFERENCES run(id) ON DELETE CASCADE, number INTEGER NOT NULL, staged_at BLOB NOT NULL, trashed_at BLOB,
  PRIMARY KEY (run_id, number)
) STRICT, WITHOUT ROWID;
CREATE TABLE scan_summary (
  id INTEGER PRIMARY KEY, finished_at INTEGER NOT NULL, kind TEXT NOT NULL, junk_bytes INTEGER NOT NULL, cache_bytes INTEGER NOT NULL,
  duplicate_bytes INTEGER NOT NULL, unknown_folders INTEGER NOT NULL
) STRICT;
CREATE TABLE exclusion (id INTEGER PRIMARY KEY, kind TEXT NOT NULL CHECK (kind IN ('path', 'name', 'keep')), value BLOB NOT NULL, UNIQUE (kind, value)) STRICT;
CREATE TABLE setting (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT, WITHOUT ROWID;
",
    "
CREATE TABLE place (id INTEGER PRIMARY KEY, value BLOB NOT NULL UNIQUE) STRICT;
CREATE TABLE log (id INTEGER PRIMARY KEY, at INTEGER NOT NULL, line TEXT NOT NULL) STRICT;
",
];

impl Db {
    /// Opens or creates the database in PhClean's own folder. A damaged file is kept beside a new one.
    pub fn open(folder: &Path) -> Result<Db> {
        let file = folder.join("phclean.db");
        match Db::try_open(&file) {
            Ok(db) => Ok(Db { db, damaged: None }),
            Err(e) if is_damage(&e) => {
                let kept = folder.join(format!("phclean-damaged-{}.db", crate::time::seconds()));
                for end in ["", "-wal", "-shm"] {
                    let with = |p: &Path| {
                        let mut name = p.as_os_str().to_owned();
                        name.push(end);
                        PathBuf::from(name)
                    };
                    match std::fs::rename(with(&file), with(&kept)) {
                        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(rusqlite::Error::ToSqlConversionFailure(e.into())),
                        _ => {}
                    }
                }
                Ok(Db { db: Db::try_open(&file)?, damaged: Some(kept) })
            }
            Err(e) => Err(e),
        }
    }

    fn try_open(file: &Path) -> Result<Connection> {
        let db = Connection::open(file)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o600));
        }
        db.pragma_update(None, "journal_mode", "WAL")?;
        // Every saved plan is on the disk before the first file moves.
        db.pragma_update(None, "synchronous", "FULL")?;
        #[cfg(target_os = "macos")]
        db.pragma_update(None, "fullfsync", true)?;
        db.pragma_update(None, "foreign_keys", true)?;
        // What the user deletes from the history is overwritten, not only marked as free.
        db.pragma_update(None, "secure_delete", true)?;
        let check: String = db.query_row("PRAGMA quick_check(1)", (), |r| r.get(0))?;
        let version: usize = db.query_row("PRAGMA user_version", (), |r| r.get::<_, i64>(0))?.try_into().unwrap_or(usize::MAX);
        if check != "ok" {
            return Err(damage("the database is damaged"));
        }
        if version > UPGRADES.len() {
            // Not damage: the file stays as it is, and PhClean does not start.
            return Err(rusqlite::Error::ToSqlConversionFailure("this database was written by a newer PhClean".into()));
        }
        if version > 0 && version < UPGRADES.len() {
            let mut backup = file.as_os_str().to_owned();
            backup.push(format!(".version-{version}"));
            // An older backup of the same version means that an earlier upgrade did not finish.
            if !Path::new(&backup).exists() {
                db.execute("VACUUM INTO ?1", [Path::new(&backup).to_string_lossy()])?;
            }
        }
        for (i, upgrade) in UPGRADES.iter().enumerate().skip(version) {
            db.execute_batch(&format!("BEGIN; {upgrade} PRAGMA user_version = {}; COMMIT;", i + 1))?;
        }
        Ok(db)
    }

    /// Saves the whole plan in one step, before anything moves.
    pub fn save_plan(&mut self, run: &Record, items: &[Item], bundles: &[Bundle]) -> Result<()> {
        let t = self.db.transaction()?;
        t.execute(
            "INSERT INTO run (id, started_at, tool, method, state, policy_version, scanned_count) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![run.id, run.started_at, run.tool, run.method, run.state, run.policy_version, run.scanned as i64],
        )?;
        {
            let mut add = t.prepare("INSERT INTO run_item VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)")?;
            for i in items {
                add.execute(params![
                    run.id,
                    i.position,
                    bytes(&i.original),
                    identity(&i.snapshot.identity),
                    i.snapshot.size as i64,
                    i.on_disk as i64,
                    i.snapshot.modified,
                    i.rule,
                    i.state,
                    i.new_place.as_deref().map(bytes),
                    i.bundle.as_ref().map(|b| b.0),
                    i.bundle.as_ref().map(|b| &b.1),
                    i.error
                ])?;
            }
            let mut add = t.prepare("INSERT INTO bundle VALUES (?1, ?2, ?3, NULL)")?;
            for b in bundles {
                add.execute(params![run.id, b.number, bytes(&b.staged_at)])?;
            }
        }
        t.commit()
    }

    /// Saves the results of several items in one step.
    pub fn save_items<'a>(&mut self, run: &str, items: impl IntoIterator<Item = &'a Item>) -> Result<()> {
        let t = self.db.transaction()?;
        {
            let mut set = t.prepare("UPDATE run_item SET state = ?3, new_place = ?4, error_code = ?5 WHERE run_id = ?1 AND position = ?2")?;
            for i in items {
                set.execute(params![run, i.position, i.state, i.new_place.as_deref().map(bytes), i.error])?;
            }
        }
        t.commit()
    }

    pub fn save_bundle_place(&self, run: &str, number: u32, place: &Path) -> Result<()> {
        self.db.execute("UPDATE bundle SET trashed_at = ?3 WHERE run_id = ?1 AND number = ?2", params![run, number, bytes(place)]).map(drop)
    }

    /// Counts the items and ends the run.
    pub fn finish(&self, run: &str, state: RunState, free_change: Option<i64>) -> Result<Record> {
        self.db.execute(
            "UPDATE run SET state = ?2, finished_at = ?3, measured_free_change = ?4,
               cleaned_count = (SELECT count(*) FROM run_item WHERE run_id = ?1 AND state IN ('trashed', 'deleted', 'quarantined')),
               cleaned_bytes = (SELECT coalesce(sum(on_disk), 0) FROM run_item WHERE run_id = ?1 AND state IN ('trashed', 'deleted', 'quarantined')),
               skipped_count = (SELECT count(*) FROM run_item WHERE run_id = ?1 AND state IN ('planned', 'skipped', 'returned')),
               failed_count = (SELECT count(*) FROM run_item WHERE run_id = ?1 AND state IN ('failed', 'unknown'))
             WHERE id = ?1",
            params![run, state, crate::time::seconds(), free_change],
        )?;
        self.run(run)
    }

    pub fn run(&self, id: &str) -> Result<Record> {
        self.db.query_row("SELECT * FROM run WHERE id = ?1", [id], record)
    }

    /// The history, the newest first.
    pub fn runs(&self) -> Result<Vec<Record>> {
        self.db.prepare("SELECT * FROM run ORDER BY started_at DESC, id DESC")?.query_map((), record)?.collect()
    }

    pub fn unfinished(&self) -> Result<Option<Record>> {
        self.db.query_row("SELECT * FROM run WHERE state = 'running' ORDER BY started_at LIMIT 1", (), record).optional()
    }

    pub fn items(&self, run: &str) -> Result<Vec<Item>> {
        self.db.prepare("SELECT * FROM run_item WHERE run_id = ?1 ORDER BY position")?.query_map([run], item)?.collect()
    }

    pub fn bundles(&self, run: &str) -> Result<Vec<Bundle>> {
        let read = |r: &Row| Ok(Bundle { number: r.get(1)?, staged_at: path(r.get(2)?), trashed_at: r.get::<_, Option<Vec<u8>>>(3)?.map(path) });
        self.db.prepare("SELECT * FROM bundle WHERE run_id = ?1 ORDER BY number")?.query_map([run], read)?.collect()
    }

    /// What the records know in the staging folders: every bundle, and files that another program had swapped in.
    pub fn staged(&self) -> Result<Vec<PathBuf>> {
        let known = "SELECT staged_at FROM bundle UNION ALL SELECT new_place FROM run_item WHERE error_code = 'SWAPPED_KEPT' AND new_place IS NOT NULL";
        self.db.prepare(known)?.query_map((), |r| r.get(0).map(path))?.collect()
    }

    /// Forgets finished runs that are older than this, or all with `None`. Files in the quarantine keep their record.
    pub fn clear_history(&self, before: Option<i64>) -> Result<usize> {
        self.db.execute(
            "DELETE FROM run WHERE state <> 'running' AND started_at < ?1
             AND NOT EXISTS (SELECT 1 FROM run_item WHERE run_id = run.id AND (state = 'quarantined' OR error_code = 'SWAPPED_KEPT'))",
            [before.unwrap_or(i64::MAX)],
        )
    }

    /// Removes what is left of deleted records: the write-ahead file, and copies that were made before an upgrade or kept
    /// after damage.
    pub fn sweep(&self) -> Result<()> {
        self.db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", (), |_| Ok(()))?;
        let Some(folder) = self.db.path().map(Path::new).and_then(Path::parent) else { return Ok(()) };
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("phclean.db.version-") || name.starts_with("phclean-damaged-") {
                std::fs::remove_file(entry.path()).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))?;
            }
        }
        Ok(())
    }

    /// Adds a line to the technical log. The newest ones stay.
    pub fn note(&self, line: &str) -> Result<()> {
        self.db.execute("INSERT INTO log (at, line) VALUES (?1, ?2)", params![crate::time::seconds(), line])?;
        self.db.execute("DELETE FROM log WHERE id <= (SELECT max(id) FROM log) - ?1", [MOST_LINES]).map(drop)
    }

    /// The technical log, the oldest line first.
    pub fn log(&self) -> Result<Vec<(i64, String)>> {
        self.db.prepare("SELECT at, line FROM log ORDER BY id")?.query_map((), |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
    }

    /// Forgets lines that are older than this, or all with `None`.
    pub fn clear_log(&self, before: Option<i64>) -> Result<()> {
        self.db.execute("DELETE FROM log WHERE at < ?1", [before.unwrap_or(i64::MAX)]).map(drop)
    }

    pub fn save_summary(&self, s: &ScanSummary) -> Result<()> {
        self.db
            .execute(
                "INSERT INTO scan_summary (finished_at, kind, junk_bytes, cache_bytes, duplicate_bytes, unknown_folders) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![s.finished_at, s.kind, s.junk_bytes as i64, s.cache_bytes as i64, s.duplicate_bytes as i64, s.unknown_folders as i64],
            )
            .map(drop)
    }

    pub fn last_summary(&self) -> Result<Option<ScanSummary>> {
        let number = |r: &Row, i| r.get::<_, i64>(i).map(|n| n as u64);
        self.db
            .query_row("SELECT * FROM scan_summary ORDER BY id DESC LIMIT 1", (), |r| {
                Ok(ScanSummary {
                    finished_at: r.get(1)?,
                    kind: r.get(2)?,
                    junk_bytes: number(r, 3)?,
                    cache_bytes: number(r, 4)?,
                    duplicate_bytes: number(r, 5)?,
                    unknown_folders: number(r, 6)?,
                })
            })
            .optional()
    }

    /// `kind` is `path`, `name`, or `keep` for copies that are always kept.
    pub fn exclusions(&self, kind: &str) -> Result<Vec<PathBuf>> {
        self.db.prepare("SELECT value FROM exclusion WHERE kind = ?1 ORDER BY id")?.query_map([kind], |r| r.get(0).map(path))?.collect()
    }

    pub fn add_exclusion(&self, kind: &str, value: &Path) -> Result<()> {
        self.db.execute("INSERT INTO exclusion (kind, value) VALUES (?1, ?2) ON CONFLICT DO NOTHING", params![kind, bytes(value)]).map(drop)
    }

    pub fn remove_exclusion(&self, kind: &str, value: &Path) -> Result<()> {
        self.db.execute("DELETE FROM exclusion WHERE kind = ?1 AND value = ?2", params![kind, bytes(value)]).map(drop)
    }

    /// Where the last deep scan looked. The next one starts with the same choice.
    pub fn places(&self) -> Result<Vec<PathBuf>> {
        self.db.prepare("SELECT value FROM place ORDER BY id")?.query_map((), |r| r.get(0).map(path))?.collect()
    }

    pub fn set_places(&mut self, places: &[PathBuf]) -> Result<()> {
        let t = self.db.transaction()?;
        t.execute("DELETE FROM place", ())?;
        for place in places {
            t.execute("INSERT INTO place (value) VALUES (?1) ON CONFLICT DO NOTHING", [bytes(place)])?;
        }
        t.commit()
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        self.db.query_row("SELECT value FROM setting WHERE key = ?1", [key], |r| r.get(0)).optional()
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.db.execute("INSERT INTO setting VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = ?2", [key, value]).map(drop)
    }
}

fn damage(text: &str) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CORRUPT), Some(text.into()))
}

fn is_damage(e: &rusqlite::Error) -> bool {
    matches!(e.sqlite_error_code(), Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase))
}

fn record(r: &Row) -> Result<Record> {
    let count = |i| r.get::<_, i64>(i).map(|n| n as u64);
    Ok(Record {
        id: r.get(0)?,
        started_at: r.get(1)?,
        finished_at: r.get(2)?,
        tool: r.get(3)?,
        method: r.get(4)?,
        state: r.get(5)?,
        policy_version: r.get(6)?,
        scanned: count(7)?,
        cleaned: count(8)?,
        skipped: count(9)?,
        failed: count(10)?,
        cleaned_bytes: count(11)?,
        free_change: r.get(12)?,
    })
}

fn item(r: &Row) -> Result<Item> {
    let id: [u8; 24] = r.get(3)?;
    let part = |i: usize| u64::from_le_bytes([id[i], id[i + 1], id[i + 2], id[i + 3], id[i + 4], id[i + 5], id[i + 6], id[i + 7]]);
    let identity = Identity { volume: part(0), number: part(8) as u128 | (part(16) as u128) << 64 };
    let bundle: Option<u32> = r.get(10)?;
    Ok(Item {
        position: r.get(1)?,
        original: path(r.get(2)?),
        snapshot: Snapshot { identity, size: r.get::<_, i64>(4)? as u64, modified: r.get(6)?, kind: Kind::File },
        on_disk: r.get::<_, i64>(5)? as u64,
        rule: r.get(7)?,
        state: r.get(8)?,
        new_place: r.get::<_, Option<Vec<u8>>>(9)?.map(path),
        bundle: bundle.zip(r.get(11)?),
        error: r.get(12)?,
    })
}

fn identity(i: &Identity) -> [u8; 24] {
    let mut out = [0; 24];
    out[..8].copy_from_slice(&i.volume.to_le_bytes());
    out[8..].copy_from_slice(&i.number.to_le_bytes());
    out
}

/// Paths keep the exact form of the system.
#[cfg(unix)]
fn bytes(path: &Path) -> Vec<u8> {
    std::os::unix::ffi::OsStrExt::as_bytes(path.as_os_str()).to_vec()
}
#[cfg(unix)]
fn path(bytes: Vec<u8>) -> PathBuf {
    let name: OsString = std::os::unix::ffi::OsStringExt::from_vec(bytes);
    name.into()
}
#[cfg(windows)]
fn bytes(path: &Path) -> Vec<u8> {
    std::os::windows::ffi::OsStrExt::encode_wide(path.as_os_str()).flat_map(u16::to_le_bytes).collect()
}
#[cfg(windows)]
fn path(bytes: Vec<u8>) -> PathBuf {
    let wide: Vec<u16> = bytes.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
    let name: OsString = std::os::windows::ffi::OsStringExt::from_wide(&wide);
    name.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use phclean_testkit::Area;

    fn run(id: &str) -> Record {
        Record {
            id: id.into(),
            started_at: 5,
            finished_at: None,
            tool: "junk".into(),
            method: "trash".into(),
            state: RunState::Running,
            policy_version: 1,
            scanned: 9,
            cleaned: 0,
            skipped: 0,
            failed: 0,
            cleaned_bytes: 0,
            free_change: None,
        }
    }

    fn thing(position: u32) -> Item {
        #[cfg(unix)]
        let name = path(vec![b'/', 0xff, b'a']);
        #[cfg(windows)]
        let name = path(vec![0x43, 0, 0x3a, 0, 0x5c, 0, 0, 0xd8]);
        Item {
            position,
            original: name,
            snapshot: Snapshot { identity: Identity { volume: u64::MAX, number: u128::MAX - 7 }, size: 5, modified: -3, kind: Kind::File },
            on_disk: 4096,
            rule: Some("r".into()),
            state: ItemState::Planned,
            new_place: None,
            bundle: Some((1, "000001 x".into())),
            error: None,
        }
    }

    #[test]
    fn everything_comes_back_unchanged() {
        let area = Area::new(None).unwrap();
        let mut db = Db::open(area.root()).unwrap();
        let items = [thing(0), Item { bundle: None, ..thing(1) }];
        let bundle = Bundle { number: 1, staged_at: "x".into(), trashed_at: None };
        db.save_plan(&run("a"), &items, std::slice::from_ref(&bundle)).unwrap();
        assert_eq!(db.items("a").unwrap(), items);
        assert_eq!(db.bundles("a").unwrap(), [bundle]);
        assert_eq!(db.unfinished().unwrap().unwrap(), run("a"));
        let done = Item { state: ItemState::Trashed, new_place: Some("y".into()), ..thing(0) };
        let failed = Item { state: ItemState::Failed, error: Some("IO".into()), bundle: None, ..thing(1) };
        db.save_items("a", [&done, &failed]).unwrap();
        db.save_bundle_place("a", 1, Path::new("z")).unwrap();
        drop(db);
        let db = Db::open(area.root()).unwrap();
        assert_eq!(db.items("a").unwrap(), [done, failed]);
        assert_eq!(db.bundles("a").unwrap()[0].trashed_at.as_deref(), Some(Path::new("z")));
        let r = db.finish("a", RunState::Done, Some(-1)).unwrap();
        assert_eq!((r.cleaned, r.failed, r.skipped, r.cleaned_bytes, r.free_change), (1, 1, 0, 4096, Some(-1)));
        assert_eq!(db.unfinished().unwrap(), None);
        assert_eq!(db.clear_history(Some(5)).unwrap(), 0);
        assert_eq!(db.clear_history(None).unwrap(), 1);
        assert!(db.items("a").unwrap().is_empty() && db.runs().unwrap().is_empty());
    }

    #[test]
    fn settings_exclusions_and_totals() {
        let area = Area::new(None).unwrap();
        let mut db = Db::open(area.root()).unwrap();
        db.set_places(&["b".into(), "a".into(), "b".into()]).unwrap();
        db.set_places(&["b".into(), "a".into()]).unwrap();
        assert_eq!(db.places().unwrap(), [Path::new("b"), Path::new("a")]);
        assert_eq!(db.setting("theme").unwrap(), None);
        db.set_setting("theme", "dark").unwrap();
        db.set_setting("theme", "light").unwrap();
        assert_eq!(db.setting("theme").unwrap().unwrap(), "light");
        for _ in 0..2 {
            db.add_exclusion("path", Path::new("a")).unwrap();
        }
        assert!(db.add_exclusion("other", Path::new("a")).is_err());
        assert_eq!(db.exclusions("path").unwrap(), [Path::new("a")]);
        db.remove_exclusion("path", Path::new("a")).unwrap();
        assert!(db.exclusions("path").unwrap().is_empty());
        let s = ScanSummary { kind: "quick".into(), junk_bytes: 3, ..Default::default() };
        db.save_summary(&s).unwrap();
        assert_eq!(db.last_summary().unwrap().unwrap(), s);
    }

    #[test]
    fn damage_is_kept_and_a_newer_version_is_left_alone() {
        let area = Area::new(None).unwrap();
        let file = area.file("phclean.db", &[7; 9000]).unwrap();
        let db = Db::open(area.root()).unwrap();
        let kept = db.damaged.clone().unwrap();
        assert_eq!(std::fs::read(kept).unwrap(), [7; 9000]);
        assert!(db.runs().unwrap().is_empty());
        db.db.pragma_update(None, "user_version", 99).unwrap();
        drop(db);
        assert!(Db::open(area.root()).is_err());
        assert!(file.exists());
    }

    #[cfg(unix)]
    #[test]
    fn only_the_user_can_read_it() {
        use std::os::unix::fs::PermissionsExt;
        let area = Area::new(None).unwrap();
        let _db = Db::open(area.root()).unwrap();
        assert_eq!(std::fs::metadata(area.path("phclean.db").unwrap()).unwrap().permissions().mode() & 0o777, 0o600);
    }
}
