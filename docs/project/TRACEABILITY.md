# Requirements traceability matrix

Every requirement has a design or a recorded reason for waiting. **No requirement is proven yet, because there is no app.** The column says what the proof will be. The [proof of concept](test-reports/2026-12-25-proof-of-concept.md) answered the P4 checks with test programs, and the engine must pass them again in Phase 5. P4 numbers are the [Phase 4 checks](../architecture/ARCHITECTURE.md#phase-4-checks).

| ID | Design | Planned proof | Status |
|---|---|---|---|
| DSH-01 | [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | Volumes compared with system tools | PROPOSED |
| DSH-02 | [DATA_MODEL](../architecture/DATA_MODEL.md), [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | Totals and date after a synthetic scan | PROPOSED |
| DSH-03 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | Interface test | PROPOSED |
| DSH-04 | [DATA_MODEL](../architecture/DATA_MODEL.md) | Interface test | PROPOSED |
| DSH-05 | [DATA_MODEL](../architecture/DATA_MODEL.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | Phase 2 design: no score, no alarm words | PROPOSED |
| JNK-01 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | Rule checker | PROPOSED |
| JNK-02 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | Synthetic Windows folders | PROPOSED |
| JNK-03 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | P4-04, synthetic macOS folders | PROPOSED |
| JNK-04 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | Synthetic Linux folders | PROPOSED |
| JNK-05 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | Open, locked and recent files | PROPOSED |
| JNK-06 | None in 1.0 | Later (D-4) | DEFERRED |
| JNK-07 | [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md) | Later. Test that both folders are refused | DEFERRED |
| CCH-01 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | Interface test | PROPOSED |
| CCH-02 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | Totals on synthetic folders | PROPOSED |
| CCH-03 | [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md), [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | P4-10, full synthetic profile | PROPOSED |
| CCH-04 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | P4-10 | PROPOSED |
| CCH-05 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | Off by default | PROPOSED |
| CCH-06 | None in 1.0 | Later (D-4) | DEFERRED |
| DUP-01 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Generated files with equal names and sizes | PROPOSED |
| DUP-02 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Count of bytes read | PROPOSED |
| DUP-03 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Change one byte after the scan | PROPOSED |
| DUP-04 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Hard links and shared copies | PROPOSED |
| DUP-05 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | P4-09 | PROPOSED |
| DUP-06 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | Interface test | PROPOSED |
| DUP-07 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Interface test | PROPOSED |
| DUP-08 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Same suggestion in every run | PROPOSED |
| DUP-09 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Plan with all copies is refused | PROPOSED |
| DUP-10 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md), [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | Interface and export tests | PROPOSED |
| DUP-11 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Later (D-5) | DEFERRED |
| DUP-12 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Later (D-5) | DEFERRED |
| STO-01 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | Compared with system tools | PROPOSED |
| STO-02 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | Known folder tree | PROPOSED |
| STO-03 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | P4-08, keyboard test | PROPOSED |
| STO-04 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | Interface and export tests | PROPOSED |
| STO-05 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | Sparse, compressed and linked files | PROPOSED |
| STO-06 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md), [ARCHITECTURE](../architecture/ARCHITECTURE.md) | Denied folder | PROPOSED |
| LRG-01 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | Known folder tree | PROPOSED |
| LRG-02 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | Hostile preview files | PROPOSED |
| LRG-03 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | Interface test | PROPOSED |
| TRS-01 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | P4-06 | PROPOSED |
| TRS-02 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | P4-06 | PROPOSED |
| TRS-03 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | System dialog test | PROPOSED |
| TRS-04 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | P4-06, put back on each system | PROPOSED |
| HIS-01 | [DATA_MODEL](../architecture/DATA_MODEL.md) | Counts match the files on disk | PROPOSED |
| HIS-02 | [ARCHITECTURE](../architecture/ARCHITECTURE.md), [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | Export without paths | PROPOSED |
| HIS-03 | [SECURITY_ARCHITECTURE](../architecture/SECURITY_ARCHITECTURE.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | Age limit and delete button | PROPOSED |
| SET-01 | [DATA_MODEL](../architecture/DATA_MODEL.md) | Interface test | PROPOSED |
| SET-02 | [DATA_MODEL](../architecture/DATA_MODEL.md) | Interface test | PROPOSED |
| SET-03 | [DATA_MODEL](../architecture/DATA_MODEL.md) | Weaker values are refused | PROPOSED |
| SAF-01 | [ARCHITECTURE](../architecture/ARCHITECTURE.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | Compare a full tree before and after a scan | PROPOSED |
| SAF-02 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | No run without a confirmed plan | PROPOSED |
| SAF-03 | [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md) | Every protected place, every tool | PROPOSED |
| SAF-04 | [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md), [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | Change policy result after the preview | PROPOSED |
| SAF-05 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md), [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | Links, junctions, mounts | PROPOSED |
| SAF-06 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | Mounted volume inside a scan | PROPOSED |
| SAF-07 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | P4-05, changed files | PROPOSED |
| SAF-08 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | P4-02, P4-03 | PROPOSED |
| SAF-09 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | Not preselected, system dialog | PROPOSED |
| SAF-10 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md), [DATA_MODEL](../architecture/DATA_MODEL.md) | P4-11 | PROPOSED |
| SAF-11 | [SECURITY_ARCHITECTURE](../architecture/SECURITY_ARCHITECTURE.md) | Hostile names | PROPOSED |
| SAF-12 | [DATA_MODEL](../architecture/DATA_MODEL.md) | Commands accept no path to clean | PROPOSED |
| SAF-13 | [SECURITY_ARCHITECTURE](../architecture/SECURITY_ARCHITECTURE.md), [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md) | Start as administrator | PROPOSED |
| SAF-14 | [CLEANING_SAFETY_POLICY](../architecture/CLEANING_SAFETY_POLICY.md) | SAFE item in a protected place | PROPOSED |
| NFR-01 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | P4-07 | PROPOSED |
| NFR-02 | [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | P4-07 | PROPOSED |
| NFR-03 | [ARCHITECTURE](../architecture/ARCHITECTURE.md) | P4-07, P4-08 | PROPOSED |
| NFR-04 | [DUPLICATE_DETECTION_DESIGN](../architecture/DUPLICATE_DETECTION_DESIGN.md) | Memory while hashing a large file | PROPOSED |
| NFR-05 | [CLEANING_AND_TRASH](../architecture/CLEANING_AND_TRASH.md) | P4-11 | PROPOSED |
| NFR-06 | [SECURITY_ARCHITECTURE](../architecture/SECURITY_ARCHITECTURE.md) | Network watch during a full test | PROPOSED |
| NFR-07 | [STORAGE_ANALYZER_DESIGN](../architecture/STORAGE_ANALYZER_DESIGN.md) | axe-core, NVDA, VoiceOver, Orca | PROPOSED |
| NFR-08 | [PLATFORM_ADAPTERS](../architecture/PLATFORM_ADAPTERS.md) | P4-12, hand tests | PROPOSED |
| NFR-09 | [ARCHITECTURE](../architecture/ARCHITECTURE.md), [SCANNING_AND_RULES](../architecture/SCANNING_AND_RULES.md) | Package graph test | PROPOSED |
| NFR-10 | [TECH_STACK](../architecture/TECH_STACK.md) | License and cost review | PROPOSED |
| NFR-11 | [ARCHITECTURE](../architecture/ARCHITECTURE.md) | Denied and failing folders | PROPOSED |
| NFR-12 | [TECH_STACK](../architecture/TECH_STACK.md) | No text outside translation files | PROPOSED |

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
