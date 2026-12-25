# Third-party licenses

**PhClean's own code is under the [MIT License](LICENSE). That license does not cover the work of others.** Each library keeps its own license, and its notices must travel with every release.

> **Checked on 2026-12-25.** No app exists, so nothing below is shipped yet. The engine uses `windows`, `objc2`, `objc2-foundation`, `rustix`, `blake3`, `rusqlite`, `sysinfo`, `serde`, `toml` and `thiserror` from this list. The only third-party work inside this repository is the set of icons in the mockup.

## In this repository now

| Work | Where | License |
|---|---|---|
| [Lucide icons](https://lucide.dev/license) | `docs/design/mockup` | ISC, Copyright (c) 2026 Lucide Icons and Contributors. A few icons come from Feather, MIT, Copyright (c) 2013-present Cole Bemis |

## Planned for the app

| Library | Version checked | License |
|---|---|---|
| tauri, tauri-build | 2.13.1, 2.8.1 | MIT or Apache-2.0 |
| tauri-plugin-dialog | 2.9.0 | MIT or Apache-2.0 |
| windows | 0.101.0 | MIT or Apache-2.0 |
| objc2, objc2-foundation | 0.6.5, 0.3.2 | MIT |
| rustix | 1.1.7 | MIT or Apache-2.0 |
| blake3 | 1.8.9 | CC0-1.0 or Apache-2.0 |
| rusqlite, with SQLite | 0.44.0 | MIT. SQLite is in the public domain |
| sysinfo | 0.40.5 | MIT |
| serde, toml | 1.0.230, 1.2.3 | MIT or Apache-2.0 |
| ts-rs | 12.0.1 | MIT |
| crossbeam-channel, thiserror | 0.5.17, 2.0.24 | MIT or Apache-2.0 |
| tracing | 0.1.45 | MIT |
| react, react-dom | 19.3.1 | MIT |
| react-aria-components | 1.23.0 | Apache-2.0 |
| zustand | 5.1.1 | MIT |
| @tanstack/react-virtual | 3.15.4 | MIT |
| d3-hierarchy | 3.1.3 | ISC |
| i18next, react-i18next | 27.2.17, 18.0.5 | MIT |
| lucide-react | 1.96.0 | ISC |
| @tauri-apps/api, plugin-dialog | 2.13.0, 2.9.0 | MIT or Apache-2.0 |

## Used only to build and test

Not part of the app: TypeScript 7.1.2 (Apache-2.0), Vite 8.4.6, Vitest 5.1.2, Tailwind CSS 4.3.5, Oxlint 1.99.0 with oxlint-tsgolint 7.1.2000, WebdriverIO 10.2.0 (all MIT), Playwright 1.66.1 (Apache-2.0), axe-core with its Playwright package (MPL-2.0), proptest and tempfile (MIT or Apache-2.0).

## What the check found

| Set | Packages, direct and indirect | Licenses | Known weaknesses |
|---|---|---|---|
| Rust engine and shell | 433 | Checked in Phase 1: permissive, five MPL-2.0 | None |
| Interface, shipped | 26 | MIT, Apache-2.0, ISC, 0BSD | None |
| Interface, build and test tools | 150 | Also MPL-2.0 and BlueOak-1.0.0 | None |
| Whole-app test tool (WebdriverIO) | About 350 | Also PSF-2.0, CC-BY, and one package without a stated license | **25 entries, 18 rated high**, see [SF-02](docs/project/SECURITY_FINDINGS.md) |

The numbers come from throwaway lock files made on 2026-12-25 with `cargo audit` and `npm audit`. They change over time.

## At release

The build makes the full list with every license text and puts it into the app (About, "Show licenses") and into the release. An automatic check stops licenses that are not on the [allowed list](docs/architecture/TECH_STACK.md#rules-for-dependencies). WebView2 and WebKitGTK have their own terms, which are reviewed in Phase 9, mainly for AppImage.
