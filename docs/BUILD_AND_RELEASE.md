# Build and release

**Status:** the packages and the way to a release are built and [tested](phase-9/PHASE_9_REPORT.md). The first release is the beta 0.9.0.

## Tools

All tools are free. Exact versions of all libraries are in `Cargo.lock` and `app/package-lock.json`.

| Tool | Version | For |
|---|---|---|
| Rust | 1.100 | Engine and shell |
| Node.js | 22 or later | Interface |
| Windows | Visual Studio Build Tools 2022, WebView2 (part of Windows 11) | |
| macOS | Xcode command line tools | |
| Linux | WebKitGTK 4.1 and GTK 3 development packages | |

## Commands

The [commands for the engine](REPOSITORY.md#commands-for-the-engine) work since Phase 5. These work in the folder `app` since Phase 6:

```text
npm ci                  install libraries from the lock file
npx tauri dev           start the app for development
npm run unit            tests of the interface
npx tauri build         packages for this system
```

One source gives three versions ([decision 0015](decisions/0015-details-from-the-platforms.md)). Only the last one can remove real files:

| Version | Command, in `app` |
|---|---|
| Practice | `npx tauri build -- --profile checked` |
| Look | `npx tauri build --config src-tauri/tauri.look.json --features look -- --profile checked` |
| Full | `npx tauri build --config src-tauri/tauri.full.json` |

## Packages

| System | Package | Signature |
|---|---|---|
| Windows x64 and ARM | Installer for the current user (NSIS), ZIP without installation | None |
| macOS | One DMG for Apple and Intel chips | Without a name ("ad hoc"), which Apple chips need to start it. Not signed by Apple, not notarized |
| Linux x64 | AppImage, DEB, RPM | None |

A package is called signed or notarized only if it really is. The [installation page](INSTALLATION.md#what-your-system-says-at-the-first-start) says what the systems show.

`tools/collect-packages.sh release <folder>` collects them after the build and makes the ZIP.

## Making a release

1. All conditions of the phase in the [roadmap](ROADMAP.md#what-must-be-true-to-go-on) are met.
2. `version` in `Cargo.toml` is raised. It is the only place: the app and the packages read it. The part "Unreleased" in the changelog becomes `## [X.Y.Z] - date`.
3. The [public workflow](../.github/workflows/packages.yml) "Packages" is started by hand on `main`, with **Run workflow**. It stops if the version was released before.
4. It builds all packages on clean computers from lock files, and installs, starts, updates and removes each. Nobody uploads a package from a private computer.
5. It checks that no package is missing, gives each file a name without a version, such as `PhClean-macOS.dmg`, and adds `SHA256SUMS`, `LICENSES-OF-OTHERS.txt` and a [proof of origin](https://docs.github.com/en/actions/security-for-github-actions/using-artifact-attestations/using-artifact-attestations-to-establish-provenance-for-builds) for each file.
6. It ends as a **draft**, which only the owner can see and publish. Publishing creates the tag `vX.Y.Z` on the commit that was built. A version below 1.0 is called beta and marked as a pre-release.
7. The links in the README, in the installation guide and in the changelog are checked. GitHub's address `releases/latest` leaves out pre-releases, so links to a beta name its version.

Steps 4 and 5 also run for every change, with the version that only looks, and without the proof. The draft and the proof run only for a release.

## Licenses in the packages

`tools/licenses.mjs` collects the license texts of everything inside the program. The build puts them into the app and stops if one is missing. The AppImage also brings WebKitGTK and other libraries of Ubuntu, most of them under the LGPL. Their licenses are inside it, in `usr/share/doc`. Their source code is in the [archive of Ubuntu](https://packages.ubuntu.com/noble/), and anybody can replace them, because they are separate files.

## Versions

Semantic Versioning. A looser safety policy or a change in what is selected at first is never hidden in a small version. The changelog names it at the top.

## If a release is bad

The release is marked and withdrawn, the reason is published, and a fixed version follows. Published files are never replaced under the same version.
