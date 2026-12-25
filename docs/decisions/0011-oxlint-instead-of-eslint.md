# 0011: Oxlint instead of ESLint

**Status:** PROPOSED, 2026-12-25. Approved together with Phase 3

## Problem

Phase 1 chose TypeScript 7.1 and ESLint. A test installation in Phase 3 failed: ESLint's TypeScript support (`typescript-eslint` 8.77) requires a TypeScript older than 6.1. Its maintainers say that it [cannot support TypeScript 7 yet](https://github.com/typescript-eslint/typescript-eslint/issues/12518).

## Options

| Option | For | Against |
|---|---|---|
| **Oxlint with type-aware rules** | Works with TypeScript 7. Its type-aware mode is [stable since July 2026](https://oxc.rs/blog/2026-07-22-type-aware-linting-stable) and covers 59 of 61 type rules. MIT, fewer packages | Must match the TypeScript version. Fewer custom rules |
| Stay on TypeScript 6 | ESLint works | Starts the project on an old compiler |
| Both TypeScript versions | ESLint works | Two compilers can disagree |

## Decision

Use Oxlint and `oxlint-tsgolint` with TypeScript 7.1.

## Consequences

- The Rust side does not change. No app code depends on this choice.
- The rule "no raw HTML in the interface" must exist as an Oxlint rule or as a small script. Phase 4 checks this.
- Going back to ESLint later costs one configuration file.
