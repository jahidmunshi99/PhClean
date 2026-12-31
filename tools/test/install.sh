#!/usr/bin/env bash
# Installs a package, starts it, removes it, and looks at what is left. Linux and macOS.
# The program shows that its engine started by opening its notes in the folder of the user.
# With a newer package as the second argument, it updates before it removes. The notes of the user must stay the same file.
# Usage: install.sh <package> [<newer package>]
set -eu
[ "${PHCLEAN_THROWAWAY:-}" = true ] || { echo "Only for throwaway computers."; exit 2; }
[ $# -le 2 ] || { echo "Too many files: $*"; exit 2; }
package=$(realpath "$1"); next=${2:+$(realpath "$2")}
case $(uname) in Darwin) own="$HOME/Library/Application Support/PhClean" ;; *) own="${XDG_DATA_HOME:-$HOME/.local/share}/phclean" ;; esac
# The version that only looks keeps its notes in a marked temporary folder instead.
look=; kept='the notes of the user'; case $(basename "$package") in *Look*|*look*) look=yes; kept="nothing"; own=$(mktemp -d)/none ;; esac
# Is the program running, with its engine open? Notes of an earlier start prove nothing, so it must hold them open itself.
notes() {
  pid=$(pgrep -x phclean | head -1); [ -n "$pid" ] || return 1
  if [ -n "$look" ]; then ls "${TMPDIR:-/tmp}"/phclean-test-"$pid"-*/PhClean/phclean.db >/dev/null 2>&1
  elif [ "$(uname)" = Linux ]; then readlink "/proc/$pid/fd/"* 2>/dev/null | grep -qx "$own/phclean.db"
  else lsof -a -p "$pid" "$own/phclean.db" >/dev/null 2>&1; fi
}
say() { echo "| $(basename "$package") | $1 |" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"; }
number() { ls -i "$own/phclean.db" | awk '{ print $1 }'; }
start() { # the program and its arguments
  # With a session of its own, as on a desktop. Otherwise the portal of the desktop is started without a screen, and GTK
  # waits 25 seconds for it in every program.
  if [ "$(uname)" = Linux ]; then xvfb-run -a dbus-run-session -- "$@" >/tmp/app.log 2>&1 & else "$@" >/tmp/app.log 2>&1 & fi
  began=$SECONDS
  for _ in $(seq 120); do if notes; then break; fi; sleep 0.5; done
  took=$((SECONDS - began))
  notes || { say '**FAIL**, it did not start'; cat /tmp/app.log; exit 1; }
  sleep 3
  pgrep -x phclean >/dev/null || { say '**FAIL**, it ended by itself'; cat /tmp/app.log; exit 1; }
  pkill -TERM -x phclean; sleep 2
  say "started in about $took s"
}
# Puts the program there again or newer, starts it, and compares the notes.
update() { # how to install, the version it must have afterwards, and how to ask for it
  [ -n "$next" ] || return 0
  before=$(number)
  $1 "$next"
  [ "$($3)" = "$2" ] || { say "**FAIL**, after the update it is version $($3), not $2"; exit 1; }
  start "${@:4}"
  [ "$(number)" = "$before" ] || { say '**FAIL**, the update replaced the notes of the user'; exit 1; }
  if [ -n "$2" ]; then what="updated to $2"; else what="started $(basename "$next") after it"; fi
  say "PASS: $what, the notes of the user stayed"
}
gone() { for path in "$@"; do if [ -e "$path" ]; then say "**FAIL**, $path is left"; exit 1; fi; done; }
rm -rf "$own"
case $package in
  *.deb)
    name=$(dpkg-deb -f "$package" Package)
    put() { sudo apt-get install -y -q "$1" >/dev/null; }
    version() { dpkg-query -W -f '${Version}' "$name"; }
    put "$package"
    start phclean
    if [ -n "$next" ]; then update put "$(dpkg-deb -f "$next" Version)" version phclean; fi
    files=$(dpkg -L "$name" | while read -r f; do if [ -f "$f" ]; then echo "$f"; fi; done)
    sudo apt-get remove -y -q "$name" >/dev/null
    while read -r f; do gone "$f"; done <<<"$files" ;;
  *.rpm)
    name=$(rpm -qp --qf '%{NAME}' "$package")
    put() { sudo dnf install -y -q "$1" >/dev/null; }
    version() { rpm -q --qf '%{VERSION}' "$name"; }
    put "$package"
    start phclean
    if [ -n "$next" ]; then update put "$(rpm -qp --qf '%{VERSION}' "$next")" version phclean; fi
    files=$(rpm -ql "$name" | while read -r f; do if [ -f "$f" ]; then echo "$f"; fi; done)
    sudo dnf remove -y -q "$name" >/dev/null
    while read -r f; do gone "$f"; done <<<"$files" ;;
  *.AppImage)
    chmod +x "$package"
    start "$package"
    # A newer AppImage is just another file, and it does not tell its version. So this only proves that it is a different
    # file, that it starts, and that it keeps the notes.
    if [ -n "$next" ]; then
      if cmp -s "$package" "$next"; then say '**FAIL**, the newer file is the same file'; exit 1; fi
      update 'chmod +x' '' true "$next"
    fi ;;
  *.dmg)
    put() {
      at=$(hdiutil attach -nobrowse "$1" | sed -n 's/^.*\(\/Volumes\/.*\)$/\1/p' | tail -1)
      app=$(basename "$at"/*.app)
      rm -rf "/Applications/$app"; cp -R "$at/$app" /Applications/; hdiutil detach -quiet "$at"
      codesign --verify --deep --strict "/Applications/$app"
    }
    version() { plutil -extract CFBundleShortVersionString raw "/Applications/$app/Contents/Info.plist"; }
    put "$package"
    program="/Applications/$app/Contents/MacOS/phclean"
    start "$program"
    # What macOS thinks of a program without a paid signature. Nothing here hides it.
    say "chips: $(lipo -archs "$program"). Gatekeeper: $(spctl --assess --type execute "/Applications/$app" 2>&1 | tail -1)"
    if [ -n "$next" ]; then update put "$(basename "$next" | cut -d_ -f2)" version "$program"; fi
    rm -r "/Applications/$app" ;;
esac
# The notes hold the list for putting files back. They stay on purpose, and the guide says how to remove them.
[ -n "$look" ] || [ -s "$own/phclean.db" ] || { say '**FAIL**, the notes of the user are gone'; exit 1; }
# The web view of the system keeps a folder of its own for each program.
left=$(cd "$HOME" && ls -d "${XDG_DATA_HOME:-.local/share}"/org.phclean.* .cache/org.phclean.* Library/{WebKit,Caches,Preferences}/org.phclean.* 2>/dev/null | tr '\n' ' ' || true)
say "PASS: installed, started, removed. Left: $kept${left:+, and from the web view: $left}"
