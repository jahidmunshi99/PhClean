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
run speed --title "$(findmnt -no FSTYPE -T /tmp)"

browsers() {
  google-chrome --headless=new --no-first-run https://example.com/ >/dev/null 2>&1 &
  microsoft-edge --headless=new --no-first-run https://example.com/ >/dev/null 2>&1 &
  firefox --headless https://example.com/ >/dev/null 2>&1 &
  sleep 25
  run browsers --expect running
  pkill chrome; pkill msedge; pkill firefox; sleep 5
  run browsers --expect closed
}
browsers
exit $failed
