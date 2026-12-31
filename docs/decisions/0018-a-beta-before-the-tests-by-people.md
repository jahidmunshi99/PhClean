# 0018: A beta before the tests by people

**Status:** APPROVED by the owner, 2026-12-31

## Problem

The full version was offered to nobody until people had tried PhClean on their own computers. These tests are slow to start, and the owner wants everybody to be able to download and install PhClean.

## Decision

Version 0.9.0 is published as a **beta**, before the tests O-01 to O-03 in the [open points](../project/OUTSTANDING.md) are done. Version 1.0 still waits for them and for its own approval.

| Point | How |
|---|---|
| Honest | The release, the README and the installation guide say beta, no signature, and what was not tested |
| Name | Versions below 1.0 are marked as a pre-release on GitHub |
| Files | Names without a version number, for example `PhClean-Setup-Windows-x64.exe` |
| Safety | Nothing in the program changes. Every rule of the safety policy applies, and the Trash stays the choice at first |

## Danger that remains

A mistake that only shows on real computers would now meet real files. What limits it: preview and confirmation, the Trash first, History that puts files back, no administrator rights, and the option to [withdraw a release](../BUILD_AND_RELEASE.md#if-a-release-is-bad).
