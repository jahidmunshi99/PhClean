#!/usr/bin/env bash
# Installs a package, starts it, removes it, and looks at what is left. Linux and macOS.
# The program shows that its engine started by creating its notes in the folder of the user.
# Usage: install.sh <package>
set -eu
[ "${PHCLEAN_THROWAWAY:-}" = true ] || { echo "Only for throwaway computers."; exit 2; }
package=$(realpath "$1")
case $(uname) in Darwin) own="$HOME/Library/Application Support/PhClean" ;; *) own="${XDG_DATA_HOME:-$HOME/.local/share}/phclean" ;; esac
# The version that only looks keeps its notes in a marked temporary folder instead.
look=; kept='the notes of the user'; case $(basename "$package") in *Look*|*look*) look=yes; kept="nothing"; own=$(mktemp -d)/none ;; esac
notes() { if [ -n "$look" ]; then ls "${TMPDIR:-/tmp}"/phclean-test-"$(pgrep -x phclean | head -1)"-*/PhClean/phclean.db >/dev/null 2>&1; else [ -s "$own/phclean.db" ]; fi; }
say() { echo "| $(basename "$package") | $1 |" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"; }
start() { # the program and its arguments
  rm -rf "$own"
  if [ "$(uname)" = Linux ]; then xvfb-run -a "$@" >/tmp/app.log 2>&1 & else "$@" >/tmp/app.log 2>&1 & fi
  for _ in $(seq 60); do if notes; then break; fi; sleep 0.5; done
  notes || { say '**FAIL**, it did not start'; cat /tmp/app.log; exit 1; }
  sleep 3
  pgrep -x phclean >/dev/null || { say '**FAIL**, it ended by itself'; cat /tmp/app.log; exit 1; }
  pkill -TERM -x phclean; sleep 2
}
gone() { for path in "$@"; do if [ -e "$path" ]; then say "**FAIL**, $path is left"; exit 1; fi; done; }
case $package in
  *.deb)
    sudo apt-get install -y -q "$package" >/dev/null
    start phclean
    files=$(dpkg -L "$(dpkg-deb -f "$package" Package)" | while read -r f; do if [ -f "$f" ]; then echo "$f"; fi; done)
    sudo apt-get remove -y -q "$(dpkg-deb -f "$package" Package)" >/dev/null
    while read -r f; do gone "$f"; done <<<"$files" ;;
  *.rpm)
    sudo dnf install -y -q "$package" >/dev/null
    start phclean
    name=$(rpm -qp --qf '%{NAME}' "$package"); files=$(rpm -ql "$name" | while read -r f; do if [ -f "$f" ]; then echo "$f"; fi; done)
    sudo dnf remove -y -q "$name" >/dev/null
    while read -r f; do gone "$f"; done <<<"$files" ;;
  *.AppImage)
    chmod +x "$package"
    APPIMAGE_EXTRACT_AND_RUN=1 start "$package" ;;
  *.dmg)
    at=$(hdiutil attach -nobrowse "$package" | sed -n 's/^.*\(\/Volumes\/.*\)$/\1/p' | tail -1)
    app=$(basename "$at"/*.app)
    cp -R "$at/$app" /Applications/; hdiutil detach -quiet "$at"
    codesign --verify --deep --strict "/Applications/$app"
    start "/Applications/$app/Contents/MacOS/phclean"
    lipo -archs "/Applications/$app/Contents/MacOS/phclean"
    rm -r "/Applications/$app" ;;
esac
# The notes hold the list for putting files back. They stay on purpose, and the guide says how to remove them.
[ -n "$look" ] || [ -s "$own/phclean.db" ] || { say '**FAIL**, the notes of the user are gone'; exit 1; }
# The web view of the system keeps a folder of its own for each program.
left=$(cd "$HOME" && ls -d "${XDG_DATA_HOME:-.local/share}"/org.phclean.* .cache/org.phclean.* Library/{WebKit,Caches,Preferences}/org.phclean.* 2>/dev/null | tr '\n' ' ' || true)
say "PASS: installed, started, removed. Left: $kept${left:+, and from the web view: $left}"
