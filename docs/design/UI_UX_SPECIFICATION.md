# UI and UX specification

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 2

PhClean's interface has one job: **show what fills the disk, and let people remove only what they chose.** This page holds the rules for the whole app.

| Document | Content |
|---|---|
| [SCREENS.md](SCREENS.md) | All 26 screens with pictures, states, interactions and accessibility |
| [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) | Colors, type, spacing, icons and every component |
| [INTERACTIONS.md](INTERACTIONS.md) | Selecting, cleaning, keyboard, screen readers, notifications, wording |
| [Clickable mockup](mockup/phclean-mockup.html) | Download and open in a browser. Sample data, no access to files |

The mockup shows Windows. On macOS and Linux "Recycle Bin" becomes "Trash", folder names change, and the system draws the window's title bar.

## Design principles

| Principle | What follows from it |
|---|---|
| Facts, not alarms | No health score, no "problems found", no red numbers. A full disk is a fact |
| The reason stands next to the choice | Each category says what it is and what happens after cleaning |
| Never preselect a doubt | Only items of the class SAFE are ticked. Everything else starts empty |
| Unknown is shown | Places that PhClean cannot read are hatched and named, never counted as zero |
| One way to clean | Every tool leads to the same preview, confirmation, progress and result |
| The way back is always named | Before, during and after cleaning the text says how to put files back |

## The space ledger

This is the element that makes PhClean recognizable. It answers "how much is that, really?" on every page.

![Space ledger on the results page](mockup/pictures/07-scan-results-light.webp)

- The **upper bar** is the whole drive, true to scale: used, not visible, selected, free.
- The **lens** below enlarges the marigold part. Filled pieces are selected, outlined pieces are found but not selected.
- Ticking an item fills its piece at once.
- Four numbers below say the same in text.

A cleaner usually shows its find as a huge number. The ledger shows that 3.6 GB is a thin line on a 476 GB drive. That is less impressive and more honest.

## Navigation

```mermaid
flowchart LR
  W[Welcome] --> O[Onboarding] --> D[Dashboard]
  D --> Q[Quick scan] --> P[Scan progress] --> R[Scan results]
  D --> DS[Deep scan] --> P
  R --> J[Junk and Caches]
  J --> V[Preview]
  DU[Duplicates] --> CO[Compare] --> V
  ST[Storage, Map, Large files] --> V
  V --> C[Confirm] --> CP[Cleaning] --> RE[Results]
  RE --> B[Recycle Bin]
  RE --> H[History]
  H -->|put back| H
  X[Recovery] -.->|after an interruption| D
```

| Side bar | Pages inside |
|---|---|
| Dashboard | Quick scan, Deep scan, progress, results |
| Clean up | Junk, Caches. Both share one selection |
| Duplicates | Groups, comparison |
| Storage | Overview, Map, Large files |
| Recycle Bin | List, permanent deletion |
| History | List, details, put back |
| Settings | General, Exclusions, Privacy and security, Permissions, About |

Seven entries, two levels, no hidden menu. The cleaning flow keeps the entry it was started from. Each page keeps its scroll position, filter and selection until the next scan.

## Page structure

| Area | Content | Scrolls |
|---|---|---|
| Header | Title, one sentence, page buttons, tabs, ledger | No |
| Content | Lists, tables, map | Yes |
| Action bar | What is selected, and the next step at the right | No |

The title states the result where there is one: "Drive C has 61.4 GB free", "6.30 GB in extra copies". There is at most one main button in a window.

## Window sizes

| Width or height | Change |
|---|---|
| 1200 by 800 | First size. Side bar 208 px |
| Below 900 px wide | Side bar shows icons with tooltips, 56 px. Two columns become one. The least important table column hides |
| Below 640 px high | Smaller title, thinner ledger |
| 800 by 560 | Smallest window |
| Larger than 1440 px | Content grows, text lines stay at most 72 characters |

Text size follows the system. At 200 percent the layout behaves like a smaller window. The app is for desktop computers only, so there is no phone layout.

## Themes

Light and dark are equal. The app follows the system until the user chooses. Both use the same names for colors, so no component has its own dark version. In the high-contrast mode of Windows, system colors replace ours and patterns keep the meaning of the ledger.

## Walk through the main tasks

Each task was walked through in the clickable mockup by the designer. **No user has tested the design yet.** A test with 3 to 5 people is planned for Phase 6, when the first real screens exist.

| Task | Steps after the Dashboard | What was changed after the walk |
|---|---|---|
| Clean safe caches | Quick scan, start, preview, continue, confirm | Results lead straight to the preview, without a detour through Junk |
| Clean one more category | Clean up, tick, preview | The new total shows at the button, not only at the top |
| Put a cleaning back | History, put everything back | The same action is also on the results page |
| Free the space for real | Result, Recycle Bin, empty, system dialog | The result now says "The space is not free yet", because people expect it to be |
| Remove a duplicate | Duplicates, compare, preview | "This copy stays" replaces an empty, disabled check box |
| Find what fills the disk | Storage, Map | The table is one click away and keeps the same place |
| Recover after a crash | Choose, continue | The choices now say what happens to files that were only set aside |

## Changes to the approved architecture

One detail differs. The owner approved it with Phase 2, and the architecture document was corrected:

| Architecture | Design | Reason |
|---|---|---|
| Treemap "colored by file category" | One neutral color, marigold for areas that can be cleaned, hatching for unreadable parts | Seven colors would need a legend, are hard to tell apart for many people, and would hide the one thing that leads to an action. The kind of file is shown by name, in the table and in the Overview |

Everything else follows the architecture, including its staging folder, the three result numbers and the system dialog.

## Family likeness

PhClean uses the neutral colors and the blue of the other Ph apps, so they look related. The ledger, marigold and the page structure belong to PhClean alone. No screen copies another cleaner.
