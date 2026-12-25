# 0007: The interface sends IDs, not paths

- **Date:** 2026-12-25
- **Status:** APPROVED with Phase 1, 2026-12-25

## Context

The interface shows untrusted names in a web view.

## Decision

The engine keeps scans and plans. The interface receives copies and sends IDs. PhUninstaller made the same choice.

## Consequences

- A fault in the interface can only choose items the engine already found and allowed.
- Permanent deletion also needs a system dialog outside the web view.

## Alternatives

| Alternative | Why not |
|---|---|
| Send paths and check them | Every check must be perfect |
| Trust the interface | One display fault could delete files |
