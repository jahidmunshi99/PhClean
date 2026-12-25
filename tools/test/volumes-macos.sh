#!/usr/bin/env bash
# Cleans made-up files on small disk images. Only for a throwaway Mac, because it uses the real Trash.
set -u
[ "${GITHUB_ACTIONS:-}" = true ] || { echo "Only for GitHub's throwaway computers."; exit 2; }
failed=0
for fs in "APFS" "HFS+" "ExFAT"; do
  name="pc-$(echo "$fs" | tr -d +)" # FAT names hold only 11 letters
  hdiutil create -quiet -size 1g -fs "$fs" -volname "$name" "/tmp/$name.dmg" && hdiutil attach -quiet "/tmp/$name.dmg" || { echo "$fs: not run"; continue; }
  expect=clean; [ "$fs" = ExFAT ] && expect=stay # no safe move there, see CLEANING_AND_TRASH.md
  if PHCLEAN_TEST_VOLUME=/Volumes/$name PHCLEAN_TEST_EXPECT=$expect cargo test -q --release --locked -p phclean-clean --test volume -- --nocapture; then
    echo "PASS $fs, $expect"
  else
    echo "FAIL $fs, $expect"; failed=1
  fi
done
exit $failed
