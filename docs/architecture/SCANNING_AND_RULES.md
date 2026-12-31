# Scanning and cleaning rules

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 1 · **Date:** 2026-12-25

> Corrected on 2026-12-25 after Phase 4, see [decision 0012](../decisions/0012-corrections-from-the-proof-of-concept.md). Details added in Phase 5 are in [decision 0013](../decisions/0013-details-from-the-engine.md).

A scan reads metadata, never changes anything, and never follows a link. **A file becomes a cleaning candidate only when a named rule explains why.**

## Scan engine

```mermaid
flowchart LR
  R["Roots<br/>chosen or from rules"] --> Q["Folder queue"]
  Q --> W["Workers<br/>open without links,<br/>read entries"]
  W -->|"subfolders on same volume"| Q
  W --> B["Batches"]
  B --> T["Builder thread<br/>compact tree"]
  T --> X["Rules"]
  T --> Y["Duplicates"]
  T --> Z["Storage analysis"]
```

| Topic | Design |
|---|---|
| Opening | Each folder is opened relative to its parent's open handle. Links, junctions and mounts are recorded and not entered |
| Volumes | A scan stays on the volume of its root. Other volumes need to be added by the user. Network volumes can be analyzed, never cleaned |
| Cycles | Impossible through links. Folder identities are still tracked against bind mounts and firmlinks |
| Workers | SSD: number of processors, at most 8. Hard disk, USB and network: 1 or 2. Unknown: 2 |
| Order | Deepest folders first, so the queue stays small |
| Queues | Bounded. A slow consumer slows the readers instead of filling memory |
| Cancel and pause | Checked at every folder and every 256 entries |
| Exclusions | Applied before a folder is opened |
| Errors | Recorded on the folder. The folder counts as unknown |

### Memory

Items are stored in one array. Each has a parent number, sizes, times, flags and a position in a shared name store. The design budget is 64 bytes per item plus its name, about **90 to 100 MB for 1 million files**. The limit is 500 MB (NFR-02). Above 5 million items, small files are summarized per folder. P4-07 measures this.

Scan results stay in memory only. They disappear when the app closes. The dashboard keeps totals and the date.

### Quick and Deep Scan

| | Quick Scan | Deep Scan |
|---|---|---|
| Looks at | Only the places named by rules | Rules plus the folders and volumes the user chose |
| Produces | Junk and cache candidates | Also storage analysis, large files and, if chosen, duplicates |
| Reads file content | No | Only for duplicates |
| Depth | As the rules say | Everything, or 1 to 100 folders deep if the user sets a limit. Deeper folders are counted and shown as not looked at |

## Rules

Rules are TOML files in `rules/windows`, `rules/macos` and `rules/linux`. They are built into the app, so nothing is downloaded and each change is reviewed like code.

```toml
[rule]
id        = "win.chrome.cache"
name      = "Google Chrome cache"
category  = "browser-cache"
class     = "REVIEW"
reason    = "Copies of web pages. Chrome downloads them again when needed."
effect    = "Pages may load more slowly the first time."
source    = "https://chromium.googlesource.com/chromium/src/+/main/docs/user_data_dir.md"

[[location]]
base      = "LocalAppData"
path      = "Google/Chrome/User Data/{profile}/Cache"
profile   = ["Default", "Profile *"]
requires  = ["Preferences"]

[conditions]
not_running    = ["chrome.exe"]
min_age_hours  = 0
```

| Part | Meaning |
|---|---|
| `base` | A folder the system names, such as `LocalAppData`. Never a drive letter |
| `path` | Exact folder names. A pattern can stand for one level only, never for "everything below" |
| `files` | Names of the files that count, for example only `*.log`. Without it, all files in this folder and below |
| `source` | Page that explains why the files can go |
| `default` | `false` for developer caches, which the user has to switch on |
| `requires` | Something that must exist beside the location, to prove that the layout is the expected one |
| `not_running` | Programs that must be closed |
| `min_age_hours` | Minimum time since last use or change |

The folder names of Chrome, Edge and Firefox were checked in Phase 4. On Linux, Firefox 147 and later keep profiles in `~/.config/mozilla/firefox`, older ones in `~/.mozilla/firefox`.

**A rule that does not fit is skipped, not stretched.** If the layout is unknown or a condition cannot be checked, there is no candidate.

### Checks for every rule

1. The automatic check refuses a rule whose location is, or contains, a protected location.
2. Every rule needs a synthetic folder set with files that must match and files that must not.
3. Every rule has a source that explains why the location is disposable.
4. A new rule starts as REVIEW. It becomes SAFE only after a test with the real app: clean, restart, nothing lost.

### Rules for 1.0

The files are in [`rules/`](../../rules): 12 for Windows, 12 for macOS and 11 for Linux. A rule becomes SAFE for one system only when the [test with the real app](../project/test-reports/2026-12-26-platforms.md) passed there. All others are REVIEW.

| Group | Windows | macOS | Linux | Class |
|---|---|---|---|---|
| Browser cache: Chrome, Edge, Firefox | Yes | Yes | Yes | SAFE |
| Browser cache: Safari | | Yes, if access allows | | SAFE |
| Thumbnail cache | Yes | | Yes | REVIEW. SAFE after proof: the automatic computers make no thumbnails |
| Temporary files | Older than 7 days | Older than 7 days | Older than 10 days | REVIEW |
| Crash reports and dumps | Yes | Yes | No, they need administrator rights | REVIEW |
| Logs of named apps | Yes | Yes | Yes | REVIEW |
| Cache of VS Code | Yes | Yes | Yes | SAFE |
| Developer caches: npm, pip, Cargo, Gradle | Off by default | Off by default | Off by default | REVIEW |
| Trash | Own screen | Own screen | Own screen | Never automatic |

An app cache without its own rule is shown in the storage analyzer, not offered for cleaning.

## Files in use

No system offers one perfect answer, so several signals are combined. Any single signal is enough to skip a file.

| Signal | Windows | macOS | Linux |
|---|---|---|---|
| Owner program is running | Yes | Yes | Yes |
| Used or changed recently | Yes | Yes | Yes |
| File is locked | Opening for removal fails | Advisory locks | `flock`, as [systemd does](https://systemd.io/TEMPORARY_DIRECTORIES/) |
| File is open | Restart Manager names the program | To be tested | `/proc` for the user's own programs |

On macOS and Linux an open file can be moved without an error, and the program continues with it. That is another reason why the Trash is the default.
