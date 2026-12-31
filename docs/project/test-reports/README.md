# Test reports

| Date | Phase | What | Result |
|---|---|---|---|
| 2026-12-25 | 0 | Speed of SHA-256 and BLAKE3, reading metadata of 500,000 empty files, Linux VM | [Numbers](../../PERFORMANCE_BENCHMARKS.md#measured-so-far) |
| 2026-12-25 | 2 | Mockup: accessibility, contrast, keyboard, window sizes | [Phase 2 report](../../phase-2/PHASE_2_REPORT.md#what-was-checked) |
| 2026-12-25 | 3 | Documents, planned libraries, licenses, known weaknesses | [Phase 3 report](../../phase-3/PHASE_3_REPORT.md#what-was-checked) |
| 2026-12-25 | 4 | Proof of concept: safe moves, Trash, recovery, speed, window, packages | [Report](2026-12-25-proof-of-concept.md) |
| 2026-12-25 | 5 | Engine: sudden ends, power cuts, swapped files, Trash, volumes, speed | [Report](2026-12-25-engine.md) |
| 2026-12-25 | 6 | Interface: all pages, keyboard, accessibility, real window on seven computers | [Report](2026-12-25-interface.md) |
| 2026-12-26 | 7 | Platforms: real browsers and tools, real Trash, installing and removing | [Report](2026-12-26-platforms.md) |
| 2026-12-26 | 8 | Full test: attacks, network, speed of the window, changed code, all systems again | [Report](2026-12-26-full-test.md) |
| 2026-12-31 | 10 | Audit: requirements and documents against the program, seven mistakes, all systems and packages again | [Report](2026-12-31-audit.md) |

The full version was tested only on throwaway computers.

## Form for a report

A file `YYYY-MM-DD-topic.md` with:

1. Question, and the requirement or check it belongs to (for example P4-02).
2. System, version, filesystem, computer. No user or computer name.
3. Commit and exact commands.
4. Result as numbers, with the raw output attached or quoted.
5. What failed, and what was not run.
6. What this means for the design.
