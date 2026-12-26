# Interface test report, Phase 6

**Date:** 2026-12-25 · **Phase:** 6 · All files were made up. No test looked at a real user folder.

## Questions

1. Do all 26 screens work with the real engine, with the keyboard alone, in light and dark, and in the smallest window?
2. Does the real window work on each system, and does it allow only what it should?

## How

| Test | Where | What |
|---|---|---|
| [Commands](../../../app/service/tests/commands.rs), 11 tests | Seven computers | Every command with good and strange input, against a practice computer |
| [Unit](../../../app/src/text/texts.test.ts), 9 tests | Linux | Sizes, dates, names that try to deceive, texts, arrow keys on the map |
| [Pages](../../../app/e2e/pages.spec.ts), 11 tests | Chromium 159, Linux | All pages with the real engine behind them. axe-core 4.14 on each one, in light and dark, at 1200 by 800 and 800 by 560. No page may scroll sideways |
| [Walk](../../../app/src-tauri/examples/walk.js), 24 checks | Real window, seven computers | From the first start to a cleaning and back, duplicates, storage, Trash and settings. axe-core on 23 pages. Unknown commands and the internet must be refused |

```text
cargo test -p phclean-service
npm run unit
npm run e2e
cargo run --profile checked -p phclean --example walk --features tauri/custom-protocol
```

## Results

Commit `53b9e2e`, [run 51804066541](https://github.com/jahidmunshi99/PhClean/actions/runs/51804066541). Commands, unit tests and pages: all passed.

| Computer at GitHub | Web view | Walk, 24 checks | Practice version |
|---|---|---|---|
| Windows Server 2025, x64 | WebView2 158 | Passed | Installer, 3.4 MB |
| Windows 11, ARM | WebView2 159 | Passed | Installer, 2.9 MB |
| Ubuntu 24.04 | WebKitGTK 2.52.6 | Passed | DEB, and AppImage with 80 MB |
| Ubuntu 26.04 | WebKitGTK 2.52.6 | Passed | DEB, and AppImage with 84 MB |
| macOS 15, Apple chip | WebKit 20621 | Passed | DMG, 4.3 MB |
| macOS 26 | WebKit 21624 | Passed | DMG, 4.3 MB |
| macOS 27 | WebKit 22625 | Passed | DMG, 4.3 MB |

The tests of the engine and the system tests passed again on all seven computers. GitHub cancelled some Mac jobs at first because no Mac was free. They were started again once, and all but one ran.

The speed test on macOS 26 did not run for this commit, because GitHub had no free Mac. It passed on 2026-12-26 for the last commit of the pull request, `3523b02`, [run 51908189211](https://github.com/jahidmunshi99/PhClean/actions/runs/51908189211): 1 million files in 24 to 41 s, 172 MB of memory. All 28 checks passed there, and pull request 3 was merged.

## Found and fixed

- With a refusing Trash, the choice to set files aside disappeared before the user could take it.
- After looking at a group of duplicates, the focus did not return to that group.
- Inside the map, the focus was lost when a folder was opened, so Backspace did nothing.
- Choosing a copy to keep and then the suggested one again left the group out of "Select all except one".
- A button that is off looked as if it was on while the mouse was over it.
- Settings showed the old value for a moment.
- On Windows, the first run of the walk failed at its last check. The test asked for the report of the content policy before the web view had sent it. The connection was refused in both runs.
- Asking which files can be put back could stop the engine for ever. This was a mistake in new code, found by the first test.

## Not run

- **Installing the packages.** They were built, but nobody has installed them on a clean system.
- **Nobody who does not know PhClean has tried it.** The [tasks for 3 to 5 people](../../phase-6/TRY_IT.md) are ready.
- **Screen readers.** axe-core finds only a part of the problems. NVDA, VoiceOver and Orca need a person.
- Large text and high contrast of the system. The styles for high contrast exist, but no one has looked at them.
- Real graphics cards. The computers of GitHub have none.
- Interruption: the recovery page was tested with a made-up report. The recovery itself is tested in the [engine](2026-12-25-engine.md).

## What this means

The design works as built. The [differences](../../decisions/0014-details-from-the-interface.md) wait for approval.
