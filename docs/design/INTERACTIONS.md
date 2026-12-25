# Interactions

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 2

## Selecting

- Only SAFE items are ticked at the start. A new scan starts fresh.
- Junk and Caches share one selection. Duplicates and Large files each have their own. One cleaning never mixes them, because they go to the Recycle Bin in different ways.
- A group has a check box with three states when it has more than one item that can be cleaned. It never ticks REVIEW items together with SAFE ones.
- The total next to the button is the truth. It updates within 100 ms.
- If an item cannot be ticked, its row says why.

## Cleaning, step by step

```mermaid
stateDiagram-v2
  [*] --> Selecting
  Selecting --> Checking: Preview cleaning
  Checking --> Preview
  Preview --> Selecting: Change selection
  Preview --> Expired: 15 minutes or new scan
  Expired --> Checking: Check again
  Preview --> Confirm: Continue
  Confirm --> Preview: Cancel or Escape
  Confirm --> SystemDialog: only for permanent deletion
  SystemDialog --> Preview: Cancel
  Confirm --> Cleaning: Move to Recycle Bin
  SystemDialog --> Cleaning: Delete permanently
  Cleaning --> Result: done or stopped
  Result --> [*]
```

| Safeguard | Behavior |
|---|---|
| No accident by keyboard | After each step the focus is on the title. Enter there does nothing |
| No accident by double click | The confirm button works 500 ms after the dialog opens, and only once |
| No setting around it | Preview and confirmation cannot be turned off |
| No surprise | The confirmation repeats amount, files, target and the way back |
| No guess | The result shows measured numbers and lists every file that stayed |

If PhClean was started as administrator or root, or an interrupted cleaning waits for a decision, cleaning buttons are off with the reason beside them.

## Putting back

From History, the results page or the Recycle Bin. If the old place is taken, one dialog offers **Skip**, **Choose another folder** and **Put back with a new name**. There is no "Replace". The choice can be applied to all remaining files.

## Leaving and closing

| Situation | Behavior |
|---|---|
| Other page during a scan or cleaning | Allowed. A progress line stays in the side bar |
| Close during a scan | Closes and stops the scan. Nothing is lost |
| Close during a cleaning | "Stop cleaning and close?" with **Keep cleaning** and **Stop and close** |
| Computer sleeps during a cleaning | Continues afterwards and checks each file again |

## Keyboard

Everything works without a mouse. Shortcuts use Command instead of Ctrl on a Mac.

| Key | Action |
|---|---|
| Tab, Shift and Tab | Next, previous control. Order: side bar, header, content, action bar |
| F6 | Jump between side bar, content and action bar |
| Arrow keys | Move in the side bar, tabs, tables, radio buttons and the map |
| Space | Tick or untick |
| Enter | Open a row or press a button |
| Escape | Close a dialog or menu. Never cancels a running cleaning |
| Backspace | In the map: up one folder |
| Ctrl and 1 to 7 | Side bar pages |
| Ctrl and F | Search on this page |
| Ctrl and comma | Settings |
| Shift and F10 | Context menu |

No shortcut starts a cleaning or a deletion.

## Focus

- A new page puts the focus on its title. Going back puts it where it was.
- A dialog keeps the focus inside. It starts on the question. After closing it returns to the button that opened it.
- When a row disappears, the focus goes to the next row, or to the title if the list is empty.
- The focus ring is always visible and at least 2 px wide.

## Screen readers

Names and roles for NVDA, VoiceOver and Orca:

| Element | Is read as |
|---|---|
| Category check box | "Temporary files, 3.14 GB, check first, not ticked" and its explanation |
| Ledger | One picture with one sentence that holds all numbers |
| Map | "Map of Alex, 7 items". Each area: "Videos, 71.2 GB, folder" |
| Locked row | Name, size and the reason |
| Confirmation | The question, then the text, before any button |

| Announced | When | How |
|---|---|---|
| New total | Half a second after the last change | Waits for a pause |
| Progress | Start, each part, at most every 10 seconds, end | Waits for a pause |
| Error | At once | Interrupts |
| File names during work | Never | |

## Pointer

Every target is at least 24 by 24 px and usually 36 px high. Nothing needs dragging, hovering or a right click: each such action also has a button or menu. Tooltips repeat information and never hold the only copy.

## Movement

Changes that show a result, such as the ledger filling, take 150 ms. Nothing moves by itself except real progress. With "reduce motion" in the system, changes are instant.

## Wording

| Say | Not |
|---|---|
| Move to Recycle Bin, Move to Trash | Clean now, Fix |
| Delete permanently | Erase, Shred, Secure delete |
| Put back | Undo, Restore |
| Check first | Warning, Risky |
| Up to 3.63 GB | You will gain 3.63 GB |
| Not visible to PhClean | Unknown error, 0 bytes |
| 3 files are in use by Edge | Some files could not be processed |

Short sentences, one idea each. An action keeps its name from the button to the result. Errors say what happened, then what to do. They do not apologize. File names are shown as they are, with invisible and direction-changing characters made visible, so a name cannot pretend to be another one. All text comes from translation files. Layouts leave room for text that is 40 percent longer.
