# Phase 7 report: the platforms

**Status:** APPROVED, 2026-12-26 · **Date:** 2026-12-26

PhClean now works with the real folders, the real Recycle Bin and Trash, and real apps. On GitHub's throwaway computers it cleaned Chrome, Edge, Firefox, Safari, VS Code and developer tools, and none of them lost anything but its cache.

## Completed

| Part | What it does |
|---|---|
| Three versions | **Practice** with made-up files, **look** with your real files but without any way to change them, **full** for the release. The full version is not offered for download |
| Real apps | A [test](../../tools/test/real-apps.py) uses each app, cleans, compares all other files byte for byte, puts back, cleans again and uses the app again |
| "Safe to clean" | Caches of browsers and VS Code earned it. They are selected at first, and only they can be deleted for good. That choice is never made for you, and the system asks once more |
| Snap and Flatpak | Firefox and Chrome from these stores can be cleaned |
| macOS | A button opens the page Privacy & Security. One DMG for Apple and Intel chips |
| Packages | Installed, started and removed on each system |

## What works where

"Tested" means on an automatic computer. **No row was tested on a person's own computer yet.**

| Feature | Windows | macOS | Linux |
|---|---|---|---|
| Browser caches: clean, put back, delete for good | Tested: Chrome, Edge, Firefox | Tested: Chrome, Edge, Firefox, Safari | Tested: Chrome, Edge, Firefox, also from Snap and Flatpak |
| VS Code: cache and logs | Tested | Tested | Tested |
| npm, pip, Cargo, Gradle | Tested | Tested | Tested |
| Temporary files | Tested | Tested | Tested |
| Thumbnails | Made-up files only, "Check first" | **Not supported** | Made-up files only, "Check first" |
| Crash reports | Made-up files only, "Check first" | Made-up files only, "Check first" | **Not supported**, needs an administrator |
| Trash: list, put back, delete | Tested | Tested for files that PhClean moved there. Listing the rest needs access. Putting back what other apps trashed: **not supported**, Finder does it | Tested |
| Duplicates, storage map, large files | Tested with made-up files | Tested with made-up files | Tested with made-up files |
| Limited access to folders | Not needed | macOS 27.3: **untested** | Not needed |
| Cleaning exFAT and FAT32 | Made-up volumes | **Not supported** | Made-up volumes |
| Network folders, places of the administrator | **Never cleaned** | **Never cleaned** | **Never cleaned** |

[Compatibility](../CROSS_PLATFORM_COMPATIBILITY.md) has the full list of systems and drives.

## Tested

The [test report](../project/test-reports/2026-12-26-platforms.md) has the numbers for each app and package.

## Failed and fixed

- **On Windows, PhClean cleaned nothing if a program was installed for one user only.** This is so on most real computers. Only the test with a normal user could show it.
- On Windows, PhClean's notes for putting files back lay in the folder of its own installer. They have their own folder now.
- Firefox from Snap and Flatpak was protected as a whole.

## Remaining

- **Your own computers.** Please start the [look version](LOOK_VERSION.md) on Windows 11 and on the Mac. It cannot change anything.
- macOS 27.3, screen readers, large text, a hard disk, a USB drive, OneDrive, iCloud, real graphics cards on Linux. All of them need a person or a real computer.
- 3 to 5 people with the practice version, from Phase 6.
- From decision 0014, waiting for what people say: a filter on the Trash page, copying the details on the About page.

## Risks that remain

- **An app changes where it keeps its data** (R-19). The test with real apps now runs for every change, so it is noticed.
- **macOS 27.3 may show PhClean very little** (R-11).
- **Unsigned programs** (R-17). Windows and macOS warn. Phase 9 decides.

## Documents updated

Test report, decision 0015, safety policy, rules, platform adapters, compatibility, installation, build guide, testing strategy, troubleshooting, tracker, risks, security findings, traceability, README and changelog.

## Approval needed

1. **[Decision 0015](../decisions/0015-details-from-the-platforms.md), with safety policy version 2.** The new exception lets PhClean clean named cache folders of closed Snap and Flatpak apps. Everything else of these apps stays protected.
2. **Merging pull request 4 into `main`.**
3. **Starting Phase 8**, testing: attacks, watching the network, speed, and all systems again.

## Recommended next step

**Approve, and start the look version on your Windows 11 computer.** Phase 8 can begin at the same time. If the look version shows anything under "Safe to clean" that you would miss, that is fixed first.
