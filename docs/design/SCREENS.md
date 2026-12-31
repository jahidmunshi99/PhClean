# Screen-by-screen design

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 2

Every screen is shown with sample data in light and dark. The clickable version is [phclean-mockup.html](mockup/phclean-mockup.html): download it and open it in a browser. Its **State** list shows the empty, loading and error state of each screen, and **Window** shows the smaller sizes.

This file is made from the mockup's source by `node docs/design/mockup/src/build.mjs`. Change the text there, not here.

**The app differs from these pictures in some details.** Among others it has no update check, and the settings hold a depth for scans and a technical log. Each difference has its reason in the decisions [0014](../decisions/0014-details-from-the-interface.md), [0016](../decisions/0016-details-from-the-packages.md) and [0017](../decisions/0017-details-from-the-audit.md).

Rules that hold for every screen are in [UI_UX_SPECIFICATION.md](UI_UX_SPECIFICATION.md) and [INTERACTIONS.md](INTERACTIONS.md) and are not repeated.

**First start:** [01 Welcome](#01-welcome), [02 Onboarding](#02-onboarding)

**Dashboard:** [03 Dashboard](#03-dashboard), [04 Quick scan](#04-quick-scan), [05 Deep scan](#05-deep-scan)

**Scanning:** [06 Scan progress](#06-scan-progress), [07 Scan results](#07-scan-results)

**Clean up:** [08 Junk cleaner](#08-junk-cleaner), [09 Cache cleaner](#09-cache-cleaner)

**Duplicates:** [10 Duplicate finder](#10-duplicate-finder), [11 Duplicate comparison](#11-duplicate-comparison)

**Storage:** [12 Storage analyzer](#12-storage-analyzer), [13 Treemap explorer](#13-treemap-explorer), [14 Large file finder](#14-large-file-finder)

**Recycle Bin:** [15 Recycle Bin manager](#15-recycle-bin-manager)

**Cleaning:** [16 Cleaning preview](#16-cleaning-preview), [17 Cleaning confirmation](#17-cleaning-confirmation), [17b Permanent deletion, system dialog](#17b-permanent-deletion-system-dialog), [18 Cleaning progress](#18-cleaning-progress), [19 Cleaning results](#19-cleaning-results)

**History:** [20 Cleaning history](#20-cleaning-history)

**Settings:** [21 Exclusion manager](#21-exclusion-manager), [22 Settings](#22-settings), [23 Privacy and security](#23-privacy-and-security), [24 Permissions](#24-permissions), [25 About PhClean](#25-about-phclean)

**Errors and recovery:** [26 Recovery after an interruption](#26-recovery-after-an-interruption), [26b Error messages](#26b-error-messages)

## 01 Welcome

| Light | Dark |
|---|---|
| ![Welcome, light](mockup/pictures/01-welcome-light.webp) | ![Welcome, dark](mockup/pictures/01-welcome-dark.webp) |

**Purpose.** Say what PhClean does and what it will never do, before asking for anything.

**Layout.** One column, 640 px wide, centered in the window. No side bar, because nothing can be opened yet.

**Components.** Product mark, page title, three promises with icons, primary and normal button.

**Interactions.**

- **Set up PhClean** opens the setup.
- **Skip setup** opens the Dashboard with the safest settings: Recycle Bin, update check off, no scan started.

**Navigation.** Shown once. Settings, About can open it again.

| State | What the user sees |
|---|---|
| Empty | Does not apply. The screen has fixed content. |
| Loading | Does not apply. It appears within one second of the start, before any disk access. |
| Error | **PhClean was started as an administrator.** It does not need these rights. You can look around, but cleaning stays off until you start it normally. Actions: Close PhClean, Continue without cleaning. |

**Accessibility.** Focus starts on the title, so a screen reader reads the promises before the buttons. Icons are decorative and hidden from it.

**Small windows.** The column scrolls. Buttons stay in reading order after the text.

## 02 Onboarding

| Light | Dark |
|---|---|
| ![Onboarding, light](mockup/pictures/02-onboarding-light.webp) | ![Onboarding, dark](mockup/pictures/02-onboarding-dark.webp) |

**Purpose.** Explain the workflow, show which places PhClean can see, and ask the only two questions that need an answer.

**Layout.** Same column as Welcome, with three named steps on top: How it works, Access, Preferences. The picture shows the last step.

**Components.** Step list, radio choices, one check box, Back and Next.

**Interactions.**

- **How it works**: scan, look, preview, confirm, put back.
- **Access**: lists places that PhClean can and cannot read. On macOS it offers Choose folder. Full Disk Access is mentioned second, as optional.
- **Preferences**: Recycle Bin or ask each time, and the update check, which is off.
- Every step can be skipped. No answer allows cleaning without preview and confirmation.

**Navigation.** Welcome, then three steps, then the Dashboard. Back keeps the answers.

| State | What the user sees |
|---|---|
| Empty | Does not apply. Each step has a safe answer selected. |
| Loading | The Access step checks which places can be read. Each line says “Checking” until its answer arrives. Next stays usable. |
| Error | **Your choices could not be saved.** PhClean cannot write to its settings folder. It will use the safest settings until this is fixed. Actions: Try again, Continue. |

**Accessibility.** The current step is announced with its number. Each question is a group with a heading.

**Small windows.** Steps wrap onto a second line. The column scrolls.

## 03 Dashboard

| Light | Dark |
|---|---|
| ![Dashboard, light](mockup/pictures/03-dashboard-light.webp) | ![Dashboard, dark](mockup/pictures/03-dashboard-dark.webp) |

**Purpose.** Answer two questions in a few seconds: how full is the disk, and where could space come from (DSH-01 to DSH-05).

**Layout.** The title states the free space. The large space ledger follows across the full width. Below it, a table of findings on the left, and plain facts about the computer on the right.

**Components.** Large space ledger, findings table, facts list, scan buttons.

**Interactions.**

- **Quick scan** and **Deep scan** open their start screens.
- **Open** in a line goes to that tool.
- With more than one drive, the drive name in the title opens a list of drives.

**Navigation.** First entry of the side bar and the start page after setup.

| State | What the user sees |
|---|---|
| Empty | **Nothing scanned yet.** A quick scan looks at known places for files that apps can make again. It reads names and sizes only and changes nothing. Actions: Quick scan, Deep scan. |
| Loading | **Reading your drives.** Free space comes from Windows and appears first. Results of the last scan follow. |
| Error | **The saved results could not be read.** Your files are not affected. PhClean kept the damaged record aside and starts with an empty one. Actions: Quick scan, Show details. |

**Accessibility.** The ledger has a text version with all four numbers. The findings are a real table. There is no score and no warning color, because a full disk is a fact and not a fault.

**Small windows.** Below 900 px the facts move under the table.

## 04 Quick scan

| Light | Dark |
|---|---|
| ![Quick scan, light](mockup/pictures/04-quick-scan-light.webp) | ![Quick scan, dark](mockup/pictures/04-quick-scan-dark.webp) |

**Purpose.** Say what will be looked at, and start the scan.

**Layout.** Choices on the left, a short list of what the scan does and does not do on the right, start button in the action bar.

**Components.** Check boxes with explanations, information note, action bar.

**Interactions.**

- Developer caches are off by default (CCH-05). The choice is remembered. The picture shows them turned on.
- **Start quick scan** goes straight to Scan progress.

**Navigation.** From the Dashboard. Cancel goes back.

| State | What the user sees |
|---|---|
| Empty | With nothing ticked, the start button is off and the bar says “Choose at least one kind of file”. |
| Loading | While installed apps are detected, the three choices are shown and usable. The second line reads “Looking for installed apps”. |
| Error | **Drive C cannot be read.** Windows refused access to your user folder. Another program or a policy may be blocking it. Actions: Try again, Show details. |

**Accessibility.** Each check box is named by its title and described by its text.

**Small windows.** The explanation moves below the choices.

## 05 Deep scan

| Light | Dark |
|---|---|
| ![Deep scan, light](mockup/pictures/05-deep-scan-light.webp) | ![Deep scan, dark](mockup/pictures/05-deep-scan-dark.webp) |

**Purpose.** Choose places and depth for a full measurement.

**Layout.** Places first, then what to look for, limits on the right.

**Components.** Check boxes, Add a folder, one list box, action bar.

**Interactions.**

- **Add a folder** opens the system’s own folder dialog. On macOS this is also how access is given.
- Duplicates are off, because they read file contents.
- A time appears only when an earlier scan of the same places gives a real measurement. PhClean never invents one.

**Navigation.** From the Dashboard, and from an empty Storage or Duplicates page.

| State | What the user sees |
|---|---|
| Empty | With no place chosen, the start button is off and the bar says “Choose a drive or folder”. |
| Loading | Drives appear as Windows reports them. A slow drive shows “Waiting for this drive” and does not hold up the others. |
| Error | **Drive D is no longer connected.** It was removed or has gone to sleep. The other places can still be scanned. Actions: Look again, Continue without it. |

**Accessibility.** Two groups with headings. An added folder is announced and gets the focus.

**Small windows.** Limits move below the choices.

## 06 Scan progress

| Light | Dark |
|---|---|
| ![Scan progress, light](mockup/pictures/06-scan-progress-light.webp) | ![Scan progress, dark](mockup/pictures/06-scan-progress-dark.webp) |

**Purpose.** Show honest progress, and let the user pause or stop.

**Layout.** Ledger that fills while the scan runs, current part with bar, table of all parts, running facts on the right.

**Components.** Space ledger, progress bar, parts table, action bar.

**Interactions.**

- The bar counts finished parts. It never shows a made-up percentage. In a deep scan it follows the used space that has been measured.
- **Pause** keeps the scan and becomes **Continue**.
- **Stop scan** takes effect within one second and asks nothing, because nothing is lost but time.
- The user can open other pages. A small progress line then stays at the bottom of the side bar.
- “Show finished scan” exists only in this mockup.

**Navigation.** Opens Scan results on its own when it ends, only if the user is still on this page. Otherwise a notification offers it.

| State | What the user sees |
|---|---|
| Empty | Does not apply. |
| Loading | **Preparing the scan.** Checking drives and open apps. This takes a moment. |
| Error | **The drive was removed.** The scan stopped because drive D is no longer connected. Nothing was changed. Results from drive D were discarded. Actions: Scan again, Close. |

**Accessibility.** Changes are announced at most every 10 seconds, plus at the start, the end and at every problem. The file path is not announced.

**Small windows.** The facts move below the table. The path is cut in the middle, never at the file name.

## 07 Scan results

| Light | Dark |
|---|---|
| ![Scan results, light](mockup/pictures/07-scan-results-light.webp) | ![Scan results, dark](mockup/pictures/07-scan-results-dark.webp) |

**Purpose.** Summarize one scan by what the user can do with it.

**Layout.** The title gives the ready amount. Ledger, then one line for each kind of result, then gaps, then the action bar.

**Components.** Space ledger, results table, note, action bar.

**Interactions.**

- **Look** opens the matching page, scrolled to the first such item.
- **Preview cleaning** takes the selected items to the preview. Nothing is cleaned from here.

**Navigation.** After each scan, and from “Last quick scan” on the Dashboard.

| State | What the user sees |
|---|---|
| Empty | **Nothing to clean.** The places PhClean knows are already tidy. A deep scan can still find large files and duplicates. Actions: Deep scan, Close. |
| Loading | **Adding up the results.** This takes a moment after a large scan. |
| Error | **The scan finished with gaps.** 14 folders could not be read, so the results are incomplete. What was found is correct and can be used. Actions: Show results, Show folders. |

**Accessibility.** Each kind has an icon and words, so color is never the only sign.

**Small windows.** The meaning column hides below 900 px and moves into a second line of the first column.

## 08 Junk cleaner

| Light | Dark |
|---|---|
| ![Junk cleaner, light](mockup/pictures/08-junk-light.webp) | ![Junk cleaner, dark](mockup/pictures/08-junk-dark.webp) |

**Purpose.** Show junk by category with reason, size and safety class, and let the user select (JNK-01 to JNK-05).

**Layout.** Tabs Junk and Caches, space ledger, three groups by safety class, action bar.

**Components.** Tabs, space ledger, category rows, class marks, action bar.

**Interactions.**

- Ticking a row updates the ledger and the action bar at once. Junk and Caches share one selection.
- The arrow opens the list of files with size, date and folder. Single files can be left out there.
- A locked row cannot be ticked, and says why and what to do instead.
- The context menu of a row has Show in folder and Never clean this, which adds an exclusion.

**Navigation.** Side bar, Clean up. Preview cleaning goes on.

| State | What the user sees |
|---|---|
| Empty | **No junk found.** PhClean looked in 11 places on this computer. Actions: Look at caches, Show places. |
| Loading | Categories appear as they finish. Each waiting line keeps its place and says “Measuring”, so nothing jumps. |
| Error | A category that fails stays in the list with “Could not be measured”, the reason, and Try again. The others are not affected. |

**Accessibility.** The check box carries name and size, for example “Temporary files, 3.14 GB”. The new total is announced once, half a second after the last change.

**Small windows.** The file count hides below 900 px. The ledger lens becomes thinner in a low window.

## 09 Cache cleaner

| Light | Dark |
|---|---|
| ![Cache cleaner, light](mockup/pictures/09-caches-light.webp) | ![Cache cleaner, dark](mockup/pictures/09-caches-dark.webp) |

**Purpose.** Show caches by owner: browsers, apps, developer tools (CCH-01 to CCH-05).

**Layout.** Same as Junk, but grouped by owner, because people think of “the Edge cache” and not of a class.

**Components.** Same as Junk.

**Interactions.**

- Same as Junk.
- An open app is shown with its size but cannot be selected. After closing it, **Check again** in the row looks once more, without a full scan.
- Every browser row says what is not touched.
- Thumbnails and temporary files are on the Junk page and are counted once.

**Navigation.** Clean up, second tab.

| State | What the user sees |
|---|---|
| Empty | **No caches found.** None of the supported browsers and apps has a cache here. Actions: Show supported apps. |
| Loading | Same as Junk: lines keep their place and say “Measuring”. |
| Error | Same as Junk: only the failed line shows its problem. |

**Accessibility.** Same as Junk. A skipped row is still reachable, so its reason can be read.

**Small windows.** Same as Junk.

## 10 Duplicate finder

| Light | Dark |
|---|---|
| ![Duplicate finder, light](mockup/pictures/10-duplicates-light.webp) | ![Duplicate finder, dark](mockup/pictures/10-duplicates-dark.webp) |

**Purpose.** List groups of identical files by the space they would free (DUP-01, DUP-06 to DUP-10).

**Layout.** Title with the total, ledger, filters, table of groups, action bar.

**Components.** Space ledger, list boxes, table, action bar.

**Interactions.**

- Nothing is selected at first. The picture shows the state after one group was handled.
- **Select all except one** keeps the suggested copy in each group. Groups inside project folders are left out. The result can be changed group by group.
- More menu: ignore this group, ignore a folder, save a report.
- Same name with different contents is never listed as a duplicate. A search by name can show it, marked “different contents”.

**Navigation.** Compare opens the comparison of that group.

| State | What the user sees |
|---|---|
| Empty | **Look for duplicates.** PhClean compares the contents of files with the same size. It reads them but does not change them. Actions: Choose folders. |
| Loading | **Comparing files.** 1,204 of 3,310 files with equal size compared. Groups appear when their contents are confirmed. Actions: Pause, Stop. |
| Error | **3 files changed during the comparison.** They were left out, because PhClean can no longer be sure that they are identical. Actions: Show groups, Show files. |

**Accessibility.** A sortable table with announced sort order. “2 of 3” is text and not only a mark.

**Small windows.** Size each hides below 900 px.

## 11 Duplicate comparison

| Light | Dark |
|---|---|
| ![Duplicate comparison, light](mockup/pictures/11-compare-light.webp) | ![Duplicate comparison, dark](mockup/pictures/11-compare-dark.webp) |

**Purpose.** Let the user see all copies side by side and decide which one stays (DUP-06 to DUP-10).

**Layout.** One column for each copy with preview, facts, keep and remove. More than three copies become a table with one preview on the right.

**Components.** Copy panel, preview, radio button, check box, action bar.

**Interactions.**

- Exactly one copy is always marked Keep. Its Remove box is off and says “This copy stays”.
- Changing Keep makes the former copy removable but does not tick it.
- Copies in a project folder show “In a project, stays” and cannot be ticked.
- A folder can be marked “Always keep copies here”. That rule then decides first.
- Hard links appear as one file, with the note that removing a name would not free space.

**Navigation.** Next group moves through the list. All groups goes back to the same scroll position.

| State | What the user sees |
|---|---|
| Empty | **This group has only one copy left.** The others were moved or changed since the scan. There is nothing to remove. Actions: All groups. |
| Loading | Names, folders and dates appear at once. The picture area says “Loading preview” with the same size. |
| Error | No preview: the area shows the file type and “No preview for this type of file”. A damaged picture says “The preview could not be made”. The comparison stays valid. |

**Accessibility.** Keep is one radio group across all copies, so the arrow keys move the choice. Each panel is an article named by file and folder.

**Small windows.** Three columns stay at 800 px. Previews become lower in a low window.

## 12 Storage analyzer

| Light | Dark |
|---|---|
| ![Storage analyzer, light](mockup/pictures/12-storage-light.webp) | ![Storage analyzer, dark](mockup/pictures/12-storage-dark.webp) |

**Purpose.** Show what takes the space, by kind and by folder (STO-01, STO-02, STO-04 to STO-06).

**Layout.** Tabs Overview, Map, Large files. Kinds as horizontal bars on the left, largest folders on the right.

**Components.** Tabs, bar list, table, buttons.

**Interactions.**

- A kind opens Large files with that filter.
- A folder opens the Map at that folder.
- **Save report** writes a CSV or JSON file where the user chooses. It offers to hide personal folder names.
- Bars show size on disk. Where the logical size differs, the folder page shows both.

**Navigation.** Side bar, Storage.

| State | What the user sees |
|---|---|
| Empty | **This drive is not measured yet.** A deep scan reads names and sizes, and then shows what takes the space. Actions: Deep scan. |
| Loading | **Measuring drive C.** 212 GB of 415 GB so far. The largest folders already show below and may still grow. Actions: Pause, Stop. |
| Error | **The measurement is not complete.** The scan was stopped after 212 GB. These numbers are too low. Actions: Measure again, Show what is there. |

**Accessibility.** Each bar is text plus number. All bars share one color, because their length carries the meaning. The unknown part is hatched and named.

**Small windows.** Folders move below the bars.

## 13 Treemap explorer

| Light | Dark |
|---|---|
| ![Treemap explorer, light](mockup/pictures/13-treemap-light.webp) | ![Treemap explorer, dark](mockup/pictures/13-treemap-dark.webp) |

**Purpose.** Find the large areas of a drive by looking (STO-03).

**Layout.** Path on top, map in the middle, key below, details of the selected area in the action bar.

**Components.** Path, treemap, table view, key, action bar.

**Interactions.**

- One click or arrow keys select an area. Double click, Enter or **Open folder** goes inside. Backspace goes up.
- **Table** shows the same folder as a sortable table. The choice is remembered.
- At most 2,000 areas are drawn. The rest joins one area named “Other” with its number of items, which opens as a table.
- A selected file offers **Add to cleaning**, which leads to the usual preview. Whole folders cannot be removed.
- Marigold marks areas that Clean up knows. They open their row there.

**Navigation.** From Overview at any folder. The path leads back up.

| State | What the user sees |
|---|---|
| Empty | **This folder is empty.** It holds no files on this computer. Actions: Up one folder. |
| Loading | **Drawing the map.** The table is ready already. Actions: Show table. |
| Error | **This folder cannot be read.** Windows does not allow it. Its size is unknown, so it is not drawn to scale. Actions: Show permissions, Up one folder. |

**Accessibility.** The table is the equal alternative. The map is one stop for Tab, the arrow keys move inside. Each area is named, for example “Videos, 71.2 GB, folder”. Names are left out where they do not fit and stay in the tooltip.

**Small windows.** The map fills the free height, at least 300 px. Below that the page scrolls.

## 14 Large file finder

| Light | Dark |
|---|---|
| ![Large file finder, light](mockup/pictures/14-large-files-light.webp) | ![Large file finder, dark](mockup/pictures/14-large-files-dark.webp) |

**Purpose.** List the largest files and let the user decide on each one (LRG-01 to LRG-03).

**Layout.** Filters, table, action bar.

**Components.** List boxes, search field, table with check boxes, action bar.

**Interactions.**

- The size starts at 100 MB. The picture shows it set to 1 GB.
- Nothing is ever selected for the user, and there is no Select all.
- Files are selectable only in the user’s own folders. Program and system files are listed with a lock.
- **Preview file** shows text and common picture types inside PhClean. Other files offer Show in folder. PhClean never runs a file.
- Sort by clicking a column head: name, date or size.

**Navigation.** Storage, third tab.

| State | What the user sees |
|---|---|
| Empty | **No files larger than 1 GB.** Choose a smaller size to see more files. Actions: Show files over 100 MB. |
| Loading | **Looking for large files.** The largest files appear first and may still move while the scan runs. |
| Error | **This list is from 22 December.** 4 files in it no longer exist or have changed. They cannot be selected. Actions: Measure again, Show list. |

**Accessibility.** The check box carries file name and size. The sort order is announced.

**Small windows.** The type column hides below 900 px.

## 15 Recycle Bin manager

| Light | Dark |
|---|---|
| ![Recycle Bin manager, light](mockup/pictures/15-recycle-bin-light.webp) | ![Recycle Bin manager, dark](mockup/pictures/15-recycle-bin-dark.webp) |

**Purpose.** Show what waits in the Recycle Bin, put items back, or delete them for good (TRS-01 to TRS-04).

**Layout.** Title with total, ledger, filter, table, note about PhClean’s folder, action bar.

**Components.** Space ledger, table, note, normal button and danger button.

**Interactions.**

- **Put back** returns the selected items to their old folders. If something with that name exists there, PhClean asks and never overwrites.
- **Delete permanently** replaces Empty Recycle Bin while items are selected.
- Both permanent actions open the system dialog (screen 17b).
- On macOS and Linux the name is Trash everywhere.

**Navigation.** Side bar, and from Cleaning results.

| State | What the user sees |
|---|---|
| Empty | **The Recycle Bin is empty.** Files you clean will wait here until you empty it. Actions: Go to Dashboard. |
| Loading | **Reading the Recycle Bin.** 212 items. A full Recycle Bin can take a moment. |
| Error | **The Recycle Bin cannot be listed.** The system did not allow it. You can still open it in File Explorer. On a Mac, PhClean can list only what it moved itself. Actions: Open in File Explorer, Try again. |

**Accessibility.** Red is used with words and never alone. The danger button is last in the order and never has the first focus.

**Small windows.** The table scrolls. Both buttons stay visible.

## 16 Cleaning preview

| Light | Dark |
|---|---|
| ![Cleaning preview, light](mockup/pictures/16-preview-light.webp) | ![Cleaning preview, dark](mockup/pictures/16-preview-dark.webp) |

**Purpose.** Show exactly what will happen, before it happens (SAF-02, SAF-07). Every tool leads here.

**Layout.** What on the left, how on the right, what was left out, action bar with the time limit.

**Components.** Space ledger, table, radio choices, action bar.

**Interactions.**

- **Move to the Recycle Bin** is always selected first, whatever was used last time.
- **Delete permanently** appears only when every selected item is marked Safe to clean. Otherwise the choice is off and says why. Duplicates and large files never offer it.
- If a drive has no Recycle Bin, the first choice becomes “Leave these files where they are”. The second is “Set aside in a PhClean folder on this drive”, which shows how much space it keeps using. History can put these files back or delete them.
- **Show every file** opens the full list in the same window, with search.
- **Continue** opens the confirmation. No setting skips this screen (SET-03).

**Navigation.** From Junk, Caches, Duplicates and Large files. Cancel goes back with the selection kept.

| State | What the user sees |
|---|---|
| Empty | **Nothing left to clean.** All selected files changed or were removed since the scan. Actions: Scan again. |
| Loading | **Checking every file once more.** 11,406 of 18,111 files checked. PhClean leaves out everything that changed since the scan. Actions: Cancel. |
| Error | **This preview is too old.** It was made more than 15 minutes ago, and files may have changed. Your selection is kept. Actions: Check again, Change selection. |

**Accessibility.** Focus starts on the title. Pressing Enter there does nothing, so nobody continues by accident.

**Small windows.** How moves below What. The class column hides below 900 px.

## 17 Cleaning confirmation

| Light | Dark |
|---|---|
| ![Cleaning confirmation, light](mockup/pictures/17-confirm-light.webp) | ![Cleaning confirmation, dark](mockup/pictures/17-confirm-dark.webp) |

**Purpose.** Get one clear decision with the amount, the target and the way back.

**Layout.** Dialog of 520 px over the preview.

**Components.** Dialog, title as a question, two buttons that name the action.

**Interactions.**

- The title and the button use the same words: “Move to the Recycle Bin”. There is no “OK” and no “Yes”.
- Escape and Cancel close it. A click outside does nothing.
- There is no “Do not ask again”.

**Navigation.** From the preview. Leads to progress or back.

| State | What the user sees |
|---|---|
| Empty | Does not apply. The dialog opens only with at least one item. |
| Loading | After the click the button says “Starting” and is off, so a second click has no effect. The plan can run only once. |
| Error | If the preview expired while the dialog was open, the dialog closes and the preview shows “This preview is too old”. |

**Accessibility.** Role alertdialog, named by its question and described by its text. Focus starts on the question. Tab goes to Cancel first and stays inside. The focus returns to Continue after closing.

**Small windows.** At most the window width less 24 px on each side. The text scrolls and the buttons stay visible.

## 17b Permanent deletion, system dialog

| Light | Dark |
|---|---|
| ![Permanent deletion, system dialog, light](mockup/pictures/17b-system-dialog-light.webp) | ![Permanent deletion, system dialog, dark](mockup/pictures/17b-system-dialog-dark.webp) |

**Purpose.** Confirm what cannot be undone, outside the web view, so that no page content can click it.

**Layout.** The dialog of the operating system. The picture only shows wording and order, the real look comes from Windows, macOS or Linux.

**Components.** System dialog with question, consequence and two buttons.

**Interactions.**

- Cancel is the default button, so Enter cancels.
- The amount and the number of items are always named.
- On an SSD PhClean never says “securely erased”.

**Navigation.** From Recycle Bin, or from the confirmation when Delete permanently was chosen.

| State | What the user sees |
|---|---|
| Empty | Does not apply. |
| Loading | Does not apply. |
| Error | If the system cannot show a dialog, nothing is deleted and PhClean says so. |

**Accessibility.** The system dialog is known to screen readers and follows the system’s text size.

**Small windows.** Placed by the operating system.

## 18 Cleaning progress

| Light | Dark |
|---|---|
| ![Cleaning progress, light](mockup/pictures/18-cleaning-light.webp) | ![Cleaning progress, dark](mockup/pictures/18-cleaning-dark.webp) |

**Purpose.** Show what is happening and allow a clean stop.

**Layout.** Ledger, current category with bar, table of categories with their status, action bar.

**Components.** Space ledger, progress bar, table, action bar.

**Interactions.**

- Each file is checked and set aside in a private folder on the same drive. At the end that folder goes to the Recycle Bin as one item. This is why the status says “Set aside” first.
- **Stop** ends after the current file. Files already set aside go to the Recycle Bin, the rest stays. The results say which is which.
- There is no pause, because a half-finished cleaning should not wait.
- Scanning and other cleanings are off until this one ends. Other pages can be opened.
- Closing the window asks once: “Stop cleaning and close?”
- “Show finished cleaning” exists only in this mockup.

**Navigation.** Opens the results when done.

| State | What the user sees |
|---|---|
| Empty | Does not apply. |
| Loading | **Writing the safety record.** PhClean notes every file before it touches it. This makes it possible to put them back. |
| Error | **Nothing was cleaned: drive C is full.** PhClean could not write its safety record, so it stopped and put 9,204 files back in their places. Actions: Show result, Close. |

**Accessibility.** The status is announced at the start, at each new category, at a problem and at the end. File names are not announced.

**Small windows.** The table scrolls under the bar.

## 19 Cleaning results

| Light | Dark |
|---|---|
| ![Cleaning results, light](mockup/pictures/19-result-light.webp) | ![Cleaning results, dark](mockup/pictures/19-result-dark.webp) |

**Purpose.** Tell the truth about the result, including what did not work.

**Layout.** Three measured numbers, the next step, the list of files that stayed, action bar.

**Components.** Number row, note, table, action bar.

**Interactions.**

- The three numbers are never added up or mixed: moved, free now, free after emptying.
- **Put everything back** opens this entry in History with that action ready.
- Repeated problems are grouped, for example “41 files in use by Edge”.

**Navigation.** After each cleaning. The same content stays in History.

| State | What the user sees |
|---|---|
| Empty | **Nothing was moved.** All files had changed or were in use. They are still where they were. Actions: Scan again. |
| Loading | **Measuring free space.** PhClean asks Windows again and does not guess. |
| Error | **Nothing was cleaned.** The Recycle Bin did not accept 3.63 GB at once, so PhClean put every file back. Clean fewer files at a time, or empty the Recycle Bin first. Actions: Change selection, Open Recycle Bin. |

**Accessibility.** The title is announced when the page opens. A problem comes before the numbers when more than one file in a hundred failed.

**Small windows.** The three numbers stay side by side down to 800 px.

## 20 Cleaning history

| Light | Dark |
|---|---|
| ![Cleaning history, light](mockup/pictures/20-history-light.webp) | ![Cleaning history, dark](mockup/pictures/20-history-dark.webp) |

**Purpose.** Show past cleanings and put files back (HIS-01 to HIS-03, TRS-04).

**Layout.** List on the left, details of the selected entry on the right.

**Components.** Table, facts list, buttons.

**Interactions.**

- **Put everything back** asks once and shows progress like a cleaning.
- **Choose files** opens the list with search and check boxes.
- **Save report** offers to hide personal folder names, on by default.
- **Clear history** warns that single files can then no longer be put back by PhClean, and names the open entries.

**Navigation.** Side bar, Dashboard and Cleaning results.

| State | What the user sees |
|---|---|
| Empty | **No cleaning yet.** Each cleaning is listed here with everything it moved, and can be put back. Actions: Quick scan. |
| Loading | The list appears at once. The number of files that can still be put back says “Checking the Recycle Bin” until it is known. |
| Error | **212 of 1,942 files cannot be put back.** They were removed from the Recycle Bin by someone or something else. The other 1,730 can still return. Actions: Put back 1,730 files, Show missing files. |

**Accessibility.** Selecting a line announces the details heading. Status is always text.

**Small windows.** Details move below the list.

## 21 Exclusion manager

| Light | Dark |
|---|---|
| ![Exclusion manager, light](mockup/pictures/21-exclusions-light.webp) | ![Exclusion manager, dark](mockup/pictures/21-exclusions-dark.webp) |

**Purpose.** Manage what PhClean must ignore, and show what it always protects.

**Layout.** Settings tab with buttons, table and the fixed list of protected places.

**Components.** Buttons, table, list with locks.

**Interactions.**

- Add opens the system’s folder or file dialog.
- “Applies to” can be Everything, Cleaning or Duplicates.
- Remove works at once and shows a notification with Undo.
- A new exclusion makes an open preview invalid.

**Navigation.** Settings, second tab. “Never clean this” in other pages adds lines here.

| State | What the user sees |
|---|---|
| Empty | **No exclusions.** The built-in protection is always active. Add a folder if PhClean should ignore it completely. Actions: Add folder. |
| Loading | Does not apply. The list is small and local. |
| Error | **This exclusion is not in use.** D:\Backup\Photos was not found, because drive D is not connected. It stays in the list and works again when the drive returns. Actions: Close. |

**Accessibility.** Each Remove button is named with its line. After removal the focus moves to the next line.

**Small windows.** The date column hides below 900 px.

## 22 Settings

| Light | Dark |
|---|---|
| ![Settings, light](mockup/pictures/22-settings-light.webp) | ![Settings, dark](mockup/pictures/22-settings-dark.webp) |

**Purpose.** Change look, scanning and cleaning preferences (SET-01 to SET-03).

**Layout.** Tabs on top. Each setting is one line with name, explanation and control.

**Components.** Tabs, setting line, list box, check box.

**Interactions.**

- Changes apply at once. There is no Save button.
- Fixed safety rules are shown as text, so nobody searches for a switch that does not exist.
- Limits are enforced by the engine too, for example at least 7 days.

**Navigation.** Last entry of the side bar. Ctrl and comma, or Command and comma on a Mac.

| State | What the user sees |
|---|---|
| Empty | Does not apply. |
| Loading | Does not apply. Settings are read before the window opens. |
| Error | **This change could not be saved.** The old value stays active. PhClean cannot write to its settings folder. Actions: Try again, Show folder. |

**Accessibility.** Each control is named by its line and described by its explanation.

**Small windows.** Tabs scroll sideways when they do not fit.

## 23 Privacy and security

| Light | Dark |
|---|---|
| ![Privacy and security, light](mockup/pictures/23-privacy-light.webp) | ![Privacy and security, dark](mockup/pictures/23-privacy-dark.webp) |

**Purpose.** Show what is stored, delete it, and control the only connection (NFR-06, SET-02).

**Layout.** Three sections: stored data, connections, logs.

**Components.** Table, setting lines, quiet buttons.

**Interactions.**

- Deleting asks once. Deleting history names the cleanings that could then no longer be put back.
- The update check is off until the user agrees. It shows a notice and never installs by itself.

**Navigation.** Settings, third tab.

| State | What the user sees |
|---|---|
| Empty | A line with no data says “Nothing stored” and has no Delete button. |
| Loading | Sizes say “Measuring” for a moment. |
| Error | **The update check did not work.** github.com could not be reached. PhClean works without a connection. Actions: Try again. |

**Accessibility.** Delete buttons are named with what they delete.

**Small windows.** One column at every size.

## 24 Permissions

| Light | Dark |
|---|---|
| ![Permissions, light](mockup/pictures/24-permissions-light.webp) | ![Permissions, dark](mockup/pictures/24-permissions-dark.webp) |

**Purpose.** Explain which places are closed, what that means, and what can be done.

**Layout.** Note, table of places with access and meaning, part for the current system.

**Components.** Note, table, buttons.

**Interactions.**

- Windows and Linux: only explains and names the system tool that can help. There is no button for more rights.
- macOS: **Choose folder** opens the system dialog. **Open System Settings** is second.
- **Check again** tests all places by reading.

**Navigation.** Settings, fourth tab. Every “not readable” message links here.

| State | What the user sees |
|---|---|
| Empty | **PhClean can read every place it looked at.** Nothing is missing from your results. Actions: Go to Dashboard. |
| Loading | Each line says “Checking” until its test is done. |
| Error | **The folder is still closed.** The system did not give access. On a work computer this may be decided by your organization. Actions: Check again, Leave it out. |

**Accessibility.** Access is a word with an icon.

**Small windows.** The meaning column hides below 900 px and shows under the name.

## 25 About PhClean

| Light | Dark |
|---|---|
| ![About PhClean, light](mockup/pictures/25-about-light.webp) | ![About PhClean, dark](mockup/pictures/25-about-dark.webp) |

**Purpose.** Show version, license, source and details for a problem report.

**Layout.** Mark, name and license, buttons, facts, thanks.

**Components.** Product mark, buttons, facts list, links.

**Interactions.**

- Links open in the browser, and the button says so with an icon and the words “opens in browser” for screen readers.
- **Copy these details** contains no names and no folders.

**Navigation.** Settings, last tab.

| State | What the user sees |
|---|---|
| Empty | Does not apply. |
| Loading | Check for updates says “Checking” and keeps its width. |
| Error | If the check fails, the line below the button says “github.com could not be reached” with Try again. |

**Accessibility.** Facts are a description list. The mark is decorative.

**Small windows.** One column at every size.

## 26 Recovery after an interruption

| Light | Dark |
|---|---|
| ![Recovery after an interruption, light](mockup/pictures/26-recovery-light.webp) | ![Recovery after an interruption, dark](mockup/pictures/26-recovery-dark.webp) |

**Purpose.** After a crash or power loss, tell exactly what happened and offer a safe way on (NFR-05, SAF-10).

**Layout.** Same column as Welcome. Three counts, two choices, one button.

**Components.** Number row, radio choices, note, buttons.

**Interactions.**

- Put everything back is selected first.
- **Finish with these files** handles only files that were already checked and set aside. It never touches the ones still in place. For those the user scans again.
- **Decide later** opens the Dashboard with a note on top. Cleaning buttons are off and say why.
- The uncertain file is shown with both possible places.

**Navigation.** Opens at the start after an interruption, before the Dashboard.

| State | What the user sees |
|---|---|
| Empty | Does not apply. It appears only after an interruption. |
| Loading | **Checking what happened.** PhClean compares its safety record with 18,111 files. It changes nothing while checking. |
| Error | **The safety record is damaged.** PhClean cannot say for certain which files were moved. It kept the record and the folder with the files it had set aside. Cleaning stays off. Actions: Show folder, Save details. |

**Accessibility.** Focus starts on the title. The three numbers are read with their labels.

**Small windows.** The column scrolls.

## 26b Error messages

| Light | Dark |
|---|---|
| ![Error messages, light](mockup/pictures/26b-errors-light.webp) | ![Error messages, dark](mockup/pictures/26b-errors-dark.webp) |

**Purpose.** Give every error code one plain message (NFR-11).

**Layout.** Pattern sheet. In the app these lines appear in results, in notes and in rows.

**Components.** Note, table.

**Interactions.**

- Messages name the thing, the reason and the next step. They do not apologize and do not blame.
- Codes are shown only under Details and in reports.
- Try again appears only when a second try can work.

**Navigation.** Messages stay next to the thing they are about.

| State | What the user sees |
|---|---|
| Empty | Does not apply. |
| Loading | Does not apply. |
| Error | This page is the pattern for all errors. |

**Accessibility.** An error note is announced at once. A note that only informs waits for a pause.

**Small windows.** Tables scroll sideways inside their own area.
