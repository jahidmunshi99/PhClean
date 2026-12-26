# Phase 8 report: full test

**Status:** READY FOR REVIEW · **Date:** 2026-12-26

**No critical or high safety problem is known.** PhClean was attacked, watched and measured on Windows, macOS and Linux. The tests and a review of all code that removes files found six mistakes. All are fixed and tested again.

## Completed

| Asked for | Done |
|---|---|
| Automated and integration tests | All levels of the [strategy](../TESTING_STRATEGY.md) run on GitHub's computers with every change |
| Security tests | Random commands, files and a second reading of the policy. No protected file was touched, nothing was lost |
| Performance tests | The window stays quick while a whole drive is scanned, on all systems |
| Behavior on each system | The same tests on Windows Server 2025, Windows 11 ARM, macOS 15 and 26, Ubuntu 24.04 and 26.04, and a Fedora container |
| Bugs found, fixed, tested again | Six, each with a test that shows it |
| Review of everything that removes files | [Written down](../project/test-reports/2026-12-26-full-test.md#every-place-in-the-code-that-can-remove-something), operation by operation |
| Known weaknesses in libraries | None. Checked with every change and every week |

New since Phase 7: thumbnails of Linux and crash reports of Windows and macOS are now tested with real files of the system. The network is watched: PhClean and its web view called no other computer.

## Tested

The [test report](../project/test-reports/2026-12-26-full-test.md) has all numbers. The code was also broken on purpose in 1,255 places. The tests noticed 76 of 100. The others were read one by one, and new tests now cover the ones that matter.

## Failed and fixed

- **Files could be forgotten.** If PhClean's notes were damaged while files waited in its private folder, only the first start told the user. Now every start does (SF-11).
- **Deleting a very deep folder from the Trash ended PhClean** (SF-10). No other file was touched.
- A small file could hold a picture that needs gigabytes of memory in the preview (SF-12).
- An impossible date in a foreign Trash made a number overflow (SF-09).
- On a slow Mac, stopping a scan took 1.8 seconds once. It now ends at once. All stops since then took less than 0.7 seconds.
- Three signs that hide or turn text in a file name were not made visible.
- A web view on Windows is now told to look up no names at all and to load no updates of its own. It made no connection before either. This is a second lock.

## Remaining

These need a person or a real computer. **None of them was tested, and none is claimed to work:**

- The [look version](../phase-7/LOOK_VERSION.md) on your Windows 11 computer and your Mac.
- 3 to 5 people with the [practice version](../phase-6/TRY_IT.md).
- macOS 27.3 with its new access rules, screen readers, large text, a hard disk, a USB drive, OneDrive and iCloud, real graphics cards on Linux, Windows 10.

## Risks that remain

- **macOS 27.3 may show PhClean very little** (R-11), and **Linux graphics cards** may show a blank window (R-13). Both are High in the register, because they were never tried. They cannot lose a file.
- **Unsigned programs** (R-17). See the decision below.
- **An app changes where it keeps its data** (R-19). The test with real apps runs with every change to PhClean, so it is noticed at the next one.

## Documents updated

Test report, testing strategy, performance, security findings, risk register, traceability, tracker, data model, repository guide, licenses, README and changelog.

## Approval needed

1. **Phase 8, and merging its pull request into `main`.**
2. **Starting Phase 9**, the packages.
3. **How 1.0 is signed (D-8).** This had to be decided before Phase 9:

| Choice | Cost | What users see |
|---|---|---|
| **A. Unsigned, with checksums and GitHub's proof of origin** (recommended) | Free | Windows warns at the first start. On a Mac, the user has to allow PhClean in System Settings |
| B. Pay Apple for a developer account | 99 USD a year | No warning on the Mac. Windows still warns |

[SignPath Foundation](https://signpath.org/terms) signs Windows programs of open projects for free, but only projects that were already released. PhClean can ask there after 1.0. Its name is then shown as the publisher.

## Recommended next step

**Approve with choice A.** Phase 9 builds and tests the packages, and publishes nothing. Please try the look version meanwhile.
