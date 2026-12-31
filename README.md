<div align="center">

<img src="app/public/icon.svg" width="88" height="88" alt="PhClean logo">

# PhClean

**A careful storage cleaner for Windows, macOS and Linux. Free and open source.**

It shows what fills your disk and lets you remove only what you choose. Everything stays on your computer.

[![Latest version](https://img.shields.io/github/v/release/jahidmunshi99/PhClean?include_prereleases&label=latest&color=1453b0)](https://github.com/jahidmunshi99/PhClean/releases)
[![Downloads](https://img.shields.io/github/downloads/jahidmunshi99/PhClean/total?color=1453b0)](https://github.com/jahidmunshi99/PhClean/releases)
[![Tests](https://github.com/jahidmunshi99/PhClean/actions/workflows/engine.yml/badge.svg?branch=main)](https://github.com/jahidmunshi99/PhClean/actions/workflows/engine.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-1453b0)](LICENSE)

<br>

<a href="https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Setup-Windows-x64.exe"><img src="https://img.shields.io/badge/Download_for_Windows-1453b0?style=for-the-badge&logo=windows&logoColor=white" alt="Download for Windows" height="44"></a>
&nbsp;
<a href="https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-macOS.dmg"><img src="https://img.shields.io/badge/Download_for_macOS-111827?style=for-the-badge&logo=apple&logoColor=white" alt="Download for macOS" height="44"></a>
&nbsp;
<a href="https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Linux-amd64.deb"><img src="https://img.shields.io/badge/Download_for_Ubuntu-374151?style=for-the-badge&logo=ubuntu&logoColor=white" alt="Download for Ubuntu" height="44"></a>

<sub>Version 0.9.0 beta &nbsp;|&nbsp; <a href="#download-and-install">All systems</a> · <a href="docs/INSTALLATION.md">Install help</a> · <a href="https://github.com/jahidmunshi99/PhClean/releases">All versions</a> · <a href="docs/INSTALLATION_BN.md">বাংলায় ইনস্টল গাইড</a></sub>

<br><br>

<img src="docs/design/mockup/pictures/03-dashboard-light.webp" alt="The Dashboard as designed, with sample data" width="860">

<sub>A design picture with sample data. More in the <a href="docs/design/SCREENS.md">screen design</a>.</sub>

</div>

> [!WARNING]
> **This is a beta, and it can remove your real files.** It passed all tests on automatic computers, but people have not tested it on their own computers yet. Keep a backup of files that matter, and stay with the Recycle Bin or Trash, so that you can put files back. To look around without any danger, use the [practice version](docs/phase-6/TRY_IT.md) with made-up files.

## Download and install

| Your computer | Download | Size |
|---|---|---|
| Windows 11 | [**PhClean-Setup-Windows-x64.exe**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Setup-Windows-x64.exe) | 3.5 MB |
| Windows 11 with an ARM chip, such as Snapdragon | [**PhClean-Setup-Windows-ARM64.exe**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Setup-Windows-ARM64.exe) | 3 MB |
| Windows without installing | [PhClean-Portable-Windows-x64.zip](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Portable-Windows-x64.zip), [PhClean-Portable-Windows-ARM64.zip](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Portable-Windows-ARM64.zip) | 5 MB |
| Mac with macOS 15 or later, Apple or Intel chip | [**PhClean-macOS.dmg**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-macOS.dmg) | 9 MB |
| Ubuntu 24.04 or 26.04 | [**PhClean-Linux-amd64.deb**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Linux-amd64.deb) | 5 MB |
| Fedora | [**PhClean-Linux-x86_64.rpm**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Linux-x86_64.rpm) | 5 MB |
| Linux without installing | [**PhClean-Linux-x86_64.AppImage**](https://github.com/jahidmunshi99/PhClean/releases/download/v0.9.0/PhClean-Linux-x86_64.AppImage) | 83 MB |

### Windows in three steps

1. Download and open **PhClean-Setup-Windows-x64.exe**.
2. If a blue box says **"Windows protected your PC"**, choose **More info**, then **Run anyway**.
3. Follow the installer. PhClean is then in the Start menu. It needs no administrator.

If **Smart App Control** is on, Windows 11 blocks PhClean and has no exception for one program. We do not advise turning this protection off.

### macOS in four steps

1. Download **PhClean-macOS.dmg**, open it and drag **PhClean** into **Applications**.
2. Open PhClean. macOS says that it cannot check the app. Choose **Done**, not the Trash.
3. Open **System Settings, Privacy & Security**, scroll down and choose **Open Anyway**. Confirm with your password.
4. PhClean opens. You do this only once.

### Linux

```text
sudo apt install ./PhClean-Linux-amd64.deb      Ubuntu
sudo dnf install ./PhClean-Linux-x86_64.rpm     Fedora
chmod +x PhClean-Linux-x86_64.AppImage && ./PhClean-Linux-x86_64.AppImage
```

> [!TIP]
> **Why the warnings?** A paid signature costs money every year, and PhClean has none. GitHub builds each file [in public](https://github.com/jahidmunshi99/PhClean/actions/workflows/packages.yml) from the code in this repository. Every release has checksums and a proof of origin. The [installation page](docs/INSTALLATION.md#check-your-download) shows how to check them.

## What it does

| Tool | Purpose |
|---|---|
| Clean up | Find caches and temporary files that apps can make again |
| Duplicates | Find files with identical contents. One copy always stays |
| Storage | Show the largest folders and files as a map and a table |
| Recycle Bin and Trash | See what waits there, put it back or delete it |
| History | See each cleaning and put its files back |

## What it will never do

- Remove anything without a preview and your confirmation.
- Touch system files, passwords, browser profiles or your documents as "junk".
- Ask for administrator rights.
- Send information about your files anywhere. See [PRIVACY.md](PRIVACY.md).
- Clean the registry, "boost" memory or frighten you with scores.

These rules are part of the [safety policy](docs/architecture/CLEANING_SAFETY_POLICY.md).

## Status

Version 0.9.0 is a beta. Version 1.0 comes after tests by people on their own computers. What is open is in the [list of open points](docs/project/OUTSTANDING.md), and the [phase tracker](docs/project/PHASE_TRACKER.md) shows the whole project. Found a problem? [Open an issue](https://github.com/jahidmunshi99/PhClean/issues).

## Learn more

| | |
|---|---|
| All documents | [docs/README.md](docs/README.md) |
| Plan | [Roadmap](docs/ROADMAP.md) |
| Help | [Contributing](CONTRIBUTING.md), [code of conduct](CODE_OF_CONDUCT.md), [support](SUPPORT.md) |
| Report a safety problem | [SECURITY.md](SECURITY.md) |

## License

[MIT](LICENSE), copyright 2026 Proghive. Libraries by others keep their own licenses, see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
