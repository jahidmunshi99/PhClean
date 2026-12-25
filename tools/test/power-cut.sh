#!/usr/bin/env bash
# Cuts the power at every step of a cleaning, on small test volumes. Linux only, needs root.
# The volume is a file. At the chosen step the program is killed and the file is copied at once.
# The copy holds only what had reached the disk, like a real disk after a power cut.
# Usage: power-cut.sh <test program "kill">, built with `cargo test --profile checked -p phclean-clean --test kill --no-run`
set -eu
[ "$(id -u)" = 0 ] || { echo "Needs root to mount the test volumes."; exit 2; }
kill_test=$(realpath "$1")
work=$(mktemp -d /tmp/phclean-power-XXXXXX)
live=$work/live; other=$work/other; mkdir "$live" "$other"
trap 'umount -q "$live" "$other" 2>/dev/null || true; rm -r "$work"' EXIT
child() { # job, step, folder
  PHCLEAN_TEST_JOB=$1 PHCLEAN_TEST_KILL_AT=$2 PHCLEAN_TEST_ROOT=$3 "$kill_test" --exact child --nocapture 2>&1
}
bad=0
echo "| Result | Volume | Method | Power cuts |"; echo "|---|---|---|---|"
for fs in ext4 btrfs xfs; do
  command -v "mkfs.$fs" >/dev/null || { echo "| not run | $fs | | no tools here |"; continue; }
  for job in trash delete single; do
    cuts=0; wrong=0
    for step in $(seq 1 60); do
      truncate -s 400M "$work/disk"; "mkfs.$fs" -q "$work/disk" >/dev/null 2>&1
      mount -o loop "$work/disk" "$live"
      root=$(child "make files" 0 "$live" | sed -n 's/^.*ROOT=//p'); sync -f "$live"
      { child "$job" "$step" "$root" >"$work/log" && ended=1 || ended=0; } 2>/dev/null
      cp --sparse=always "$work/disk" "$work/after"   # the power is gone now
      umount "$live"; rm "$work/disk"
      [ $ended = 1 ] && { rm "$work/after"; break; }
      mount -t tmpfs none "$other"   # the system now gives the volume another device number, as after a restart
      options=loop; [ $fs = xfs ] && options=loop,nouuid
      mount -o $options "$work/after" "$live"
      cuts=$((cuts + 1))
      decision=put-back; [ $((step % 2)) = 0 ] && decision=finish
      child "check $job $decision" 0 "$root" >"$work/log" || { wrong=$((wrong + 1)); echo "$fs, $job, step $step:"; grep -A8 panicked "$work/log" || cat "$work/log"; }
      umount "$live"; umount "$other"; rm "$work/after"
    done
    if [ $wrong = 0 ] && [ $cuts -gt 5 ]; then result=PASS; else result='**FAIL**'; bad=1; fi
    echo "| $result | $fs | $job | $cuts, $wrong with a problem |"
  done
done
exit $bad
