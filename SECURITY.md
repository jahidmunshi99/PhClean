# Security

PhClean removes files. A mistake in it can cost someone their data, so safety problems are treated like security problems.

> There is no release yet. Until then this page covers the versions for trying, the code and the documents.

## Report a problem privately

Use **Report a vulnerability** on the [Security tab](https://github.com/jahidmunshi99/PhClean/security). Please do not open a public issue. If the button is missing, open an issue that says only that you found a safety problem, without any details, and the owner will arrange a private way.

Say what you did, what happened, which version and which system. Use made-up files to show it. Never send private files or real folder lists.

| Step | Goal |
|---|---|
| First answer | Within 7 days |
| Decision if it is a problem | Within 14 days |
| Fix for a critical problem | As soon as possible, before any other work |

These are goals of a small project and not a guarantee. Reporters are named in the release notes if they wish.

## What counts

- PhClean removes, moves or offers something that the [safety policy](docs/architecture/CLEANING_SAFETY_POLICY.md) protects.
- A file is deleted permanently although the user chose the Trash.
- A link, junction or changed file leads PhClean to a different file.
- The interface can make the engine do something the user did not confirm.
- "Put back" overwrites something, or writes to a wrong place.
- Data leaves the computer, or reports show more than the user agreed to.
- A download from the releases page could come from somewhere other than this repository.

**Does not count:** another harmful program that already runs with the same rights. It can delete files without PhClean.

## Supported versions

Only the newest release gets fixes. No release exists yet.

The design is in [SECURITY_ARCHITECTURE.md](docs/architecture/SECURITY_ARCHITECTURE.md), known findings are in the [register](docs/project/SECURITY_FINDINGS.md).
