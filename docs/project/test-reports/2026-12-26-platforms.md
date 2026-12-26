# Platform test report, Phase 7

**Date:** 2026-12-26 · **Phase:** 7 · Only throwaway computers of GitHub were cleaned. All data in the apps was made by the test.

## Questions

1. Does PhClean clean the caches of real apps, and does the app lose nothing?
2. Can every cleaning be put back from the real Recycle Bin or Trash?
3. Do the packages install, start and go away again?

## How

| Test | Steps |
|---|---|
| [Browsers](../../../tools/test/real-apps.py) | Start the browser and open a page that stores a login, a draft, a database entry and 12 pictures. Open it again: the pictures must come from the cache. Clean. **Compare every other file of the browser, byte for byte.** Put back and compare again. Clean again, and for safe rules a third time with "Delete permanently". After each cleaning the login, draft and entry must still be there, and the cache must fill again |
| Tools for developers | Use the tool, clean, compare, use it again |
| VS Code | Change a setting, clean caches and logs, start again, look for the setting |
| Packages: [Linux and macOS](../../../tools/test/install.sh), [Windows](../../../tools/test/install-windows.ps1) | Install the full version, start it, wait until its engine works, close it, remove it, look for what is left |

The full version of PhClean did the cleaning, with the commands that the window uses. Only the answer to the dialog of the system came from the test. On Windows, all of this ran as a [new user without administrator rights](../../../tools/test/as-person.ps1).

## Real apps

All passed ([run of commit 50d702c](https://github.com/jahidmunshi99/PhClean/actions/runs/51918355909)). The numbers are what one cleaning took away. No other file of any app changed.

| App | Windows Server 2025 | Windows 11 ARM | macOS 15 | macOS 26 | Ubuntu 24.04 | Ubuntu 26.04 |
|---|---|---|---|---|---|---|
| Chrome | 28 files, 11.0 MB | 28 files, 10.0 MB | 21 files, 4.6 MB | 21 files, 4.6 MB | 21 files, 5.0 MB | 21 files, 5.0 MB |
| Edge | 29 files, 10.7 MB | 29 files, 10.7 MB | 22 files, 5.3 MB | 22 files, 5.3 MB | 22 files, 5.3 MB | 22 files, 5.3 MB |
| Firefox | 22 files, 42.2 MB | 213 files, 48.3 MB | 22 files, 41.4 MB | 22 files, 41.4 MB | 21 files, 27.1 MB | 21 files, 27.0 MB |
| Firefox from Snap | Does not exist there | Does not exist there | Does not exist there | Does not exist there | 68 files, 57.3 MB | 71 files, 57.3 MB |
| Chrome from Flatpak | Does not exist there | Does not exist there | Does not exist there | Does not exist there | 21 files, 9.6 MB | 21 files, 9.6 MB |
| Firefox from Flatpak | Does not exist there | Does not exist there | Does not exist there | Does not exist there | 39 files, 32.7 MB | 38 files, 32.8 MB |
| Safari | Does not exist there | Does not exist there | 41 files, 5.3 MB | 42 files, 5.4 MB | Does not exist there | Does not exist there |
| npm | 12 files, 7.2 MB | 12 files, 7.2 MB | 12 files, 7.2 MB | 12 files, 7.2 MB | 12 files, 7.2 MB | 12 files, 7.2 MB |
| pip | 30 files, 1.1 MB | 30 files, 1.1 MB | 36 files, 3.3 MB | 36 files, 3.3 MB | 30 files, 1.2 MB | 30 files, 1.2 MB |
| Cargo | 1 files, 0.0 MB | 1 files, 0.0 MB | 53 files, 8.6 MB | 53 files, 8.6 MB | 50 files, 10.5 MB | 50 files, 10.5 MB |
| Gradle | 6 files, 0.4 MB | 6 files, 0.4 MB | 6 files, 0.4 MB | 6 files, 0.4 MB | 6 files, 0.4 MB | 6 files, 0.4 MB |
| VS Code, caches and logs | 62 files, 17.3 MB | 56 files, 17.2 MB | 57 files, 17.0 MB | 58 files, 17.2 MB | 60 files, 17.3 MB | 60 files, 17.3 MB |
| Temporary files | Passed | Passed | Passed | Passed | Passed | Passed |

Rules that passed on a system are SAFE there. Rules for developer tools, logs and temporary files stay "Check first", as designed.

## Packages

All passed ([run of commit fb6ab56](https://github.com/jahidmunshi99/PhClean/actions/runs/51921415241)).

| Package | Tested on | Result | Left behind |
|---|---|---|---|
| Windows installer, x64 | Windows Server 2025 | Installed, started, removed | Notes, folder of the web view |
| Windows installer, ARM | Windows 11 ARM | Installed, started, removed | Notes, folder of the web view |
| DMG, universal | macOS 26, Apple chip | Installed, started, removed | Notes, two folders of the web view |
| DMG, Intel | macOS 15, Intel | Installed, started, removed | Notes, two folders of the web view |
| DEB and AppImage | Ubuntu 24.04 | Installed, started, removed | Notes, folder of the web view |
| RPM, look version | Container with Fedora 45 | Installed, started, removed | Folder of the web view |

The tests of the engine also passed in the Fedora container. No package is signed.

Removing a package leaves two folders on purpose or by the system: the notes with history and settings, and a folder of the web view. [Installation](../../INSTALLATION.md#uninstall) names both.

## Found and fixed

- **On Windows, PhClean cleaned nothing when a program was installed for one user only.** Windows names the folder of such programs like a part of the system. It lies inside the home folder, so the policy trusted no home folder and refused everything. That is the case on most real computers. No test with made-up files could show it.
- PhClean's own notes were in the folder into which its Windows installer puts the program (SF-08).
- Firefox from Snap or Flatpak could not be cleaned, because all data of such apps is protected. [Decision 0015](../../decisions/0015-details-from-the-platforms.md) proposes a narrow exception.
- Ending the elevated rights with `runas /trustlevel` is not enough for a test on Windows. PhClean still saw an administrator, and only looked. That was correct.
- The first version of the test closed browsers too hard, and they lost their own cookies before any cleaning. The test now closes them as a person does.

## Not run

| What | Why | Until then |
|---|---|---|
| macOS 27.3 and its access rules | GitHub has no such computer | Limits are described, not tested |
| Thumbnails of Windows and Linux, crash reports with real apps | The automatic computers make none | These rules stay "Check first" |
| Real graphics cards on Linux | None there | Risk R-13 stays open |
| Hard disks, USB drives, OneDrive, iCloud, Dropbox | Need real computers | Tested with made-up volumes and attributes only |
| Windows 10, Windows 11 on x64, Fedora on a real computer | No such computer there. Windows Server 2025 and Windows 11 on ARM took their place, and a container for Fedora | Listed as such in [Compatibility](../../CROSS_PLATFORM_COMPATIBILITY.md) |
| Screen readers, large text, high contrast | Need a person | Risk R-28 stays open |
| The window with real files | The window was tested with made-up files, and the full version was only started | The [look version](../../phase-7/LOOK_VERSION.md) is for people |
