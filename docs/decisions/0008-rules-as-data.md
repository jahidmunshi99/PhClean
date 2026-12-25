# 0008: Cleaning rules are data in the repository

- **Date:** 2026-12-25
- **Status:** APPROVED with Phase 1, 2026-12-25

## Context

Rules change often and are the most likely source of mistakes.

## Decision

TOML files, checked automatically, with a synthetic test for each rule, built into the app.

## Consequences

- Anyone can read what PhClean cleans.
- A changed rule needs a new release.

## Alternatives

| Alternative | Why not |
|---|---|
| Rules in code | Harder to review |
| Rules downloaded at run time | Network use, and a remote way to delete files |
| Reuse BleachBit's rules | GPL license |
