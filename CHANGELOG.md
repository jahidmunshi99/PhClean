# Changelog

All notable changes are listed here, newest first. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Releases use [Semantic Versioning](https://semver.org/).

## Unreleased

Nothing yet.

## [0.9.0] - 2026-12-31

**The first beta. PhClean can remove your real files, and people have not tested it on their own computers yet.** It passed all tests on automatic computers with Windows 11, macOS 15 to 27, Ubuntu and Fedora. Version 1.0 comes after the tests by people.

- **Keep a backup** of files that matter, and read the preview before you confirm.
- Stay with the Recycle Bin or Trash, which is chosen at first. History in PhClean can put these files back.
- **The files have no paid signature.** Windows and macOS warn at the first start, and Windows with Smart App Control on blocks PhClean. The [installation page](docs/INSTALLATION.md) says what to do, and how to check your download.
- Not tested yet: Windows 10, screen readers, Linux with a real graphics card, hard disks, USB drives, OneDrive and iCloud. All limits are in the list of [open points](docs/project/OUTSTANDING.md).

| Your computer | File |
|---|---|
| Windows 11 | `PhClean-Setup-Windows-x64.exe` |
| Windows 11 with an ARM chip, such as Snapdragon | `PhClean-Setup-Windows-ARM64.exe` |
| Windows without installing | `PhClean-Portable-Windows-x64.zip` or `PhClean-Portable-Windows-ARM64.zip` |
| Mac, Apple or Intel chip, macOS 15 or later | `PhClean-macOS.dmg` |
| Ubuntu 24.04 or 26.04 | `PhClean-Linux-amd64.deb` |
| Fedora | `PhClean-Linux-x86_64.rpm` |
| Linux without installing | `PhClean-Linux-x86_64.AppImage` |

Found a problem? [Open an issue](https://github.com/jahidmunshi99/PhClean/issues). If a file is in danger, [report it privately](https://github.com/jahidmunshi99/PhClean/security).

### Added

- Phase 10, the final audit: a limit for the depth of a deep scan, types of files to exclude, a deep scan remembers its places, and a technical log without names of files that can be shown, saved, deleted and switched off. See the [test report](docs/project/test-reports/2026-12-31-audit.md).
- Phase 9: packages for Windows x64 and ARM with a ZIP that needs no installation, one DMG for both kinds of Mac, AppImage, DEB and RPM. A button at GitHub builds a draft of a release with checksums, licenses and a proof of origin. Buttons open the pages of PhClean in the browser, and the app shows the licenses of others.
- Phase 8: full test. Attacks with random commands and files, a second reading of the safety policy, a watch over all connections, and the speed of the window while a whole drive is scanned. See the [test report](docs/project/test-reports/2026-12-26-full-test.md).
- Phase 7: PhClean works with real folders, the real Trash and real apps. A [look version](docs/phase-7/LOOK_VERSION.md) shows real files and cannot change them. Caches of browsers and VS Code are safe to clean where the test with the real app passed, and only these can be deleted for good. Firefox from Snap and Flatpak, and Chrome from Flatpak, are supported. See the [test report](docs/project/test-reports/2026-12-26-platforms.md).
- Phase 6: the interface. All 26 screens in a real window on Windows, macOS and Linux, as a [practice version](docs/phase-6/TRY_IT.md) with made-up files, and the [test report](docs/project/test-reports/2026-12-25-interface.md).
- Phase 5: the engine. Safe file access, safety policy, scan, 35 cleaning rules, exact duplicates, storage analysis, cleaning, Trash, put back, history and recovery, with the [test report](docs/project/test-reports/2026-12-25-engine.md).
- Phase 4: test programs for safe moves, the Trash, speed, recovery and packages, an automatic check of licenses and known weaknesses, and the [test report](docs/project/test-reports/2026-12-25-proof-of-concept.md).
- Phase 3: license, policies, contribution guide, testing strategy, roadmap, build and release plan, registers, issue forms and an automatic check of the documents.
- Phase 2: design of all 26 screens in light and dark, design system, interaction rules, clickable mockup.
- Phase 1: architecture, safety policy version 1, ten decision records, traceability matrix.
- Phase 0: research, 75 requirements, risk register.

### Changed

- **Safety policy version 3**, approved with [decision 0017](docs/decisions/0017-details-from-the-audit.md): duplicates and large files cannot be selected in folders where apps keep their data, for example `AppData`, `~/Library` or a photo library.
- On Windows, a foreign file beside PhClean is never taken for a library or program of Windows. Fixed.
- Deleted history is overwritten, and older copies of it are removed. Fixed.
- The setting for caches of developer tools had no effect. Fixed.
- PhClean will not check for updates itself. It connects to nothing at all ([decision 0016](docs/decisions/0016-details-from-the-packages.md)).
- The library `field-offset` is updated from 0.3.7, which its makers withdrew, to 0.3.8. The only change in its code is a stricter type for memory safety. It is used on Linux only.
- A very full Trash could keep PhClean running after its window was closed. Fixed.
- Files that an earlier cleaning had set aside are never forgotten, also if the notes of PhClean were damaged. Fixed.
- Deleting a folder from the Trash with thousands of folders inside each other ended PhClean. Fixed: it stays, and the result says so.
- Pictures of more than 100 million points are not shown in the preview.
- On Windows, the web view may not look up any name or load updates of its own.
- **Safety policy version 2**, approved with [decision 0015](docs/decisions/0015-details-from-the-platforms.md): cache folders of Snap and Flatpak apps may be cleaned while the app is closed.
- **Caches that are safe to clean are now selected at first**, as the design says. Until now, no rule was proven.
- On Windows, PhClean cleaned nothing if programs were installed for one user only. Fixed.
- Three libraries and one test tool are left out, and open points of the design are settled in [decision 0014](docs/decisions/0014-details-from-the-interface.md).
- Details that the engine settled are in [decision 0013](docs/decisions/0013-details-from-the-engine.md). For example, every cleaning rule starts as "Check first".
- The storage map uses neutral colors and one color for areas that can be cleaned, instead of a color for each kind of file. Approved with Phase 2.
- Oxlint is proposed instead of ESLint, because ESLint's TypeScript support does not work with TypeScript 7. See [decision 0011](docs/decisions/0011-oxlint-instead-of-eslint.md).
