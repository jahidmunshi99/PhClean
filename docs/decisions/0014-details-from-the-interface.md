# 0014: Details that the interface settled

**Status:** PROPOSED with Phase 6, 2026-12-25

## Problem

While the interface was built and tested, some planned tools turned out to be more than the app needs, one planned test tool still brings known weaknesses ([SF-02](../project/SECURITY_FINDINGS.md)), and some points of the design were open. Nothing here changes the safety policy.

## Proposal: tools

| # | Planned | Built | Why |
|---|---|---|---|
| 1 | Tailwind CSS | The style sheet of the approved mockup, as plain CSS | The approved design already is a style sheet. A second description of it could only differ |
| 2 | Zustand | About 20 lines on top of React's own store function | One store, no further needs |
| 3 | React Aria Components | The dialogs, lists and check boxes that the system's web view brings | They bring keyboard and screen reader behavior by themselves. Only the map and the tabs needed own arrow keys |
| 4 | WebdriverIO for the whole app | Playwright with the real engine behind the page, and an own test program that walks through the real window on each system | WebdriverIO brings 25 known weaknesses. The own program also checks each page with axe in WebView2, WKWebView and WebKitGTK |

The first three save three libraries that would be shipped.

## Proposal: behavior

| # | Change | Why |
|---|---|---|
| 5 | The commands are in their own package, `app/service`, apart from the window | They can be tested without a window |
| 6 | The interface asks for the progress five times a second, instead of receiving events | One direction only. The window needs no right to receive anything |
| 7 | More and smaller commands than planned, 40 in all, listed in [DATA_MODEL](../architecture/DATA_MODEL.md#commands). None accepts a path | Each has one job and one kind of answer |
| 8 | "Show in folder" starts the file manager of the system: Explorer, Finder, or `xdg-open`. This is the only place that starts another program, always with a fixed program and one path, without a shell | The design asks for the button. The libraries for it bring unmaintained packages (SF-01) |
| 9 | Until Phase 7, only a **practice version** exists. It makes its own files, refuses every folder outside of them, and removes them when it closes | People can try everything without any risk |
| 10 | History is kept for 90 days at first, as the design says. The engine used 365 | The documents and the engine differed |
| 11 | The map shows one level at a time | Areas inside areas are too small to press or read |
| 12 | Removing an exclusion asks first. The design had an Undo | One way to confirm everywhere |

## Left out for now

| Part of the design | When |
|---|---|
| Check for updates, on the welcome, Privacy and About pages | Phase 9, together with the releases |
| Logs, and saving them for a report | Phase 8. No logs are written yet, and the Privacy page says so |
| "Ask me each time" and "Delete permanently" | Phase 7, when the first rule is proven with its real app |
| "Skip temporary files newer than" | Not planned. The age is part of each rule, so nobody can set it too low |
| Filter on the Recycle Bin page, copying the details on the About page | Phase 7, if people miss them in the tests |
| Choosing a closed folder again on a Mac | Phase 7, on a real Mac |
| The full list of licenses inside the app | Phase 9, with the first release |

## Consequences

- The shipped interface uses seven libraries of others. The [stack](../architecture/TECH_STACK.md) and the [licenses](../../THIRD_PARTY_LICENSES.md) name them.
- SF-02 can be closed.
