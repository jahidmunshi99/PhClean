# Phase 9 report: packages and the way to a release

**Status:** APPROVED by the owner on 2026-12-31 · **Date:** 2026-12-26

**PhClean can be installed, updated and removed on Windows, macOS and Linux.** Nothing is published, and there is no release. No package has a paid signature, and none is notarized by Apple.

## Completed

| System | Packages | Size |
|---|---|---|
| Windows 11, x64 and ARM | Installer, and a ZIP that needs no installation | x64 3.5 MB, ZIP 4.6 MB. ARM 3.0 MB, ZIP 4.3 MB |
| macOS 15 and newer | One DMG for Apple and Intel chips | 8.9 MB |
| Linux x64 | AppImage, DEB, RPM | AppImage 83 MB, DEB and RPM 5 MB each |

- A tag builds all packages, checks them, and ends as a draft of a release with checksums, licenses and notes. Only the owner can publish it. The steps are in [Build and release](../BUILD_AND_RELEASE.md#making-a-release).
- The app shows the license texts of all 331 libraries in it. The build stops if one is missing.
- Buttons open the pages of PhClean in the browser of the user. There are three fixed addresses.
- The [installation guide](../INSTALLATION.md) says what each system warns about, and how to remove everything.

## Tested

On GitHub's throwaway computers, with the full version. "Updated" means that a package with a higher number was put over the first one, and the history of the user stayed the same file.

| Computer | Installed and started | Updated | Removed |
|---|---|---|---|
| Windows Server 2025, x64 | Yes | Yes | Yes |
| Windows 11, ARM | Yes | Yes | Yes |
| macOS 26, Apple chip | Yes, in 1 second | Yes | Yes |
| macOS 15, Intel chip | Yes, in 1 second | Yes | Yes |
| Ubuntu 24.04, DEB | Yes, in 1 second | Yes | Yes |
| Fedora 45 in a container, RPM | Yes, in 3 seconds | Yes | Yes |
| Ubuntu 24.04, AppImage | Yes, in 1 second | See below | See below |

An AppImage and the ZIP are only files, so there is nothing to install or remove. For the AppImage, a newer file was started after the older one and kept the history. The ZIP was started once.

The way to a release was rehearsed with the look version: all eight packages were there, with the licenses and a checksum for each.

Removing PhClean leaves its history on purpose, because it holds the list for putting files back. The guide says how to remove it too.

## Failed and fixed

- Tools of the build system were collected together with the packages for Linux. Only packages of PhClean are taken now.
- Making the DMG failed once on the Intel Mac, because the system was still reading the disk image. Its search is now off on that computer.
- On Linux, the first start in the test took 28 seconds, and once more than the 30 that were allowed. The reason is not in PhClean: GTK waits 25 seconds for a service of the desktop, which had no screen on that computer. Shown by a test with a service that hangs: 25.3 seconds, and 0.8 without it. The test now has a whole desktop session and writes down the time. The [help page](../TROUBLESHOOTING.md) names the way out for users.
- The test of an update only saw that a program was running, because the history was already there from the first start. It now has to be open in the program itself.
- **PhClean could stay alive after its window was closed.** At the end it waited without a limit for everything that was running, also for reading the Trash. On Linux, with 400,000 files in the Trash, that took 3.9 seconds. Now it waits only for changes to files, and at most one second for reading: 1.1 seconds.
- **On Windows, the window twice did not close within 15 seconds.** This was another reason: on the very first start of a new user, Windows sets up its web view while the window is still empty, and a request to close waits for that. The window answered, did nothing else, and closed by itself afterwards. The test now waits for the page, as a person would, and writes down the time. What stays: who closes the empty window at the very first start may have to wait some seconds.
- **Tests blamed PhClean for what the systems do themselves.** A crash report on macOS was "not back": macOS writes it under a hidden name first and gives it its real name later, and the test looked for the hidden one. PhClean had put back every file. In the same way, VS Code and Safari still wrote for some seconds after they were closed. PhClean rightly left such fresh files alone. The tests now wait until nothing changes for ten seconds.
- A library for Linux (`field-offset`) was withdrawn by its makers. The new version was read and compared before it was taken: one type is stricter, for memory safety.
- The number of the version was written in three places. It is now in one, and the test for the attacks was adjusted to it.

## Remaining

**None of these was tested, and none is claimed to work:**

- **The last two steps of a release:** the proof of origin and the draft run only for a tag. No tag was made, because that is part of Phase 10.
- The warnings of Windows and macOS after a real download. The computers of GitHub do not show them.
- Windows 10, and the packages on a computer of a person. The [look version](../phase-7/LOOK_VERSION.md) is ready for your Windows 11 computer and your Mac.
- 3 to 5 people with the [practice version](../phase-6/TRY_IT.md).

GitHub had no free Mac for three tests of the last change: the engine on macOS 15 and on Xcode 27, and the real apps on macOS 15. All three passed at the end of Phase 8. They have to pass again before the merge.

**Added on 2026-12-31:** two of them passed on this code. The third, the engine on macOS 15, never got a Mac here and passed in Phase 10, on code that contains all of Phase 9.

## Signing: what is true today

| System | State | What the user sees |
|---|---|---|
| Windows | Not signed | SmartScreen warns, and the user can go on. **If Smart App Control is on, Windows 11 blocks PhClean**, and there is no exception for one program |
| macOS | Signed only for the computer itself ("ad hoc"), not notarized | macOS refuses the first start. The user allows it in System Settings, Privacy & Security, "Open Anyway" |
| Linux | Not signed | No warning. The checksums of the release show whether a file is complete |

- **Windows, free:** [SignPath Foundation](https://signpath.org/terms) signs open projects, but only after a first release. PhClean can ask after 1.0.
- **macOS, 99 USD a year:** an Apple developer account. Nothing was bought.

## Risks that remain

- **Unsigned programs** (R-17): some people will stop at the warning, and with Smart App Control they cannot start PhClean at all.
- **macOS 27.3** (R-11) and **graphics cards on Linux** (R-13) are still High in the [register](../project/RISK_REGISTER.md), because no real computer was tried. They cannot lose a file.

## Documents updated

Installation, build and release, privacy, security, security architecture, licenses of others, troubleshooting, requirements, risk register, tracker, look version, README and changelog.

## Approval needed

1. **Phase 9, and merging its pull request into `main`** when its checks have passed.
2. **[Decision 0016](../decisions/0016-details-from-the-packages.md):** PhClean 1.0 does not check for updates. It connects to nothing at all. The price: nobody is told about a new version.
3. **Starting Phase 10**, the final check. Publishing 1.0 needs your word again.

## Recommended next step

**Approve all three.** Before 1.0 is published, please try the look version on your Windows 11 computer and your Mac. It cannot change a file.
