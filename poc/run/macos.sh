#!/usr/bin/env bash
# Runs all file checks on a throwaway Mac. Makes small disk images as test volumes.
set -u
[ "${GITHUB_ACTIONS:-}" = true ] || { echo "Only for GitHub's throwaway computers. See poc/README.md."; exit 2; }
cd "$(dirname "$0")/../files"
poc=$PWD/target/release/phclean-poc-files
out=$PWD/results.md
failed=0
# Every run has a time limit, because a call can wait for a question that nobody sees.
run() {
  echo "$(date +%T) $*"
  perl -e 'alarm shift; exec @ARGV' 600 "$poc" "$@" >>"$out" || { failed=1; echo "ended with $?: $*"; }
}

printf '# macOS %s, %s\n\n' "$(sw_vers -productVersion)" "$(uname -m)" >"$out"
for fs in "APFS" "HFS+" "ExFAT"; do
  name="pc-$(echo "$fs" | tr -d +)" # FAT names hold only 11 letters
  hdiutil create -quiet -size 1g -fs "$fs" -volname "$name" "/tmp/$name.dmg" && hdiutil attach -quiet "/tmp/$name.dmg"
done
run moves --title "APFS, main disk" --other /Volumes/pc-APFS
run race --title "APFS, main disk" --n 300000
run moves --at /Volumes/pc-APFS --title "APFS disk image"
run moves --at /Volumes/pc-HFS --title "HFS+ disk image"
run moves --at /Volumes/pc-ExFAT --title "ExFAT disk image"
run trash --real-trash yes --title "APFS, main disk"
run trash --real-trash yes --at /Volumes/pc-APFS --title "APFS disk image"
run trash --real-trash yes --at /Volumes/pc-ExFAT --title "ExFAT disk image"
run cloud
run crash
run speed --title "APFS" --n 200000

browsers() {
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --no-first-run --no-default-browser-check https://example.com/ >/dev/null 2>&1 &
  "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge" --no-first-run --no-default-browser-check https://example.com/ >/dev/null 2>&1 &
  "/Applications/Firefox.app/Contents/MacOS/firefox" https://example.com/ >/dev/null 2>&1 &
  sleep 40
  run browsers --expect running
  pkill -f "Google Chrome"; pkill -f "Microsoft Edge"; pkill firefox; sleep 5
  run browsers --expect closed
}
browsers
exit $failed
