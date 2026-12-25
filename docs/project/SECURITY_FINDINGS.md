# Security findings

Real findings in the design, tools or code. Possible dangers are in the [risk register](RISK_REGISTER.md). Problems found by others stay private until they are fixed.

| ID | Date | Finding | Level | State | Treatment |
|---|---|---|---|---|---|
| SF-01 | 2026-12-25 | Three unmaintained Rust packages come with two optional Tauri plugins | Low | Closed | Both plugins are left out. A new check found no entry in 433 packages |
| SF-02 | 2026-12-25 | The whole-app test tool WebdriverIO 10.2 brings packages with 25 known weaknesses, 18 rated high. They come from five packages (`css-what`, `domutils`, `glob`, `minimatch`, `parse5`), and most let bad input waste processor time or crash the tool | Low for users, because nothing of it is shipped | Open | Keep it in its own folder with its own lock file, run it only in tests without secrets, check again before Phase 6, replace it if nothing changed |
