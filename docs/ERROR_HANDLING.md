# Error handling

**Status:** the engine uses these codes since Phase 5, the interface shows their messages since Phase 6.

**Three rules:** no failure is hidden, one bad file never stops the whole job, and when PhClean is not sure it leaves the file alone.

## One type of error

Every failure in the engine becomes one typed value:

| Field | Content | Who sees it |
|---|---|---|
| Code | One of the codes below | Reports, "Details" |
| Message key | Text from the translation file | User |
| Item | ID of the file, if there is one | Interface, which shows its name |
| System code | Number from the operating system | Log |
| Step | For example `scan.open`, `clean.stage` | Log |

Code that meets an error it does not know uses `INTERNAL` and stops the job. It never continues with a guess.

## From situation to behavior

| Situation in the brief | Code | One item or whole job | Try again |
|---|---|---|---|
| Access denied, missing permission | `ACCESS_DENIED` | Item | No |
| File locked | `IN_USE` | Item | Yes, by the user |
| File not found | `NOT_FOUND` | Item | No |
| Unexpected change | `CHANGED` | Item | After a new scan |
| Protected place | `REFUSED` | Item | No |
| Link, junction or mount in the way | `LINK` | Item | No |
| Content only in the cloud | `CLOUD_ONLY` | Item | No |
| Disk unavailable | `VOLUME_GONE` | Job for that drive | After reconnecting |
| Not enough storage | `DISK_FULL` | Job, before the next item | After freeing space |
| Trash refuses | `TRASH_UNAVAILABLE` | Whole bundle, everything is put back | With fewer files |
| Damaged data, failed hash | `IO` | Item | Once, automatically, for reading only |
| Invalid path | `INVALID_PATH` | Item | No |
| The place is taken when a file goes back | `EXISTS` | Item | In another folder |
| Volume without a safe move, or another volume | `NO_SAFE_MOVE`, `OTHER_VOLUME` | Item | No |
| Another program swapped a file during its move | `SWAPPED`: it is back at its place. `SWAPPED_KEPT`: it is safe in PhClean's folder | Job stops | After a new scan |
| Deeper than the limit the user set for a scan | `TOO_DEEP` | Folder, shown as not looked at | With another limit |
| The ending of a file name that cannot be excluded | `FILE_TYPE` | Nothing is saved | With another ending |
| Interrupted cleaning, crash | `INTERRUPTED` | Recovery at the next start | |
| Fault in PhClean | `INTERNAL` | Job | No |

An interrupted **scan** changes nothing. Its results are dropped, and the user can scan again.

**Never repeated automatically:** any step that moves or deletes.

## Showing errors

- Messages follow the [wording rules](design/INTERACTIONS.md#wording) and the [examples](design/SCREENS.md#26b-error-messages): what happened, then what to do.
- Equal errors are counted together: "41 files in use by Edge".
- A job with skipped items ends as "completed with issues", never as a plain success.
- Unknown sizes are shown as "not visible to PhClean", never as 0.

## Logs

| In the log | Not in the log |
|---|---|
| Time, version, system | File and folder names |
| Error code, system code, rule ID, and for a fault in PhClean the line in its source code | File contents, hashes |
| Counts | User name, computer name |

Paths belong only to the cleaning history, because putting back needs them. The log is a table in PhClean's own database. It holds 30 days by default, at most 5,000 lines, and the user can switch it off. **Settings, Privacy, Show log** shows every line before "Save log" writes it to a file.

## Crashes

1. A crash in a background job ends that job as `INTERNAL`. The window stays open.
2. The plan is on disk before the first file moves, so the next start can compare it with the disk. See [recovery](architecture/CLEANING_AND_TRASH.md#journal-and-recovery).
3. Cleaning stays off until the user has decided what happens to files that were set aside.
4. Nothing is uploaded.

## Tests

Each code has at least one test that produces it for real or with the memory-only adapter. The adapter can fail at every single step of a cleaning. After each failure the test checks that every file is either in its old place, set aside with a record, or in the Trash.
