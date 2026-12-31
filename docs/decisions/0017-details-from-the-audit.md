# 0017: Details that the audit settled

**Status:** APPROVED with Phase 10, 2026-12-31

## Problem

The final audit compared every requirement and every promise in the documents with the program. In five places the program did less than it promised, and in one it allowed more than is safe. **Point 1 changes the safety policy. It only becomes stricter.**

## Proposal: safety

| # | Change | Why |
|---|---|---|
| 1 | Duplicates and large files cannot be selected in folders where apps keep their data, in hidden folders of the home folder, and in folders that the system shows as one file, such as a photo library. [Policy version 3](../architecture/CLEANING_SAFETY_POLICY.md#places-of-apps) | "Select all except one" could have moved parts of an app or of a photo library to the Trash. The user could have put them back, but would first have had a broken app |
| 2 | On Windows, PhClean loads libraries only from the folder of Windows, and starts Explorer with its full path | The ZIP often runs in "Downloads", where a website can put a file with the name of a library |

## Proposal: what was promised and missing

| # | Change | Why |
|---|---|---|
| 3 | A limit for the depth of a deep scan, 1 to 100 folders. At first there is none. The map says how many folders were not looked at | SET-01 |
| 4 | Types of files can be excluded, for example `iso` | SET-01 |
| 5 | A deep scan remembers the places that were chosen last | SET-01, "default locations". A list of its own in Settings would be a second place for the same choice |
| 6 | A technical log in the database: codes, numbers and names of rules. 30 days at first, can be 7 days or off. It can be shown, saved and deleted | [0014](0014-details-from-the-interface.md) left it out for later. A table in the database needs no second kind of file, and "delete" really deletes it |
| 7 | Deleted history is overwritten in the database, and copies from upgrades and damages are removed | "Delete" has to mean it |

## Still left out

Open from [0014](0014-details-from-the-interface.md): the filter on the Recycle Bin page and copying the details on the About page. Nobody has asked for them yet, because the test with people is open. They can come after 1.0.

## Consequences

- An upgrade of the database adds two tables. A copy of the old one is made first.
- A few large files that PhClean offered before are now only shown, for example the disk of a virtual machine. Its own app can remove it properly.
