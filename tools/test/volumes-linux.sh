#!/usr/bin/env bash
# Cleans made-up files on small test volumes. Only for a throwaway Linux computer, because it needs sudo to mount them.
set -u
[ "${GITHUB_ACTIONS:-}" = true ] || { echo "Only for GitHub's throwaway computers."; exit 2; }
failed=0
for fs in ext4 btrfs xfs vfat exfat; do
  image=/tmp/$fs.img; mount=/tmp/volume-$fs
  truncate -s 1G "$image"; mkdir "$mount"
  sudo "mkfs.$fs" "$image" >/dev/null 2>&1
  options=loop; case $fs in vfat|exfat) options=loop,uid=$(id -u) ;; esac
  if ! sudo mount -o "$options" "$image" "$mount"; then echo "$fs: not run, it could not be mounted here"; continue; fi
  case $fs in vfat|exfat) ;; *) sudo chown "$(id -u)" "$mount" ;; esac
  if PHCLEAN_TEST_VOLUME=$mount PHCLEAN_TEST_EXPECT=clean cargo test -q --release --locked -p phclean-clean --test volume -- --nocapture; then
    echo "PASS $fs"
  else
    echo "FAIL $fs"; failed=1
  fi
  sudo umount "$mount"; rm "$image"
done
exit $failed
