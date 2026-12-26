# Phase tracker

| Phase | Status | Evidence |
|---|---|---|
| 0 Research | APPROVED, 2026-12-25 | [Report](../phase-0/PHASE_0_REPORT.md) |
| 1 Architecture | APPROVED, 2026-12-25 | [Report](../phase-1/PHASE_1_REPORT.md) |
| 2 Interface design | APPROVED, 2026-12-25 | [Report](../phase-2/PHASE_2_REPORT.md) |
| Gate: architecture and design approved | APPROVED, 2026-12-25 | Both reports above |
| 3 Documents and repository | APPROVED, 2026-12-25 | [Report](../phase-3/PHASE_3_REPORT.md) |
| 4 Proof of concept | APPROVED, 2026-12-25 | [Report](../phase-4/PHASE_4_REPORT.md), [test results](test-reports/2026-12-25-proof-of-concept.md) |
| 5 Engine | APPROVED, 2026-12-25 | [Report](../phase-5/PHASE_5_REPORT.md), [test results](test-reports/2026-12-25-engine.md) |
| 6 Interface | APPROVED, 2026-12-26. The test with 3 to 5 people is still open | [Report](../phase-6/PHASE_6_REPORT.md), [test results](test-reports/2026-12-25-interface.md) |
| 7 Platforms | APPROVED, 2026-12-26 | [Report](../phase-7/PHASE_7_REPORT.md), [test results](test-reports/2026-12-26-platforms.md) |
| 8 Testing | APPROVED, 2026-12-26 | [Report](../phase-8/PHASE_8_REPORT.md), [test results](test-reports/2026-12-26-full-test.md) |
| 9 Packaging | READY FOR REVIEW | [Report](../phase-9/PHASE_9_REPORT.md) |
| 10 Audit and release | NOT STARTED | |

The [roadmap](../ROADMAP.md) says what each phase must deliver.

## Owner's decisions

| ID | Decision | Date |
|---|---|---|
| D-1 | Trash by default. Permanent deletion is offered for SAFE caches, never preselected | 2026-12-25 |
| D-2 | PhClean owns cleaning. PhUninstaller keeps only leftovers of apps it removes | 2026-12-25 |
| D-3 | Full support: Windows 11, macOS 15 or later on Apple silicon, Ubuntu 24.04 and 26.04. Second tier: Windows 10 22H2, Intel Mac, Fedora | 2026-12-25 |
| D-4 | Nothing in 1.0 needs administrator rights | 2026-12-25 |
| D-5 | Similar images and videos come after 1.0 | 2026-12-25 |
| D-6 | Tauri 2, Rust, React, TypeScript. Kept after Phase 4. Avalonia stays the fallback until the first screens ran on real Linux graphics cards | 2026-12-25 |
| D-7 | Duplicates and large files in personal folders: only files the user selects, only to the Trash | 2026-12-25 |
| D-8 | No paid signing now | 2026-12-25 |

## Outstanding

| Item | Needed by |
|---|---|
| The owner can test by hand on a Windows 11 computer and has a Mac (2026-12-25). Still open: the chip and macOS version of the Mac, and a computer with Linux. The [open tests](test-reports/2026-12-26-full-test.md#not-run) need them | Before 1.0 |
| Change PhUninstaller's Cleanup plan to match D-2. It is another repository, so it waits for the owner's word | Before 1.0 |
| 3 to 5 people try the main tasks with the [practice version](../phase-6/TRY_IT.md) | Before Phase 6 is COMPLETED |
| Screen readers: NVDA, VoiceOver and Orca. Needs a person | Before 1.0 |
| The owner looks at the own computers with the [look version](../phase-7/LOOK_VERSION.md) | Before 1.0 |
| Protect `main` on GitHub. Only the owner can switch it on | Phase 9 |
| Switch on private vulnerability reporting. Only the owner can | Phase 9 |
| Measure a scan on a real hard disk. A slow, busy network disk needed up to 110 seconds for 1 million files | Before 1.0 |
| Test the rule for thumbnails on Windows. It needs a person at the desktop | Before 1.0 |
| Decide how 1.0 is signed (D-8). Phase 9 prepares it without a paid signature | Before 1.0 |
