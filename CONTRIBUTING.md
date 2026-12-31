# Contributing

Version 0.9.0 is a beta. The program is complete and was audited. Tests by people come before 1.0. You can try the [practice version](docs/phase-6/TRY_IT.md). See the [roadmap](docs/ROADMAP.md).

**Welcome now:** corrections to the documents, ideas, and reports about cache folders of apps you know well. Please open an issue first.

## Rules that every change follows

1. **Safety first.** The order is user safety, data integrity, reliability, privacy, performance, convenience.
2. **Only `phclean-clean` may remove, move or rename files.** Everything else reads.
3. **The default answer is refuse.** A change to the [safety policy](docs/architecture/CLEANING_SAFETY_POLICY.md) needs the owner's approval, a new policy version and a test that fails without it.
4. **No test touches real user files.** Tests work in marked temporary folders with made-up files. See the [testing strategy](docs/TESTING_STRATEGY.md).
5. **No shell commands made from text**, no administrator rights, no network calls.
6. **A new library needs a reason.** Its license must be on the [allowed list](docs/architecture/TECH_STACK.md#rules-for-dependencies).
7. **The architecture does not change silently.** A different choice needs a [decision record](docs/decisions/README.md).
8. **Say what you tested, and on which system.** "Compiles" is not "tested".

## How to send a change

1. Create a branch: `feat/…`, `fix/…` or `docs/…`.
2. Keep one purpose per pull request.
3. Add tests. A bug fix starts with a test that fails.
4. Update the documents and the [changelog](CHANGELOG.md) in the same pull request.
5. Run the [commands of the repository guide](docs/REPOSITORY.md#commands-for-the-engine) and `node tools/check-docs.mjs`.
6. Fill in the pull request form.

Commit messages say what changes and why, in the form "Add thumbnail rule for Linux".

## Adding a cleaning rule

A rule needs all of this, or it is not accepted:

- The exact folder and the app that owns it.
- A source that shows the app can recreate the files. The app's own documentation is best.
- What the user notices after cleaning.
- A test with made-up files, including files that must **not** match.

[SCANNING_AND_RULES.md](docs/architecture/SCANNING_AND_RULES.md) describes the format.

## License of contributions

By contributing you agree that your work is published under the [MIT License](LICENSE). Do not copy code or rules from projects with another license.

Everyone follows the [code of conduct](CODE_OF_CONDUCT.md). Security problems go to [SECURITY.md](SECURITY.md) and not into an issue.
