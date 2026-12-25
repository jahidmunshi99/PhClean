# Phase 3 report: documents and repository

**Status:** READY FOR REVIEW · **Date:** 2026-12-25

The project has all documents the brief asks for, a license, policies, and an automatic check that keeps the documents consistent. **There is still no app code.**

## Completed

- License, contribution guide, code of conduct, security and privacy policies, support page, changelog and license register.
- Roadmap, testing strategy, speed targets, error handling, compatibility, build and release plan, installation and troubleshooting. All mark what is only planned.
- Registers for security findings and test reports. Bugs are tracked in GitHub Issues.
- Issue forms, a pull request form, and a [guide to the repository](../REPOSITORY.md) with the purpose of each folder and setting.
- [`tools/check-docs.mjs`](../../tools/check-docs.mjs), which runs on GitHub after each change.
- Your approval of Phase 2 is recorded, and the storage design now says neutral colors.

## Remaining

Nothing in the documents. Three things need the owner, because this workspace is not allowed to change repository settings:

1. Turn on **private vulnerability reporting** in the [security settings](https://github.com/jahidmunshi99/PhClean/settings/security_analysis). It is off, and the security policy depends on it.
2. Check there that secret scanning with push protection is on. Its state could not be read.
3. Add a description and topics on the [main page](https://github.com/jahidmunshi99/PhClean), and turn the wiki off. Optional.

Protection of `main` follows in Phase 4.

## Changes to approved decisions

Approving Phase 3 approves both, unless you say otherwise.

| Change | Why |
|---|---|
| **Oxlint instead of ESLint** as the tool that finds mistakes in the interface code ([decision 0011](../decisions/0011-oxlint-instead-of-eslint.md)) | ESLint's TypeScript support does not install with TypeScript 7, which was approved in Phase 1 |
| Tools that are **never shipped** may also use the licenses BlueOak-1.0.0, PSF-2.0 and CC-BY | Some test tools use them. The rules for shipped libraries stay the same |

Lock files move from Phase 3 to Phase 4, because there is no package to lock yet.

## What was checked

| Check | Result |
|---|---|
| Documents: links, headings, required files, states, requirement IDs, generated design files | Passed |
| The check itself, with seven planted mistakes | All seven found |
| Planned Rust libraries, 433 packages, known weaknesses | None found |
| Planned interface libraries that are shipped, 26 packages, licenses | All allowed |
| Interface libraries with development tools, 176 packages, known weaknesses | None found |
| The same with WebdriverIO, 529 packages | **25 known weaknesses, 18 rated high** |

**Not checked:** outside links, a legal review of the policies, and the issue forms as shown on GitHub. No app test exists.

## Failed and fixed

| Problem | Treatment |
|---|---|
| ESLint could not be installed with the approved versions | Oxlint proposed |
| WebdriverIO, a test tool, brings packages with known weaknesses | Open as [SF-02](../project/SECURITY_FINDINGS.md). It is never shipped, gets its own folder, and is checked again before Phase 6 |
| The storage design contradicted the approved screens | Corrected |
| GitHub refused changes to repository settings | Listed above for the owner |

## Risks that remain

The [register](../project/RISK_REGISTER.md) has one new risk, R-29, about test tools with known weaknesses. The largest open ones are still the same: a wrong file could be removed (Phase 4 and 5 tests), Trash behavior on real systems (P4-02), and unsigned packages (decision before Phase 9).

## Documents updated

README, tracker, risk register, decisions, technology, storage design, and the status of the Phase 2 documents. The [list of documents](../README.md) shows everything.

## Approval needed

1. Phase 3 with the two changes above.
2. **Which computers can you test on?** Windows 11, a Mac (and which chip), or Linux with a desktop. Without one, results for that system come only from GitHub's automatic computers and are marked that way.

## Recommended next step

**Phase 4, proof of concept.** Small test programs answer the [12 open questions](../architecture/ARCHITECTURE.md#phase-4-checks), starting with the safe opening of files, the Trash and the packages. They work only on made-up files in marked folders, never on personal files. The phase ends with a report and does not build the app.
