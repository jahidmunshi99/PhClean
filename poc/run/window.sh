#!/usr/bin/env bash
# Installs the packages of the test window on a throwaway computer, starts them, and removes them again.
set -u
[ "${GITHUB_ACTIONS:-}" = true ] || { echo "Only for GitHub's throwaway computers. See poc/README.md."; exit 2; }
cd "$(dirname "$0")/../window"
out=$PWD/results.md
bundle=$PWD/target/release/bundle
failed=0
export PHCLEAN_POC_RESULT=$PWD/one.md
: >"$out"

# start "what" command...
start() {
  what=$1; shift
  rm -f one.md
  "$@" >start.log 2>&1 &
  pid=$!
  for _ in $(seq 90); do [ -s one.md ] && break; sleep 1; done
  if [ -s one.md ]; then
    printf '### %s: starts\n\n' "$what" >>"$out"; cat one.md >>"$out"; echo >>"$out"
  else
    printf '### %s: **did not start**\n\n```text\n%s\n```\n\n' "$what" "$(tail -20 start.log)" >>"$out"
    failed=1
  fi
  sleep 1; kill $pid 2>/dev/null
}
note() { printf -- '- %s\n' "$1" >>"$out"; }
sizes() { for f in "$@"; do note "$(basename "$f"): $(($(wc -c <"$f") / 1000)) KB"; done; }

case $(uname -s) in
Linux)
  printf '# %s\n\n' "$(. /etc/os-release; echo "$PRETTY_NAME")" >>"$out"
  deb=$(ls "$bundle"/deb/*.deb) rpm=$(ls "$bundle"/rpm/*.rpm) app=$(ls "$bundle"/appimage/*.AppImage)
  sizes "$deb" "$rpm" "$app"; echo >>"$out"
  cp "$deb" /tmp/test.deb
  sudo apt-get install -y -q /tmp/test.deb >/dev/null || failed=1
  start "DEB, installed" xvfb-run -a phclean-poc-window
  start "AppImage" env APPIMAGE_EXTRACT_AND_RUN=1 xvfb-run -a "$app"
  # Fedora, in a container. This tests the package, not a Fedora desktop.
  mkdir -p fedora; cp "$rpm" fedora/test.rpm; cp "$app" fedora/test.AppImage; chmod 777 fedora
  docker run --rm -v "$PWD/fedora:/t" -e PHCLEAN_POC_RESULT=/t/rpm.md fedora:latest sh -c '
    . /etc/os-release; echo "$PRETTY_NAME" >/t/name
    dnf install -y -q /t/test.rpm xorg-x11-server-Xvfb xauth >/t/dnf.log 2>&1
    timeout 90 xvfb-run -a phclean-poc-window >/t/start.log 2>&1
    PHCLEAN_POC_RESULT=/t/app.md APPIMAGE_EXTRACT_AND_RUN=1 timeout 90 xvfb-run -a /t/test.AppImage >/t/app.log 2>&1; true'
  for kind in rpm app; do
    if [ -s fedora/$kind.md ]; then
      printf '### %s in %s: starts\n\n' "$kind" "$(cat fedora/name)" >>"$out"; cat fedora/$kind.md >>"$out"; echo >>"$out"
    else
      printf '### %s in Fedora: **did not start**\n\n```text\n%s\n```\n\n' "$kind" "$(tail -15 fedora/dnf.log fedora/start.log fedora/app.log 2>&1)" >>"$out"; failed=1
    fi
  done
  ;;
Darwin)
  printf '# macOS %s, %s\n\n' "$(sw_vers -productVersion)" "$(uname -m)" >>"$out"
  dmg=$(ls "$bundle"/dmg/*.dmg)
  sizes "$dmg"
  hdiutil attach -quiet -nobrowse -mountpoint /tmp/dmg "$dmg"
  mkdir -p ~/Applications; cp -R "/tmp/dmg/PhClean Test Window.app" ~/Applications/
  hdiutil detach -quiet /tmp/dmg
  app=~/Applications/"PhClean Test Window.app"
  note "Signature: $(codesign -dv "$app" 2>&1 | grep -i signature || echo none)"
  note "Would Gatekeeper accept a download of it: $(spctl -a -t exec "$app" 2>&1 | sed 's/.*: //' | head -1)"
  note "The signature fits the app: $(codesign --verify --deep --strict "$app" 2>&1 && echo yes)"
  echo >>"$out"
  # "open" starts it the way a double click does.
  start "DMG, copied to Applications" open -n -W --stdout "$PWD/app.log" --stderr "$PWD/app.log" --env "PHCLEAN_POC_RESULT=$PHCLEAN_POC_RESULT" "$app"
  if [ $failed = 1 ]; then
    { echo '```text'; pgrep -fl phclean-poc-window; tail -20 app.log; ls -t ~/Library/Logs/DiagnosticReports 2>/dev/null | head -5
      log show --last 3m --style compact --predicate 'process == "phclean-poc-window"' 2>/dev/null | grep -iv "debug" | tail -30; echo '```'; } >>"$out"
  fi
  ;;
*)
  printf '# Windows %s, %s\n\n' "$(cmd //c ver | tr -d '\r\n')" "$PROCESSOR_ARCHITECTURE" >>"$out"
  setup=$(ls "$bundle"/nsis/*-setup.exe)
  sizes "$setup"
  note "Signature: $(powershell -NoProfile -Command "(Get-AuthenticodeSignature '$(cygpath -w "$setup")').Status")"
  "$setup" //S
  dir=$(cygpath "$LOCALAPPDATA")/"PhClean Test Window"
  for _ in $(seq 60); do [ -f "$dir/uninstall.exe" ] && break; sleep 1; done
  note "Installed for one user, without an administrator's question, in %LOCALAPPDATA%: $([ -f "$dir/phclean-poc-window.exe" ] && echo yes || { echo no; })"
  echo >>"$out"
  PHCLEAN_POC_RESULT=$(cygpath -w "$PWD/one.md")
  start "Installer" "$dir/phclean-poc-window.exe"
  "$dir/uninstall.exe" //S
  for _ in $(seq 30); do [ -f "$dir/phclean-poc-window.exe" ] || break; sleep 1; done
  note "Uninstalled: $([ -f "$dir/phclean-poc-window.exe" ] && echo no || echo yes)"
  ;;
esac
exit $failed
