#!/usr/bin/env bash
# Copies the finished packages of one build into a folder. On Windows it also makes the ZIP that needs no installation.
# Usage: collect-packages.sh <profile: release or checked> <folder>
set -euo pipefail
profile=$1 to=$2
mkdir -p "$to"
# Only our own packages: Tauri keeps its tools for the AppImage in the same folder, and they are AppImages too.
find target -path "*/$profile/bundle/*" -name 'PhClean*' \( -name '*.deb' -o -name '*.rpm' -o -name '*.AppImage' -o -name '*.dmg' -o -name '*-setup.exe' \) -exec cp {} "$to/" \;
setup=$(find "$to" -name '*-setup.exe')
if [ -n "$setup" ]; then
  name=$(basename "$setup" -setup.exe)
  folder=$(mktemp -d)
  cp "target/$profile/phclean.exe" "$folder/"
  cp LICENSE "$folder/LICENSE.txt"
  node tools/licenses.mjs "$folder/LICENSES-OF-OTHERS.txt"
  cat > "$folder/README.txt" <<'END'
PhClean without installation: start phclean.exe.

It needs WebView2, which is part of Windows 11. Settings and history are in the folder "PhClean Data" of your user
(%LOCALAPPDATA%), the same as with the installer, not beside the program.
END
  (cd "$folder" && 7z a -tzip -bso0 archive.zip ./*)
  mv "$folder/archive.zip" "$to/$name-portable.zip"
fi
ls -l "$to"
