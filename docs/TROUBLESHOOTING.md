# Troubleshooting

## The system does not start PhClean

PhClean has no paid signature yet. The [installation page](INSTALLATION.md#what-your-system-says-at-the-first-start) says what each system shows.

## On Linux, the window opens only after half a minute

A service of the desktop, the "portal", does not answer. GTK, which draws the window, waits 25 seconds for it, also in other programs. This often helps: `systemctl --user restart xdg-desktop-portal`.

## A file is missing after a cleaning

1. **Do not empty the Recycle Bin or Trash.**
2. Open **History** and select the cleaning.
3. Choose **Put everything back**, or **Choose files**.

In the Recycle Bin all files of one cleaning are together in a folder such as "PhClean 2026-12-25 14.30". Windows and Finder can put back only the whole folder. Single files need PhClean.

If the Recycle Bin was emptied, PhClean cannot bring files back. Use your backup.

## Free space did not change

Cleaned files wait in the Recycle Bin and still use space until you empty it. After that, less space than expected can have these reasons: snapshots or backups of the system still hold the files, copies shared their space, or another program is writing.

## A folder is "not visible to PhClean"

The system does not allow PhClean to read it, and PhClean never asks for administrator rights. **Settings, Access** shows each place and what can be done. On a Mac, a button there opens the settings of macOS, where you allow it.

## Something cannot be selected

| Shown | Reason | What to do |
|---|---|---|
| Skipped, app open | The app would lose files it is using | Close it, choose Check again |
| Not cleanable here | It needs an administrator | Use the system's own storage settings |
| In a project | It could be source code | Remove it yourself in the file manager |
| An app keeps its data here | The app may need this file, even if an equal one exists | Remove it in the app itself |

## The buttons for cleaning are off

- PhClean was started as administrator or root. Close it and start it normally.
- A cleaning was interrupted. Open PhClean's question about it and decide.

## The preview expired

A preview is valid for 15 minutes, because files change. Choose **Check again**. Your selection stays.

## The numbers differ from another program

PhClean shows space on the disk, counts hard links once, and leaves out what it cannot read. Other programs may add up the length of all files.

## Report a problem

Open an [issue](https://github.com/jahidmunshi99/PhClean/issues). **Settings, About** shows your version and system. **Settings, Privacy, Show log** shows error codes that help to find the reason. It holds no names of files, and you decide if you add it. Copy nothing with names of files or people into an issue. If PhClean offered or removed something it should protect, [report it privately](../SECURITY.md).
