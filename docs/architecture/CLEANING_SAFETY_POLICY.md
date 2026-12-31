# Cleaning safety policy

**Status:** version 3 PROPOSED on 2026-12-31. The owner approved version 1 on 2026-12-25 and version 2 on 2026-12-26 · **Policy version:** 3 · **Date:** 2026-12-31

> Version 3 is stricter in one point: [places of apps](#places-of-apps) are closed for duplicates and large files too. Nothing became looser. Proposed in [decision 0017](../decisions/0017-details-from-the-audit.md).

> Version 2 adds [the exception for packed apps](#the-exception-for-packed-apps) and the folder of PhClean's notes on Windows. Both were approved on 2026-12-26 with [decision 0015](../decisions/0015-details-from-the-platforms.md).

**The default answer is refuse.** An item can be removed only if a tool is allowed to touch that kind of place and no protection applies. This file is the single written source. `phclean-safety` implements it, and tests compare the two.

## How a decision is made

```mermaid
flowchart TB
  A["Item, opened without following links"] --> B{"Regular file or link itself,<br/>local volume, one clear place?"}
  B -->|no| R["REFUSED with reason"]
  B -->|yes| C{"In, or parent of,<br/>an always protected place?"}
  C -->|yes| R
  C -->|no| D{"In a personal or project place?"}
  D -->|yes| E{"Does this tool have<br/>an exception?"}
  E -->|no| R
  E -->|yes| P
  D -->|no| P{"Picked by the user,<br/>in a place of an app?"}
  P -->|yes| R
  P -->|no| F{"Named rule matches,<br/>or picked by the user in<br/>duplicates or large files?"}
  F -->|no| R
  F -->|yes| G{"Same identity, size, time?<br/>Not in use?"}
  G -->|no| R
  G -->|yes| OK["ALLOWED for this item, now"]
```

The decision runs when a plan is made and again immediately before each item is moved (SAF-04). Only the second one counts.

**Places are compared by identity, not by text.** For each item, the policy walks up through the parent folders and compares each folder's system identity with the protected ones. Different spelling, upper and lower case, short Windows names or macOS firmlinks cannot get around it. Text rules run as a second, independent check.

## Always protected (class PROTECTED)

No tool, setting or confirmation can remove these.

| Group | Windows | macOS | Linux |
|---|---|---|---|
| System | Windows folder including `WinSxS`, `Installer`, `System32`; boot and recovery partitions; `System Volume Information` | `/System`, `/usr`, `/bin`, `/sbin`, `/Library`, `/private/var` except the user's own temporary folder | `/boot`, `/etc`, `/usr`, `/bin`, `/sbin`, `/lib*`, `/var`, `/dev`, `/proc`, `/sys`, `/run`, `/opt`, `/snap` |
| Programs | `Program Files`, `Program Files (x86)`, `WindowsApps` | `/Applications`, `~/Applications` | Package folders, `~/.local/bin`, Flatpak and Snap data |
| Credentials | Credential Manager, `Protect`, `.ssh`, `.gnupg` | Keychains, `.ssh`, `.gnupg` | Keyrings, `.ssh`, `.gnupg`, password stores |
| Browser and mail profiles | Whole profile folders | Whole profile folders | Whole profile folders |
| Other people | Every other user's folder | Same | Same |
| Containers | Drive roots, mount points, the home folder itself, and every folder named in this policy | Same | Same |
| PhClean | Its own database and staging folder in `%LOCALAPPDATA%\PhClean Data`, and its program | Same | Same |

`/tmp` and `/var/tmp` on Linux and the Windows temporary folder of the current user are not in this list. Rules may name them.

Administrator-owned places are refused in 1.0 even when they would be safe (D-4).

### The exception for browser caches

On Windows, browsers keep the cache inside the profile folder. A browser rule may therefore name exact cache folders inside a profile. The exception is valid only if all of these are true:

1. The rule names the folder exactly. No pattern for the cache folder's own name.
2. The browser is not running.
3. The folder's parent looks like a real profile (`requires`).
4. No database or settings file with a known sensitive name is among the candidates: `Cookies`, `Login Data`, `History`, `Bookmarks`, `Web Data`, `Preferences`, `Sessions`, `places.sqlite`, `logins.json`, `key4.db`, `cookies.sqlite`.

If point 4 is ever true, the whole rule stops for that profile and an error is reported.

### The exception for packed apps

Snap and Flatpak keep everything of an app in one folder below `~/snap` or `~/.var/app`. Those places are protected. A rule may name a cache folder there only if all of these are true:

1. The folder is below `~/snap/<app>/common/.cache` or `~/.var/app/<app>/cache`, and its path contains one of the known names of cache folders, such as `Cache` or `cache2`.
2. The rule names programs that must be closed, and none of them is running.
3. No file with a sensitive name is among the candidates, as above.

Settings, profiles and documents of packed apps stay protected for every tool.

## Personal places

Documents, Desktop, Downloads, Pictures, Music, Videos, and cloud folders such as OneDrive, iCloud Drive and Dropbox. The system is asked where they are, so moved folders are found.

| Tool | Allowed |
|---|---|
| Junk and cache cleaner | Never |
| Duplicates, large files | Single files the user selected, only to the Trash (D-7) |

## Places of apps

An app keeps settings, databases and parts of itself in folders of its own. Two equal files there are not one too many: each app looks for its own. A photo library or a virtual machine looks like a large file or like many single files, but only its app may change it.

| Place | Windows | macOS | Linux |
|---|---|---|---|
| Folders of apps | `AppData` | `~/Library` | `~/.config`, `~/.local/share`, `~/.cache`, `~/.local/state` |
| Hidden files and folders directly in the home folder, such as `.vscode`, and `NTUSER.DAT` | Yes | Yes | Yes |
| Folders that the system shows as one file: `.app`, `.photoslibrary`, `.fcpbundle`, `.lrdata`, `.utm` and similar | Yes | Yes | Yes |

| Tool | Allowed |
|---|---|
| Junk and cache cleaner | Only what a rule names, as before |
| Duplicates, large files | Shown, not selectable |

Personal and temporary folders inside such a place stay open, for example iCloud Drive in `~/Library`.

**The limit of this rule:** a program that was installed outside of the usual folders, for example a game in `D:\Games`, looks like any other folder. PhClean cannot know it. The files go only to the Trash, the preview names each one, and the folder can be excluded.

## Project places

A folder counts as a project if it, or a parent up to the home folder, contains one of these: `.git`, `.hg`, `.svn`, `package.json`, `Cargo.toml`, `pyproject.toml`, `go.mod`, `pom.xml`, `build.gradle`, `*.sln`, `*.xcodeproj`, `CMakeLists.txt`.

| Tool | Allowed |
|---|---|
| Junk and cache cleaner | Never |
| Duplicates, large files | Shown, not selectable |

Two limits keep this rule useful:

- Markers directly in the home folder are ignored. Some people keep `.git` or `package.json` there, and nothing could ever be cleaned otherwise.
- For a cleaning rule, the search starts at the parent of the rule's own folder. Caches often contain copies of other people's projects, and those do not make the cache a project.

## What each class allows

| Class | Selected at first | Trash | Permanent deletion |
|---|---|---|---|
| SAFE | Yes | Yes | Offered, never preselected (D-1) |
| REVIEW | No | Yes | No |
| RESTRICTED | No | No, shown with an explanation | No |
| PROTECTED | Never | Never | Never |

**A class is never enough on its own** (SAF-14). A SAFE item still passes every check above.

## Always refused, whatever the place

- Anything that is not a regular file, or a link treated as a link: devices, sockets, pipes, mounts.
- Items on network volumes and read-only volumes.
- Cloud-only files.
- Names the system cannot address clearly, such as Windows names ending in a dot or space, device names and alternate streams.
- Everything, if PhClean was started as administrator or root. The app then only analyzes and says why.

## Changing this policy

A change needs the owner's approval, a new policy version, tests that fail without it, and an entry in the changelog. Making the policy looser also needs a decision record.
