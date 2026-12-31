# PhClean product requirements

**Status:** APPROVED by the owner on 2026-12-25, together with decisions D-1 to D-8

This is the Product Requirements Document. It turns the project brief into numbered requirements that later phases can design, build and test against. All requirements for 1.0 are implemented. What proves each one, and what was not tested, is in the [traceability matrix](project/TRACEABILITY.md).

**Release column.** `1.0` is planned for the first release, `Later` for after it. The reasons are in section O of the [Phase 0 report](phase-0/PHASE_0_REPORT.md).

**Source column.** The section of the project brief. "Research" marks a requirement that Phase 0 research added.

## Product

PhClean helps people see what fills their disk and remove what they no longer need, without risking files that matter.

| | |
|---|---|
| Main user | Someone whose disk is filling up and who is not a system expert |
| Second user | A developer or power user with large caches, build output and duplicate files |
| Workflow | Scan, analyze, explain, preview, approve, clean, verify |
| Order of priorities | User safety, data integrity, reliability, privacy, performance, convenience |

**Out of scope:** registry cleaning, driver updates, memory "boosting", malware scanning, uninstalling apps, secure wiping, scheduled or automatic cleaning.

## Functional requirements

### Dashboard

| ID | Requirement | Source | Release |
|---|---|---|---|
| DSH-01 | Show total, used and available space for each volume, read from the operating system | 3.1 | 1.0 |
| DSH-02 | Show recoverable space, junk, cache and duplicate totals from the last scan, with the scan's date | 3.1 | 1.0 |
| DSH-03 | Start Quick Scan, Deep Scan and Storage Analysis | 3.1 | 1.0 |
| DSH-04 | Show the last scan and recent cleaning history | 3.1 | 1.0 |
| DSH-05 | Show a System Health overview made only of plain facts, such as free space and access still missing. No score and no alarm wording | 3.1, Research | 1.0 |

### Junk cleaner

| ID | Requirement | Source | Release |
|---|---|---|---|
| JNK-01 | Find candidates only through named rules. Each rule has a location, an owner, a reason and a safety class | 3.2 | 1.0 |
| JNK-02 | Windows rules: user temp, app temp, crash dumps, thumbnail cache, logs | 3.2 | 1.0 |
| JNK-03 | macOS rules: user temp, app caches, diagnostic logs, crash reports | 3.2 | 1.0 |
| JNK-04 | Linux rules: user temp, app caches, thumbnail cache, user-owned logs | 3.2 | 1.0 |
| JNK-05 | Exclude temporary files that are recent, open or locked. Honor `flock` on Linux | 3.2, Research | 1.0 |
| JNK-06 | Windows system temp and Linux package caches, which need administrator rights (D-4) | 3.2 | Later |
| JNK-07 | Installer leftovers, only with proof that they are not needed. Never touch `WinSxS` or `C:\Windows\Installer` | 3.2, Research | Later |

### Cache cleaner

| ID | Requirement | Source | Release |
|---|---|---|---|
| CCH-01 | Separate browser, application, thumbnail, temporary and developer categories | 3.3 | 1.0 |
| CCH-02 | For each category show location, size, file count, recoverable space, safety class and whether administrator rights are needed | 3.3 | 1.0 |
| CCH-03 | Browser rules name exact cache folders. Passwords, bookmarks, history, cookies and sessions are never candidates | 3.3 | 1.0 |
| CCH-04 | Skip a browser or app that is running, and say so | 3.2, Research | 1.0 |
| CCH-05 | Developer caches are optional and off by default. Exclude folders that can hold work that cannot be downloaded again | 3.3 | 1.0 |
| CCH-06 | System caches (D-4) | 3.3 | Later |

### Duplicate finder

| ID | Requirement | Source | Release |
|---|---|---|---|
| DUP-01 | Call files duplicates only when their content is identical. Name or size alone is never enough | 3.4 | 1.0 |
| DUP-02 | Narrow by size, then by a partial hash, then by a full cryptographic hash | 3.4 | 1.0 |
| DUP-03 | Compare byte by byte with the kept copy immediately before a duplicate is removed | 4, Research | 1.0 |
| DUP-04 | Recognize hard links as one file. Say when removing a copy will not free space | Research | 1.0 |
| DUP-05 | Never download cloud-only files to hash them. List them as skipped | Research | 1.0 |
| DUP-06 | Show name, location, size, type, date, verification status, copy count, and the kept and candidate copies | 3.4 | 1.0 |
| DUP-07 | Distinguish same name, same size, same content, and same content under different names | 3.4 | 1.0 |
| DUP-08 | Manual selection, explained recommendations, and "select all except one verified copy" | 3.4 | 1.0 |
| DUP-09 | At least one verified copy in every group always stays. The engine enforces this, not only the interface | 3.4, Research | 1.0 |
| DUP-10 | Preview, compare locations, exclude folders, ignore files, export a report | 3.4 | 1.0 |
| DUP-11 | Similar images | 3.4 | Later |
| DUP-12 | Similar videos | 3.4 | Later |

### Storage analyzer and large files

| ID | Requirement | Source | Release |
|---|---|---|---|
| STO-01 | Overview of disks and partitions | 3.5 | 1.0 |
| STO-02 | Folder sizes, largest files, largest folders, file types and categories | 3.5 | 1.0 |
| STO-03 | Interactive treemap with drill-down, and an equivalent sortable table | 3.5, 6 | 1.0 |
| STO-04 | Sort by size, name and date. Export reports | 3.5 | 1.0 |
| STO-05 | Show size on disk and logical size where they differ. Count hard links once | Research | 1.0 |
| STO-06 | Show unreadable folders as unknown, never as empty | 4, Research | 1.0 |
| LRG-01 | List the largest files above a chosen size, with category, location and date | 3.6 | 1.0 |
| LRG-02 | Safe preview, open containing folder, exclusions | 3.6 | 1.0 |
| LRG-03 | Never label a file as junk because it is large | 3.6 | 1.0 |

### Trash manager

| ID | Requirement | Source | Release |
|---|---|---|---|
| TRS-01 | Show item count and total size where the system allows it | 3.7 | 1.0 |
| TRS-02 | List and review items. Explain when access or the system prevents it | 3.7 | 1.0 |
| TRS-03 | Delete permanently only after its own confirmation | 3.7 | 1.0 |
| TRS-04 | Restore items on Windows and Linux. On macOS restore only items that PhClean moved | 3.7, Research | 1.0 |

### History and settings

| ID | Requirement | Source | Release |
|---|---|---|---|
| HIS-01 | Record date, category, scanned, cleaned, skipped, failed, space recovered and errors | 3.8 | 1.0 |
| HIS-02 | Export history. Offer to hide personal paths in the export | 3.8, 8 | 1.0 |
| HIS-03 | Keep records locally, for a time the user chooses, with one action to delete them | 3.8, 8 | 1.0 |
| SET-01 | Theme, language, default locations, exclusions, scan depth and size filters | 3.9 | 1.0 |
| SET-02 | Confirmation, privacy, log retention and update preferences. Updates: a button that opens the releases page ([decision 0016](decisions/0016-details-from-the-packages.md)) | 3.9 | 1.0 |
| SET-03 | No setting can switch off the preview, the confirmation or the protected-path rules | 4, Research | 1.0 |

## Safety requirements

These apply to every feature. A release is blocked while any of them fails a test.

| ID | Requirement | Source |
|---|---|---|
| SAF-01 | Scanning never writes to, renames or deletes a scanned item | 4.1 |
| SAF-02 | Nothing is removed without a preview and an explicit confirmation | 4.2 to 4.4 |
| SAF-03 | One central, versioned and tested policy decides what is protected. Default is refuse | 4.2 |
| SAF-04 | The policy runs again immediately before each removal, inside the code that removes | 4.16 |
| SAF-05 | Links, junctions and other reparse points are never followed during a scan or removal | 4.8, 4.10, 4.12 |
| SAF-06 | A scan stays on the volume where it started unless the user adds another | 4.13, 4.14 |
| SAF-07 | An item is removed only if its identity, size and modification time still match the scan | 4.15, 4.16 |
| SAF-08 | Items are moved to the system Trash by default. If that fails they stay in place. There is no silent permanent deletion | 4.1, Research |
| SAF-09 | Permanent deletion is a separate, explicit choice with its limits explained | 4.1 |
| SAF-10 | Every action is written to a journal before it happens and completed after | 4.20 |
| SAF-11 | File names are data. They never reach a shell, a format string or raw HTML | 4.19 |
| SAF-12 | The interface sends the IDs of selected items, never paths | Research |
| SAF-13 | The main app never runs with administrator rights | 4.18 |
| SAF-14 | A category label is never proof that a file is safe | 4.1 |

### Safety classes

| Class | Meaning | Selected by default | Can be cleaned |
|---|---|---|---|
| SAFE | A named rule matched, the owner can recreate it, and it is not in use | Yes | Yes, after confirmation |
| REVIEW | Probably not needed, but only the user can know | No | Yes, after selection and confirmation |
| RESTRICTED | Needs special permission or may be sensitive | No | Not in 1.0 (D-4) |
| PROTECTED | System, personal, credential, profile or project data | Never | Never by the cleaners |

**One rule needs care (D-7).** The brief protects Documents, Desktop and Downloads, but duplicates and large files are often there. The junk and cache cleaners can never touch those folders. The duplicate and large-file tools can, only for files the user picks one by one or by a visible selection rule, and only to the Trash. Folders where apps keep their data stay closed for them too ([decision 0017](decisions/0017-details-from-the-audit.md)).

## Non-functional requirements

The numbers were proposed as targets. They are [measured](PERFORMANCE_BENCHMARKS.md) since Phase 4.

| ID | Area | Requirement |
|---|---|---|
| NFR-01 | Performance | Scan the metadata of 1 million files on a local SSD in under 60 seconds |
| NFR-02 | Memory | Stay under 500 MB while analyzing 1 million files |
| NFR-03 | Response | The interface answers input within 100 ms during a scan. Cancel takes effect within 1 second |
| NFR-04 | Hashing | Read files in fixed-size blocks. Memory use does not grow with file size |
| NFR-05 | Reliability | After a crash during cleaning, the next start reports exactly what was and was not removed |
| NFR-06 | Privacy | No account, telemetry, advertising or upload. No connection at all in 1.0 ([decision 0016](decisions/0016-details-from-the-packages.md)). A later update check would be off until the user agrees |
| NFR-07 | Accessibility | WCAG 2.2 AA contrast, full keyboard use, and named controls for NVDA, VoiceOver and Orca |
| NFR-08 | Compatibility | The platforms chosen in the Phase 0 decisions. Nothing else is claimed |
| NFR-09 | Maintenance | Platform code sits behind one interface. Rules are data with tests |
| NFR-10 | Cost | Free to build and test. No paid API, service or tool is needed |
| NFR-11 | Errors | Every failure is counted and shown in plain words. "Unknown" is never shown as zero |
| NFR-12 | Languages | All interface text comes from translation files. English first |

## Traceability

Each requirement is linked to its design and planned proof in the [traceability matrix](project/TRACEABILITY.md).
