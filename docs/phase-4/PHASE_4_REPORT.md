# Phase 4 report: proof of concept

**Status:** APPROVED by the owner on 2026-12-25, with decision 0012 and with keeping Tauri

Small test programs confirmed the architecture: files can be moved, trashed and put back safely on all three systems, and no attack made them take a wrong file. They also found **mistakes in the written design**, which are corrected in a proposal for you. **There is still no app**, and no personal file was touched.

## Completed

- Test programs in [`poc/`](../../poc/README.md) for the [12 open questions](../architecture/ARCHITECTURE.md#phase-4-checks), run on GitHub's throwaway computers for Windows, macOS and Linux.
- A [test report](../project/test-reports/2026-12-25-proof-of-concept.md) with a written answer to each question.
- An automatic check of licenses and known weaknesses, after each change and every week.
- [Decision 0012](../decisions/0012-corrections-from-the-proof-of-concept.md) with the corrections to the design.

## The answers in short

| Topic | Result |
|---|---|
| Moving files safely (P4-01, P4-05) | Works. **No wrong file taken** in any attack |
| Trash and Recycle Bin (P4-02, P4-03, P4-06) | Works. The planned Windows call never deleted for good. The usual one did |
| Recovery after a sudden end (P4-11) | Works after two corrections |
| 1 million files (P4-07) | About 7 seconds on Linux and 21 to 28 on macOS. **On Windows up to 84 seconds**, more than the target of 60. Memory is far below its limit |
| Window, map and packages (P4-08, P4-12) | Works on Windows, Ubuntu, Fedora and macOS 15, 26 and 27. Real Linux graphics cards are untested |
| Cloud files and browsers (P4-09, P4-10) | Works with made-up cloud files, and with Chrome, Edge and Firefox |
| Limited access on macOS 27.3 (P4-04) | **Open.** Needs a real Mac |

## Remaining

Some tests need real computers: a Mac with macOS 27.3, a Windows 11 computer with a USB drive and OneDrive, and a Linux desktop with a real graphics card. The [full list](../project/test-reports/2026-12-25-proof-of-concept.md#not-run) is in the test report. Only the Mac test must come before the Mac cleaning rules in Phase 5. The others can wait for later phases.

## Failed and fixed

| Problem | Treatment |
|---|---|
| After a power cut, the journal could claim a move that had not reached the disk | The disk must finish first. Tested at every step |
| After a restart, recovery could refuse to put files back | It no longer depends on a number that changes |
| Btrfs could show a full folder as empty | The list is read through a new handle |
| macOS offers no safe move on exFAT drives | Proposal: analyze them, do not clean them in 1.0 |
| The map failed on a virtual Mac with macOS 27 | The page draws without the graphics card there |
| Early Windows results looked good for the wrong reason | Test corrected and repeated |

## Risks that remain

The [register](../project/RISK_REGISTER.md) is updated. The largest open ones:

- **macOS 27.3** may hide most cache folders from PhClean (R-11). Untested.
- **The first scan on Windows** can be too slow. It must be measured on a real computer in Phase 5.
- **Linux graphics cards** may show the map badly (R-13), and the test app started slowly on Ubuntu without a desktop (R-31, new).
- A file that was swapped during a cleaning can end in the staging folder. The app must report it (R-30, new).
- **Unsigned packages** frighten users or are blocked (R-17). Decision before Phase 9.

## Documents updated

Decisions, risk register, security findings, tracker, traceability, compatibility, performance, build and release, repository guide, README and changelog. The approved architecture documents only got a note that points to the proposal.

## Approval needed

1. **Phase 4 with [decision 0012](../decisions/0012-corrections-from-the-proof-of-concept.md)**, and merging its pull request into `main`.
2. **Keep Tauri**, with Avalonia as the fallback until the first real screens have run on real Linux graphics cards.

Two things only you can do:

- Tell which computers you can test on.
- Turn on private vulnerability reporting and the protection of `main` in the [repository settings](https://github.com/jahidmunshi99/PhClean/settings).

## Recommended next step

**Phase 5, the engine.** It starts with the safety package and its tests, then scanning, the Trash and recovery, then rules, duplicates and sizes. The Phase 4 tests move into the engine's own test suite. No screens are built before Phase 6.
