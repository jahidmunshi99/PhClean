# 0016: Details that the packages settled

**Status:** APPROVED with Phase 9, 2026-12-31

## Problem

The approved design has a check for updates: off at first, once a week after the user agrees. Phase 9 had to build it, and to decide what a release contains.

## Proposal: PhClean stays without any connection

| # | Change | Why |
|---|---|---|
| 1 | **No check for updates in 1.0.** The Privacy page has "Show new versions", and the About page has "New versions", "Source code" and "Report a problem". The browser of the user opens them | PhClean reads the names of all files. "It never connects" can be tested and is, for every change. "It connects only for this" needs trust, a library for encrypted connections, and care forever |
| 2 | The interface names one of three fixed pages. It cannot give an address | Even an interface that was taken over can send nothing out this way |

**The price:** nobody is told about a new version. If that turns out to be a problem, the check can come later as designed, off until the user agrees. It would need this record to be replaced.

## Proposal: what a release contains

| # | Decision | Why |
|---|---|---|
| 3 | Windows also gets packages for ARM | The tests run on such a computer for every change, so it costs nothing |
| 4 | One DMG for Apple and Intel chips | Nobody has to know their chip |
| 5 | The ZIP for Windows needs no installation, but keeps settings and history in the folder of the user | Beside the program, the list for putting files back would be lost with the folder |
| 6 | The DEB and RPM packages are called `ph-clean` in the system | The build tool makes this name out of "PhClean" and offers no other |
| 7 | The app holds the license texts of all libraries in it. The build stops if one is missing | The licenses ask for it |
| 8 | A tag builds everything and ends as a draft. Only the owner can publish it. Since 0.9.0, "Run workflow" on `main` starts it, and publishing creates the tag | [Build and release](../BUILD_AND_RELEASE.md#making-a-release) |

## Consequences

- PRIVACY.md and the security architecture say "no connection" instead of "one connection".
- The version is written in one place, `Cargo.toml`.
