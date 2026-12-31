# Third-party licenses

**PhClean's own code is under the [MIT License](LICENSE). That license does not cover the work of others.** Each library keeps its own license, and its notices must travel with every release.

> **Checked on 2026-12-31.** The libraries inside a release are listed in its file `LICENSES-OF-OTHERS.txt`. This repository holds two things of others: the icons in the mockup, and one license text.

## In this repository now

| Work | Where | License |
|---|---|---|
| [Lucide icons](https://lucide.dev/license) | `docs/design/mockup` | ISC, Copyright (c) 2026 Lucide Icons and Contributors. A few icons come from Feather, MIT, Copyright (c) 2013-present Cole Bemis |

## Used by the app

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
| thiserror | 2.0.24 | MIT or Apache-2.0 |
| react, react-dom | 19.3.1 | MIT |
| @tanstack/react-virtual | 3.15.4 | MIT |
| d3-hierarchy | 3.1.3 | ISC |
| i18next | 27.2.17 | MIT |
| lucide-react | 1.96.0 | ISC |
| @tauri-apps/api | 2.13.0 | MIT or Apache-2.0 |

## Used only to build and test

Not part of the app: TypeScript 7.1.2 (Apache-2.0), Vite 8.4.6, Vitest 5.1.2, Oxlint 1.99.0 with oxlint-tsgolint 7.1.2000 (all MIT), Playwright 1.66.1 (Apache-2.0), axe-core with its Playwright package (MPL-2.0), proptest and tempfile (MIT or Apache-2.0), libfuzzer-sys 0.4.13 (MIT or Apache-2.0, and NCSA), and the programs cargo-fuzz, cargo-mutants and cargo-deny (MIT or Apache-2.0).

## What the check found

| Set | Packages, direct and indirect | Licenses | Known weaknesses |
|---|---|---|---|
| Rust engine and shell | 431 | Permissive, five MPL-2.0 | None |
| Interface, shipped | 26 | MIT, Apache-2.0, ISC, 0BSD | None |
| Interface, build and test tools | 150 | Also MPL-2.0 and BlueOak-1.0.0 | None |

`cargo audit`, `cargo deny` and `npm audit` checked the lock files on 2026-12-31. They run for every change of a lock file and every week. Of all these, 333 works are inside a finished program.

## At release

The build collects every license text, puts the list into the app (About, "Show licenses") and into the release as `LICENSES-OF-OTHERS.txt`. It stops if a text is missing. An automatic check stops licenses that are not on the [allowed list](docs/architecture/TECH_STACK.md#rules-for-dependencies).

| Part | In which package | License |
|---|---|---|
| WebView2 loader of Microsoft, a small library | Windows | BSD-3-Clause. WebView2 itself is part of Windows and not in the package |
| WebKitGTK, GTK and other libraries of Ubuntu | Only AppImage | Mostly LGPL-2.1 or later. They are separate files with their licenses beside them. DEB and RPM use the ones of the system |
