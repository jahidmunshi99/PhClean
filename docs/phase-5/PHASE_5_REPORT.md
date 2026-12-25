# Phase 5 report: the engine

**Status:** APPROVED by the owner on 2026-12-25 · **Date:** 2026-12-25

The engine is written and works on Windows, macOS and Linux, tested only with made-up files. It scans, finds junk and exact duplicates, cleans through the Trash, puts files back, and recovers after a crash or a power cut. **In all tests, no file was lost and no wrong file was taken.** It has no window yet: that is Phase 6.

## Completed

| Package | What it does |
|---|---|
| [`crates/platform`](../../crates/platform) | Looks at files, folders, volumes and running programs. Changes nothing |
| [`crates/safety`](../../crates/safety) | Decides for each file if it may be removed. When in doubt: no |
| [`crates/core`](../../crates/core) | Scan, cleaning rules, exact duplicates, sizes, reports |
| [`crates/clean`](../../crates/clean) | **The only package that can move or remove files.** Also history, settings and recovery |
| [`rules/`](../../rules) | 35 cleaning rules: 12 for Windows, 12 for macOS, 11 for Linux |

## Tested

Seven computers at GitHub run all tests for every change. The [test report](../project/test-reports/2026-12-25-engine.md) has the details.

| Test | Result |
|---|---|
| Program killed at every step, about 890 times | Nothing lost |
| Power cut at every step on Linux, 144 times | Nothing lost |
| Another program swaps a file during its move, 100,000 times on each computer | No wrong file taken |
| Real Trash of each system, and ten kinds of volumes | Cleaned and put back, or left alone |
| 1 million files | 2 to 17 seconds on Linux, 21 to 39 on macOS, 3 to 28 on Windows, with a target of 60. **On a slow, busy disk Windows needed up to 110.** At most 195 MB of memory |

The condition for leaving this phase is met: **every safety requirement has a passing test on the three systems, and only one package can remove files.** The [matrix](../project/TRACEABILITY.md) links 49 requirements to their tests.

## Failed and fixed

- After a power cut on Btrfs, a common Linux disk format, recovery could stop or show one file under two names. Fixed, no file was lost.
- A file that another program swapped in could become invisible in the Linux Trash. Fixed.
- On Windows, a folder looked empty when it was read a second time. Fixed.
- Several first versions of the tests were wrong and were corrected.

## Remaining

- **Rules with real apps.** The files are made up, so nobody has seen yet if Chrome or npm really lose nothing. That needs real computers, in Phase 7. Until then every rule stays "Check first", and nothing can be deleted for good.
- **A Mac with macOS 27.3**, USB drives, hard disks, real cloud services and Safari are untested.
- **Slow disks.** Hard disks and network disks can take longer than the target of 60 seconds. Hard disks are measured in Phase 7.
- The tests of the safety package reach 91 percent of its lines. The goal, every branch, is not reached and moves to Phase 8.

## Risks that remain

- **macOS 27.3** may hide most cache folders (R-11). Untested.
- **Rules can become outdated** when apps move their folders (R-19). An unknown layout is skipped.
- **Linux graphics cards** and a slow start on some Linux computers (R-13, R-31) are checked with the first screens.
- **Unsigned packages** are blocked or frighten users (R-17). Decision before Phase 9.

## Documents updated

Test report, traceability, risks, security findings, tracker, data model, scanning and rules, cleaning and Trash, error handling, compatibility, performance, testing strategy, repository guide, licenses, README, changelog, and a new [decision 0013](../decisions/0013-details-from-the-engine.md).

## Approval needed

1. **Phase 5 with [decision 0013](../decisions/0013-details-from-the-engine.md)**, and merging its pull request into `main`. The most visible points: all rules start as "Check first", and there is no rule for Linux crash reports, because those need administrator rights.
2. **Starting Phase 6.**

Three things only you can do, none of them blocks Phase 6:

- You have a Windows 11 computer. Say if PhClean may be tested on it later, and if there is also a Mac or a Linux computer. A Mac with macOS 27.3 would help most.
- Turn on private vulnerability reporting and the protection of `main` in the [repository settings](https://github.com/jahidmunshi99/PhClean/settings).
- Say if PhUninstaller's cleanup plan should be changed to match decision D-2.

## Recommended next step

**Phase 6, the interface.** It starts with the window and three real screens, Dashboard, Clean up and the confirmation, on all three systems. 3 to 5 people should try them before the other screens are built. It still works only with made-up files.
