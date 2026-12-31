# Phase 10 report: final audit

**Status:** APPROVED by the owner on 2026-12-31. Publishing 1.0 is not part of it · **Date:** 2026-12-31

**The program is ready for a release. The release is not.** No critical or high safety problem is known, and every requirement for 1.0 is built and tested on automatic computers. But no person has used PhClean on a real computer yet. Nothing is published.

## Verdict for each area

| Area | Result | Evidence |
|---|---|---|
| Requirements | All for 1.0 are built. Five are planned for later | [Matrix](../project/TRACEABILITY.md) |
| Architecture | As approved. Two tests keep the limits between the packages | [packages](../../crates/clean/tests/packages.rs) |
| Screens and use | All 26 screens, light and dark, keyboard, automatic accessibility check. **Not tried by people or with screen readers** | [Interface](../../app/e2e/pages.spec.ts) |
| Security | Three findings in this phase, all fixed. None is open | [Findings](../project/SECURITY_FINDINGS.md) |
| Privacy | No connection at all. "Delete" now really deletes | [PRIVACY](../../PRIVACY.md) |
| Performance | All targets are met on SSDs. A real hard disk was never measured | [Numbers](../PERFORMANCE_BENCHMARKS.md) |
| Systems | Windows, macOS and Linux on automatic computers. **No computer of a person** | [Compatibility](../CROSS_PLATFORM_COMPATIBILITY.md) |
| Tests | All levels passed on all systems, except those that need a person | [Audit report](../project/test-reports/2026-12-31-audit.md) |
| Documents | 18 were out of date and are corrected | [List](../README.md) |
| Licenses | 333 works of others are inside, all texts are included, all may be used under MIT | [Licenses](../../THIRD_PARTY_LICENSES.md) |
| Packages and installing | Eight packages. Installed, updated and removed on each system. **Not signed, not notarized** | [Phase 9](../phase-9/PHASE_9_REPORT.md) |
| Upgrade and recovery | An update keeps history and settings, the database is copied before an upgrade. Killed at every step and after power cuts, no file was lost | [Engine](../project/test-reports/2026-12-25-engine.md) |

## Failed and fixed

Seven mistakes, all with a test. The [bug list](../project/BUGS.md) has the details.

- **High: Duplicates and Large files could reach into folders of apps**, such as `AppData`, `~/Library` or a photo library. One copy always stayed, and all went to the Trash, but an app could have stopped working until the files were put back. These places are closed now.
- On Windows, a foreign file in "Downloads" could have been taken for a part of Windows when PhClean ran from the ZIP.
- "Delete history" left names of files in free parts of the database.
- The setting for caches of developer tools had no effect.
- Depth of a scan, excluded types of files and remembered places were marked as done, but were missing. So was the technical log.
- Each cleaning saved a wrong number for the safety policy.

## Remaining before 1.0

All of these need you or another person. The full list is in [OUTSTANDING](../project/OUTSTANDING.md).

1. The [look version](../phase-7/LOOK_VERSION.md) on your Windows 11 computer and on your Mac. It cannot change a file.
2. 3 to 5 people with the [practice version](../phase-6/TRY_IT.md).
3. Two switches on GitHub: [private vulnerability reports](https://github.com/jahidmunshi99/PhClean/settings/security_analysis) and [protection of `main`](https://github.com/jahidmunshi99/PhClean/settings/branches).
4. Your word on the signature (D-8).

## Risks that remain

- **macOS 27.3** may show PhClean very little (R-11), and a **graphics card on Linux** may show a blank window (R-13). Both are High, because nobody tried. They cannot lose a file.
- **Without a signature** (R-17), Windows and macOS warn. Windows with Smart App Control on does not start PhClean at all.
- A program outside of the usual folders, for example a game in `D:\Games`, looks like any other folder (L-01).

## Documents updated

New: list of bugs, list of outstanding issues, decision 0017, audit report. Updated: safety policy, requirements, matrix, risk register, security findings, tracker, privacy, compatibility, architecture, data model, error handling, installation help, licenses, README and changelog.

## Approval needed

1. **Merging pull request 7 into `main`.** It contains all of Phase 9 too. Pull request 6 was approved, but one of its tests never got a Mac from GitHub, so it was not merged. The same test passed here.
2. **[Decision 0017](../decisions/0017-details-from-the-audit.md) with version 3 of the safety policy.** It is stricter only.

**Publishing 1.0 is not part of this.** It needs your word again, after the points above.

## Recommended next step

**Approve both, then start the look version on your Windows 11 computer.** If you find nothing wrong there and on the Mac, a first public test version, 0.9.0, is the careful way to 1.0.
