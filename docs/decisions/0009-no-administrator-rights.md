# 0009: No administrator rights in 1.0

- **Date:** 2026-12-25
- **Status:** APPROVED with Phase 1, 2026-12-25

## Context

The owner decided D-4.

## Decision

No helper program and no request for rights. If the app is started as administrator or root, cleaning is off.

## Consequences

- Windows system files and package caches are only shown, with a link to the system's own tool.
- The most dangerous kind of mistake is not possible.

## Alternatives

| Alternative | Why not |
|---|---|
| Separate helper | Large safety effort for little extra space |
| Whole app as administrator | Every mistake would have full power |
