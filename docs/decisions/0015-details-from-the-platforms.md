# 0015: Details that the real systems settled

**Status:** PROPOSED for approval with Phase 7

## Problem

Until Phase 6, PhClean only worked with files that it made itself. Phase 7 connects it with the real folders, the real Trash and real apps. That needs clear versions of the program, and it showed two places where the approved safety policy was too strict or not precise enough. **Points 3 and 4 change the safety policy.**

## Proposal: three versions, chosen when the program is built

| # | Version | Files | Can move or remove | For |
|---|---|---|---|---|
| 1 | Practice | Made up | Only the made-up ones | Trying every step |
| 1 | Look | Real | **Nothing.** The barrier that protects all tests is part of this program | Trying it with one's own files, without any risk |
| 1 | Full | Real | What the user confirms | The release. Until then only throwaway computers of GitHub run it, and it is not offered for download |

No setting, file or command can change the version later. Each has its own name and its own identifier, so they can be installed side by side.

## Proposal: safety

| # | Change | Why |
|---|---|---|
| 2 | A rule becomes SAFE for one system only after the test with the real app on that system. The list of proven rules is part of the tests | The policy asks for the proof. Now nobody can forget it |
| 3 | **New exception:** Snap and Flatpak keep all data of an app under `~/snap` and `~/.var/app`, which are protected as places of programs. A rule for a program that must be closed may name an exact cache folder below `~/snap/<app>/common/.cache` or `~/.var/app/<app>/cache`. Everything else there stays protected | Ubuntu installs Firefox as a Snap. Without the exception, PhClean could not clean the browser that most Ubuntu users have |
| 4 | On Windows, PhClean keeps its own notes in `%LOCALAPPDATA%\PhClean Data`. The folder `PhClean` beside it holds the program, and both are protected | The installer puts the program into `%LOCALAPPDATA%\PhClean` and may remove that folder. The notes hold the list for putting files back |
| 5 | "Delete permanently" is offered only if every selected item belongs to a SAFE rule. The choice is never remembered, the plan is made again for it, and the dialog of the system asks once more | D-1. The setting "Ask me each time" only means that neither way is chosen at first |

## Proposal: tests

| # | Change | Why |
|---|---|---|
| 6 | Real apps are tested by one Python program on GitHub's throwaway computers, `tools/test/real-apps.py` | It uses the app, cleans, compares every other file byte for byte, puts everything back, cleans again and uses the app again. Python, because a rule waits until no program named `node` runs |
| 7 | On Windows, these tests run as a new user without administrator rights | GitHub's Windows computers always have those rights, and PhClean then only looks |

## Consequences

- `docs/architecture/CLEANING_SAFETY_POLICY.md` becomes version 2.
- People can try the look version on their own computers before the first release.
- On a Mac, only one place lets the user decide what apps may read. PhClean opens it with a button and cannot change anything there itself.
