# 0005: BLAKE3 and a byte comparison

- **Date:** 2026-12-25
- **Status:** APPROVED with Phase 1, 2026-12-25

## Context

The brief asks for SHA-256 or another justified secure hash.

## Decision

Use BLAKE3 to find groups. Compare byte by byte with the kept copy immediately before removal.

## Consequences

- In Phase 0 tests BLAKE3 was about 3.7 times faster on one core than SHA-256. The difference matters on fast SSDs and is hidden by slow disks.
- Removal never depends on a hash alone.
- Exports contain BLAKE3 values, which fewer other tools can check.

## Alternatives

| Alternative | Why not |
|---|---|
| SHA-256 | Safe and widely known, but slower. Possible as an export option later |
| Fast hash without security | A hostile file could imitate another. Not acceptable for deletion |
