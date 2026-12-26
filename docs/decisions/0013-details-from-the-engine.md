# 0013: Details that the engine settled

**Status:** APPROVED by the owner on 2026-12-25

## Problem

While the engine was written and tested, some points of the approved design turned out to be open, or could not be built as written. None of them makes cleaning less careful.

## Decision

| # | Change | Why |
|---|---|---|
| 1 | **All 35 cleaning rules start in the group "Check first" (REVIEW).** The design planned SAFE for browser caches and thumbnails | The design also says that a rule becomes SAFE only after a test with the real app. Those tests need real computers. Until then, nothing can be deleted for good, only moved to the Trash |
| 2 | No rule for Linux crash reports in 1.0 | Ubuntu and Fedora keep them in folders that need administrator rights, which 1.0 never asks for (D-4) |
| 3 | Only one PhClean runs for each user. A second one says so and ends | Two programs could clean the same files at the same time |
| 4 | After a power cut, Btrfs can show one file under its old **and** its new name. Recovery keeps the user's name and removes the other one, but only when both certainly lead to the same file | Found by the power cut test |
| 5 | New folders and the new place of a file are written to disk **before** the old place | Same test. In the worst case a file is in two places, never in none |
| 6 | If a different file was swapped in and cannot go back, it gets a name that starts with "Kept" and stays in PhClean's own folder. The result names it, and History can put it back | It must not reach the Trash inside a bundle where nobody looks for it (R-30) |
| 7 | Five more error codes: `EXISTS`, `OTHER_VOLUME`, `NO_SAFE_MOVE`, `SWAPPED`, `SWAPPED_KEPT` | The interface can then say exactly what happened |
| 8 | The database also has a table for bundles, the size on disk of each item, and the state `unknown` for a file that recovery cannot find | Needed to put single files back out of a bundle |
| 9 | Rule files name their source, which file names they cover, and if they are on at first | Every rule can be checked by reading it |
| 10 | The packages are in `crates/platform`, `crates/safety`, `crates/core` and `crates/clean`, and the tools for tests in `crates/testkit`. Their names stay as planned | Shorter paths |

## Consequences

- Without SAFE rules, the app offers "Delete permanently" nowhere until a rule is proven with the real app. That happens in Phase 7.
- The approved documents contain these changes, marked with this record.
