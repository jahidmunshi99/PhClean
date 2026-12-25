# Changelog

All notable changes are listed here, newest first. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Releases will use [Semantic Versioning](https://semver.org/).

## Unreleased

There is no release. The project is in planning.

### Added

- Phase 4: test programs for safe moves, the Trash, speed, recovery and packages, an automatic check of licenses and known weaknesses, and the [test report](docs/project/test-reports/2026-12-25-proof-of-concept.md).
- Phase 3: license, policies, contribution guide, testing strategy, roadmap, build and release plan, registers, issue forms and an automatic check of the documents.
- Phase 2: design of all 26 screens in light and dark, design system, interaction rules, clickable mockup.
- Phase 1: architecture, safety policy version 1, ten decision records, traceability matrix.
- Phase 0: research, 75 requirements, risk register.

### Changed

- The storage map uses neutral colors and one color for areas that can be cleaned, instead of a color for each kind of file. Approved with Phase 2.
- Oxlint is proposed instead of ESLint, because ESLint's TypeScript support does not work with TypeScript 7. See [decision 0011](docs/decisions/0011-oxlint-instead-of-eslint.md).
