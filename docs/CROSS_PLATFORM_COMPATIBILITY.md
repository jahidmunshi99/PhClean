# Compatibility

**Status:** tested on automatic computers, **not released yet, so no system is supported yet.** The full version cleaned the caches of real apps there, see the [Phase 7 test report](project/test-reports/2026-12-26-platforms.md). Real computers of people still have to follow.

## Systems

| System | Tier | Automatic tests | Hand tests | App tested |
|---|---|---|---|---|
| Windows 11 x64 | Full | On Windows Server, which is close but not equal | Needed | No |
| macOS 15 or later, Apple silicon | Full | Yes | Needed | No |
| Ubuntu 24.04 and 26.04 | Full | Yes | Needed | No |
| Windows 10 22H2 | Second | No runner exists | Where available | No |
| macOS 15 or 26, Intel | Second | Yes, while GitHub offers it | Where available | No |
| Fedora, current | Second | In a container, engine only | Where available | No |
| Others, including Windows on ARM | Not promised | | | No |

**Full** means tests for each release. **Second** means tests where a computer is available, with known problems listed. Windows 10 lost normal support from Microsoft in October 2025. macOS 27 does not run on Intel Macs.

## Features in 1.0

| Feature | Windows | macOS | Linux |
|---|---|---|---|
| Sizes, map, large files, exact duplicates | Yes | Yes, for readable places | Yes |
| Temporary files, logs, crash reports, thumbnails | Yes | Yes. No thumbnail rule | Yes. Logs of named apps only, no crash reports |
| Browser and app caches | Yes | If access is given | Yes |
| Developer caches | Yes, off at first | Yes, off at first | Yes, off at first |
| Move to Trash and put back | Yes | Yes | Yes |
| List the Trash | Yes | Only with access | Yes |
| Put back what other apps trashed | Yes | No. Finder does it | Yes |
| Places that need an administrator | No | No | No |

## Filesystems and places

| Place | Analyze | Clean |
|---|---|---|
| NTFS, APFS, ext4, Btrfs, XFS | Engine tested | Engine tested |
| ReFS, HFS+ | Engine tested | Engine tested |
| exFAT, FAT32 on Windows and Linux | Engine tested | Engine tested on test volumes, not on USB drives. Hard links do not exist there |
| exFAT, FAT32 on macOS | Engine tested. macOS 15 may show fewer duplicates there | **Not in 1.0**: macOS offers no safe move there, so nothing could be put back safely |
| Network folders | Yes, slowly | **Never** |
| Read-only volumes | Yes | Never |
| Files that exist only in the cloud | Listed, never opened | Never |
| Folders inside containers or WSL | Shown as one file or as not visible | Never |

## Known differences that users notice

- **macOS 27.3 and later** gives access folder by folder. PhClean sees less there until folders are chosen.
- **Windows** counts 1 GB as 1,024 MB, macOS and Linux as 1,000 MB. PhClean follows the system, so its numbers match the file manager.
- **Linux without `openat2`** (kernel older than 5.6) can analyze but not clean.
- **Permanent deletion, snapshots and shared copies:** deleting a file can free less than its size, above all on APFS and Btrfs. PhClean shows the measured change.

Results are added here with a link to the [test report](project/test-reports/README.md) once they exist. Sources are in [PLATFORM_ADAPTERS.md](architecture/PLATFORM_ADAPTERS.md) and the [Phase 0 report](phase-0/PHASE_0_REPORT.md#f-cross-platform-feasibility).
