# Test report: proof of concept

**Phase 4, 2026-12-25.** Small test programs in [`poc/`](../../../poc/README.md) answered the [12 open questions](../../architecture/ARCHITECTURE.md#phase-4-checks) of the architecture. They used only made-up files in marked temporary folders. **They are not the app.** The engine must pass the same tests again in Phase 5.

## Answers

| Check | Question in short | Answer |
|---|---|---|
| [P4-01](#p4-01) | Do safe moves work and refuse links? | **Yes** on all planned filesystems. Not possible on exFAT under macOS |
| [P4-02](#p4-02) | Can the Recycle Bin delete something for good by surprise? | **Not with the planned call.** The usual Windows call does it. USB drives not tested |
| [P4-03](#p4-03) | Does the Mac Trash work as planned? | **Yes** on macOS 26. Limited access on 27.3 not tested |
| [P4-04](#p4-04) | What does macOS 27.3 show? | **Open.** Needs a real Mac |
| [P4-05](#p4-05) | Can a swapped link redirect a removal? | **No**, 0 wrong files in all attempts |
| [P4-06](#p4-06) | Can PhClean list the Trash and put items back? | **Yes** on all three systems, except exFAT under macOS |
| [P4-07](#p4-07) | Is a scan of 1 million files fast enough? | **Yes** on Linux and macOS. On Windows the first scan took 30 and 73 seconds, with a target of 60. Hard disk not tested |
| [P4-08](#p4-08) | Is the map with 2,000 areas smooth? | **Yes** without a graphics card. Real cards not tested |
| [P4-09](#p4-09) | Are cloud-only files recognized without a download? | **Yes** with a made-up cloud folder. Real services not tested |
| [P4-10](#p4-10) | Are browser caches and running browsers found? | **Yes** for Chrome, Edge and Firefox. Safari not tested |
| [P4-11](#p4-11) | Does recovery work after a sudden end? | **Yes, after two corrections** |
| [P4-12](#p4-12) | Do packages install and start? | @@P12@@ |

The roadmap lets Phase 4 end only if P4-02, P4-05 and P4-11 passed or their design was changed. **All three are met.** For P4-02, a USB drive is still missing.

## Computers

GitHub's throwaway computers: Ubuntu 24.04 and 26.04, Windows Server 2025, Windows 11 on ARM, macOS 15, 26 and 27.0.1 on Apple silicon, macOS 15 on Intel. Also a Fedora 45 container, and the Linux workspace for power cuts. All of them are virtual, so times are only a guide.

Program: commit `@@SHA@@`. Commands: [`poc/run`](../../../poc/README.md). Raw results: @@RAW@@.

## P4-01

**Moves by open folder.** Passed on NTFS, ReFS, FAT32 and exFAT (Windows), APFS and HFS+ (macOS), ext4, Btrfs, XFS, FAT32 and exFAT (Linux).

Each run tried odd names, a path of 1,600 characters, a changed file, a different file with the same name, size and time, links in the path, a taken target name, a mounted volume, and another volume. Nothing was overwritten and no link was followed.

Findings:

- **exFAT under macOS has no safe move.** The program refused and left the file alone. Proposal: analyze such drives, but do not clean them in 1.0.
- Under Windows, a file on FAT32 or exFAT gets a new number when it moves. Recovery compares name, size and time there.
- **Btrfs shows an old folder handle an empty list** for files that came later. The list is now read through a new handle.

## P4-02

**Recycle Bin**, Windows 11 and Windows Server 2025:

| Case | `RecycleItem` (planned) | `IFileOperation` (usual call) | Usual call with a check before each item |
|---|---|---|---|
| Normal file, folder with 2,000 files | In the bin | In the bin | In the bin |
| File larger than the bin | **Refused, stays in place** | Deleted for good | **Deleted for good** |
| Folder larger than the bin | Refused | Deleted for good | Refused |
| Bin switched off | Refused | Deleted for good | Refused |
| Network share | Refused | Deleted for good | Refused |

This confirms the planned call and rules out the usual one. A full bin could push out older items. That did not happen with two items of 30 MB in a bin of 50 MB.

## P4-03

**Mac Trash**, macOS 26, on the main disk and on APFS and exFAT volumes. Files and a bundle of 10,000 files arrived with the same identity, the bundle in 1 to 32 ms. A second file with the same name got a new name. A locked file was refused and stayed.

## P4-04

**Not run.** GitHub offers macOS 27.0.1, and the new access rules came with 27.3. No Mac cleaning rule should be called finished before this test.

## P4-05

**Swaps during a move.** Another program swapped a folder for a link, or a file for another file, as fast as it could.

| Filesystem | Attempts for each attack | Wrong files taken | Control: simple move by path |
|---|---|---|---|
| ext4 | 1,000,000 | **0** | 4 and 13 |
| Btrfs, XFS | 100,000 | **0** | 0 to 5 |
| APFS | 300,000 | **0** | 4 and 5 |
| NTFS | 100,000 | **0** | 0 |
| ReFS | 100,000 | **0** | 0 and 177 |

"Control" is a simple move by path, as many programs do it. It shows that the attack is real where it took wrong files.

In rare cases a different file was moved, recognized, and could not go back because its place was taken again. It stayed whole in the staging folder. The app must report this.

## P4-06

**List and put back.** Linux: all cases passed, together with GNOME's own tool. Windows: files and folders of 2,000 files were found with the right old place and put back, on NTFS and FAT32. macOS: PhClean's own items were put back from the main disk and an APFS volume. A taken place was never overwritten.

## P4-07

**Scan**, files of 0 to 16 KB, 200 levels deep at one place. Five runs each, middle value:

| Computer | First scan or empty cache | Files already in memory | Highest memory |
|---|---|---|---|
| Ubuntu 24.04 and 26.04, 1 million files | 6.5 and 7.2 s, slowest 10.0 s | 0.9 s | 84 MB |
| macOS 26, 1 million files, 3 processors | 20.5 s, slowest 24.7 s | 14.5 s | 154 MB |
| Windows Server 2025, 1 million files | **73 s, then 30 s** | 1.4 s | 150 MB |
| Windows 11 on ARM, 1 million files | 30 s, then 50 s | 2.6 s | 128 MB |

Windows has no command to empty its cache, so its first two scans stand for that case. They followed directly after the million files were written.

The targets are 60 seconds and 500 MB. Every file and byte was counted, and a scan stopped within 20 ms. **On one Windows computer the first scan missed the time target.** It must be measured again on a real Windows computer before the target is confirmed or changed.

## P4-08

**Map with 2,000 areas:**

@@WINDOW@@

On two Ubuntu computers without a desktop, the installed app needed 33 seconds from start to the end of the measurement, against 3 seconds in Fedora and 4 seconds in the workspace. Something in the system most likely did not answer. @@BUS@@ This is risk R-31.

## P4-09

**Cloud-only files.** Windows: a made-up cloud folder was entered, and its cloud-only file was recognized without a download. macOS: downloads can be switched off for the scan.

## P4-10

**Browsers**, real windows with new profiles. Chrome, Edge and Firefox were found running and closed, with the expected cache folders, on all three systems. On Linux, Firefox 147 and later use a new place (`~/.config/mozilla/firefox`), which the planned rule did not know.

## P4-11

**Sudden end.** The program was killed at each of 26 steps of a cleaning and up to 9 steps of the recovery: 218 kills on each system, and every file was whole and in one known place.

On Linux, the virtual disk also lost power at each of 26 steps on ext4, Btrfs and XFS. This found **two real mistakes in the design**, both corrected and tested again:

1. The journal could say "in the Trash" although the move had not reached the disk.
2. After a restart, recovery could refuse to put files back, because the number of the device had changed.

## P4-12

**Packages of a small test window:**

@@PACK@@

## Failed and fixed

| Problem | Treatment |
|---|---|
| Two mistakes in recovery (P4-11) | Design corrected, [decision 0012](../../decisions/0012-corrections-from-the-proof-of-concept.md) |
| Empty folder list on Btrfs (P4-01) | Design corrected |
| Early Windows results were wrong: paths with forward slashes made every call fail, which looked like a correct refusal | Test corrected, that answer now counts as a failure. All results here are from later runs |
| The first test of the page rules proved nothing, because the network blocked the request anyway | The browser's own report of the violation is checked |
| Browsers without a window used other folders | Tests use real windows |

## Not run

| Open test | Needs |
|---|---|
| macOS 27.3 with limited access (P4-03, P4-04), a real iCloud file, Safari | A Mac with macOS 27.3 |
| USB drive in the Recycle Bin, real OneDrive, power cut on Windows | A Windows 11 computer |
| Map on NVIDIA, AMD and Intel graphics, start time on a real desktop | A Linux desktop |
| Hard disk speed, real Dropbox | Any computer that has them |
| Windows 10 | A Windows 10 computer |

## What it means

- **Keep the architecture**, with the corrections in decision 0012.
- **Keep Tauri.** The window, the map and the packages work. The remaining doubt is Linux graphics cards, so Avalonia stays the fallback until the first real screens have run on them.
