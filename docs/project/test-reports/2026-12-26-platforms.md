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

@@APPS@@

Rules that passed on a system are SAFE there. Rules for developer tools, logs and temporary files stay "Check first", as designed.

## Packages

@@PACKAGES@@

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
