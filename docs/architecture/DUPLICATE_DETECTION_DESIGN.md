# Duplicate detection design

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 1 · **Date:** 2026-12-25

Two files are duplicates only when every byte is the same. **PhClean proves this twice: with a full hash during the scan, and byte by byte immediately before a copy is removed.**

## Steps

```mermaid
flowchart TB
  A["Files from the scan"] --> B{"Regular file, local,<br/>not empty, above minimum size?"}
  B -->|no| S["Not compared, reason counted"]
  B -->|yes| C["Group by identity<br/>hard links become one file"]
  C --> D["Group by exact size"]
  D --> E["Hash first and last 16 KiB"]
  E --> F["Full BLAKE3 hash"]
  F --> G{"Changed while reading?"}
  G -->|yes| S
  G -->|no| H["Duplicate group"]
```

A file alone in its group after any step is not read further.

| Setting | Default |
|---|---|
| Minimum size | 1 MiB, adjustable down to 1 byte |
| Block size for reading | 1 MiB, so memory does not grow with file size |
| Files read at once | SSD: up to 4. Hard disk: 1 |
| Cloud-only files | Never opened |

The size and time are read before and after hashing. If they differ, the file is dropped from the group.

## What the user sees

| Term | Meaning |
|---|---|
| Same content | A duplicate group. The only kind that can be selected |
| Same content, different names | Shown inside the group |
| Same name | Information only |
| Same size | Internal step, never shown as a result |
| Hard link | One file with several names. Removing one name frees nothing |

Copies on APFS, Btrfs, XFS or ReFS may share their storage. The app cannot reliably know this. It says "may free less" for such volumes and measures afterwards.

## Which copy to keep

PhClean suggests one copy and says why. The first rule that decides wins:

1. A copy the user marked as "always keep".
2. A copy in a protected or project folder.
3. A copy that is not in Downloads or a temporary folder.
4. The older copy.
5. The shorter path, then alphabetical order, so the result is always the same.

Nothing is selected until the user chooses copies or presses "Select all except one".

## Rules the engine enforces

- At least one verified copy in each group stays. A plan that selects all is refused, whatever the interface sends (DUP-09).
- Copies in project folders and in [folders of apps](CLEANING_SAFETY_POLICY.md#places-of-apps) are shown and cannot be selected.
- Copies in Documents, Desktop and Downloads can be selected one by one or by the visible rule. They can only go to the Trash (D-7).

Immediately before a copy is removed:

1. The kept copy is opened and stays open. Its identity must match the scan.
2. The copy to remove is opened, checked and compared with it byte by byte.
3. Any difference or read error skips this copy.
4. After the move, the kept copy must still be at its place.

## Export

CSV or JSON with group, name, location, size, date and hash. The user can hide paths.

## Not in 1.0

Similar images and videos (D-5). They would be a separate engine with a "looks similar" label. They never use the word duplicate and never select anything.
