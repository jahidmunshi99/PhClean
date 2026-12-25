# 0006: SQLite for history, plans and settings

- **Date:** 2026-12-25
- **Status:** APPROVED with Phase 1, 2026-12-25

## Context

History must survive crashes, be searchable, and prove what happened.

## Decision

One SQLite file. The whole plan is saved before the first move, results follow in batches.

## Consequences

- Recovery compares the plan with the disk, so no slow save is needed for each file.
- SQLite is included in the app, so all systems behave the same.

## Alternatives

| Alternative | Why not |
|---|---|
| One text file per run | Simple, but searching and deleting old data needs own code |
| Text journal and database | Two sources of truth |
