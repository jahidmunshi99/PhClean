# PhClean risk register

**Status:** IN PROGRESS, reviewed in the final audit, Phase 10 · **Date:** 2026-12-31

Likelihood and impact are judgements. Each risk is reviewed at the end of every phase. The evidence is in the [Phase 0 report](../phase-0/PHASE_0_REPORT.md).

**Critical** means a user can lose files or control of the computer. No Critical or High risk may be open and untreated in a release candidate.

## Safety and security

| ID | Risk | Likelihood | Impact | Rating | Planned treatment | Proven in |
|---|---|---|---|---|---|---|
| R-01 | A cleaning rule matches a file the user needs | Medium | Severe | Critical | Named rules only, central policy with default refuse, REVIEW class, Trash by default **Phase 5:** 35 rules, each with files that must match and must not. All are REVIEW until tested with the real apps **Phase 7:** 13 rules passed with the real apps and are SAFE. All other files of the apps were compared **Phase 10:** Duplicates and Large files are closed for folders of apps too | Proven in Phase 7, 8 and 10 |
| R-02 | A folder is replaced by a link between scan and removal | Low | Severe | Critical | Open folder handles, private staging folder, identity check after the move, no administrator rights. [Tested](test-reports/2026-12-25-proof-of-concept.md#p4-05) with millions of attempts: no wrong file was taken **Phase 5:** the [engine](test-reports/2026-12-25-engine.md) took no wrong file in 700,000 attempts **Phase 8:** [random attacks](test-reports/2026-12-26-full-test.md) found no way either | Proven in Phase 5 and 8 |
| R-03 | The system Trash cannot take an item and deletes it permanently instead | Medium | Severe | Critical | Use calls that only recycle. If refused, leave the item and report it. [Tested](test-reports/2026-12-25-proof-of-concept.md#p4-02) on Windows. USB drives are untested **Phase 7:** real apps were cleaned and put back from the real Recycle Bin | Proven in Phase 7, USB drives open |
| R-04 | All copies in a duplicate group are removed | Low | Severe | Critical | The engine keeps one verified copy and compares bytes before removal **Phase 5:** proven for the [engine](test-reports/2026-12-25-engine.md), also when the kept copy disappears during the job | Proven in Phase 5 |
| R-05 | Browser profile data is removed with the cache, because on Windows they share a folder | Medium | Severe | Critical | Exact folder names, skip running browsers, tests with a full synthetic profile. The folders of Chrome, Edge and Firefox are [confirmed](test-reports/2026-12-25-proof-of-concept.md#p4-10), Safari is not **Phase 5:** exact folders, closed browser and a full made-up profile are tested **Phase 7:** real Chrome, Edge, Firefox and Safari kept login, storage and all other files | Phase 7, with real browsers |
| R-06 | A test run removes real files | Low | Severe | Critical | Tests accept only a marked temporary root. Removal tests run in CI or virtual machines | Phase 3 |
| R-07 | A mounted drive or network share is cleaned by accident | Low | Severe | High | Stay on one volume. Network volumes are read-only for PhClean. Another volume and a mount point were refused in every [test](test-reports/2026-12-25-proof-of-concept.md#p4-01) **Phase 5:** network folders were refused | Proven in Phase 5 |
| R-08 | A release or a dependency is tampered with | Low | Severe | High | Pinned dependencies and CI actions, few packages, checksums, proof of origin, owner publishes, no automatic updates. **Phase 10:** no known weakness in 431 Rust packages and the packages of the interface. All actions are fixed to a commit, and only the job for a release may write. `main` is protected since 2026-12-31: only through a pull request with a passing check, no force push | Done, keep running |
| R-09 | A hostile file name runs code in the interface or a shell | Low | High | High | No shell. Names are shown as text. Strict content policy. **Phase 6:** in place, and signs that hide or turn text are made visible. **Phase 8:** random names and commands found nothing, three more hidden signs are shown | Proven in Phase 8 |
| R-10 | An administrator helper gives other programs a way to gain rights | Medium | Severe | High | No helper in 1.0 (decided, D-4). Cleaning is off when started as administrator | Closed for 1.0 |

## Platform

| ID | Risk | Likelihood | Impact | Rating | Planned treatment | Proven in |
|---|---|---|---|---|---|---|
| R-11 | macOS 27.3 access rules hide most of `~/Library` from PhClean | High | High | High | Work with folders the user chooses, show unknown areas, test early on 27.3. **Still untested: it needs a real Mac** **Phase 7:** a button opens the right settings page | Open: [O-02](OUTSTANDING.md) |
| R-12 | Windows and Linux file-in-use checks miss an open file | Medium | Medium | Medium | Combine age, locks and running-app checks. Files go to the Trash. Windows refused to move a file that another program had locked. Linux and macOS move open files, and the program keeps working with them **Phase 5:** all signals are combined and tested. Files that a program opens and closes again can still be missed | Phase 7 |
| R-13 | The Linux web view shows a blank window or a slow treemap with some graphics drivers | Medium | High | High | Test early. The map was [smooth](test-reports/2026-12-25-proof-of-concept.md#p4-08) without a graphics card. **Real NVIDIA, AMD and Intel cards are untested.** Avalonia stays the fallback | Open: [O-04](OUTSTANDING.md) |
| R-14 | Cloud-only files are downloaded during a scan and fill the disk | Medium | High | High | Check attributes before opening. Never read such files. [Works](test-reports/2026-12-25-proof-of-concept.md#p4-09) with a made-up cloud folder. Real OneDrive, iCloud and Dropbox are untested | Phase 7 |
| R-15 | "Recovered space" is wrong because of clones, links, snapshots or the Trash | High | Medium | High | Say "estimated". Measure free space afterwards. Explain differences | Phase 4, 5 |
| R-16 | Windows 10 and Intel Mac cannot be tested automatically for long | High | Medium | Medium | Second support tier, tested by hand and described honestly | Phase 7 |

## Project

| ID | Risk | Likelihood | Impact | Rating | Planned treatment | Proven in |
|---|---|---|---|---|---|---|
| R-17 | Unsigned builds are blocked or frighten users | High | High | High | Never claim a signature that does not exist. The [installation page](../INSTALLATION.md) says what the systems show. **Phase 9:** 1.0 is prepared without a paid signature. Windows with Smart App Control on does not start such a program at all, and there is no exception for one program. After 1.0, SignPath Foundation can sign for free | After 1.0 |
| R-18 | Microsoft Defender flags PhClean as unwanted software | Medium | High | High | No scores, no alarm wording, exact lists. Submit builds for review. **Phase 10:** the packages ran on Windows computers of GitHub, but this says nothing about SmartScreen or a new list of Microsoft | With the first release |
| R-19 | Browser, system or app updates move cache folders | High | Medium | Medium | Rules are versioned data. An unknown layout means "skip" **Phase 5:** an unknown layout gives no result, tested **Phase 7:** the test with current versions of the apps runs for every change | Phase 7 |
| R-20 | The scope is too large to finish well | High | High | High | Small 1.0, optional features later, approval at each phase | Phase 1 |
| R-21 | PhClean and PhUninstaller build the same cleaning feature twice | High | Medium | Medium | Decided (D-2): PhClean owns cleaning. PhUninstaller's plan still has to be changed | Phase 5 |
| R-22 | A dependency's license conflicts with MIT distribution | Low | Medium | Low | License register written, all planned libraries fit. An automatic check runs after each change and every week | Done, keep running |
| R-23 | Tauri 3 arrives during development | Medium | Medium | Medium | Stay on Tauri 2. Keep the engine free of Tauri code | Phase 1 |

## Added in Phase 1

| ID | Risk | Likelihood | Impact | Rating | Planned treatment | Proven in |
|---|---|---|---|---|---|---|
| R-24 | The app stops while files are in the staging folder | Medium | High | High | Plan saved first, recovery at start, cleaning off until resolved. [Tested](test-reports/2026-12-25-proof-of-concept.md#p4-11): the program was killed at every step, and Linux lost power at every step **Phase 5:** proven for the [engine](test-reports/2026-12-25-engine.md) | Proven in Phase 5 |
| R-25 | A bundle in the Trash confuses users who look for one file | Medium | Low | Low | Designed: the folder name appears in preview, confirmation, Recycle Bin page and History, which can put back single files | Test with users in Phase 6 |
| R-26 | The Windows call for opening without links is not clearly documented | Medium | High | High | Test on Windows 10 and 11, NTFS and ReFS. **Closed:** each level is opened and checked by itself, with documented calls ([decision 0012](../decisions/0012-corrections-from-the-proof-of-concept.md)) | Closed |
| R-27 | The design was never tried by users, so people may misread "Check first" or the space ledger | Medium | Medium | Medium | Test with 3 to 5 people ([O-03](OUTSTANDING.md)) on the first real screens, before the rest is built. **Phase 6:** all screens were built at once, because they share their parts. The [practice version](../phase-6/TRY_IT.md) and seven tasks are ready for the test | Before Phase 6 is COMPLETED |
| R-28 | The web views read the ledger, the map or long tables badly to screen readers, above all with Orca | Medium | Medium | Medium | Text or a table exists for each of them. **Phase 6:** the automatic check finds nothing. Still to test with the three screen readers | Phase 7 |
| R-29 | A test tool with known weaknesses runs on a developer's computer or an automatic runner | Medium | Medium | Medium | Own folder and lock file, no secrets in test runs, replace it if it is not repaired. **Phase 6:** gone, the tool is not used ([0014](../decisions/0014-details-from-the-interface.md)) | Closed |
| R-30 | While a file is moved, another program swaps it for a different one, and its old place is taken again. The different file stays in the staging folder | Low | Medium | Medium | Seen in up to 1 of 1,000 attacks. The file is whole. The app must report it and offer to put it back **Phase 5:** the engine names the file, keeps it apart and can put it back | Screen in Phase 6 |
| R-31 | The app starts slowly on Linux when a part of the desktop does not answer. On two test computers without a desktop it took 33 seconds | Medium | Medium | Medium | Find the cause on a real desktop, start the window before asking other services | First screens, Phase 6 |
| R-32 | Without SAFE rules and without tests on real computers, users see many "Check first" items and the app feels less useful | Medium | Low | Low | Honest wording. Test the rules with real apps in Phase 7, then raise single rules to SAFE **Phase 7:** done for browsers and VS Code | Phase 7 |

## Security findings

See [SECURITY_FINDINGS.md](SECURITY_FINDINGS.md).
