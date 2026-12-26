# Build and release

**Status:** plan for releases. A practice version is built for each change, see [Try it](phase-6/TRY_IT.md). Phase 4 [built, installed and started](project/test-reports/2026-12-25-proof-of-concept.md#p4-12) packages of a small test window. Phase 9 completes this page.

## Tools

All tools are free. Exact versions are pinned with the first package.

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

| System | Package | Signed in 1.0 |
|---|---|---|
| Windows x64 | Installer for the current user (NSIS), portable ZIP if it works | Open |
| macOS | One DMG for Apple and Intel chips | Open |
| Linux x64 | AppImage, DEB, RPM | Checksums. Package signature open |

**Signing is not decided** (decision D-8, needed before Phase 9). Without it, Windows shows a strong warning, and macOS users must allow the app in System Settings. A package is called signed or notarized only if it really is.

Sizes of the test window, which has no features: 1.9 MB for Windows, 2.6 MB for DEB and RPM, 2.3 MB for macOS, 81 to 86 MB for the AppImage, because it brings its own web view.

## Making a release

1. All conditions of the phase in the [roadmap](ROADMAP.md#what-must-be-true-to-go-on) are met.
2. The version is raised, and the changelog gets a date.
3. The owner creates the tag `vX.Y.Z`.
4. The public workflow builds all packages on clean runners from lock files. Nobody uploads a package from a private computer.
5. It adds SHA-256 checksums, the full license list, and a [build attestation](https://docs.github.com/en/actions/security-for-github-actions/using-artifact-attestations/using-artifact-attestations-to-establish-provenance-for-builds) that proves where each file came from.
6. Packages are tested on clean systems: install, start, scan, clean made-up files, put back, update, uninstall.
7. The owner publishes the draft.

## Versions

Semantic Versioning. A looser safety policy or a change in what is selected at first is never hidden in a small version. The changelog names it at the top.

## If a release is bad

The release is marked and withdrawn, the reason is published, and a fixed version follows. Published files are never replaced under the same version.
