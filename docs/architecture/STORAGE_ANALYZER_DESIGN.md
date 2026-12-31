# Storage analyzer design

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 1 · **Date:** 2026-12-25

The analyzer explains where space went. It uses the same scan tree as every other tool, so numbers agree across screens.

## Sizes

| Number | Use |
|---|---|
| Size on disk | Folder totals, treemap, recoverable space |
| Logical size | Shown beside it when it differs, for example for sparse and compressed files |
| Unknown | Folders that could not be read. Always shown as their own area |

- Hard links count once, at the first path in a fixed order. The others show "linked".
- Cloud-only files count as their size on disk, usually zero.
- **Totals will not equal the system's own number.** System areas, snapshots and shared storage are outside the view. The app shows the difference as "Other and not visible" and never hides it.

## Views

| View | Content |
|---|---|
| Volumes | Capacity, used, available, filesystem, type |
| Treemap | Areas by size, in neutral colors with one color for areas that can be cleaned (changed with Phase 2, 2026-12-25), with drill-down and a path bar |
| Table | The same data as rows: name, size, share, items, date. Sortable |
| Largest files | Top 1,000 above the chosen size, default 100 MB |
| Largest folders | Top 200, with parents that only repeat a child left out |
| File types | Documents, images, video, audio, archives, apps, code, other |

The table is the accessible equal of the treemap. Both have the same actions and keyboard selection.

## Treemap

The interface asks the engine for one folder at a time. The engine returns at most 2,000 areas. Smaller ones are joined into "Other, N items". The layout uses `d3-hierarchy`, drawn on a canvas with an invisible, focusable list for keyboards and screen readers. P4-08 tests the speed on Linux.

## Actions

Open the containing folder, copy the path, exclude, preview, and add to a cleaning plan.

- **Large files are never called junk** (LRG-03). They start unselected, and their class is REVIEW.
- Only single regular files can be added. Whole folders cannot be removed from the analyzer in 1.0.
- Files in [folders of apps](CLEANING_SAFETY_POLICY.md#places-of-apps) are shown and cannot be selected.

## Preview

The interface receives a small copy of the content, never a path or direct access.

| Type | Preview |
|---|---|
| Text | First 64 KiB, as plain text |
| PNG, JPEG, WebP, GIF | Up to 20 MB, shown by the web view |
| Everything else, including SVG, HTML, PDF and Office files | Facts only: name, type, size, dates |

## Export

Folders, largest files and types as CSV or JSON, with the option to hide paths. Cells that start with `=`, `+`, `-` or `@` are escaped so that a spreadsheet does not run a file name as a formula.
