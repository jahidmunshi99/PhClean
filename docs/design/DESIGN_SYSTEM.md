# Design system

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 2

The source of all values is [style.css](mockup/src/style.css). Phase 6 turns them into Tailwind theme values and React components.

| Light | Dark |
|---|---|
| ![Component sheet, light](mockup/pictures/00-components-light.webp) | ![Component sheet, dark](mockup/pictures/00-components-dark.webp) |

## Colors

Contrast is measured against the panel color. Text needs 4.5, graphics and borders of controls need 3 ([WCAG 2.2](https://www.w3.org/TR/WCAG22/)).

| Name | Light | Dark | Used for | Contrast, light and dark |
|---|---|---|---|---|
| `chrome` | #F3F4F6 | #16191D | Window, side bar, notes | |
| `panel` | #FFFFFF | #1B1F24 | Content, dialogs | |
| `hover` | #E9EBEE | #262B32 | Pointer over an item | |
| `text` | #111418 | #F1F3F5 | Text | 18.5, 14.9 |
| `text2` | #4A525D | #A3ACB7 | Explanations, paths | 7.9, 7.2 |
| `accent` | #1557B0 | #7DB3FF | Main button, links, focus, progress | 7.0, 7.7 |
| `on-accent` | #FFFFFF | #0A1B33 | Text on `accent` | 7.0, 8.0 on `accent` |
| `accent-soft` | #E3EEFC | #1A2F4F | Selected line, current page | |
| `reclaim` | #C47A00 | #FFC247 | Only space that can be freed | 3.4, 10.3, graphics only |
| `reclaim-soft` | #FFF1D6 | #3A2E12 | Lens background | |
| `space-used` | #5B6775 | #8B96A3 | Used space, bars | 5.8, 5.5 |
| `space-free` | #DDE1E6 | #30363E | Free space, always with an outline | |
| `control` | #7C8591 | #6C7683 | Borders of controls | 3.7, 3.6 |
| `line` | #C6CBD2 | #323840 | Dividers, decoration only | |
| `success` | #1B7038 | #6FD38F | Safe to clean, done | 6.1, 9.0 |
| `warning` | #755C00 | #F2D04B | Check first, caution | 6.4, 11.0 |
| `danger` | #B0123F | #FF8FA8 | Permanent deletion, errors | 7.0, 7.7 |

Rules:

- **Marigold means "can be freed" and nothing else.** It is never text and never a button. Text on it is always #111418.
- **Red means permanent deletion or an error.** Moving to the Recycle Bin is blue.
- Color never carries meaning alone. A word, an icon or a pattern says the same.
- In the ledger, a 2 px gap separates marigold from its neighbors, because marigold and gray differ too little in brightness.

## Type

System fonts: Segoe UI Variable on Windows, San Francisco on macOS, the desktop's font on Linux. Nothing is bundled or downloaded. The pictures here were made on Linux and show its default font.

| Role | Size and line | Weight |
|---|---|---|
| Page title, result numbers | 28 and 36 | 600 |
| Dialog title, page title in low windows | 20 and 28 | 600 |
| Section | 16 and 24 | 600 |
| Body, buttons, tables | 14 and 20 | 400, names 600 |
| Table heads, marks, second lines | 13 and 18 | 400 |
| Notes | 12 and 16 | 400 |

Numbers use figures of equal width, so columns line up and do not jump while counting. No text in capitals, no italics. Sizes are written "3.63 GB", "61.4 GB", "410 MB": three digits, one space. Drives and files use the units of the system: Windows counts 1 GB as 1,024 MB, macOS and Linux as 1,000 MB.

## Spacing and shape

| Item | Value |
|---|---|
| Base step | 4 px. Used: 4, 8, 12, 16, 24, 32, 40 |
| Page margin | 32 px, below 900 px 20 px |
| Row height | 52 px with explanation, 36 px compact |
| Corner | Controls 6 px, window panel 8 px, dialogs 10 px, ledger 3 px |
| Shadow | Dialogs and menus only |
| Dividers | 1 px. Lists use lines and not boxes |

## Icons

[Lucide](https://lucide.dev/license) (ISC license), 16 px, line 2 px, color of the text beside it. An icon helps to recognize a word and does not replace it. Only four buttons have no text: show files, show in folder, menu and close. They have a name for screen readers and a tooltip.

## Components

Built on [React Aria Components](https://react-spectrum.adobe.com/react-aria/), which bring keyboard and screen reader behavior.

### Buttons

| Kind | Look | Use |
|---|---|---|
| Main | Filled `accent` | The next step. At most one in a window |
| Normal | Border | Other actions |
| Quiet | Text in `accent` | Actions inside a row |
| Danger | Border and text in `danger` | Permanent deletion only. Never filled, never first |

Height 36 px, inside margin 16 px, 8 px between buttons. The label names the action: "Move to Recycle Bin", never "OK". States: normal, pointer over (`hover`), pressed (darker), focus (2 px `accent` ring, 2 px away), off (gray, and the reason stands beside it), working (label changes, width stays).

### Cards

There is no general card. Lists use lines, facts use columns. The one framed panel is the **copy panel** in the duplicate comparison, because each copy is a separate thing to compare. Frame 1 px `line`, the kept copy 2 px `accent` plus the words "Keep this copy".

### Category row

Check box, name with explanation, class mark, number of files, size, arrow. The whole name area ticks the box. The arrow opens the files. A locked row has an inactive box and its reason.

### Class marks

| Class | Mark | Words |
|---|---|---|
| SAFE | Check in a circle, green | Safe to clean |
| REVIEW | Eye, dark yellow | Check first |
| RESTRICTED | Lock, gray | Not cleanable here |
| App is open | Pause, gray | Skipped, app open |
| PROTECTED | Lock, gray | Not shown in cleaning lists. Listed in Exclusions as "Always protected" |

### Tables

Heads stay visible while scrolling. Numbers are right-aligned. Sortable heads are buttons with an arrow and announce the order. Selected lines use `accent-soft` and a check box. Lines appear only between rows. More than 200 rows are drawn as needed, and screen readers still get the full count.

### Dialogs

Width 520 px, at most the window less 24 px. The title is a question that names the action and the amount. Buttons at the right: Cancel, then the action. One dialog at a time. Used only for cleaning, putting back, clearing history and closing during a cleaning. Permanent deletion uses the dialog of the **operating system**.

### Notes

| Kind | Look | Use |
|---|---|---|
| Information | `chrome`, info icon | Helps to decide |
| Caution | `chrome`, triangle in `warning` | Needs a decision |
| Error | `danger-soft`, crossed circle | Something did not work |

A note stands next to what it is about, has one button at most, and does not disappear on its own.

### Notifications

Short messages at the bottom of the content: "Exclusion removed. Undo". They stay for 10 seconds, longer while the pointer or focus is on them, and only three are kept. Nothing important appears only there. A notification of the operating system is sent only when a scan or cleaning ends while the window is in the background. The user can turn that off.

### Progress

| Kind | Use |
|---|---|
| Bar with steps | Quick scan: finished parts of all parts |
| Bar with amount | Deep scan: measured of used space. Cleaning: files done of all files |
| Text "Measuring" | One value in a list is not ready |
| Circle | Waits of 1 to 10 seconds without a known end |

Below one second nothing is shown. A percentage appears only when it is true. Remaining time is never guessed.

### Charts

| Chart | Rules |
|---|---|
| Space ledger | See [the specification](UI_UX_SPECIFICATION.md#the-space-ledger). Pieces under 3 px are drawn at 3 px, the marigold part at 8 px at least |
| Bars | One color, sorted, name on the left and number on the right. "Other" and "Not visible" last |
| Treemap | Two neutral tones for files and folders, marigold, hatching. White gap 1 px. Names from 60 by 34 px on. At most 2,000 areas. Always with a table |

No pie, gauge, ring or speedometer.

### Empty, loading and error

One pattern: icon, title, one or two sentences, one or two buttons. The texts of every screen are in [SCREENS.md](SCREENS.md).
