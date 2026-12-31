# PhClean

A careful storage cleaner for Windows, macOS and Linux. It shows what fills your disk and lets you remove only what you choose.

> **Status: early development. There is no release yet.** The program and its packages for all three systems are built and tested on automatic computers. The final audit is done. Tests by people on their own computers come before the first release. You can try a [practice version](docs/phase-6/TRY_IT.md) with made-up files, or [look at your own files](docs/phase-7/LOOK_VERSION.md) with a version that cannot change them. See the [phase tracker](docs/project/PHASE_TRACKER.md).

![The Dashboard as designed, with sample data](docs/design/mockup/pictures/03-dashboard-light.webp)

*A design picture with sample data. More in the [screen design](docs/design/SCREENS.md).*

## What it does

| Tool | Purpose |
|---|---|
| Clean up | Find caches and temporary files that apps can make again |
| Duplicates | Find files with identical contents. One copy always stays |
| Storage | Show the largest folders and files as a map and a table |
| Recycle Bin and Trash | See what waits there, put it back or delete it |
| History | See each cleaning and put its files back |

## What it will never do

- Remove anything without a preview and your confirmation.
- Touch system files, passwords, browser profiles or your documents as "junk".
- Ask for administrator rights.
- Send information about your files anywhere. See [PRIVACY.md](PRIVACY.md).
- Clean the registry, "boost" memory or frighten you with scores.

These rules are part of the [safety policy](docs/architecture/CLEANING_SAFETY_POLICY.md).

## Learn more

| | |
|---|---|
| All documents | [docs/README.md](docs/README.md) |
| Plan | [Roadmap](docs/ROADMAP.md) |
| Help | [Contributing](CONTRIBUTING.md), [code of conduct](CODE_OF_CONDUCT.md), [support](SUPPORT.md) |
| Report a safety problem | [SECURITY.md](SECURITY.md) |

## License

[MIT](LICENSE), copyright 2026 Proghive. Libraries by others keep their own licenses, see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
