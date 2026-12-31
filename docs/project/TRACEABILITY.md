# Requirements traceability matrix

Every requirement has a design or a recorded reason for waiting. **READY FOR REVIEW** means: a passing test is linked in the row, with the results in the reports of [Phase 5](test-reports/2026-12-25-engine.md), [Phase 6](test-reports/2026-12-25-interface.md) [Phase 7](test-reports/2026-12-26-platforms.md), [Phase 8](test-reports/2026-12-26-full-test.md) and the [audit](test-reports/2026-12-31-audit.md). On 2026-12-31 each row was compared with the program again. No requirement is COMPLETED, because no release exists yet. P4 numbers are the [Phase 4 checks](../architecture/ARCHITECTURE.md#phase-4-checks).

| ID | Design | Proof | Status |
|---|---|---|---|
| DSH-01 | [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | [platform/folder](../../crates/platform/tests/folder.rs), [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| DSH-02 | [DATA_MODEL](../architecture/DATA_MODEL.md), [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [db](../../crates/clean/src/db.rs), [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| DSH-03 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| DSH-04 | [DATA_MODEL](../architecture/DATA_MODEL.md) | [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| DSH-05 | [DATA_MODEL](../architecture/DATA_MODEL.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| JNK-01 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [core/rules](../../crates/core/tests/rules.rs), [real apps](../../tools/test/real-apps.py) | READY FOR REVIEW |
| JNK-02 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [core/rules](../../crates/core/tests/rules.rs) | READY FOR REVIEW |
| JNK-03 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | [core/rules](../../crates/core/tests/rules.rs). Limited access of macOS 27.3 (P4-04) is untested | READY FOR REVIEW |
| JNK-04 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [core/rules](../../crates/core/tests/rules.rs). Without crash reports ([0013](../decisions/0013-details-from-the-engine.md)), [real apps](../../tools/test/real-apps.py) | READY FOR REVIEW |
| JNK-05 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [safety/policy](../../crates/safety/tests/policy.rs), [core/rules](../../crates/core/tests/rules.rs) | READY FOR REVIEW |
| JNK-06 | None in 1.0 | Later (D-4) | DEFERRED |
| JNK-07 | [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md) | Later. Test that both folders are refused | DEFERRED |
| CCH-01 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [cleaning](../../app/e2e/clean.spec.ts), [real apps](../../tools/test/real-apps.py) | READY FOR REVIEW |
| CCH-02 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | [core/rules](../../crates/core/tests/rules.rs), [cleaning](../../app/e2e/clean.spec.ts), [real apps](../../tools/test/real-apps.py) | READY FOR REVIEW |
| CCH-03 | [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md), [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [core/rules](../../crates/core/tests/rules.rs), [safety/policy](../../crates/safety/tests/policy.rs), [real apps](../../tools/test/real-apps.py) | READY FOR REVIEW |
| CCH-04 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [core/rules](../../crates/core/tests/rules.rs), [safety/policy](../../crates/safety/tests/policy.rs), [cleaning](../../app/e2e/clean.spec.ts), [real apps](../../tools/test/real-apps.py) | READY FOR REVIEW |
| CCH-05 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [core/rules](../../crates/core/tests/rules.rs), [real apps](../../tools/test/real-apps.py) | READY FOR REVIEW |
| CCH-06 | None in 1.0 | Later (D-4) | DEFERRED |
| DUP-01 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | [core/scan](../../crates/core/tests/scan.rs) | READY FOR REVIEW |
| DUP-02 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | [core/scan](../../crates/core/tests/scan.rs) | READY FOR REVIEW |
| DUP-03 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | [clean/engine](../../crates/clean/tests/engine.rs) | READY FOR REVIEW |
| DUP-04 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | [core/scan](../../crates/core/tests/scan.rs) | READY FOR REVIEW |
| DUP-05 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | [core/scan](../../crates/core/tests/scan.rs), on Windows with an attribute. Real cloud services are [not tested](OUTSTANDING.md) | READY FOR REVIEW |
| DUP-06 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | [pages](../../app/e2e/pages.spec.ts) | READY FOR REVIEW |
| DUP-07 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | [pages](../../app/e2e/pages.spec.ts) | READY FOR REVIEW |
| DUP-08 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | [core/scan](../../crates/core/tests/scan.rs), [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| DUP-09 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | [clean/engine](../../crates/clean/tests/engine.rs), [clean/hostile](../../crates/clean/tests/hostile.rs) | READY FOR REVIEW |
| DUP-10 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md), [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | [pages](../../app/e2e/pages.spec.ts), [commands](../../app/service/tests/commands.rs) | READY FOR REVIEW |
| DUP-11 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Later (D-5) | DEFERRED |
| DUP-12 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Later (D-5) | DEFERRED |
| STO-01 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | [platform/volumes](../../crates/platform/tests/volumes.rs) | READY FOR REVIEW |
| STO-02 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | [core/scan](../../crates/core/tests/scan.rs) | READY FOR REVIEW |
| STO-03 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | [pages](../../app/e2e/pages.spec.ts) | READY FOR REVIEW |
| STO-04 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | [pages](../../app/e2e/pages.spec.ts), [commands](../../app/service/tests/commands.rs) | READY FOR REVIEW |
| STO-05 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | [core/scan](../../crates/core/tests/scan.rs) | READY FOR REVIEW |
| STO-06 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md), [ARCHITECTURE](../architecture/ARCHITECTURE.md) | [core/scan](../../crates/core/tests/scan.rs), [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| LRG-01 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | [core/scan](../../crates/core/tests/scan.rs) | READY FOR REVIEW |
| LRG-02 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | [core/scan](../../crates/core/tests/scan.rs), [pages](../../app/e2e/pages.spec.ts) | READY FOR REVIEW |
| LRG-03 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | [pages](../../app/e2e/pages.spec.ts) | READY FOR REVIEW |
| TRS-01 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | [clean/real_trash](../../crates/clean/tests/real_trash.rs), [real apps](../../tools/test/real-apps.py) | READY FOR REVIEW |
| TRS-02 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | [clean/real_trash](../../crates/clean/tests/real_trash.rs) | READY FOR REVIEW |
| TRS-03 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | [commands](../../app/service/tests/commands.rs), [pages](../../app/e2e/pages.spec.ts) | READY FOR REVIEW |
| TRS-04 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | [clean/real_trash](../../crates/clean/tests/real_trash.rs), [clean/engine](../../crates/clean/tests/engine.rs) | READY FOR REVIEW |
| HIS-01 | [DATA_MODEL](../architecture/DATA_MODEL.md) | [clean/engine](../../crates/clean/tests/engine.rs) | READY FOR REVIEW |
| HIS-02 | [ARCHITECTURE](../architecture/ARCHITECTURE.md), [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | [clean/engine](../../crates/clean/tests/engine.rs) | READY FOR REVIEW |
| HIS-03 | [SECURITY_ARCHITECTURE](../architecture/SECURITY_ARCHITECTURE.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | [clean/engine](../../crates/clean/tests/engine.rs), [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| SET-01 | [DATA_MODEL](../architecture/DATA_MODEL.md) | [core/scan](../../crates/core/tests/scan.rs), [pages](../../app/e2e/pages.spec.ts), [commands](../../app/service/tests/commands.rs) | READY FOR REVIEW |
| SET-02 | [DATA_MODEL](../architecture/DATA_MODEL.md) | [pages](../../app/e2e/pages.spec.ts) | READY FOR REVIEW |
| SET-03 | [DATA_MODEL](../architecture/DATA_MODEL.md) | [clean/engine](../../crates/clean/tests/engine.rs) | READY FOR REVIEW |
| SAF-01 | [ARCHITECTURE](../architecture/ARCHITECTURE.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | [core/rules](../../crates/core/tests/rules.rs) | READY FOR REVIEW |
| SAF-02 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | [clean/engine](../../crates/clean/tests/engine.rs), [cleaning](../../app/e2e/clean.spec.ts), [real apps](../../tools/test/real-apps.py) | READY FOR REVIEW |
| SAF-03 | [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md) | [safety/policy](../../crates/safety/tests/policy.rs) | READY FOR REVIEW |
| SAF-04 | [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md), [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | [clean/engine](../../crates/clean/tests/engine.rs), [clean/hostile](../../crates/clean/tests/hostile.rs) | READY FOR REVIEW |
| SAF-05 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | [safety/policy](../../crates/safety/tests/policy.rs), [platform/folder](../../crates/platform/tests/folder.rs), [core/scan](../../crates/core/tests/scan.rs) | READY FOR REVIEW |
| SAF-06 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [core/scan](../../crates/core/tests/scan.rs), [safety/policy](../../crates/safety/tests/policy.rs) | READY FOR REVIEW |
| SAF-07 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | [clean/engine](../../crates/clean/tests/engine.rs), [clean/hostile](../../crates/clean/tests/hostile.rs) | READY FOR REVIEW |
| SAF-08 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | [clean/engine](../../crates/clean/tests/engine.rs), [clean/volume](../../crates/clean/tests/volume.rs) | READY FOR REVIEW |
| SAF-09 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | [clean/engine](../../crates/clean/tests/engine.rs), [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| SAF-10 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | [clean/kill](../../crates/clean/tests/kill.rs), [power cuts](../../tools/test/power-cut.sh) | READY FOR REVIEW |
| SAF-11 | [SECURITY_ARCHITECTURE](../architecture/SECURITY_ARCHITECTURE.md) | [safety/policy](../../crates/safety/tests/policy.rs), [clean/engine](../../crates/clean/tests/engine.rs), [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| SAF-12 | [DATA_MODEL](../architecture/DATA_MODEL.md) | [clean/engine](../../crates/clean/tests/engine.rs) | READY FOR REVIEW |
| SAF-13 | [SECURITY_ARCHITECTURE](../architecture/SECURITY_ARCHITECTURE.md), [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md) | [safety/policy](../../crates/safety/tests/policy.rs) | READY FOR REVIEW |
| SAF-14 | [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md) | [safety/policy](../../crates/safety/tests/policy.rs) | READY FOR REVIEW |
| NFR-01 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [speed](../../crates/core/examples/speed.rs), on local SSDs | READY FOR REVIEW |
| NFR-02 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [speed](../../crates/core/examples/speed.rs) | READY FOR REVIEW |
| NFR-03 | [ARCHITECTURE](../architecture/ARCHITECTURE.md) | [Whole drive in the window](../../app/src-tauri/examples/look.js) | READY FOR REVIEW |
| NFR-04 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | [speed](../../crates/core/examples/speed.rs) | READY FOR REVIEW |
| NFR-05 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | [clean/kill](../../crates/clean/tests/kill.rs), [clean/hostile](../../crates/clean/tests/hostile.rs) | READY FOR REVIEW |
| NFR-06 | [SECURITY_ARCHITECTURE](../architecture/SECURITY_ARCHITECTURE.md) | The [window](../../app/src-tauri/examples/walk.js) refuses every connection. The network is watched on [Linux, macOS](../../tools/test/network.sh) and [Windows](../../tools/test/network-windows.ps1) | READY FOR REVIEW |
| NFR-07 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | axe-core on every page: [cleaning](../../app/e2e/clean.spec.ts), [pages](../../app/e2e/pages.spec.ts). Screen readers are [not tested](OUTSTANDING.md) | READY FOR REVIEW |
| NFR-08 | [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | Real [apps](../../tools/test/real-apps.py) and packages. [Hand tests](OUTSTANDING.md) are open | IN PROGRESS |
| NFR-09 | [ARCHITECTURE](../architecture/ARCHITECTURE.md), [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | [clean/packages](../../crates/clean/tests/packages.rs) | READY FOR REVIEW |
| NFR-10 | [TECH_STACK](../architecture/TECH_STACK.md) | [Licenses](../../THIRD_PARTY_LICENSES.md), checked every week. No paid service or tool is used | READY FOR REVIEW |
| NFR-11 | [ARCHITECTURE](../architecture/ARCHITECTURE.md) | [core/scan](../../crates/core/tests/scan.rs), [clean/engine](../../crates/clean/tests/engine.rs), [cleaning](../../app/e2e/clean.spec.ts) | READY FOR REVIEW |
| NFR-12 | [TECH_STACK](../architecture/TECH_STACK.md) | [texts](../../app/src/text/texts.test.ts) | READY FOR REVIEW |

## Requirements and screens

Every functional requirement for 1.0 has a place in the [screen design](../design/SCREENS.md). Requirements that are not listed have no screen of their own.

| ID | Screens |
|---|---|
| DSH-01 | 03 |
| DSH-02 | 03, 07 |
| DSH-03 | 03, 04, 05 |
| DSH-04 | 03, 20 |
| DSH-05 | 03 |
| JNK-01 | 08 |
| JNK-02 | 08 |
| JNK-03 | 08 |
| JNK-04 | 08 |
| JNK-05 | 08, 22 |
| CCH-01 | 09 |
| CCH-02 | 07, 08, 09 |
| CCH-03 | 09 |
| CCH-04 | 04, 09 |
| CCH-05 | 04, 09, 22 |
| DUP-01 | 10 |
| DUP-02 | 05, 06 |
| DUP-03 | 11, 16 |
| DUP-04 | 11 |
| DUP-05 | 05, 10 |
| DUP-06 | 10, 11 |
| DUP-07 | 10, 11 |
| DUP-08 | 10, 11 |
| DUP-09 | 10, 11 |
| DUP-10 | 10, 11, 21 |
| STO-01 | 03, 12 |
| STO-02 | 12, 13, 14 |
| STO-03 | 13 |
| STO-04 | 12, 13, 14 |
| STO-05 | 12 |
| STO-06 | 12, 13, 24 |
| LRG-01 | 14 |
| LRG-02 | 14, 21 |
| LRG-03 | 14 |
| TRS-01 | 15 |
| TRS-02 | 15 |
| TRS-03 | 15, 17b |
| TRS-04 | 15, 20 |
| HIS-01 | 19, 20 |
| HIS-02 | 20 |
| HIS-03 | 20, 22, 23 |
| SET-01 | 21, 22 |
| SET-02 | 22, 23 |
| SET-03 | 16, 22 |
| SAF-02 | 16, 17 |
| SAF-08 | 16, 17, 26b |
| SAF-09 | 16, 17b |
| NFR-05 | 26 |
| NFR-06 | 02, 23 |
| NFR-07 | All, and [INTERACTIONS](../design/INTERACTIONS.md) |
| NFR-11 | 26b |
| NFR-12 | All, and [INTERACTIONS](../design/INTERACTIONS.md#wording) |
