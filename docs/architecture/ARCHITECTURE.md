# PhClean architecture

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 1 · **Date:** 2026-12-25

PhClean is a desktop app with a Rust engine and a web-based interface. **Only one package contains code that removes files, and it accepts only items that the user approved in a plan the engine itself created.** Everything else can look but not touch.

All of this is built. Points marked **P4-xx** were assumptions, and Phase 4 tested them, see [Phase 4 checks](#phase-4-checks). Later changes are in the [decision records](../decisions/README.md).

## Documents

| Document | Content |
|---|---|
| [TECH_STACK.md](TECH_STACK.md) | Technologies, versions, licenses |
| [SCANNING_AND_RULES.md](SCANNING_AND_RULES.md) | Scan engine, cleaning rules, file-in-use checks |
| [DUPLICATE_DETECTION_DESIGN.md](DUPLICATE_DETECTION_DESIGN.md) | Exact duplicate search |
| [STORAGE_ANALYZER_DESIGN.md](STORAGE_ANALYZER_DESIGN.md) | Sizes, treemap, large files |
| [CLEANING_SAFETY_POLICY.md](CLEANING_SAFETY_POLICY.md) | What may never be removed |
| [CLEANING_AND_TRASH.md](CLEANING_AND_TRASH.md) | Plans, staging, Trash, permanent deletion, restore, recovery |
| [SECURITY_ARCHITECTURE.md](SECURITY_ARCHITECTURE.md) | Threats, trust boundaries, privacy, supply chain |
| [PLATFORM_ADAPTERS.md](PLATFORM_ADAPTERS.md) | System calls for Windows, macOS and Linux |
| [DATA_MODEL.md](DATA_MODEL.md) | Types, local database, commands between interface and engine |
| [Decision records](../decisions/README.md) | Why each main choice was made |

## Structure

```mermaid
flowchart TB
  UI["Interface<br/>React. No file access"]
  APP["app<br/>Commands, jobs, settings"]
  CORE["phclean-core<br/>Scan, rules, duplicates, sizes"]
  CLEAN["phclean-clean<br/>Plans, removal, restore, history<br/>The only package that removes files"]
  SAFE["phclean-safety<br/>Protected locations, final verdict"]
  PLAT["phclean-platform<br/>Read-only system calls"]
  OS[("Windows, macOS, Linux")]
  UI -->|"IDs and options, never paths to clean"| APP
  APP --> CORE
  APP --> CLEAN
  CLEAN --> CORE
  CLEAN --> SAFE
  CORE --> SAFE
  CORE --> PLAT
  SAFE --> PLAT
  CLEAN --> PLAT
  PLAT --> OS
  CLEAN -->|"remove, move, restore"| OS
```

| Package | Responsibility | Removes files | Unsafe code |
|---|---|---|---|
| `phclean-platform` | Open and read without following links, identity, volumes, known folders, processes | No | Allowed, small and reviewed |
| `phclean-safety` | Decides allow or refuse, with a reason | No | Forbidden |
| `phclean-core` | Scan engine, rules, duplicates, storage analysis, reports | No | Forbidden |
| `phclean-clean` | Plans, staging, Trash, deletion, restore, journal, history | **Yes** | Only in its system modules |
| `app` | Window, commands, job control, settings, interface | No | Forbidden |

The boundary is enforced, not only described:

- Dependencies point only in the drawn directions. A test reads the package graph and fails on any other edge.
- A lint forbids delete, rename and write calls on scanned files outside `phclean-clean`.
- `phclean-core` has no Tauri dependency, so the engine is testable without a window and the interface can be replaced (decision D-6).

The brief's ten suggested layers map to these packages: presentation and application services are `app`; domain, storage analysis, duplicates and reporting are `phclean-core`; the filesystem and platform layers are `phclean-platform`; security is `phclean-safety`; cleaning, quarantine and operation logs are `phclean-clean`.

## Main flow

```mermaid
sequenceDiagram
  actor U as User
  participant I as Interface
  participant A as app
  participant C as phclean-core
  participant K as phclean-clean
  participant S as phclean-safety
  U->>I: Start scan
  I->>A: start_scan(options)
  A->>C: Scan, read-only
  C-->>I: Progress, then results with item IDs
  U->>I: Select items
  I->>A: create_plan(scan ID, item IDs, method)
  A->>K: Build plan
  K->>S: Check every item
  K-->>I: Preview: items, reasons, sizes, refusals
  U->>I: Confirm
  I->>A: execute_plan(plan ID, confirmation token)
  A->>K: Execute once
  loop Every item
    K->>S: Check again
    K->>K: Compare identity, then move
  end
  K-->>I: Result: cleaned, skipped, failed, measured space
```

## Jobs

Long work runs as jobs on background threads. The interface thread never touches a scanned disk.

```mermaid
stateDiagram-v2
  [*] --> Queued
  Queued --> Running
  Running --> Paused: pause (scans only)
  Paused --> Running: resume
  Running --> Cancelling: cancel
  Paused --> Cancelling: cancel
  Cancelling --> Cancelled
  Running --> Completed
  Running --> CompletedWithIssues: some items skipped or failed
  Running --> Failed: cannot continue
  Completed --> [*]
  CompletedWithIssues --> [*]
  Cancelled --> [*]
  Failed --> [*]
```

- One scan and one cleaning can exist, never at the same time. A cleaning locks its scan result.
- Cancelling a cleaning stops between items. Finished items stay finished and are listed.
- Pause keeps a scan in memory. It does not survive closing the app.
- Progress is sent at most 10 times a second.
- Only one copy of the app can run per user. A lock on the local database enforces it.

## Errors

Every failure becomes one typed error with a code, a plain sentence for the user, and technical detail for the log. Errors on single items never stop a job. They are counted and listed.

| Code | Situation | What the app does |
|---|---|---|
| `ACCESS_DENIED` | No permission to read or move | Shows the area as "not visible", explains access |
| `IN_USE` | Locked or open file, running app | Skips the item, names the program if known |
| `NOT_FOUND` | Gone since the scan | Counts as "already gone", not as cleaned |
| `CHANGED` | Identity, size or time differs | Skips the item, suggests a new scan |
| `REFUSED` | Safety policy said no | Skips the item, shows the reason |
| `LINK` | Unexpected link, junction or mount | Does not follow it |
| `CLOUD_ONLY` | Content is not on this computer | Never opens it |
| `TRASH_UNAVAILABLE` | The system cannot recycle it | Leaves the item in place |
| `VOLUME_GONE` | Drive removed | Stops the job for that volume |
| `DISK_FULL` | No space for staging or the journal | Stops before the next item |
| `IO` | Damaged or unreadable data | Reports the item, continues |
| `INVALID_PATH` | A name the system cannot process safely | Reports the item, never guesses |
| `INTERRUPTED` | The app ended during a cleaning | Recovery starts at the next launch |
| `INTERNAL` | A bug | Stops the job safely, writes a line in the log |

Totals always include what is unknown. "0 bytes" means measured and empty, never "could not look" (NFR-11).

## Logs

- The technical log is a table in the local database. Lines are deleted after 30 days by default. The user can switch it off.
- Normal logs contain rule IDs, counts and error codes. Paths appear only in the cleaning history, where the user needs them.
- Exports replace the home folder with `~`. The user can hide paths completely.
- There is no crash upload. The user can show, save and delete the log in Settings, Privacy.

## Phase 4 checks

These assumptions carry the design. Each got a small test program. **The answers are in the [test report](../project/test-reports/2026-12-25-proof-of-concept.md).**

| ID | Question | If it fails |
|---|---|---|
| P4-01 | Move by open folder handle works on NTFS, ReFS, APFS, ext4, Btrfs and XFS, and refuses links | Path-based move with checks before and after |
| P4-02 | `RecycleItem` never deletes permanently: oversized file, network share, USB drive, bin switched off | Own quarantine on Windows |
| P4-03 | `trashItem` works on APFS, external drives and with folder-only access on macOS 27.3 | Own quarantine on macOS |
| P4-04 | What macOS 27.3 shows with chosen folders, and which cache folders can be chosen | Smaller list of Mac rules |
| P4-05 | A link swapped in during cleaning never redirects a removal, in 100,000 attempts | Redesign before Phase 5 |
| P4-06 | Listing and restoring the Trash on each system | Mark unsupported, open the system's own Trash |
| P4-07 | Scan of 1 million files within the time and memory targets on SSD and hard disk | Adjust targets or data layout |
| P4-08 | Treemap with 2,000 areas is smooth in WebKitGTK on NVIDIA, AMD and Intel | Avalonia for the interface |
| P4-09 | Cloud-only files are recognized without a download: OneDrive, iCloud, Dropbox | Exclude cloud folders |
| P4-10 | Browser cache folders and running-browser detection for Chrome, Edge, Firefox, Safari | Drop the browser from 1.0 |
| P4-11 | Recovery after the process is killed at every step of a cleaning | Redesign the journal |
| P4-12 | Packages build and start on every supported system | Change package format |
