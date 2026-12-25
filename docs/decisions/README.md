# Architecture decision records

Each record explains one choice. They become APPROVED with Phase 1. An approved record is never rewritten: a new one replaces it.

The owner's product decisions D-1 to D-8 are in the [phase tracker](../project/PHASE_TRACKER.md).

| Record | Status |
|---|---|
| [0001: Engine and interface are separate](0001-engine-and-interface-apart.md) | PROPOSED |
| [0002: Only one package can remove files](0002-one-package-removes.md) | PROPOSED |
| [0003: Move into a private folder before the Trash](0003-staging-before-trash.md) | PROPOSED |
| [0004: Own Trash module](0004-own-trash-module.md) | PROPOSED |
| [0005: BLAKE3 and a byte comparison](0005-duplicate-hash.md) | PROPOSED |
| [0006: SQLite for history, plans and settings](0006-local-database.md) | PROPOSED |
| [0007: The interface sends IDs, not paths](0007-ids-not-paths.md) | PROPOSED |
| [0008: Cleaning rules are data in the repository](0008-rules-as-data.md) | PROPOSED |
| [0009: No administrator rights in 1.0](0009-no-administrator-rights.md) | PROPOSED |
| [0010: Threads and bounded queues in the engine](0010-threads-not-async.md) | PROPOSED |
