# Roadmap

**The [phase tracker](project/PHASE_TRACKER.md) has the current status.** This page says what each phase must deliver. Every phase ends with a report and the owner's approval. There are no dates, because they depend on review time and test computers.

| Phase | Result | May remove files |
|---|---|---|
| 0 Research | Requirements, feasibility, risks | No |
| 1 Architecture | Technology, design documents, decisions | No |
| 2 Interface design | 26 screens, design system, mockup | No |
| 3 Documents and repository | Policies, plans, automatic check of documents | No |
| **4 Proof of concept** | Small test programs that answer the 12 open questions, with evidence | Made-up files in marked folders |
| 5 Engine | Scan, rules, duplicates, analysis, cleaning, history | Made-up files |
| 6 Interface | The approved design, connected to the engine | Made-up files |
| 7 Platforms | Trash, access, system details for each system | Test computers |
| 8 Testing | Security, speed, compatibility, fixes | Test computers |
| 9 Packaging | Installers, checksums, signing where possible | Test computers |
| 10 Audit | Final report and release 1.0 | Released app |

## What must be true to go on

| Leaving phase | Condition |
|---|---|
| 4 | Each of the [12 checks](architecture/ARCHITECTURE.md#phase-4-checks) has a written answer. P4-02, P4-05 and P4-11 passed or their design was changed |
| 5 | All safety requirements have passing tests on the three systems. No removal code outside `phclean-clean` |
| 6 | All 26 screens work with keyboard and pass the accessibility checks. 3 to 5 people tried the main tasks |
| 7 | Every feature is tested or listed as not supported, for each system |
| 8 | No known critical or high safety problem |
| 9 | Each package installs, starts and uninstalls on a clean system |
| 10 | Every requirement for 1.0 has evidence in the [matrix](project/TRACEABILITY.md) |

Within Phases 5 to 7, Windows 11 comes first, then Linux, then macOS. Automatic tests run on all three from the start.

## After 1.0

These ideas are not promised:

- Similar pictures and videos (DUP-11, DUP-12).
- Places that need administrator rights (JNK-06, CCH-06), only with a separate, small helper.
- Installer leftovers with proof (JNK-07).
- More languages, then more cleaning rules from the community.

**Not planned at all:** registry cleaning, "memory boosting", driver updates, malware scanning, automatic cleaning, uninstalling apps.
