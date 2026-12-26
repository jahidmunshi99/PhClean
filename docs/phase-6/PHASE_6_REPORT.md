# Phase 6 report: the interface

**Status:** APPROVED, 2026-12-26 · **Date:** 2026-12-25

PhClean has a window. All 26 screens of the approved design work with the engine from Phase 5, on Windows, macOS and Linux. This is a **practice version**: it makes its own files, never looks at yours, and removes its own when it closes.

![Three copies of a photo side by side, one marked to keep](pictures/compare.webp)

## Completed

| Part | What it does |
|---|---|
| [`app/service`](../../app/service) | 40 commands between interface and engine. None accepts a path |
| [`app/src-tauri`](../../app/src-tauri) | The window. It allows these commands and nothing else, and has no internet access |
| [`app/src`](../../app/src) | The interface: first start, Dashboard, scans, Clean up, Duplicates, Storage with map, Trash, History, Settings, recovery |
| [Try it](TRY_IT.md) | How to start the practice version, and seven tasks for people who see it for the first time |

## Tested

The [test report](../project/test-reports/2026-12-25-interface.md) has the details.

| Test | Result |
|---|---|
| Every page in light and dark, in a large and in the smallest window | No finding by the automatic accessibility check |
| The main way, from scan to confirmation, with the keyboard only | Passed |
| A test program walks through the real window | Passed on all seven computers: Windows (2), Ubuntu 24.04 and 26.04, macOS 15, 26 and 27 |
| Unknown commands and connections to the internet | Refused |

## Failed and fixed

- With a Trash that refuses files, the way out disappeared too early. Fixed.
- In three places the keyboard lost its position after a page changed. Fixed.
- One new command could make the engine wait for ever. Found by the first test, fixed.

## Remaining

- **3 to 5 people must try the main tasks.** This is a condition for leaving this phase, and only people can do it. The practice version and the tasks are ready. The Phase 5 report planned this test after the first three screens. All screens were built first, because they share their parts, so a finding may now change more than one page.
- The speed test on macOS 26 did not run before the approval, because GitHub had no free Mac. It passed on 2026-12-26, before pull request 3 was merged.
- Installing the packages on a clean system.
- Screen readers, large text and high contrast need a person. Planned for Phase 7.
- Left out for now: check for updates, logs, the license list inside the app, and "Delete permanently". [Decision 0014](../decisions/0014-details-from-the-interface.md#left-out-for-now) says when each one follows.

![The storage map](pictures/map.webp)

## Risks that remain

- **People may misread "Check first" or the space bar** (R-27). The test with people answers this.
- **Linux graphics cards** (R-13). GitHub's computers have none.
- **Unsigned programs** frighten people (R-17). The testers will see the warnings of Windows and macOS.

## Documents updated

Test report, decision 0014, traceability, tracker, risks, security findings, stack, licenses, data model, testing strategy, repository guide, build guide, design system, README and changelog.

## Approval needed

1. **[Decision 0014](../decisions/0014-details-from-the-interface.md).** The most visible point: four planned tools are not used. The app needs three fewer libraries, and the test tool with known weaknesses is gone.
2. **Merging the pull request into `main`.**
3. **Starting Phase 7**, at once or after the test with 3 to 5 people.

## Recommended next step

**Try the practice version yourself on Windows 11, then let 2 to 4 other people do the seven tasks.** Phase 7, the platforms, can start at the same time: it works on the engine and on real apps, and it does not change the screens. What the people find is fixed first.
