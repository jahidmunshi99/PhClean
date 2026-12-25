# 0003: Move into a private folder before the Trash

- **Date:** 2026-12-25
- **Status:** APPROVED with Phase 1, 2026-12-25

## Context

The systems' Trash calls take a path. Between the last check and the call, a folder could be swapped for a link. Caches also contain thousands of small files that would flood the Trash.

## Decision

Junk and cache items are renamed by handle into a private folder on the same volume and checked there. The folder then goes to the Trash as one item. Files the user picked one by one go to the Trash directly.

## Consequences

- The swap gap closes for bundles.
- The system's own "put back" cannot return single files of a bundle. PhClean can.
- Interrupted runs need recovery.
- A small gap remains for single items. They are checked before and after.

## Alternatives

| Alternative | Why not |
|---|---|
| Trash every file by itself | Swap gap, slow, crowded Trash |
| Own quarantine for everything | Hides disk use and surprises users who look in the Trash |
| Delete caches directly | Against the brief and D-1 |
