# Platform adapters

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 1 · **Date:** 2026-12-25

> Corrected on 2026-12-25 after Phase 4, see [decision 0012](../decisions/0012-corrections-from-the-proof-of-concept.md).

Each system has one adapter behind the same interface. **An adapter reports what the system says and decides nothing.** Reading lives in `phclean-platform`. Moving and deleting live in `phclean-clean`.

## Interface

| Part | Provides | Package |
|---|---|---|
| `Volumes` | List, capacity, filesystem, type, disk speed class, read-only, network | platform |
| `FolderReader` | Open a child folder without links, list entries with metadata in one pass | platform |
| `FileReader` | Open a regular local file without links, read blocks | platform |
| `Identity` | Volume and file number, equal only for the same file | platform |
| `KnownFolders` | Personal, cache and temporary folders from the system | platform |
| `Processes` | Running programs, who uses a file | platform |
| `Access` | What is readable, and which settings page helps | platform |
| `Mover` | Move by handle inside one volume, never overwrite | clean |
| `TrashBin` | Recycle or fail, list, restore, delete | clean |
| `Remover` | Delete one item in the staging folder by handle | clean |

A missing ability is a normal answer (`Unsupported` with a reason), not an error. A memory-only adapter serves the tests and can simulate failures at every step.

## Windows

| Need | Call | Note |
|---|---|---|
| List folder | `GetFileInformationByHandleEx`, directory classes | Returns identity and attributes in one pass. FAT32 and exFAT need the older class |
| Open without links | `NtCreateFile` with a parent handle and `FILE_OPEN_REPARSE_POINT`, one level at a time | Opens a link itself, never its target. Its type is then checked and links are refused |
| Identity | [`FILE_ID_INFO`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info) | Volume number plus 128-bit file number |
| Link or not | [Reparse tag](https://learn.microsoft.com/en-gb/windows/win32/fileio/reparse-point-tags) | Links and mounts are never entered. Cloud tags are handled separately |
| Cloud-only | [`FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS`](https://learn.microsoft.com/en-us/windows-hardware/drivers/ifs/placeholders_guidance) | Never read such a file |
| Known folders | `SHGetKnownFolderPath` | Finds moved Documents and OneDrive |
| Who uses a file | [Restart Manager](https://learn.microsoft.com/windows/win32/api/restartmanager/nf-restartmanager-rmgetlist) | Only to name the program |
| Trash | `ITransferSource::RecycleItem` | P4-02 |

Paths longer than 260 characters are supported. Dates and sizes come from the folder listing, so files are not opened during a scan.

## macOS

| Need | Call | Note |
|---|---|---|
| List folder | `getattrlistbulk` | Many entries per call. Folders that may be passed but not listed are opened with `O_SEARCH` |
| Open without links | `openat` with `O_NOFOLLOW_ANY` | |
| Identity | Device and inode number | |
| Cloud-only | `SF_DATALESS`, and downloads switched off for scan threads | [Apple's technical note](https://developer.apple.com/documentation/technotes/tn3150-getting-ready-for-data-less-files.md) describes both |
| Known folders | `FileManager` | |
| Space | Volume values for available and "important" space | Purgeable space shown separately |
| Trash | `trashItem(at:resultingItemURL:)` | Apple advises to [try and handle failure](https://developer.apple.com/forums/thread/831369), not to predict |

**Access on macOS 27.3 and later.** The app starts with what it can see. For each area without access it explains the benefit and opens the right settings page. It tests access by reading a folder, because [no call reports it](https://developer.apple.com/forums/thread/841091). It never asks for full access as the first choice, and every tool works without it. **Phase 7:** a button in Settings opens the page Privacy & Security. PhClean cannot open one place directly, and only a real Mac with 27.3 can show if this is clear enough.

## Linux

| Need | Call | Note |
|---|---|---|
| List folder | `getdents64`, `statx` | Always through a newly opened handle. Btrfs shows an older handle only what was there when it was opened |
| Open without links | `openat2` | Kernel 5.6 or later. All supported distributions have it |
| Identity | Device and inode number, mount ID | Mount ID also finds bind mounts |
| Known folders | XDG variables and `user-dirs` | |
| Disk type | `/sys/block/*/queue/rotational` | |
| Who uses a file | `/proc/<pid>/fd` | Only the user's own programs |
| Trash | Own implementation of the specification | Checks for links and the sticky bit are mandatory |

If `openat2` is missing or blocked, scanning continues with safe step-by-step opening and cleaning is switched off.

## Support tiers

| Tier | Systems | Promise |
|---|---|---|
| Full | Windows 11 x64, macOS 15 or later on Apple silicon, Ubuntu 24.04 and 26.04 | Automatic tests and hand tests for each release |
| Second | Windows 10 22H2, Intel Mac with macOS 15 or 26, current Fedora | Hand tests where a computer is available. Known problems are listed |
| Not promised | Everything else | May work |

GitHub's x64 Windows runners use Windows Server, and its Windows 11 runners use ARM. **Windows 11 x64 therefore needs hand tests on a real computer or virtual machine.**
