# PhClean Phase 2 report: interface design

**Status:** READY FOR REVIEW · **Date:** 2026-12-25

**All 26 screens are designed in light and dark, with their empty, loading and error states.** Start with the [clickable mockup](../design/mockup/phclean-mockup.html) (download and open in a browser), then read the [specification](../design/UI_UX_SPECIFICATION.md).

![Dashboard](../design/mockup/pictures/03-dashboard-light.webp)

## The choices that matter most

| Choice | What it means for users |
|---|---|
| The space ledger: the whole drive as one bar, with the found part enlarged below | People see how much they gain in relation to the drive, on every page |
| Only items that are safe to clean are ticked | Doubtful items need a decision, one by one |
| One preview, one confirmation, one result for all tools | People learn it once |
| No score and no alarm words | PhClean does not frighten people into cleaning |
| The result says "The space is not free yet" | Honest about the Recycle Bin |

## One change to the approved architecture

The treemap uses one neutral color plus marigold for areas that can be cleaned. The architecture said "colored by file category". The reason is in the [specification](../design/UI_UX_SPECIFICATION.md#changes-to-the-approved-architecture). Approving Phase 2 approves this change, unless you say otherwise. The architecture document is corrected after that.

## What was checked

| Check | Result |
|---|---|
| Automatic accessibility check (axe-core, WCAG 2.2 A and AA rules and best practice) on 29 pages in 4 states and 2 themes, 232 runs | 12 findings of one kind at first: table columns without a name. Fixed, then none |
| Contrast calculated for text and control colors | Text at least 5.8, control borders at least 3.4. Marigold against gray is only 1.7, so a gap separates them |
| Main task by keyboard only: setup, scan, tick, preview, cancel, confirm, result | Passed |
| Guards in the mockup: nothing selected, kept copy, focus inside the dialog, no dead links | Passed |
| Windows of 1200 by 800, 960 by 640 and 800 by 560 | No page is wider than its window. Clipped names in the map and a wrapped heading were fixed |
| Walk through seven main tasks | Changes are listed in the [specification](../design/UI_UX_SPECIFICATION.md#walk-through-the-main-tasks) |

**Not checked:** real users, NVDA, VoiceOver, Orca, high-contrast mode, 200 percent text size, and the look on real Windows and macOS. An automatic check finds only part of all accessibility problems. The rest needs the real app, in Phases 6 to 8.

## Phase status report

| | |
|---|---|
| 1. Completed | Specification, design system, interactions, 26 screens and 2 extra pages, component sheet, clickable mockup, 58 pictures |
| 2. Remaining in Phase 2 | The owner's review |
| 3. Tested | See above |
| 4. Failed | Table columns without names, clipped names in the map, a wrong promise on the recovery page |
| 5. Fixed | All of these. The recovery and progress pages now match the staging folder of the architecture |
| 6. Risks that remain | 28 in the [register](../project/RISK_REGISTER.md), two of them new: no user has tried the design (R-27), and the web view may read out custom parts badly (R-28) |
| 7. Documents updated | Requirements matrix, risk register, tracker, README, status of the Phase 1 documents |
| 8. Approval required | **Yes. This is the gate before any implementation: architecture and design together** |
| 9. Recommended next step | Approve Phase 2. Phase 3 then prepares the documents and the repository, still without app code |
