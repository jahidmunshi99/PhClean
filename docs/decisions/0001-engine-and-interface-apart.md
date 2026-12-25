# 0001: Engine and interface are separate

- **Date:** 2026-12-25
- **Status:** APPROVED with Phase 1, 2026-12-25

## Context

The Linux web view is the main technical risk, and deletion code must be testable without a window.

## Decision

The engine is a set of Rust packages without Tauri code. The app is a thin layer on top.

## Consequences

- The interface can be replaced if P4-08 fails.
- Engine tests run on every system without a window.
- Types cross a border and must be generated.

## Alternatives

| Alternative | Why not |
|---|---|
| Engine inside the Tauri app | Quicker at first, but ties safety code to the interface |
| Separate background program | Strong isolation, but more to install, secure and explain |
