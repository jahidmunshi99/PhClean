# 0004: Own Trash module

- **Date:** 2026-12-25
- **Status:** APPROVED with Phase 1, 2026-12-25

## Context

The usual library, `trash`, has been [unmaintained since 13 December 2026](https://github.com/Byron/trash-rs). It does not report the new place on macOS.

## Decision

Write a small module for the three systems. It either recycles and returns the new place, or leaves the item and returns an error. Ideas or code from `trash` 5.4.2 (MIT) may be used with credit.

## Consequences

- The project maintains and tests this code.
- PhUninstaller plans the same. One shared package is possible later.

## Alternatives

| Alternative | Why not |
|---|---|
| `trash` 5.4.2 | No more security fixes |
| System commands | Differ by system and need a shell or script |
