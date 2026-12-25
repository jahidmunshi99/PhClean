# PhClean technology stack

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 1 · **Date:** 2026-12-25

> Corrected on 2026-12-25 after Phase 4, see [decision 0012](../decisions/0012-corrections-from-the-proof-of-concept.md).

**Tauri 2, a Rust engine, and a React interface in TypeScript.** The owner accepted this direction with the Phase 0 report. The comparison with Electron, Qt, Avalonia and Slint is in [section E of that report](../phase-0/PHASE_0_REPORT.md#e-technology-stack).

Versions are the current stable releases on 2026-12-25. Exact versions are in [THIRD_PARTY_LICENSES.md](../../THIRD_PARTY_LICENSES.md). Lock files follow with the first package in Phase 4.

## Engine

| Need | Choice | Version | License | Why |
|---|---|---|---|---|
| Language | Rust | 1.100 | MIT or Apache-2.0 | Memory safety next to system calls |
| App shell | `tauri` | 2.13 | MIT or Apache-2.0 | Needs Rust 1.92 or later |
| Folder chooser | `tauri-plugin-dialog` | 2.9 | MIT or Apache-2.0 | System dialog, also grants access on macOS |
| Windows calls | `windows` | 0.101 | MIT or Apache-2.0 | Microsoft's own bindings |
| macOS calls | `objc2`, `objc2-foundation` | 0.6, 0.3 | MIT | Trash and volume calls |
| Linux and macOS files | `rustix` | 1.1 | MIT or Apache-2.0 | Folder-handle file calls |
| Hash | `blake3` | 1.8 | CC0 or Apache-2.0 | [Decision 0005](../decisions/0005-duplicate-hash.md) |
| Local database | `rusqlite` with bundled SQLite | 0.44 | MIT, SQLite public domain | [Decision 0006](../decisions/0006-local-database.md) |
| Running programs | `sysinfo`, processes only | 0.40 | MIT | Same call on three systems |
| Rules | `serde`, `toml` | 1, 1 | MIT or Apache-2.0 | Readable rule files |
| Types for the interface | `ts-rs` | 12 | MIT | Generates TypeScript from Rust |
| Threads | standard library, `crossbeam-channel` | 0.5 | MIT or Apache-2.0 | Bounded queues. No async runtime in the engine |
| Errors and logs | `thiserror`, `tracing` | 2, 0.1 | MIT or Apache-2.0, MIT | Typed errors, structured logs |

## Interface

| Need | Choice | Version | License |
|---|---|---|---|
| Interface library | React | 19.3 | MIT |
| Language | TypeScript, strict mode | 7.1 | Apache-2.0 |
| Build | Vite | 8.4 | MIT |
| Accessible controls | React Aria Components | 1.23 | Apache-2.0 |
| Styles | Tailwind CSS | 4.3 | MIT |
| State | Zustand | 5.1 | MIT |
| Long lists | TanStack Virtual | 3.15 | MIT |
| Treemap layout | d3-hierarchy | 3.1 | ISC |
| Translations | i18next | 27.2 | MIT |
| Icons | Lucide | 1.96 | ISC |

## Development and tests

| Need | Choice |
|---|---|
| Rust tests | Built-in tests, `proptest` for generated cases, `tempfile` for isolated folders, `cargo-fuzz` for paths and rules |
| Interface tests | Vitest, Playwright with axe-core for accessibility |
| Whole-app tests | [WebdriverIO's Tauri service](https://v2.tauri.app/develop/tests/webdriver/), which covers all three systems without a paid key |
| Quality | rustfmt, Clippy, Oxlint with type-aware rules. ESLint was planned, but its TypeScript support does not work with TypeScript 7. See [decision 0011](../decisions/0011-oxlint-instead-of-eslint.md) |
| Licenses and known weaknesses | `cargo-deny`, `cargo-audit`, `npm audit` |
| Automatic checks | GitHub Actions, free for public repositories |
| Packages | Tauri bundler: NSIS, DMG, AppImage, DEB, RPM |

All of these are free.

## What was checked

A throwaway project with the engine dependencies above was resolved on 2026-12-25. It was not compiled into an app.

- **All versions resolve together:** 472 packages across all systems, including indirect ones.
- **Licenses:** almost all are MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0 or CC0. Five indirect packages use MPL-2.0, which is allowed when unchanged. No package requires the GPL. The npm tree was checked in Phase 3, see [THIRD_PARTY_LICENSES.md](../../THIRD_PARTY_LICENSES.md).
- **Known weaknesses:** `cargo audit` found none. It listed three unmaintained packages (`zvariant`, `zvariant_derive`, `zbus_names`). They came only through two optional Tauri plugins, `opener` and `single-instance`.

## Deliberately not used

| Not used | Instead |
|---|---|
| `trash` | Own Trash module. The library is [unmaintained](https://github.com/Byron/trash-rs), see [decision 0004](../decisions/0004-own-trash-module.md) |
| `tauri-plugin-opener`, `tauri-plugin-single-instance` | A small "show in folder" call and a database lock. This avoids the unmaintained packages |
| `tauri-plugin-fs`, `-shell`, `-http` | Nothing. The interface must not have these powers |
| `tauri-specta` | `ts-rs`. The stable `tauri-specta` 1.0 was made for the older Tauri, and version 2 is a release candidate |
| Tauri 3 | Tauri 2. Version 3 is an alpha |

## Rules for dependencies

1. A new dependency needs a reason in the pull request: what it does, its license, its last release, and what it would cost to write ourselves.
2. Allowed licenses: MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0, CC0, 0BSD, and MPL-2.0 unchanged. Others need the owner's decision. Tools that are never shipped may also use BlueOak-1.0.0, PSF-2.0 and CC-BY, and the build tool `target-lexicon` "Apache-2.0 with LLVM exception".
3. `phclean-safety` uses only the standard library and `phclean-platform`.
4. Lock files are committed. Updates arrive as reviewed pull requests.
