# Installation

**There is no download yet.** Any program that calls itself PhClean today does not come from this project.

Releases will appear only on the [releases page](https://github.com/jahidmunshi99/PhClean/releases) of this repository.

## Planned needs

| System | Needed |
|---|---|
| Windows | Windows 11 x64. Windows 10 22H2 may work |
| macOS | macOS 15 or later. Apple silicon, or Intel up to macOS 26 |
| Linux | Ubuntu 24.04 or 26.04, or current Fedora, with a desktop |

PhClean will install for one user and never ask for an administrator. Only DEB and RPM packages need one, because the system installs them for everybody.

## Check a download, once releases exist

Compare the SHA-256 checksum with the one on the releases page:

| System | Command |
|---|---|
| Windows | `Get-FileHash .\file.exe` in PowerShell |
| macOS | `shasum -a 256 file.dmg` |
| Linux | `sha256sum file.AppImage` |

## Uninstall

Planned: removing PhClean leaves your history and settings unless you ask to delete them. **Put back anything you still need before you remove PhClean**, because single files from a cleaning can only be put back with its History. The files themselves stay in the Recycle Bin or Trash.
