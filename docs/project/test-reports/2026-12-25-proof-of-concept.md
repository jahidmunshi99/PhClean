# Test report: proof of concept

**Phase 4, 2026-12-25.** Small test programs in [`poc/`](../../../poc/README.md) answered the [12 open questions](../../architecture/ARCHITECTURE.md#phase-4-checks) of the architecture. They used only made-up files in marked temporary folders. **They are not the app.** The engine must pass the same tests again in Phase 5.

## Answers

| Check | Question in short | Answer |
|---|---|---|
| [P4-01](#p4-01) | Do safe moves work and refuse links? | **Yes** on all planned filesystems. Not possible on exFAT under macOS |
| [P4-02](#p4-02) | Can the Recycle Bin delete something for good by surprise? | **Not with the planned call.** The usual Windows call does it. USB drives not tested |
| [P4-03](#p4-03) | Does the Mac Trash work as planned? | **Yes** on macOS 15, 26 and 27.0.1. Limited access on 27.3 not tested |
| [P4-04](#p4-04) | What does macOS 27.3 show? | **Open.** Needs a real Mac |
| [P4-05](#p4-05) | Can a swapped link redirect a removal? | **No**, 0 wrong files in all attempts |
| [P4-06](#p4-06) | Can PhClean list the Trash and put items back? | **Yes** on all three systems, except exFAT under macOS |
| [P4-07](#p4-07) | Is a scan of 1 million files fast enough? | **Yes** on Linux and macOS. **On Windows the first scans took up to 84 seconds**, with a target of 60. Hard disk not tested |
| [P4-08](#p4-08) | Is the map with 2,000 areas smooth? | **Yes** without a graphics card. Real cards not tested |
| [P4-09](#p4-09) | Are cloud-only files recognized without a download? | **Yes** with a made-up cloud folder. Real services not tested |
| [P4-10](#p4-10) | Are browser caches and running browsers found? | **Yes** for Chrome, Edge and Firefox. Safari not tested |
| [P4-11](#p4-11) | Does recovery work after a sudden end? | **Yes, after two corrections** |
| [P4-12](#p4-12) | Do packages install and start? | **Yes** on all tested systems. All packages are unsigned |

The roadmap lets Phase 4 end only if P4-02, P4-05 and P4-11 passed or their design was changed. **All three are met.** For P4-02, a USB drive is still missing.

## Computers

GitHub's throwaway computers: Ubuntu 24.04 and 26.04, Windows Server 2025, Windows 11 on ARM, macOS 15, 26 and 27.0.1 on Apple silicon, macOS 15 on Intel. Also a Fedora 45 container, and the Linux workspace for power cuts. All of them are virtual, so times are only a guide.

Program: commit `db25872`. Commands: [`poc/run`](../../../poc/README.md). [Raw results](2026-12-25-proof). Speed was measured in several runs, also with slightly older versions, and the tables show the range of all of them.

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

**Mac Trash**, macOS 15, 26 and 27.0.1, on the main disk and on APFS and exFAT volumes. Files and a bundle of 10,000 files arrived with the same identity, the bundle in 1 to 32 ms. A second file with the same name got a new name. A locked file was refused and stayed.

## P4-04

**Not run.** GitHub offers macOS 27.0.1, and the new access rules came with 27.3. No Mac cleaning rule should be called finished before this test.

## P4-05

**Swaps during a move.** Another program swapped a folder for a link, or a file for another file, as fast as it could.

| Filesystem | Attempts for each attack | Wrong files taken | Control: simple move by path |
|---|---|---|---|
| ext4 | 1,000,000 | **0** | 9 and 18 |
| Btrfs, XFS | 100,000 | **0** | 0 to 12 |
| APFS | 300,000 | **0** | 1 and 4 |
| NTFS | 100,000 | **0** | 0 |
| ReFS | 100,000 | **0** | 0 and 4 |

"Control" is a simple move by path, as many programs do it. It shows that the attack is real where it took wrong files.

A different file was sometimes moved, recognized, and could not go back because its place was taken again. This happened up to 268 times in 300,000 attempts on APFS and up to 116 times in 1,000,000 on ext4. The file stayed whole in the staging folder. The app must report this.

## P4-06

**List and put back.** Linux: all cases passed, together with GNOME's own tool. Windows: files and folders of 2,000 files were found with the right old place and put back, on NTFS and FAT32. macOS: PhClean's own items were put back from the main disk and an APFS volume. A taken place was never overwritten.

## P4-07

**Scan**, files of 0 to 16 KB, 200 levels deep at one place. Five runs each, middle value:

| Computer | First scan or empty cache | Files already in memory | Highest memory |
|---|---|---|---|
| Ubuntu 24.04 and 26.04, 1 million files | 6 to 7 s, slowest 11.4 s | 0.8 to 1.1 s | 84 MB |
| macOS 26, 1 million files, 3 processors | 21 and 28 s, slowest 43.8 s | 15 and 26 s | 154 MB |
| Windows Server 2025, 1 million files, three runs | 30 to **73 s** | 1.4 to 2.7 s | 150 MB |
| Windows 11 on ARM, 1 million files, two runs | 5 to **84 s** | 2.6 and 4.5 s | 128 MB |

Windows has no command to empty its cache, so its first two scans stand for that case. They followed directly after the million files were written.

The targets are 60 seconds and 500 MB. Every file and byte was counted, and a scan stopped within 20 ms. **On Windows, one of the first two scans missed the time target in three of five runs.** It must be measured again on a real Windows computer before the target is confirmed or changed.

## P4-08

**Map with 2,000 areas:**

| System | Draw the map, middle value | Between two pictures | Slowest picture |
|---|---|---|---|
| Windows | 1 to 2 ms | 16 ms | 47 ms |
| Ubuntu and Fedora, without a graphics card | 5 to 8 ms | 17 ms | 654 ms |
| Mac with Apple silicon | 3 ms | 17 ms | 856 ms |
| Mac with Intel, virtual | 5 ms | **33 ms** | 172 ms |

The slowest picture is mostly the first one.

**On the virtual Mac with macOS 27 the map failed at first**: the system gave the page no graphics memory, and the page stopped with an error. The test page now notices this and draws without the graphics card, which was fast enough (3 ms). The app needs the same fallback, and the table beside the map must work without it.

On two Ubuntu computers without a desktop, the installed app needed 33 seconds from start to the end of the measurement, against 3 seconds in Fedora and 4 seconds in the workspace. Something in the system most likely did not answer. The cause is not known. This is risk R-31.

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

| System | Package | Size | Result |
|---|---|---|---|
| Windows 11 on ARM, Windows Server 2025 | Installer | 1.7 and 1.9 MB | Installs for one user without an administrator, starts, uninstalls |
| Ubuntu 24.04 and 26.04 | DEB | 2.6 MB | Installs, starts |
| Fedora 45, container | RPM | 2.6 MB | Installs, starts |
| Ubuntu and Fedora | AppImage | 81 to 86 MB | Starts |
| macOS 15, 26 and 27.0.1, Apple silicon | DMG | 2.3 MB | Starts after copying to the Applications folder |
| macOS 15, Intel | DMG | 2.5 MB | Starts |

**Nothing is signed by a known developer.** macOS says it would reject a downloaded copy, and Windows calls the installer "not signed". The Mac app needs at least an ad hoc signature for the whole app. Without it, the signature did not even fit the app. Windows 11 on normal PCs was not tested by itself, only Windows Server 2025 with the same processor type.

## Failed and fixed

| Problem | Treatment |
|---|---|
| Two mistakes in recovery (P4-11) | Design corrected, [decision 0012](../../decisions/0012-corrections-from-the-proof-of-concept.md) |
| Empty folder list on Btrfs (P4-01) | Design corrected |
| Early Windows results were wrong: paths with forward slashes made every call fail, which looked like a correct refusal | Test corrected, that answer now counts as a failure. All results here are from later runs |
| The first test of the page rules proved nothing, because the network blocked the request anyway | The browser's own report of the violation is checked |
| The page stopped on macOS 27 (P4-08) | The page now draws without the graphics card |
| The browser test on macOS 26 looked too early on a slow computer | It now waits until the browsers have a cache, and until they have closed |
| Browsers without a window used other folders | Tests use real windows |

## Weak spots of this evidence

On macOS 26, one browser test looked at Edge before it had a cache and at Chrome and Edge before they had closed, and failed. An earlier run passed. The corrected test has passed on macOS 15 and 27, but was still waiting for a free Mac with macOS 26 when this report was written. All other tests passed there.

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
