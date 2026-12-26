# Performance

**Safety comes before speed.** A faster method that skips a check is not used.

## Targets

These are proposals from the [requirements](REQUIREMENTS.md#non-functional-requirements). Phase 4 measured them with a test program, Phase 5 with the engine.

| ID | Target |
|---|---|
| NFR-01 | Metadata of 1 million files on a local SSD in under 60 seconds |
| NFR-02 | Under 500 MB of memory while analyzing 1 million files |
| NFR-03 | Answer to input within 100 ms during a scan. Cancel within 1 second |
| NFR-04 | Memory for hashing does not grow with file size |

## Measured so far

One early test in Phase 0, in a Linux virtual machine with 4 cores and a 2.1 GHz server processor:

| Test | Result |
|---|---|
| SHA-256, one thread | 1.2 to 1.4 GiB per second |
| BLAKE3, one thread | 4.6 to 5.0 GiB per second |
| BLAKE3, four cores | 9.8 to 11.5 GiB per second |
| Metadata of 500,000 empty files, cache cleared | 1.9 seconds |
| The same, second time | 0.9 seconds |

**These numbers say nothing about PhClean, Windows, macOS, hard disks or real folders.** They only show that hashing is not the bottleneck.

Phase 4 scanned 1 million made-up files with a test program, on virtual computers ([details](project/test-reports/2026-12-25-proof-of-concept.md#p4-07)):

| System | First scan or empty cache | Highest memory |
|---|---|---|
| Ubuntu | 6 to 11 seconds | 84 MB |
| macOS 26 | 21 to 44 seconds | 154 MB |
| Windows, first two scans | **5 to 84 seconds** | 150 MB |

Phase 5 measured the engine in the same way ([details](project/test-reports/2026-12-25-engine.md#speed)):

| System | First scan | Empty cache | Warm cache | Highest memory |
|---|---|---|---|---|
| Ubuntu 24.04 | 2 to 7 s | 3 to 17 s | 0.7 to 1.7 s | 154 MB |
| macOS 26 | 35 and 39 s | 21 to 35 s | 18 to 27 s | 159 MB |
| Windows Server 2025, local SSD | 3 and 4 s | 11 to 15 s | 1.6 to 2.5 s | 195 MB |
| Windows 11 on ARM, local SSD | 6 and 12 s | 17 to 28 s | 3.3 to 5.1 s | 184 MB |

Memory, canceling and hashing meet their targets everywhere. NFR-01, the time, is met on local SSDs. On a network disk that was still busy with writing, single scans on Windows took up to 110 seconds. Users with a slow or busy disk can therefore wait longer, and the screen has to show progress. Hard disks still need a real computer.

Phase 8 measured the window itself while it scans the whole drive of the computer ([details](project/test-reports/2026-12-26-full-test.md#speed-of-the-window)). 99 of 100 pictures followed each other within 21 ms, and within 53 ms on a slow Mac with an Intel processor. A scan stopped within 0.6 seconds. NFR-03 is met.

## How speed is measured

| Set of made-up files | Shape |
|---|---|
| Many small | 1 million files of 0 to 16 KB in 100,000 folders |
| Deep | Folders nested 200 deep |
| Wide | 200,000 files in one folder |
| Large | 200 files of 1 to 10 GB, partly sparse |
| Duplicates | 50,000 files, a third of them copies, many with the same size |

Each measurement runs several times with an empty and with a warm cache. The report gives the middle value and the range, together with system, disk, filesystem, and whether a virus scanner was active. Results from virtual machines are marked.

Measured are time, highest memory, time to cancel, and the longest delay of the interface.

## Rules during development

- Every change to the engine is measured. The numbers are compared with the last ones before a release. A loss of more than 20 percent opens an issue.
- Hard disks and USB drives get at most two readers.
- Files are opened only if their size matches another file. Cloud-only files are never opened.
