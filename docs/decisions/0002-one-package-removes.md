# 0002: Only one package can remove files

- **Date:** 2026-12-25
- **Status:** APPROVED with Phase 1, 2026-12-25

## Context

Safety must not depend on every developer remembering the rules.

## Decision

All code that moves or deletes scanned files is in `phclean-clean`. A lint blocks such calls elsewhere. Moving an item needs an approval value that only `phclean-safety` can create.

## Consequences

- A review of removal code has one place to look.
- Phase 0 placed these calls in the platform package. They move, so that the read-only package is truly read-only.

## Alternatives

| Alternative | Why not |
|---|---|
| Rules in a guideline | Not enforced |
| Check inside each tool | Several places to get wrong |
