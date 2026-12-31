# Outstanding issues

What is not done or not known, on 2026-12-31. Known mistakes are in [BUGS.md](BUGS.md), dangers in the [risk register](RISK_REGISTER.md).

## Only a person or a real computer can close these

| ID | Open point | Who | Needed before 1.0 |
|---|---|---|---|
| O-01 | The [look version](../phase-7/LOOK_VERSION.md) on a real Windows 11 computer. It cannot change a file | Owner | **Yes** |
| O-02 | The same on a real Mac, above all with macOS 27.3 and its new access rules (R-11) | Owner | **Yes** |
| O-03 | 3 to 5 people try seven tasks with the [practice version](../phase-6/TRY_IT.md) (R-27) | Owner, testers | **Yes**, a condition of Phase 6 |
| O-04 | A Linux computer with a real graphics card (R-13) | Somebody with Linux | Advised. Otherwise the release notes say it |
| O-05 | Screen readers: NVDA, VoiceOver, Orca (R-28) | A person who uses one | Advised. Otherwise the release notes say it |
| O-06 | A hard disk, a USB drive, OneDrive and iCloud, Windows 10 | Anybody who has one | No. Listed as not tested |
| O-07 | The rule for thumbnails on Windows. The files appear only when a person uses Explorer | Owner | No. It stays "Check first" |
| O-08 | The warnings of Windows and macOS after a real download | Owner, with the look version | Advised |

## Only the owner can decide or switch these

| ID | Open point | Needed before 1.0 |
|---|---|---|
| O-09 | Switch on private vulnerability reporting in the [settings](https://github.com/jahidmunshi99/PhClean/settings/security_analysis). [SECURITY.md](../../SECURITY.md) depends on it | **Yes** |
| O-10 | Protect `main` in the [settings](https://github.com/jahidmunshi99/PhClean/settings/branches) | **Yes** |
| O-11 | How 1.0 is signed (D-8). It is prepared without a paid signature | **Yes** |
| O-12 | Change PhUninstaller's cleanup plan to match D-2. It is another repository | No |
| O-13 | Delete three old branches: `feat/windows-speed`, `feat/phase-4-mac27`, `tmp/linux-browsers` | No |

## Known limits of 1.0

| ID | Limit |
|---|---|
| L-01 | A program outside of the usual folders, such as a game in `D:\Games`, looks like any other folder. Its files can be picked in Duplicates and Large files, and go only to the Trash. The folder can be excluded |
| L-02 | A file that a program opens and closes again can be missed by the check for files in use (R-12). It can be put back from the Trash |
| L-03 | On Linux without `openat2` (older than 5.6), and on exFAT and FAT32 with macOS, PhClean cannot clean |
| L-04 | Nobody is told about a new version ([decision 0016](../decisions/0016-details-from-the-packages.md)) |
| L-05 | The last two steps of a release, the proof of origin and the draft, run for the first time with the first tag |
