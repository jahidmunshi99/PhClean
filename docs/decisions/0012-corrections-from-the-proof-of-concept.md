# 0012: Corrections from the proof of concept

**Status:** PROPOSED, 2026-12-25. Approved together with Phase 4

## Problem

The [Phase 4 tests](../project/test-reports/2026-12-25-proof-of-concept.md) confirmed the architecture, but found places where the written design was wrong or incomplete.

## Decision

| # | Change | Found by |
|---|---|---|
| 1 | **The journal never records a move before the disk has it.** Before results are saved, the source folders, the staging folder and the Trash folder are written to disk | Power cut test on Btrfs: the journal said "in the Trash", but the files were not there |
| 2 | **Recovery does not compare the number of the device.** It can change at each restart. Inside the staging folder, file number, size and time decide | Power cut test on Btrfs: recovery refused to put files back |
| 3 | On FAT32 and exFAT under Windows, recovery compares name, size and time only, because a file gets a new number when it moves | Move test |
| 4 | On Windows each folder level is opened by itself with the documented option that opens a link instead of following it. A link is then refused by its type. The poorly documented `OBJ_DONT_REPARSE` is not needed | Move test on NTFS and ReFS. Closes R-26 |
| 5 | `RecycleItem` stays the only call for the Recycle Bin. **The usual `IFileOperation` is never used to delete, not even with a check before each item** | Bin test: it deleted a file that was larger than the bin for good, although the check had been told that the file would be recycled |
| 6 | Folders that may be passed but not listed are opened only for passing | Put back from the Trash of an external drive on a Mac |
| 7 | The Firefox rule for Linux knows both places: `~/.config/mozilla/firefox` for new profiles [since Firefox 147](https://linuxiac.com/?p=200981), and `~/.mozilla/firefox` for older ones | Browser test |
| 8 | The list of a folder is always read through a newly opened handle | Btrfs shows an older handle only what was there when it was opened. The list of a full folder was empty |
| 9 | On macOS, PhClean analyzes exFAT and FAT32 drives but does not clean them in 1.0. macOS cannot move files there without the danger of overwriting another one, so nothing could be put back safely | Trash test on an exFAT volume |
| 10 | A Mac app gets at least an "ad hoc" signature for the whole app. Without it, the signature does not fit the app | Package test |
| 11 | The map can be drawn without the graphics card. If neither way works, the table stays usable | Window test on a virtual Mac with macOS 27 |
| 12 | The build tool `target-lexicon` may use "Apache-2.0 with LLVM exception". It is not shipped, and the exception makes the license looser | License check |

## Consequences

- Saving results costs a little time, because the disk must finish first. Results are saved in batches, at least every second, so the cost stays small.
- The approved documents get these changes after approval. Until then they carry a note that points here.
