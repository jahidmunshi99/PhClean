# Testing strategy

**Status:** all automatic levels run: Unit, Integration and Speed since Phase 5, Interface and Whole app since Phase 6, Real apps and Packages since Phase 7, the full Security level since Phase 8. The level By hand is open.

**The most important test question is not "does it clean?" but "can it ever remove the wrong file?"**

## Tests never touch real files

| Safeguard | How |
|---|---|
| Marked area | Every test creates its own temporary folder with a marker file |
| Test mode | In test builds the removal code refuses every path outside a marked folder. A test proves that it refuses |
| Made-up files | A builder creates all files from a fixed seed. No real folder is ever copied |
| Own Trash | Tests with the real system Trash run only on throwaway automatic runners or test computers, never by default on a developer's computer |
| Attack tests | Run in a throwaway virtual machine |

A test that breaks one of these rules is treated as a safety bug.

## Levels

| Level | Tools | Covers | When |
|---|---|---|---|
| Unit | Rust tests, `proptest` | Path checks, protected places, classes, hashing, sizes, rules, error codes | Every change |
| Integration | Rust tests with real files | Scan, duplicates, caches, staging, put back, journal, reports | Every change, three systems |
| Security | [Random commands](../app/service/tests/attack.rs), a [second reading of the policy](../crates/safety/tests/model.rs), [`cargo-fuzz`](../fuzz), `cargo-mutants`, watching the network on [Linux, macOS](../tools/test/network.sh) and [Windows](../tools/test/network-windows.ps1) | See below | One minute each on every change, 25 minutes each and `cargo-mutants` every week |
| Interface | Vitest, Playwright, axe-core | All screens and states, keyboard, both themes, 800 by 560 | Every change from Phase 6 |
| Whole app | Own program inside the real window, with axe-core | Main tasks from scan to put back, each page | Every change from Phase 6, seven computers |
| Real apps | [Own program](../tools/test/real-apps.py) with real browsers and tools | Use the app, clean, compare every other file, put back, clean again, use it again | Every change to engine or rules from Phase 7, six computers, thrown away afterwards |
| Packages | [Linux and macOS](../tools/test/install.sh), [Windows](../tools/test/install-windows.ps1) | Install, start, remove, look for leftovers | Every change to the app from Phase 7 |
| Speed | Own programs for the [engine](../crates/core/examples/speed.rs) and the [window](../app/src-tauri/examples/look.js) | [Targets](PERFORMANCE_BENCHMARKS.md) | Every change to the engine |
| By hand | Checklist | Real Windows 11, screen readers, drives removed, sleep, updates | Before a release |

## Safety cases that must always pass

| Group | Cases |
|---|---|
| Places | Every protected place on each system, in every spelling, through every tool |
| Links | Symbolic links, junctions, mount points, loops, link to parent, link to a system folder |
| Races | File, folder or parent swapped during a cleaning, 100,000 attempts |
| Names | `..`, empty, very long, broken Unicode, right-to-left marks, new lines, device names, dots and spaces at the end |
| Changes | Content, size, time or identity changed after the scan |
| Files | In use, locked, sparse, compressed, cloud-only, hard-linked |
| Duplicates | Last copy can never be removed. Files that differ in one byte are never duplicates |
| Stops | Process killed after every step. No file is lost and none is unaccounted for |
| Trash | Full, off, too small, missing. Never a permanent deletion instead |
| Rights | Started as administrator: cleaning is off |
| Commands | Unknown, old, foreign and random IDs and values |

These tests are linked to the [requirements](project/TRACEABILITY.md). A safety test may be changed only together with the policy.

## Measuring the tests

- `phclean-safety`: every branch covered, and `cargo-mutants` finds no change that all tests overlook.
- `phclean-clean`: at least 90 percent of lines, every error path at least once.
- Other packages: no fixed number. A bug fix always adds a test.
- A test that sometimes fails is a bug. It is fixed or removed within a week and never just repeated.

## Bugs

1. Report in [GitHub Issues](https://github.com/jahidmunshi99/PhClean/issues), or privately for safety problems. Those found before the first release are in [BUGS.md](project/BUGS.md).
2. A test shows the bug.
3. The fix makes the test pass.
4. The issue links the test, the fix and the system where it was checked.

| Level | Meaning | Release |
|---|---|---|
| Critical | A wrong file can be lost | Blocked. All other work stops |
| High | Wrong numbers that lead to wrong decisions, cleaning not recoverable, crash during cleaning | Blocked |
| Medium | A feature does not work, with a way around it | Listed if not fixed |
| Low | Looks or wording | Listed if not fixed |

## Reports

Each phase from 4 on adds a [test report](project/test-reports/README.md) with system, version, commands, numbers and failures. **A test that was not run is written down as "not run".**
