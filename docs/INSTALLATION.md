# Installation

**[Version 0.9.0 beta](https://github.com/jahidmunshi99/PhClean/releases/tag/v0.9.0) can be downloaded.** It can remove your real files, and people have not tested it on their own computers yet, so keep a backup. Two other versions cannot remove your files: the [practice version](phase-6/TRY_IT.md) with made-up files, and the [look version](phase-7/LOOK_VERSION.md), which shows your real ones.

Download PhClean only from the [releases page](https://github.com/jahidmunshi99/PhClean/releases) of this repository. This page [in Bangla](INSTALLATION_BN.md).

## Which file

| System | File | Needs an administrator |
|---|---|---|
| Windows 11 | [`PhClean-Setup-Windows-x64.exe`](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Setup-Windows-x64.exe). On a computer with an ARM chip, such as Snapdragon, [`PhClean-Setup-Windows-ARM64.exe`](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Setup-Windows-ARM64.exe) | No |
| Windows 11, without installing | [`PhClean-Portable-Windows-x64.zip`](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Portable-Windows-x64.zip), or [`PhClean-Portable-Windows-ARM64.zip`](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Portable-Windows-ARM64.zip). Unpack it and start `phclean.exe` | No |
| macOS 15 or later, Apple or Intel chip | [`PhClean-macOS.dmg`](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-macOS.dmg). Drag PhClean into Applications | Only if you may not change that folder |
| Ubuntu 24.04 and 26.04 | [`PhClean-Linux-amd64.deb`](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Linux-amd64.deb): `sudo apt install ./PhClean-Linux-amd64.deb` | Yes, because the system installs it for everybody |
| Fedora | [`PhClean-Linux-x86_64.rpm`](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Linux-x86_64.rpm): `sudo dnf install ./PhClean-Linux-x86_64.rpm` | Yes, the same |
| Linux without installing | [`PhClean-Linux-x86_64.AppImage`](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Linux-x86_64.AppImage). Allow it to run in its properties, then start it | No |

Windows 10 22H2 may work, but was not tested. The installer then downloads WebView2 from Microsoft if it is missing. The ZIP does not.

## Check your download

Compare the SHA-256 checksum with the one in `SHA256SUMS` on the releases page:

| System | Command |
|---|---|
| Windows | `Get-FileHash .\file.exe` in PowerShell |
| macOS | `shasum -a 256 file.dmg` |
| Linux | `sha256sum file.AppImage` |

With the [program of GitHub](https://cli.github.com), you can also check that the file was built by the public workflow of this repository:

```text
gh attestation verify file --repo jahidmunshi99/PhClean
```

## What your system says at the first start

**PhClean has no paid signature.** Windows and macOS cannot tell who made it, and say so. Allow it only if you downloaded it from the releases page and the checksum is right.

| System | What it shows | What you can do |
|---|---|---|
| Windows | "Windows protected your PC" | **More info**, then **Run anyway** |
| Windows with Smart App Control on | It blocks PhClean, and [has no exception for one program](https://support.microsoft.com/windows/smart-app-control-faq-285ea03d-fa88-4d56-882e-6698afdb7003) | Wait for a signed version. We do not advise turning this protection off for PhClean |
| macOS | It cannot check PhClean, and offers the Trash | Close the message. Open **System Settings, Privacy & Security**, and choose [**Open Anyway**](https://support.apple.com/guide/mac-help/open-a-mac-app-from-an-unidentified-developer-mh40616/mac) within an hour |
| Linux | Nothing | |

## Update

PhClean does not look for new versions, because it never connects to the internet. **Settings, About, New versions** opens the releases page in your browser. Install the new version over the old one. Your settings and history stay.

## Uninstall

Uninstall PhClean like any other program. On a Mac, move it to the Trash. Linux knows the package as `ph-clean`: `sudo apt remove ph-clean` or `sudo dnf remove ph-clean`. For the ZIP and the AppImage, delete the files. **Your history and settings stay.** Delete their folder yourself if you want them gone:

| System | History and settings | Folder of the web view, without content about you |
|---|---|---|
| Windows | `%LOCALAPPDATA%\PhClean Data` | `%LOCALAPPDATA%\org.phclean.app` |
| macOS | `~/Library/Application Support/PhClean` | `~/Library/WebKit/org.phclean.app`, `~/Library/Caches/org.phclean.app` |
| Linux | `~/.local/share/phclean` | `~/.local/share/org.phclean.app` |

**Put back anything you still need before you remove PhClean**, because single files from a cleaning can only be put back with its History. The files themselves stay in the Recycle Bin or Trash.
