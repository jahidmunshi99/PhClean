# Data model and commands

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 1 · **Date:** 2026-12-25

> Details added in Phase 5 are proposed in [decision 0013](../decisions/0013-details-from-the-engine.md).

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
```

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

The database is upgraded in numbered steps with a backup first. If it is damaged, PhClean keeps the file, starts a new one, and says that old history is not available. Cleaning stays off until the staging folder was checked.

## Commands

The interface can call only these. All answers are typed, and long lists come in pages.

| Command | Purpose | Changes files |
|---|---|---|
| `get_overview` | Volumes, last scan, history, missing access | No |
| `start_scan`, `pause_job`, `resume_job`, `cancel_job` | Scan control | No |
| `get_candidates`, `get_duplicates`, `get_folder`, `get_largest` | Results in pages | No |
| `get_preview` | Small copy of an item's content | No |
| `show_in_folder` | Opens the system's file manager | No |
| `create_plan`, `get_plan` | Preview of a cleaning | No |
| `execute_plan` | Runs a confirmed plan once | **Yes** |
| `list_trash`, `get_trash_summary` | Trash screen | No |
| `restore_items` | Put back from History or Trash | **Yes** |
| `delete_from_trash` | Permanent, with system dialog | **Yes** |
| `resolve_recovery` | Decide about an unfinished run | **Yes** |
| `get_history`, `clear_history` | History | Only PhClean's own records |
| `get_settings`, `set_settings`, `set_exclusions` | Settings | Only PhClean's own records |
| `choose_folder` | System folder dialog, returns an ID | No |
| `export_report` | Writes a new file where the user chose | New file only |

`create_plan` takes the scan ID, item IDs and method. It never takes a path. If `set_settings` receives a value that would weaken safety, it returns an error (SET-03).
