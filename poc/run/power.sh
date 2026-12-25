#!/usr/bin/env bash
# P4-11: cuts the power at every step of a cleaning, on small test volumes. Linux only, needs root.
# The volume is a file. At the chosen step the program is killed and the file is copied at once.
# The copy holds only what had reached the disk, like a real disk after a power cut.
set -eu
exec 2>/dev/null   # hides the shell's "Aborted" lines
[ "$(id -u)" = 0 ] || { echo "Needs root to mount the test volumes."; exit 2; }
poc=$(cd "$(dirname "$0")/../files" && pwd)/target/release/phclean-poc-files
work=$(mktemp -d /tmp/phclean-poc-power-XXXXXX)
live=$work/live; copy=$work/copy; other=$work/other; mkdir "$live" "$copy" "$other"
trap 'umount -q "$live" "$copy" "$other" 2>/dev/null || true; rm -r "$work"' EXIT
bad=0
printf '### P4-11 Power cut at every step\n\n| Result | Volume | Observed |\n|---|---|---|\n'
for fs in ext4 btrfs xfs; do
  command -v "mkfs.$fs" >/dev/null || { echo "| not run | $fs | no tools here |"; continue; }
  ends=""; cuts=0; wrong=0
  for step in $(seq 1 40); do
    truncate -s 400M "$work/disk"; "mkfs.$fs" -q "$work/disk" >/dev/null 2>&1
    mount -o loop "$work/disk" "$live" 2>/dev/null || { ends="could not be mounted"; break; }
    root=$("$poc" crash-setup --at "$live"); sync -f "$live"
    if "$poc" crash-child --title clean --n "$step" --at "$root" 2>/dev/null; then done=1; else done=0; fi
    cp --sparse=always "$work/disk" "$work/after"   # the power is gone now
    umount "$live"; rm "$work/disk"
    [ $done = 1 ] && { rm "$work/after"; break; }
    options=loop; [ $fs = xfs ] && options=loop,nouuid
    mount -t tmpfs none "$other"   # the system now gives the volume another device number, as after a restart
    mount -o $options "$work/after" "$copy"
    cuts=$((cuts + 1))
    "$poc" crash-child --title recover --n 0 --at "$copy${root#"$live"}" 2>/dev/null || wrong=$((wrong + 1))
    end=$("$poc" crash-verify --at "$copy${root#"$live"}") || wrong=$((wrong + 1))
    ends="$ends$end;"
    umount "$copy"; umount "$other"; rm "$work/after"
  done
  summary=$(printf '%s' "$ends" | tr ';' '\n' | sort | uniq -c | awk '{$1=$1; print}' | paste -sd, | sed 's/,/, /g')
  if [ $wrong = 0 ] && [ $cuts -gt 0 ]; then result=PASS; else result='**FAIL**'; bad=1; fi
  echo "| $result | $fs | $cuts power cuts. $summary |"
done
echo
exit $bad
