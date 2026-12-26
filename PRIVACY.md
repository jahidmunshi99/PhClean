# Privacy

> **Planned behavior.** No app exists yet. Each point is checked against the real app before the first release.

**PhClean works on your computer and sends nothing about your files anywhere.** There is no account, no advertising, no tracking and no usage statistics.

## What stays on your computer

| Data | Why | How long |
|---|---|---|
| Names, sizes and dates found by a scan | To show results | Until PhClean closes |
| Totals of the last scan | Dashboard | Until the next scan |
| Cleaning history with original folders | To put files back | 90 days. You can change this or delete it at once |
| Technical logs without file names | To find faults | 30 days. You can change this |
| Your settings and excluded folders | To follow your wishes | Until you delete them |

File contents are read only to compare possible duplicates and to show a preview you asked for. They are never stored.

## Network

**PhClean makes no connection at all**, not even to look for updates. A [test](.github/workflows/security.yml) watches every connection on Windows, macOS and Linux for each change.

"Show new versions", "Source code" and "Report a problem" open a page of GitHub in your browser, only when you click them. GitHub then sees your internet address, as with any website. PhClean adds nothing about you or your files. [GitHub's privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) applies there.

The installer for Windows can download WebView2 from Microsoft if your Windows does not have it. Windows 11 has it.

## Reports you save

Reports are written only where you choose. PhClean shortens your home folder and offers to hide personal folder names. Look at a report before you share it.

## What PhClean cannot promise

- Other programs on your computer can read PhClean's files if they run with your rights.
- Your system may include PhClean's data in its own backups.
- A deleted file can sometimes be recovered, above all on SSDs. PhClean is not a tool for secure deletion.

A change to this page is listed in the [changelog](CHANGELOG.md). A new kind of connection would always be off until you agree.
