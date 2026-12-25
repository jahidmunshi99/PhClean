#!/usr/bin/env bash
# Runs all file checks on a throwaway Linux computer. Uses sudo to make small test volumes.
set -u
[ "${GITHUB_ACTIONS:-}" = true ] || { echo "Only for GitHub's throwaway computers. See poc/README.md."; exit 2; }
cd "$(dirname "$0")/../files"
poc=$PWD/target/release/phclean-poc-files
out=$PWD/results.md
system="$(. /etc/os-release; echo "$PRETTY_NAME"), kernel $(uname -r)"
failed=0
run() { "$poc" "$@" >>"$out" || failed=1; }

printf '# %s\n\n' "$system" >"$out"
sudo apt-get install -y -q btrfs-progs xfsprogs exfatprogs dosfstools >/dev/null
run moves --title "$(findmnt -no FSTYPE -T /tmp)" --other /dev/shm
run race --title "$(findmnt -no FSTYPE -T /tmp)" --n 1000000
for fs in btrfs xfs ext4 vfat exfat; do
  image=/tmp/$fs.img; mount=/tmp/volume-$fs
  truncate -s 1G "$image"; mkdir "$mount"
  sudo "mkfs.$fs" "$image" >/dev/null 2>&1
  options=loop; case $fs in vfat|exfat) options=loop,uid=$(id -u) ;; esac
  if sudo mount -o "$options" "$image" "$mount"; then
    case $fs in vfat|exfat) ;; *) sudo chown "$(id -u)" "$mount" ;; esac
    run moves --at "$mount" --title "$fs" --other /tmp
    case $fs in vfat|exfat) ;; *) run race --at "$mount" --title "$fs" ;; esac
  else
    printf '%s could not be mounted here.\n\n' "$fs" >>"$out"
  fi
done
run trash
run cloud
run crash
sudo ./../run/power.sh >>"$out" || failed=1
run speed --title "$(findmnt -no FSTYPE -T /tmp)"

browsers() {
  # With a window on a made-up screen, because browsers without a window use other folders.
  # The image installs this helper without the rights that Edge asks for.
  sudo chown root /opt/microsoft/msedge/msedge-sandbox; sudo chmod 4755 /opt/microsoft/msedge/msedge-sandbox
  Xvfb :77 >/dev/null 2>&1 &
  export DISPLAY=:77
  sleep 1
  google-chrome --no-first-run --no-default-browser-check https://example.com/ >/tmp/chrome.log 2>&1 &
  microsoft-edge --no-first-run --no-default-browser-check https://example.com/ >/tmp/edge.log 2>&1 &
  firefox https://example.com/ >/tmp/firefox.log 2>&1 &
  sleep 40
  run browsers --expect running
  ps -eo comm= | grep -iE "chrom|edge|fire" | sort | uniq -c
  tail -n 3 /tmp/chrome.log /tmp/edge.log /tmp/firefox.log
  pkill -9 chrome; pkill -9 msedge; pkill -9 firefox; sleep 5
  run browsers --expect closed
}
browsers
exit $failed
