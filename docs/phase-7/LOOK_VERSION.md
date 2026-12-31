# Look at your own computer, without any risk

The **look version** of PhClean shows your real files, folders and caches. It cannot move or delete any of them: the barrier that protects all tests is built into this program. It also has no connection to the internet.

## Start it

1. Open the [test runs of the packages](https://github.com/jahidmunshi99/PhClean/actions/workflows/packages.yml), then the newest run with a green mark. You must be signed in to GitHub.
2. At the bottom, under **Artifacts**, download the file for your computer and unpack it.

| Computer | File | At the first start |
|---|---|---|
| Windows 11 | `phclean-look-windows-2025` | Windows warns, because the program has no paid signature yet. Choose **More info**, then **Run anyway**. If Windows says that Smart App Control blocked it, it cannot run there |
| Mac with Apple or Intel chip, macOS 15 or later | `phclean-look-macos-26` | macOS refuses at first. Close its message, open **System Settings**, **Privacy & Security**, and choose **Open Anyway** |
| Ubuntu, Fedora | `phclean-look-ubuntu-24.04` | Install the `.deb` or `.rpm` file, or start the `.AppImage` |

If you do not want to allow a program without a signature, do not do it.

## What to look at

1. Do a quick scan. Is there anything under **Safe to clean** or **Check first** that you would never want to lose? **This is the most important question.**
2. Do a deep scan of your home folder. How long does it take, and is it a hard disk or an SSD?
3. Compare the free space with what Windows, macOS or Linux shows.
4. On a Mac: which places are closed? Try the button that opens the settings of macOS.
5. Do files that are only in OneDrive or iCloud stay there, without being downloaded?

Please add what you find to an [issue](https://github.com/jahidmunshi99/PhClean/issues). **Issues are public. Leave out names of files, folders and people.**

## Remove it

Close PhClean, then uninstall "PhClean Look" like any other program. It keeps its notes in a temporary folder and removes them when it closes.
