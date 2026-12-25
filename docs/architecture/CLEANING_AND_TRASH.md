# Cleaning, Trash and recovery

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 1 · **Date:** 2026-12-25

> Corrected on 2026-12-25 after Phase 4, see [decision 0012](../decisions/0012-corrections-from-the-proof-of-concept.md). Details added in Phase 5 are proposed in [decision 0013](../decisions/0013-details-from-the-engine.md).

**Files are first moved into a private folder on the same volume, checked there, and only then sent to the Trash or deleted.** That middle step closes the gap in which a file could be swapped after the last check.

## Plan

1. The interface sends a scan ID, item IDs and a method. The engine looks up the items itself.
2. Every item passes the [safety policy](CLEANING_SAFETY_POLICY.md). Refused items stay in the preview with their reason.
3. The preview shows each item's place, size, reason, effect and method.
4. The user confirms. The plan runs once, and expires after 15 minutes or when a new scan starts.

For permanent deletion and for emptying the Trash, the engine also opens a **system dialog** with the number and size of the items. It is drawn outside the web view, so a fault in the interface cannot confirm it.

## Two ways to remove

| | Bundle | Single |
|---|---|---|
| Used for | Junk and caches: often thousands of small files | Duplicates and large files the user picked |
| In the Trash | One folder, "PhClean 2026-12-25 14.30" | Each file by itself |
| Put back with PhClean | Yes | Yes |
| Put back with the system | No, only the bundle folder | Yes, where the system supports it |
| Protection against swapping | Full, by the private folder | Checks before and after the move |

Apple's engineers [advise against](https://developer.apple.com/forums/thread/831369) filling the shared Trash with thousands of single items and describe moving one folder instead. If staging is not possible on a volume, the single way is used.

## Moving one item in a bundle

```mermaid
flowchart TB
  A["Open the parent folder, step by step,<br/>refusing links"] --> B["Open the item, read identity,<br/>size and time"]
  B --> C{"Same as in the scan?<br/>Policy allows?"}
  C -->|no| S["Skip, record why"]
  C -->|yes| D["Rename into the staging folder,<br/>using both open folder handles"]
  D --> E{"Is the moved item<br/>the checked one?"}
  E -->|yes| F["Record as staged"]
  E -->|no| G["Move it back, stop the job,<br/>report"]
```

The rename stays on one volume, so no content is copied. It never overwrites anything.

| System | Call | Source |
|---|---|---|
| Linux | `openat2` with "no links", `renameat2` with "no replace" | [openat2](https://www.man7.org/linux/man-pages/man2/openat2.2.html), [renameat2](https://www.man7.org/linux/man-pages/man2/renameat2.2.html) |
| macOS | `openat` with `O_NOFOLLOW_ANY`, `renameatx_np` with `RENAME_EXCL` and `RENAME_NOFOLLOW_ANY` | [open](https://keith.github.io/xcode-man-pages/open.2.html), [rename](https://leancrew.com/all-this/man/man2/rename.html) |
| Windows | Open by parent handle with the option that opens a link itself, refuse it if it is one, then rename the open handle | [FILE_RENAME_INFO](https://learn.microsoft.com/en-us/windows/desktop/api/winbase/ns-winbase-file_rename_info) |

Phase 4 proved this on real systems (P4-01, P4-05).

- **A different file can be left in the staging folder.** If another program swaps a file during the move and takes its place again, the wrong file cannot go back. It stays whole, and the result names it and offers to put it back.
- **exFAT and FAT32 under macOS** have no move that is safe against overwriting. Such volumes are analyzed, not cleaned, in 1.0.

## After staging

| Method | What happens |
|---|---|
| Trash | The whole staging folder goes to the Trash as one item |
| Permanent, SAFE class only | Files in the staging folder are deleted one by one through its handle |

**If the Trash refuses the bundle**, for example because it is too large, every file is put back. The app then explains the choices: fewer files, or permanent deletion for SAFE items. It never deletes as a fallback (SAF-08).

| System | Trash call | New place is known from |
|---|---|---|
| Windows | [`ITransferSource::RecycleItem`](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itransfersource-recycleitem) | The returned item. The usual `IFileOperation` is never used: it deleted files for good in the Phase 4 tests |
| macOS | [`trashItem(at:resultingItemURL:)`](https://developer.apple.com/tutorials/data/documentation/foundation/filemanager/trashitem(at:resultingitemurl:).md) | The returned address |
| Linux | [Trash specification 1.0](https://specifications.freedesktop.org/trash/1.0) | PhClean writes the entry itself |

## Quarantine

The staging folder is also the quarantine. Files stay there only if the Trash is not available on that volume **and** the user agrees. The app shows how much space the quarantine uses and never empties it by itself. It is meant as an exception.

## Journal and recovery

The full list of planned items is saved before the first file moves. Results are saved in batches, at least every second. **Before each batch is saved, the changed folders are written to disk**, so the journal never knows more than the disk. New places come before old ones, so a file may be in two places after a power cut, but never in none. A saved plan survives a crash or power failure because the database [syncs each commit](https://www2.sqlite.org/wal.html) in the chosen mode.

At start, PhClean looks for an unfinished run and checks each item on disk. The number of the device is not compared, because it can change at a restart. File number, size and time decide. On FAT32 and exFAT only name, size and time do, because the file number changes with a move.

| Found | Meaning | Action |
|---|---|---|
| At its original place | Never moved | Mark "not cleaned" |
| In the staging folder | Moved, not finished | Ask: put back (recommended) or finish |
| In the Trash | Finished | Mark "cleaned" |
| Nowhere, method was permanent | Deleted | Mark "cleaned" |
| Nowhere, method was Trash | Unknown | Mark "unknown", tell the user |
| Under both names, the same file | The power went in the middle of a move | Keep the old name, remove the other, mark "not cleaned" |
| A different file in the staging folder | Swapped or changed by another program | Keep it under a name that starts with "Kept", tell the user |

No cleaning can start until this is resolved.

## Put back

- The original folder is opened with the same link checks.
- An existing file is never overwritten. The user can choose another folder.
- Missing folders are created again only inside a folder that still exists and passes the policy.
- When the Trash was emptied, History says that putting back is no longer possible.

## Trash manager

| | Windows | macOS | Linux |
|---|---|---|---|
| Size and count | Yes | If access allows | Yes |
| List | Yes | If access allows | Yes |
| Put back items from other apps | Yes | No, opens Finder | Yes |
| Delete chosen items, empty | Yes, with system dialog | If access allows, otherwise opens Finder | Yes, with system dialog |

## Space

The preview says "up to". The result shows three numbers: size of cleaned files, measured change in free space, and space that returns when the Trash is emptied. If the measured change is smaller, the app names the likely reasons: Trash, shared copies, snapshots or other programs writing at the same time.
