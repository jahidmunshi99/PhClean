# Bugs

Every mistake in the program that was found before the first release. Each was reproduced, fixed and tested again. Mistakes in test programs are in the phase reports. The [levels](../TESTING_STRATEGY.md#bugs) are explained in the testing strategy. After the release, new ones are in [GitHub Issues](https://github.com/jahidmunshi99/PhClean/issues).

**Open: none that is known.** Things that were never tested are in [OUTSTANDING.md](OUTSTANDING.md).

## Found in the audit, Phase 10

| ID | Mistake | Level | Fixed, and tested by |
|---|---|---|---|
| B-17 | Duplicates and large files could be selected in folders of apps: `AppData`, `~/Library`, `~/.config`, photo libraries. One copy always stayed, and all went to the Trash, but an app could have been broken until the files were put back ([SF-13](SECURITY_FINDINGS.md)) | High | [safety/policy](../../crates/safety/tests/policy.rs), [second reading](../../crates/safety/tests/model.rs) |
| B-18 | On Windows, a foreign file beside `phclean.exe` could have been taken for a library or program of Windows ([SF-15](SECURITY_FINDINGS.md)) | Medium | [install test](../../tools/test/install-windows.ps1) with twelve such files, [platform](../../crates/platform/src/windows_parts.rs) |
| B-19 | Deleted history could still be found in free parts of the database file and in older copies of it ([SF-14](SECURITY_FINDINGS.md)) | Medium | [clean/engine](../../crates/clean/tests/engine.rs) looks for the names in every file |
| B-20 | The setting "Developer tool caches" was saved but had no effect. They were found, never selected | Medium | [pages](../../app/e2e/pages.spec.ts) |
| B-21 | Scan depth, excluded types of files and remembered places were marked as done, but were missing | Medium | [core/scan](../../crates/core/tests/scan.rs), [commands](../../app/service/tests/commands.rs), [pages](../../app/e2e/pages.spec.ts) |
| B-22 | The documents promised a technical log. The program wrote none | Low | [commands](../../app/service/tests/commands.rs), [clean/engine](../../crates/clean/tests/engine.rs) |
| B-23 | Each cleaning saved the number 1 for the safety policy, although version 2 was in force | Low | [safety/policy](../../crates/safety/tests/policy.rs) compares it with the document |

## Found earlier

| ID | Phase | Mistake | Level | Evidence |
|---|---|---|---|---|
| B-01 | 5 | After a power cut on Btrfs, recovery could stop or show one file under two names | Medium | [SF-06](SECURITY_FINDINGS.md) |
| B-02 | 5 | A file that another program swapped in could become invisible in the Trash of Linux | Medium | [SF-07](SECURITY_FINDINGS.md) |
| B-03 | 5 | On Windows, a folder looked empty when it was read a second time | High | [Phase 5](../phase-5/PHASE_5_REPORT.md) |
| B-04 | 6 | With a Trash that refuses files, the way out disappeared too early | Medium | [Phase 6](../phase-6/PHASE_6_REPORT.md) |
| B-05 | 6 | In three places the keyboard lost its position after a page changed | Low | [Phase 6](../phase-6/PHASE_6_REPORT.md) |
| B-06 | 6 | One command could make the engine wait for ever | Medium | [Phase 6](../phase-6/PHASE_6_REPORT.md) |
| B-07 | 7 | On Windows, nothing could be cleaned if a program was installed for one user only | Medium | [Phase 7](../phase-7/PHASE_7_REPORT.md) |
| B-08 | 7 | The notes for putting files back lay in the folder of the installer | Medium | [SF-08](SECURITY_FINDINGS.md) |
| B-09 | 7 | Firefox from Snap and Flatpak could not be cleaned | Low | [Phase 7](../phase-7/PHASE_7_REPORT.md) |
| B-10 | 8 | Waiting files were mentioned only once if the notes were damaged | High | [SF-11](SECURITY_FINDINGS.md) |
| B-11 | 8 | Deleting a very deep folder from the Trash ended PhClean | Medium | [SF-10](SECURITY_FINDINGS.md) |
| B-12 | 8 | An impossible date in a foreign Trash made a number overflow | Low | [SF-09](SECURITY_FINDINGS.md) |
| B-13 | 8 | A small picture file could need gigabytes of memory in the preview | Low | [SF-12](SECURITY_FINDINGS.md) |
| B-14 | 8 | On a slow Mac, stopping a scan took up to 1.8 seconds | Low | [Phase 8](../phase-8/PHASE_8_REPORT.md) |
| B-15 | 8 | Three signs that hide or turn text in a file name were not made visible | Low | [Phase 8](../phase-8/PHASE_8_REPORT.md) |
| B-16 | 9 | With a very full Trash, PhClean stayed alive for seconds after its window was closed | Low | [Phase 9](../phase-9/PHASE_9_REPORT.md) |
