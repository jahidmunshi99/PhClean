# PhClean Phase 1 report: architecture

**Status:** READY FOR REVIEW · **Date:** 2026-12-25

**The architecture is complete on paper and covers every requirement planned for 1.0.** Twelve assumptions about the operating systems remain. They are listed as checks for Phase 4, each with a fallback. Start reading with [ARCHITECTURE.md](../architecture/ARCHITECTURE.md).

## The five choices that matter most

| Choice | What it means for users |
|---|---|
| Only one package can remove files, and it needs an approval from the safety policy | A mistake elsewhere in the app cannot delete anything |
| Protected folders are recognized by their system identity, not by their name | Different spelling or shortcuts cannot get around the protection |
| Junk goes to the Trash as one folder per cleaning, after a check in a private folder | The Trash stays tidy, and a file cannot be swapped at the last moment |
| The full plan is saved before the first file moves | After a crash, PhClean knows what happened to each file |
| No administrator rights at all | The worst kind of mistake is not possible |

## What this costs

- A bundle in the Trash cannot be put back file by file with Windows or Finder. PhClean's History can do it.
- Personal caches in places without a rule are shown and not cleaned. The first version will find less than aggressive cleaners do.
- Windows system files, update leftovers and Linux package caches are not cleaned in 1.0.
- After a Mac update to 27.3 or later, new users must choose folders before PhClean can see many caches.

## Changes from the Phase 0 sketch

| Change | Reason |
|---|---|
| Moving and deleting left the platform package and is now only in the cleaning package | The read-only part is truly read-only |
| Staging folder before the Trash | Closes the gap that Phase 0 described as unavoidable, for bundles |
| Two Tauri plugins left out | They bring packages that are no longer maintained |

## Phase status report

| | |
|---|---|
| 1. Completed | Architecture, 9 detailed designs, 10 decision records, traceability for 75 requirements, tracker |
| 2. Remaining in Phase 1 | The owner's review |
| 3. Tested | The engine's dependencies resolve together. Their licenses and known weaknesses were checked. Diagrams and links in the documents were checked |
| 4. Failed | Nothing |
| 5. Fixed | Two unmaintained indirect dependencies avoided by leaving out plugins |
| 6. Risks that remain | 26 in the [register](../project/RISK_REGISTER.md), three of them new. The biggest open questions are P4-02, P4-04 and P4-08 |
| 7. Documents updated | Requirements, risk register, README, Phase 0 status |
| 8. Approval required | **Yes, to start Phase 2, the interface design** |
| 9. Recommended next step | Approve Phase 1. Phase 2 then designs all screens, still without app code |
