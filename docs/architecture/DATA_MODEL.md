# Data model and commands

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 1 · **Date:** 2026-12-25

> The list of commands is the one of Phase 6, proposed in [decision 0014](../decisions/0014-details-from-the-interface.md). Details added in Phase 5 are in [decision 0013](../decisions/0013-details-from-the-engine.md), and in Phase 10 in [decision 0017](../decisions/0017-details-from-the-audit.md).

## Main types

| Type | Content |
|---|---|
| `FileIdentity` | Volume number, file number |
| `Snapshot` | Identity, size, change time, kind. What must still be true at removal |
| `Entry` | Parent, name, size on disk, logical size, times, flags |
| `Scan` | ID, options, entries, folders that could not be read |
| `Candidate` | Item ID, rule ID, class, reason, effect |
| `DuplicateGroup` | Hash, size, items, suggested copy to keep, reason |
| `Verdict` | Allowed, or refused with a reason code |
| `Plan` | ID, scan ID, method, items with verdicts, creation time, used or not |
| `Run` | One executed plan with totals |
| `RunItem` | Original place, snapshot, state, new place, error |

`Verdict::Allowed` cannot be created outside `phclean-safety`. The function that moves an item needs one as an argument. Code that forgets the check does not compile.

File names keep the system's exact form. The interface gets a readable version for display and an ID for actions, so a name that cannot be shown correctly can still be handled correctly.

## Local database

SQLite, one file in the user's app data folder, readable only by the user.

```mermaid
erDiagram
  RUN ||--o{ RUN_ITEM : contains
  RUN ||--o{ BUNDLE : uses
  RUN {
    text id PK
    int started_at
    int finished_at
    text tool
    text method
    text state
    int policy_version
    int scanned_count
    int cleaned_count
    int skipped_count
    int failed_count
    int cleaned_bytes
    int measured_free_change
  }
  RUN_ITEM {
    text run_id FK
    int position
    blob original_path
    blob identity
    int size
    int on_disk
    int modified_at
    text rule_id
    text state
    blob new_place
    int bundle
    text bundle_name
    text error_code
  }
  BUNDLE {
    text run_id FK
    int number
    blob staged_at
    blob trashed_at
  }
  SCAN_SUMMARY {
    int id PK
    int finished_at
    text kind
    int junk_bytes
    int cache_bytes
    int duplicate_bytes
    int unknown_folders
  }
  EXCLUSION {
    int id PK
    text kind
    blob value
  }
  SETTING {
    text key PK
    text value
  }
  PLACE {
    int id PK
    blob value
  }
  LOG {
    int id PK
    int at
    text line
  }
```

`PLACE` holds the places of the last deep scan. `LOG` holds the technical log, without names of files. An exclusion is a place, a type of file, or a folder whose copies always stay. Deleted rows are overwritten.

States of a run item:

```mermaid
stateDiagram-v2
  [*] --> planned
  planned --> skipped
  planned --> staged
  planned --> trashed: single way
  staged --> trashed
  staged --> deleted: permanent
  staged --> returned: Trash refused
  staged --> quarantined: user agreed
  quarantined --> restored
  trashed --> restored
  planned --> failed
  staged --> failed: a different file was swapped in
  planned --> unknown: found nowhere after a crash
  staged --> unknown: found nowhere after a crash
  quarantined --> deleted: user agreed
```

A file in a bundle has no place of its own: it is in the bundle, under its name there. Times are seconds since 1970.

The database is upgraded in numbered steps with a backup first. If it is damaged, PhClean keeps the file, starts a new one, and says that old history is not available. If the staging folder holds something that no record knows, cleaning stays off until the user has moved it to the Trash. This is checked at every start and before every cleaning.

## Commands

The interface can call only these. All answers are typed, and long lists come in pages.

| Command | Purpose | Changes files |
|---|---|---|
| `get_overview` | Drives, last scan, last cleaning, interruption | No |
| `get_places`, `choose_folder` | Places to scan. The system's dialog asks for a folder, the answer is a number | No |
| `start_scan`, `get_job`, `pause_job`, `resume_job`, `cancel_job` | Scan control and progress | No |
| `get_candidates`, `get_files`, `get_duplicates`, `get_copies`, `get_storage`, `get_folder`, `get_largest` | Results in pages | No |
| `get_preview` | Small copy of an item's content | No |
| `show_in_folder` | Opens the system's file manager | No |
| `create_plan`, `get_plan` | Preview of a cleaning | No |
| `execute_plan` | Runs a confirmed plan once | **Yes** |
| `get_trash` | Content of the Trash | No |
| `restore_items`, `restore_from_trash` | Put back from History or Trash | **Yes** |
| `delete_from_trash` | Permanent, with system dialog | **Yes** |
| `resolve_recovery`, `trash_leftovers` | Decide about an unfinished run, or about files whose record is lost | **Yes** |
| `get_history`, `get_run`, `get_run_files`, `clear_history` | History | Only PhClean's own records |
| `get_settings`, `set_setting`, `get_exclusions`, `add_exclusion`, `remove_exclusion` | Settings | Only PhClean's own records |
| `get_access`, `get_stored`, `forget_scan` | What PhClean may see, and what it keeps | Only PhClean's own records |
| `open_privacy_settings`, `open_page` | Opens the settings of macOS, or one of three fixed pages in the browser | No |
| `get_log`, `clear_log` | Technical log | Only PhClean's own records |
| `save_report` | Writes a new file where the user chose | New file only |
| `close_app` | Closes the window after a cleaning was stopped | No |

`create_plan` takes the scan ID, item IDs and method. It never takes a path. If `set_setting` receives a value that would weaken safety, it returns an error (SET-03).
