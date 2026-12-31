# Repository guide

## Today

| Path | Purpose |
|---|---|
| `README.md`, `LICENSE`, `CHANGELOG.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `PRIVACY.md`, `SUPPORT.md`, `THIRD_PARTY_LICENSES.md` | Files people and GitHub expect at the top |
| `docs/` | All other documents, see the [list](README.md) |
| `docs/design/mockup/` | Mockup with sample data. Not app code |
| `tools/check-docs.mjs` | Checks the documents. Needs only Node.js |
| `tools/licenses.mjs`, `tools/collect-packages.sh` | License texts of others, and the packages of a build |
| `poc/` | [Test programs of Phase 4](../poc/README.md). Kept as the evidence for the [report](project/test-reports/2026-12-25-proof-of-concept.md). Never part of the app |
| `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `rustfmt.toml` | Rust workspace with exact versions, and the calls that no other package may use |
| `crates/platform` | Read-only system calls |
| `crates/safety` | Decides what may be removed |
| `crates/core` | Scan, rules, duplicates, sizes, reports |
| `crates/clean` | **The only package that moves or removes files** |
| `crates/testkit` | Makes made-up files in marked folders. Only for tests |
| `app/service` | The commands between interface and engine, and the practice computer |
| `app/src-tauri` | The window, its icons and the settings of the packages. Allows these commands and nothing else |
| `app/src` | The interface. All words are in `app/src/text` |
| `app/e2e` | Tests of the interface in a browser, with the real engine behind it |
| `fuzz/` | Attacks with random files. Never part of the app, with its own list of packages |
| `.cargo/mutants.toml` | Which code `cargo-mutants` leaves alone |
| `rules/` | Cleaning rules as data, one folder for each system |
| `tools/test/` | Tests with power cuts, small test volumes, real apps, packages and the network. Only for throwaway computers |
| `deny.toml` | Allowed licenses and sources for Rust packages, checked by `cargo-deny` |
| `.github/` | Issue forms, pull request form, automatic checks of documents, dependencies and Phase 4 programs, monthly update of actions |
| `.editorconfig`, `.gitattributes`, `.gitignore` | Same text format for everyone. Keeps build output, keys and private scan results out |

## Commands for the engine

```text
cargo test --workspace                  all tests, only with made-up files
cargo clippy --workspace --all-targets  checks for mistakes and forbidden calls
cargo fmt --all                         the common text form
```

For the interface, first `npm ci` in the folder `app`:

```text
npx tauri dev                                         start the practice version
npm run lint && npm run build && npm run unit         checks, build, unit tests
cargo build --profile checked -p phclean-service --example bridge
npm run e2e                                           all pages in a browser, needs the line above
```

The first two commands for the engine run for every change on seven computers. Tests with the real Trash, small volumes and power cuts run only on GitHub's throwaway computers.

## Branches and releases

- `main` always holds the approved state. During the planning phases documents go there directly. **From Phase 4 on, every change comes through a pull request with passing checks.**
- Branches: `feat/…`, `fix/…`, `docs/…`.
- Releases are tags such as `v1.0.0`, made only by the owner. See [BUILD_AND_RELEASE.md](BUILD_AND_RELEASE.md).

## Settings on GitHub

| Setting | Wanted | Why |
|---|---|---|
| Private vulnerability reporting | On | [SECURITY.md](../SECURITY.md) depends on it |
| Secret scanning with push protection | On | Stops keys before they become public |
| Protection of `main`: pull request, passing checks, no force push | On since 2026-12-31. The check of the documents runs for every pull request and must pass | Keeps `main` stable |
| Wiki | Off | Documents live in the repository, where changes are reviewed |

The first and the third were checked on 2026-12-31 and are on. The [Phase 3 report](phase-3/PHASE_3_REPORT.md) has the state of the others.
