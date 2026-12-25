# Security findings

Real findings in the design, tools or code. Possible dangers are in the [risk register](RISK_REGISTER.md). Problems found by others stay private until they are fixed.

| ID | Date | Finding | Level | State | Treatment |
|---|---|---|---|---|---|
| SF-01 | 2026-12-25 | Three unmaintained Rust packages come with two optional Tauri plugins | Low | Closed | Both plugins are left out. A new check found no entry in 433 packages |
| SF-02 | 2026-12-25 | The whole-app test tool WebdriverIO 10.2 brings packages with 25 known weaknesses, 18 rated high. They come from five packages (`css-what`, `domutils`, `glob`, `minimatch`, `parse5`), and most let bad input waste processor time or crash the tool | Low for users, because nothing of it is shipped | Open | Keep it in its own folder with its own lock file, run it only in tests without secrets, check again before Phase 6, replace it if nothing changed |
| SF-03 | 2026-12-25 | After a power cut on Btrfs, the planned journal could say that files are in the Trash although the move had not reached the disk | High, found before any app existed | Fixed in the test program | Folders are written to disk before the journal ([decision 0012](../decisions/0012-corrections-from-the-proof-of-concept.md)). The test runs at every step on ext4, Btrfs and XFS |
| SF-04 | 2026-12-25 | After a restart, recovery could refuse to put files back, because the number of the device had changed | High, found before any app existed | Fixed in the test program | Recovery no longer uses that number. The test gives the volume another number each time |
| SF-05 | 2026-12-25 | The usual Windows call for the Recycle Bin (`IFileOperation`) deletes a file that is larger than the bin for good, although Windows announced that it would recycle it | High for any program that uses it | Avoided | PhClean uses only `RecycleItem`, which refused in every test |
| SF-06 | 2026-12-25 | After a power cut on Btrfs, recovery could stop with an error, or leave one file under two names. No file was lost | Medium, found before any app existed | Fixed | New folders and new places reach the disk first. Recovery handles both cases. The [test](test-reports/2026-12-25-engine.md) runs for every change |
| SF-07 | 2026-12-25 | On Linux, a file that another program swapped in at the last moment could stay in the Trash folder without its note, where no Trash window shows it | Medium, found before any app existed | Fixed | It keeps its note, and the result names it |
