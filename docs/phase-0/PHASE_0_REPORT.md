# PhClean Phase 0 report: research and feasibility

**Status:** APPROVED by the owner on 2026-12-25 with all recommendations (D-1 to D-8). This report is kept as it was approved. Later documents replace its architecture sketch.

## Summary

**PhClean is feasible on Windows, macOS and Linux with free tools.** The hard part is not finding files. It is removing them safely on three systems that behave differently.

Five findings shape the project:

1. **Moving files to the Trash does not free space.** The brief asks for the Trash by default and for "space recovered". Both are possible only if the app explains the second step, or offers permanent deletion for caches. This needs a decision.
2. **Apple changed the access rules this month.** Since macOS 27.3, users grant an app specific folders by default instead of the whole disk, and the app cannot check what was granted. A Mac cleaner sees less than it used to.
3. **The usual Rust library for the Trash was retired on 13 December 2026.** Its last notes describe earlier Windows versions that could delete files permanently. PhClean needs its own small, heavily tested Trash module.
4. **PhUninstaller already plans a Cleanup screen** with caches, logs, temporary files and developer output. Without a decision, the same feature gets built twice.
5. **Recommended technology: Tauri 2 with a Rust engine.** Avalonia is the fallback if the Linux interface fails its test in Phase 4.

### How to read the labels

| Label | Meaning |
|---|---|
| **[F]** | Verified fact. A source was opened, or it was measured for this report |
| **[R]** | Technical recommendation |
| **[A]** | Assumption or general knowledge, not checked for this report |
| **[Q]** | Unresolved. Needs a test or a decision |

### What was inspected

- **[F]** The PhClean repository was empty on 2026-12-25. No existing work was at risk.
- **[F]** The public PhUninstaller repository holds planning documents and no application code. It was only read.
- **[F]** The work environment is Linux with Rust 1.100, Node.js 22 and CMake. It has no Windows or macOS, so nothing in this report was tested on those systems.

## A. Product vision and scope

PhClean helps people see what fills their disk and remove what they do not need, without risking files that matter. Every removal follows the same path: scan, analyze, explain, preview, approve, clean, verify.

**In scope for 1.0 [R]:** dashboard, junk cleaner, cache cleaner, exact duplicates, storage analyzer with treemap, large files, Trash manager, history, exclusions, settings.

**Later [R]:** similar images and videos, installer leftovers, cleaning that needs administrator rights.

**Out of scope [R]:** registry cleaning, "boosting", malware scanning, uninstalling apps, secure wiping, automatic cleaning.

The exclusions protect users and the product's reputation. **[F]** Microsoft treats software as unwanted when it makes [exaggerated claims about a device's health](https://learn.microsoft.com/en-us/defender-xdr/criteria), and requires cleaners to give [details instead of vague error counts](https://www.microsoft.com/en-us/security/blog/2018/01/30/protecting-customers-from-being-intimidated-into-making-an-unnecessary-purchase/). For the same reason, "System Health" should show plain facts and no score.

## B. Functional requirements

The full list with IDs is in [REQUIREMENTS.md](../REQUIREMENTS.md).

| Module | IDs | Point to know |
|---|---|---|
| Dashboard | DSH-01 to 05 | Results always carry the date of the scan |
| Junk cleaner | JNK-01 to 07 | Only named rules find candidates |
| Cache cleaner | CCH-01 to 06 | Exact folder names, running apps skipped |
| Duplicate finder | DUP-01 to 12 | One verified copy always stays |
| Storage analyzer | STO-01 to 06 | Treemap plus an accessible table |
| Large files | LRG-01 to 03 | Never called junk |
| Trash manager | TRS-01 to 04 | Restore is limited on macOS |
| History and settings | HIS, SET | No setting can switch off safety |

## C. Non-functional requirements

There are 14 safety requirements (SAF) and 12 quality requirements (NFR) in the same document. The performance numbers are proposed targets that Phase 4 must confirm.

The main ones: scan 1 million files in under 60 seconds on an SSD, stay under 500 MB of memory, cancel within 1 second, no telemetry, WCAG 2.2 AA contrast and full keyboard use.

## D. Existing solutions

| Product | Platforms | License | Strength | What PhClean learns |
|---|---|---|---|---|
| [BleachBit 6.0.6](https://www.omgubuntu.co.uk/2026/10/bleachbit-606-update-speed-boost) | Windows, Linux, macOS in progress | [GPLv3](https://www.helpnetsecurity.com/2026/04/28/bleachbit-6-0-0-open-source-privacy-tool/) | Many cleaning rules, expert mode | Hide risky options until asked |
| [Czkawka and Krokiet 12](https://github.com/qarmin/czkawka) | Windows, macOS, Linux | MIT core, GPL-3.0 interface | Fast duplicate search in Rust | Its MIT core is a useful reference |
| [Mole](https://github.com/tw93/Mole) | macOS, with Windows and Linux command lines | GPL-3.0 | Dry run, protected paths, log | Its `clean` command deletes permanently |
| [CCleaner](https://cleanmymac.com/blog/ccleaner-for-mac-review) (described by a competitor) | Windows, macOS | Commercial | Well known | Duplicate finder is a paid feature on the Mac |
| [Microsoft PC Manager](https://www.ghacks.net/2024/02/08/microsoft-pc-manager-is-now-available-on-the-microsoft-store-for-windows-10-and-11/) | Windows | Free | Made by Microsoft | The free baseline on Windows |
| [Storage Sense](https://support.microsoft.com/kb/5000679) | Windows | Built in | Automatic, system drive only | Link to it for system files |
| [WizTree and WinDirStat](https://windowsreport.com/wiztree-vs-windirstat/) | Windows | WizTree is paid for business use, WinDirStat is free | Very fast NTFS scan | The fast scan needs administrator rights |
| [Stacer](https://github.com/oguzhaninan/Stacer) | Linux | GPL-3.0 | Friendly interface | Abandoned by its author |

**[R] The gap.** None of the products reviewed combines cleaning, exact duplicates and storage analysis on all three systems with an MIT license, a preview with reasons, and an undo path. That combination is PhClean's place. This is a judgement from nine products, not a full market study.

**[R] License rule.** Ideas from GPL projects can be studied. Their code and rule files must not be copied into an MIT project.

## E. Technology stack

### Comparison

| | Tauri 2 and Rust | Electron | Qt 6 | Avalonia 12 | Slint and Rust |
|---|---|---|---|---|---|
| Native file access | Direct | Needs native modules **[A]** | Direct | Through .NET bindings **[A]** | Direct |
| Memory safety of the engine | Strong | Mixed | Weak in C++ | Strong | Strong |
| App size and memory | Small | Large | Medium **[A]** | Medium **[A]** | Small **[A]** |
| Same look on all systems | No, three web engines | Yes | Yes | Yes | Yes |
| Accessibility | From the web engine | From Chromium | Mature **[A]** | [Full on all three, says its documentation](https://docs.avaloniaui.net/docs/app-development/accessibility) | Less proven **[A]** |
| Treemap and rich screens | Strong web tools | Strong web tools | Good | Good | More own work |
| Update burden | Moderate | [New major version every 8 weeks, three supported](https://electronjs.org/docs/latest/tutorial/electron-timelines) | Low | Moderate | Moderate |
| License | MIT or Apache-2.0 | MIT | [LGPL duties, some parts GPL](https://www.qt.io/development/open-source-lgpl-obligations?hsLang=en) | [MIT](https://github.com/AvaloniaUI/Avalonia) | [GPL, paid, or free with a visible credit](https://raw.githubusercontent.com/slint-ui/slint/HEAD/LICENSE.md) |
| Main weakness | Linux web view | Size and attack surface | C++ and license duties | Second language for system code | Fewer ready controls |

**[F] One published measurement** on a MacBook found [8.6 MiB against 244 MiB](https://dev.to/gethopp/tauri-vs-electron-performance-bundle-size-and-the-real-trade-offs-1el4) for the app, and 172 MB against 409 MB of memory with six windows, for Tauri and Electron. It was a single run by one author.

### Recommendation

**[R] Tauri 2, a Rust engine, and a React interface in TypeScript.**

- The dangerous work stays in one memory-safe language, close to the system's own calls.
- The engine is a separate library with no Tauri code. It can be tested alone, and the interface can be replaced.
- The interface can be limited to a short list of commands.
- PhUninstaller proposes Tauri 2, Rust and React too, so knowledge and components can be shared.

PhUninstaller proposes JavaScript with JSDoc types. PhClean's brief asks for strong typing, so TypeScript is recommended here. Phase 1 settles this.

### What speaks against it

- **[F]** On Linux, Tauri uses WebKitGTK. Tauri documents [blank windows, flicker and slow canvas drawing](https://v2.tauri.app/develop/debug/linux-graphics/), mostly with NVIDIA graphics.
- **[F]** [Tauri 2.13](https://v2.tauri.app/blog/tauri-2.13/) is current (7 December 2026). A Tauri 3 alpha already exists.
- **[R]** Phase 4 tests a treemap on Linux with NVIDIA, AMD and Intel graphics. If it fails, Avalonia is the fallback. The decision is made then, not after the interface is built.

### Other technical recommendations

| Topic | Recommendation | Reason |
|---|---|---|
| Trash | Own small module | **[F]** The `trash` library is [unmaintained since 13 December 2026](https://github.com/Byron/trash-rs) |
| Hash | BLAKE3, then a byte comparison before removal | **[F]** About 3.7 times faster than SHA-256 here, see section H |
| History | Local journal plus a small local database | Survives a crash and can be searched. Phase 1 decides the format |
| Cleaning rules | Data files with tests, shipped with the app | Can be reviewed. Not downloaded at run time |

## F. Cross-platform feasibility

| Feature | Windows | macOS | Linux |
|---|---|---|---|
| Disk and folder sizes | Yes | Yes, with gaps where access is missing | Yes |
| User temp, logs, crash files | Yes | Yes, partly | Yes |
| Browser cache | Yes, with special care | Yes, if access is granted | Yes |
| Exact duplicates | Yes | Yes | Yes |
| Move to Trash | Yes | Yes | Yes |
| List the Trash | Yes | **[Q]** May need access | Yes |
| Restore from the Trash | Yes | Only items PhClean moved | Yes |
| Find programs using a file | [Restart Manager](https://learn.microsoft.com/windows/win32/api/restartmanager/nf-restartmanager-rmgetlist) | **[Q]** To be tested | Own programs only **[A]** |
| System caches | Needs administrator rights | Mostly protected | Needs administrator rights |

### Windows

- **[F]** Chromium browsers keep the [cache inside the profile folder](https://chromium.googlesource.com/chromium/src/+/master/docs/user_data_dir.md) on Windows. The same folder holds passwords and history **[A]**. The brief protects browser profiles, so this needs a narrow exception for exactly named cache folders.
- **[F]** Microsoft warns that deleting from [WinSxS](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder) can stop Windows from starting. PhClean never touches it.
- **[F]** Cloud files that are not on the disk carry a [marker](https://learn.microsoft.com/en-us/windows-hardware/drivers/ifs/placeholders_guidance). Reading them downloads the content. PhClean must check the marker first.
- **[F]** Windows 10 left support on 14 October 2025. Free consumer security updates run until [12 October 2027](https://bleepingcomputer.com/news/microsoft/microsoft-quietly-extends-free-windows-10-esu-support-to-october-2027).

### macOS

- **[F]** Since [macOS 27.3](https://mjtsai.com/blog/2026/11/17/full-disk-access-in-macos-27-3/), "Choose Folders" is the default instead of full access. Users cannot pick the whole `Library` folder. Apps cannot tell the system which folders they need or detect which were granted.
- **[F]** Apple still names [disk cleaners](https://support.apple.com/149699) among apps that may ask for full access, but the user must confirm each kind of data and enter a password.
- **[F]** Apple engineers say there is [no supported way to detect Full Disk Access](https://developer.apple.com/forums/thread/841091).
- **[R]** Design for partial access. Show "not visible to PhClean" as its own area in every total. Never push users toward full access.
- **[F]** No public call for "Put Back" was found. An Apple engineer describes [unreliable results](https://developer.apple.com/forums/thread/773997). PhClean must store where each item went.
- **[F]** macOS 27 [does not run on Intel Macs](https://macrumors.com/2026/06/08/will-my-mac-run-macos-27). macOS 26 is their last version.

### Linux

- **[F]** The [Trash specification](https://specifications.freedesktop.org/trash/1.0) is public and complete. It has strict checks for links and permissions on shared drives.
- **[F]** systemd already removes old files from [`/tmp` after 10 days and `/var/tmp` after 30](https://systemd.io/TEMPORARY_DIRECTORIES/), and skips locked ones. PhClean should follow the same signals.
- **[F]** [`~/.cache`](https://specifications.freedesktop.org/basedir/0.7/) is defined as non-essential data. **[A]** Some apps still keep important files there, so each app needs its own rule.

### Automatic testing

- **[F]** GitHub's [standard runners are free for public repositories](https://docs.github.com/en/actions/reference/runners/github-hosted-runners): Windows Server, Windows 11 on ARM, macOS on Intel and Apple silicon, and Ubuntu 22.04 to 26.04.
- **[F]** There is no Windows 10 runner. Intel Mac runners [end in fall 2027](https://github.blog/changelog/2025-09-19-github-actions-macos-13-runner-image-is-closing-down/).
- **[R]** Windows 10 and Intel Mac become a second support tier, tested by hand.

## G. Security and data-loss risks

The [risk register](../project/RISK_REGISTER.md) lists 23 risks. Six are Critical because a user could lose files.

### Mature projects have made these mistakes

| What happened | Lesson |
|---|---|
| **[F]** BleachBit followed links [out of the Recycle Bin](https://www.helpnetsecurity.com/2026/04/28/bleachbit-6-0-0-open-source-privacy-tool/) until 6.0.0 | Never follow links during removal |
| **[F]** BleachBit 6.0.4 added a refusal to shred the working folder when given [an empty path, `.` or `..`](https://www.bleachbit.org/news/bleachbit-604) | Reject unclear paths at the door |
| **[F]** The `trash` library could [delete permanently and report success](https://github.com/Byron/trash-rs/blob/master/CHANGELOG.md) on Windows network shares | Use calls that recycle or fail |
| **[F]** Rust's own folder removal had a [race with links](https://openwall.com/lists/oss-security/2022/01/20/1) before 1.58.1 | Check the item, not only the path |
| **[F]** CCleaner 5.33 was [infected at the source](https://www.zscaler.com/blogs/security-research/ccleaner-compromise-yet-another-software-supply-chain-attack) in 2017, signed with a valid certificate, and downloaded about 700,000 times | Protect the build, not only the code |

### Layers of protection [R]

1. Rules name what may be cleaned. Everything else is refused.
2. The user sees every item with its reason.
3. The engine keeps the plan. The interface can send only item IDs.
4. Policy and file identity are checked again immediately before each removal.
5. A journal entry is written first. The item goes to the Trash.
6. The result is verified and shown, including what failed.

### Limits that no design removes

- The systems' Trash functions work with paths. A very small gap remains between the last check and the move. PhClean can check afterwards that the right item arrived, and it never works with administrator rights. **[R]**
- Linux gives strong protection with [`openat2`](https://www.man7.org/linux/man-pages/man2/openat2.2.html) (kernel 5.6 or later). Equal protection on Windows and macOS must be shown in Phase 4. **[Q]**
- After permanent deletion on an SSD or an encrypted disk, nobody can promise that files are recoverable or unrecoverable. The app must say so. **[A]**

## H. Performance

**[F] Measured for this report** in a Linux virtual machine with 4 cores and a 2.1 GHz server processor:

| Test | Result |
|---|---|
| SHA-256, one thread | 1.2 to 1.4 GiB per second |
| BLAKE3, one thread | 4.6 to 5.0 GiB per second |
| BLAKE3, four cores | 9.8 to 11.5 GiB per second |
| Reading metadata of 500,000 empty files, cache cleared | 1.9 seconds |
| The same, second time | 0.9 seconds |

These numbers show that hashing speed is not the bottleneck and that a million files is a normal workload. They do **not** predict Windows, macOS, hard disks or real folders. The files were empty and the disk was virtual.

### Approach [R]

- Read metadata first. Only files with equal sizes are opened.
- Compare a small part before reading whole files.
- Limit parallel reads by type of disk. A hard disk gets slower with many readers.
- Send progress to the interface in small batches. Draw only visible rows and treemap areas.
- Use ordinary system calls. The fastest Windows method [needs administrator rights](https://windowsreport.com/wiztree-vs-windirstat/) and is not worth that risk.

### Free space is harder than it looks

**[F]** On a Mac, deleting a file [may free nothing](https://eclecticlight.co/2026/11/16/when-deleting-files-may-disappoint/) because of clones, snapshots or links. Similar effects exist on other systems. **[A]** PhClean therefore shows an estimate first and the measured change afterwards.

## I. Proposed architecture

This is an overview. Phase 1 designs it in detail.

```text
Interface (React, no file access)
        |  commands with IDs only
Application layer (Tauri): jobs, progress, settings
        |
Engine (Rust library, no interface code)
   scan  |  classify  |  duplicates  |  storage analysis
        |
Safety policy  ->  Plan store  ->  Cleaner and journal
        |
Platform layer:  Windows  |  macOS  |  Linux
   volumes, file identity, Trash, locks, known folders
```

| Module | Job | May remove files |
|---|---|---|
| `phclean-core` | Scan, rules, duplicates, sizes, reports | No |
| `phclean-safety` | Protected paths and the final check | No, it only refuses |
| `phclean-clean` | Plans, removal, journal, restore | **Yes, the only one** |
| `phclean-platform` | System calls behind one interface | Only when called by the cleaner |
| `app` | Window, commands, interface | No |

The brief suggests ten layers. They all exist here as modules, but as five packages, to keep the project small enough to maintain. **[R]**

**Quarantine.** The Trash is the main undo path. A quarantine is used only where a volume has no Trash, and only after the user agrees, because it also uses space. **[R]**

## J. Proposed screens

All 26 screens from the brief are kept. Several are states of one place, which makes the app easier to learn.

| Place in the app | Screens from the brief |
|---|---|
| First start | 1 Welcome, 2 Onboarding |
| Dashboard | 3 Dashboard, 4 Quick Scan, 5 Deep Scan |
| Scan flow | 6 Progress, 7 Results |
| Clean | 8 Junk Cleaner, 9 Cache Cleaner |
| Duplicates | 10 Finder, 11 Comparison |
| Storage | 12 Analyzer, 13 Treemap, 14 Large Files |
| Trash | 15 Recycle Bin Manager |
| Cleaning flow | 16 Preview, 17 Confirmation, 18 Progress, 19 Results |
| History | 20 Cleaning History |
| Settings | 21 Exclusions, 22 Settings, 23 Privacy, 24 Permissions, 25 About |
| Everywhere | 26 Error and recovery states |

The cleaning flow is one shared sequence for every tool, so there is only one place where a removal can be confirmed.

## K. Proposed repository structure

```text
PhClean/
  README.md  LICENSE  SECURITY.md  ...   files people expect at the top
  app/                     interface and Tauri shell
  crates/
    phclean-core/
    phclean-safety/
    phclean-clean/
    phclean-platform/
  rules/                   cleaning rules as data, one folder per system
  tests/                   integration, security and synthetic file sets
  docs/
    phase-0/               this report
    architecture/          design documents
    decisions/             architecture decision records
    design/                interface specification
    project/               risks, tracker, test reports
  packaging/               installers
  .github/workflows/       automatic checks
```

Folders are created when they get content. `README.md`, `LICENSE`, `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SUPPORT.md`, `PRIVACY.md`, `CHANGELOG.md` and `THIRD_PARTY_LICENSES.md` stay at the top. The other documents from the brief go into `docs/`.

## L. Licensing

- PhClean uses the MIT License, "Copyright (c) 2026 Proghive", as the brief states. PhUninstaller uses "Jahid Munshi". That is fine if intended.
- MIT covers PhClean's own code only. Libraries keep their own licenses, and `THIRD_PARTY_LICENSES.md` lists them.

| Component | License | Fits MIT distribution |
|---|---|---|
| Tauri 2 | MIT or Apache-2.0 | Yes, with notices |
| React | MIT | Yes |
| [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) | CC0 or Apache-2.0 | Yes |
| React Aria Components, for accessible controls | Apache-2.0 | Yes, with notices |
| d3-hierarchy, for the treemap layout | ISC | Yes |
| WebView2 and WebKitGTK | Own terms, supplied by the system | Check before packaging, mainly for AppImage **[Q]** |

**[R]** An automatic check allows MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0 and CC0. MPL-2.0 is allowed for unchanged libraries. Anything else needs a decision.

### Signing and cost

Development costs nothing. Public releases without friction may not be free.

| System | Free option | Paid option |
|---|---|---|
| Windows | Unsigned, with a [strong warning](https://learn.microsoft.com/windows/apps/package-and-deploy/code-signing-options), the Microsoft Store (as an MSIX package), or [SignPath Foundation](https://signpath.org/terms) if it accepts the project after a first release | About 10 USD a month (individuals only in the USA and Canada), or 150 to 300 USD a year |
| macOS | Unsigned. Users must [allow it in System Settings](https://developer.apple.com/news/?id=saqachfa) | Apple Developer membership, about 99 USD a year **[A]** |
| Linux | Checksums and package signatures | None needed |

## M. Development roadmap

| Phase | Result | Can remove files | Status |
|---|---|---|---|
| 0 Research | This report, requirements, risks | No | APPROVED |
| 1 Architecture | Technology decision, architecture, data models, decision records | No | NOT STARTED |
| 2 Interface design | All screens, design system, both themes | No | NOT STARTED |
| **Gate** | **Architecture and design approved before any application code** | | |
| 3 Documents and repository | License, policies, automatic checks | No | NOT STARTED |
| 4 Proof of concept | Risky parts tested on all systems | Synthetic files only | NOT STARTED |
| 5 Engine | Scan, rules, duplicates, analysis, cleaning | Synthetic files only | NOT STARTED |
| 6 Interface | Approved design connected to the engine | Synthetic files only | NOT STARTED |
| 7 Platforms | Trash, permissions, packages per system | Test machines | NOT STARTED |
| 8 Testing | Security, performance, compatibility, fixes | Test machines | NOT STARTED |
| 9 Packaging | Installers and signing | Test machines | NOT STARTED |
| 10 Audit | Final report and release | Released app | NOT STARTED |

**[R]** Inside Phases 5 to 7, finish one system before starting the next: Windows 11, then Linux, then macOS. All three stay in automatic tests from the beginning.

No calendar dates are given. They depend on review time and on access to test computers.

### Phase 4 must answer

1. Can an item be moved to the Trash on each system with no path to permanent deletion?
2. What can PhClean see on macOS 27.3 with only chosen folders?
3. Does the treemap run smoothly in the Linux web view?
4. Can a link swapped in during cleaning redirect a removal?
5. Do the performance targets hold on real disks?

## N. Major technical risks

| ID | Risk | Rating |
|---|---|---|
| R-01 | A rule matches a file the user needs | Critical |
| R-03 | The Trash deletes permanently instead of recycling | Critical |
| R-05 | Browser profile data is removed with its cache | Critical |
| R-11 | macOS 27.3 hides most of `~/Library` | High |
| R-13 | The Linux web view fails with the treemap | High |
| R-17 | Unsigned builds are blocked | High |
| R-18 | Defender flags PhClean as unwanted | High |
| R-20 | The scope is too large to finish well | High |

Treatment and the full list are in the [risk register](../project/RISK_REGISTER.md).

## O. Decisions for the owner

Each has a recommendation. Approving Phase 1 without changes accepts all eight.

| # | Question | Recommendation | Why |
|---|---|---|---|
| D-1 | Where do cleaned files go? | Trash by default. For caches classed SAFE, the confirmation also offers "Delete permanently", never preselected | The Trash alone frees no space |
| D-2 | Who owns cleaning, PhClean or PhUninstaller? | PhClean. PhUninstaller keeps only the leftovers of apps it removes | Avoids building it twice |
| D-3 | Which systems does 1.0 promise? | Full: Windows 11, macOS 15 or later on Apple silicon, Ubuntu 24.04 and 26.04. Second tier, tested by hand: Windows 10 22H2, Intel Mac, Fedora | Matches what can be tested |
| D-4 | Does 1.0 clean anything that needs administrator rights? | No. Link to the system's own tools | Removes the most dangerous part |
| D-5 | Similar images and videos in 1.0? | No, later | Separate and error-prone problem |
| D-6 | Technology? | Tauri 2, Rust, React, TypeScript. Avalonia as fallback after Phase 4 | Section E |
| D-7 | Can duplicates and large files in Documents, Desktop and Downloads be removed? | Yes, but only files the user selects, and only to the Trash. The cleaners never touch those folders | The brief protects them, but duplicates are often there |
| D-8 | Pay for signing? | Not now. Decide before Phase 9 | Development stays free |

**One thing only the owner knows:** which computers are available for hand tests. A real Windows 11 PC and a Mac with macOS 27.3 matter most.

## Phase 0 status report

| | |
|---|---|
| 1. Completed | Product analysis, nine competing products, five technologies, platform limits, risks, requirements |
| 2. Remaining in Phase 0 | The owner's review |
| 3. Tested | Hash speed and metadata reading on synthetic files in one Linux virtual machine |
| 4. Failed | Nothing failed. Microsoft's registry policy page and the NVD entry could not be read, so neither is cited |
| 5. Fixed | Nothing to fix. There is no code |
| 6. Risks that remain | All 23. None is treated yet |
| 7. Documents updated | README, this report, requirements, risk register |
| 8. Approval required | **Yes, to start Phase 1** |
| 9. Recommended next step | Answer D-1 to D-8 or accept the recommendations, then approve Phase 1 |
