# Repository guide

## Today

| Path | Purpose |
|---|---|
| `README.md`, `LICENSE`, `CHANGELOG.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `PRIVACY.md`, `SUPPORT.md`, `THIRD_PARTY_LICENSES.md` | Files people and GitHub expect at the top |
| `docs/` | All other documents, see the [list](README.md) |
| `docs/design/mockup/` | Mockup with sample data. Not app code |
| `tools/check-docs.mjs` | Checks the documents. Needs only Node.js |
| `poc/` | [Test programs of Phase 4](../poc/README.md). Removed when their result is in the engine or in a report |
| `deny.toml` | Allowed licenses and sources for Rust packages, checked by `cargo-deny` |
| `.github/` | Issue forms, pull request form, automatic checks of documents, dependencies and Phase 4 programs, monthly update of actions |
| `.editorconfig`, `.gitattributes`, `.gitignore` | Same text format for everyone. Keeps build output, keys and private scan results out |

## Planned

Folders are created when they get content.

| Path | Purpose | From phase |
|---|---|---|
| `crates/phclean-platform` | Read-only system calls | 5 |
| `crates/phclean-safety` | Decides what may be removed | 5 |
| `crates/phclean-core` | Scan, rules, duplicates, sizes, reports | 5 |
| `crates/phclean-clean` | **The only package that removes files** | 5 |
| `rules/` | Cleaning rules as data, one folder for each system | 5 |
| `tests/` | Tests across packages, attack tests, builder for made-up files | 5 |
| `app/src`, `app/src-tauri` | Interface, and the window with its commands | 6 |
| `packaging/` | Installer settings and icons | 9 |

Lock files (`Cargo.lock`, `package-lock.json`, `rust-toolchain.toml`) arrive with the first package that needs them, in Phase 4. Phase 1 had planned them for Phase 3, but there is nothing to lock yet. The exact versions are recorded in [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md).

## Branches and releases

- `main` always holds the approved state. During the planning phases documents go there directly. **From Phase 4 on, every change comes through a pull request with passing checks.**
- Branches: `feat/…`, `fix/…`, `docs/…`.
- Releases are tags such as `v1.0.0`, made only by the owner. See [BUILD_AND_RELEASE.md](BUILD_AND_RELEASE.md).

## Settings on GitHub

| Setting | Wanted | Why |
|---|---|---|
| Private vulnerability reporting | On | [SECURITY.md](../SECURITY.md) depends on it |
| Secret scanning with push protection | On | Stops keys before they become public |
| Protection of `main`: pull request, passing checks, no force push | On from Phase 4 | Keeps `main` stable |
| Wiki | Off | Documents live in the repository, where changes are reviewed |

The [Phase 3 report](phase-3/PHASE_3_REPORT.md) says which of them are active.
