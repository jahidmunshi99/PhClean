# 0010: Threads and bounded queues in the engine

- **Date:** 2026-12-25
- **Status:** APPROVED with Phase 1, 2026-12-25

## Context

A scan makes many short, blocking system calls.

## Decision

Worker threads with bounded queues. The number of workers depends on the disk.

## Consequences

- Simple to pause, cancel and test.
- Memory stays limited by design.

## Alternatives

| Alternative | Why not |
|---|---|
| Async runtime | File calls block anyway, so it adds complexity without speed |
| One thread per folder | No control over load |
