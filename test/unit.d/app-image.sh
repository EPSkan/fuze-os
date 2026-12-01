#!/bin/bash
# Failed image assembly must leave the previous disk and its matching boot files together.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
repo=$tmp/repo
mkdir -p "$repo/tools/image" "$repo/install" "$repo/packaging" "$repo/build/repo" "$repo/build/app-image" "$tmp/bin"
cp "$ROOT/tools/image/build" "$repo/tools/image/build"
cp "$ROOT/packaging/lists.sh" "$repo/packaging/lists.sh"
cp -a "$ROOT/tools/image/overlay" "$repo/tools/image/overlay"
for name in Image initramfs-linux.img base.qcow2; do echo previous >"$repo/build/app-image/$name"; done
echo packages >"$repo/build/repo/fuze.db"
export IMAGE_TEST_ROOT=$tmp/root IMAGE_TEST_CALLS=$tmp/calls
cat >"$tmp/bin/cp" <<'SH'
#!/bin/bash
# The image builder uses GNU cp in Linux; the fixture also runs on macOS.
arguments=()
for argument in "$@"; do
  [[ $argument == --no-preserve=ownership ]] || arguments+=("$argument")
done
/bin/cp "${arguments[@]}"
SH
cat >"$tmp/bin/pacstrap" <<'SH'
#!/bin/bash
echo "$3" >"$IMAGE_TEST_ROOT"
mkdir -p "$3/boot" "$3/etc/pacman.d" "$3/var/cache/pacman/pkg"
echo 'Server = local' >"$3/etc/pacman.d/mirrorlist"
echo kernel >"$3/boot/Image"
echo initramfs >"$3/boot/initramfs-linux.img"
echo cache >"$3/var/cache/pacman/pkg/download"
SH
cat >"$repo/install/run" <<'SH'
#!/bin/bash
grep -qx 'HandlePowerKey=poweroff' "$2/etc/systemd/logind.conf.d/90-vm.conf" || exit 1
grep -qx '10.0.2.2 mac.fuze' "$2/etc/hosts" || exit 1
grep -qx '%wheel ALL=(ALL:ALL) ALL' "$2/etc/sudoers.d/20-fuze-admin" || exit 1
[[ $(stat -c %a "$2/etc/sudoers.d/20-fuze-admin" 2>/dev/null || stat -f %Lp "$2/etc/sudoers.d/20-fuze-admin") == 440 ]] || exit 1
printf '[options]\nServer = file:///srv/fuze-os/build/repo\n' >"$2/etc/pacman.conf"
SH
cat >"$tmp/bin/uname" <<'SH'
#!/bin/bash
echo aarch64
SH
cat >"$tmp/bin/findmnt" <<'SH'
#!/bin/bash
echo "${IMAGE_TEST_FS:-btrfs}"
SH
cat >"$tmp/bin/df" <<'SH'
#!/bin/bash
printf 'Filesystem 1024-blocks Used Available Capacity Mounted\nmock 60000000 0 %s 0%% /\n' "${IMAGE_TEST_SPACE_KIB:-52428800}"
SH
cat >"$tmp/bin/mountpoint" <<'SH'
#!/bin/bash
exit 1
SH
cat >"$tmp/bin/arch-chroot" <<'SH'
#!/bin/bash
[[ $2 != chpasswd ]] || cat >/dev/null
exit 0
SH
cat >"$tmp/bin/chattr" <<'SH'
#!/bin/bash
echo "$*" >>"$IMAGE_TEST_CALLS"
SH
cat >"$tmp/bin/truncate" <<'SH'
#!/bin/bash
echo "$2" >"$IMAGE_TEST_ROOT.capacity"
touch "$3"
SH
cat >"$tmp/bin/mkfs.ext4" <<'SH'
#!/bin/bash
exit "${IMAGE_TEST_FAILURE:-0}"
SH
cat >"$tmp/bin/qemu-img" <<'SH'
#!/bin/bash
input=${@: -2:1}
[[ -f $input && ! -d ${input%.img} ]] || exit 1
echo disk >"${!#}"
SH
for name in mount umount sed; do printf '#!/bin/bash\nexit 0\n' >"$tmp/bin/$name"; done
chmod +x "$tmp/bin/"* "$repo/install/run"

for available in 1024 16777216; do
  if IMAGE_TEST_SPACE_KIB=$available PATH="$tmp/bin:$PATH" bash "$repo/tools/image/build" --app >"$tmp/output" 2>&1; then
    fail "app-image: insufficient host space was ignored"
  fi
done
[[ ! -e $IMAGE_TEST_ROOT ]] || fail "app-image: staging started before checking host space"
status=0
IMAGE_TEST_FAILURE=23 PATH="$tmp/bin:$PATH" bash "$repo/tools/image/build" --app >"$tmp/output" 2>&1 || status=$?
[[ $status == 23 ]] || fail "app-image: assembly failure was ignored" "$(cat "$tmp/output")"
for name in Image initramfs-linux.img base.qcow2; do
  [[ $(<"$repo/build/app-image/$name") == previous ]] || fail "app-image: failed assembly replaced $name"
done
root=$(<"$IMAGE_TEST_ROOT")
[[ ! -e $root && ! -e $root.img ]] || fail "app-image: failed assembly retained its scratch disk"
stages=("$repo"/build/fuze-app-image.*)
[[ ! -e ${stages[0]} ]] || fail "app-image: failed assembly retained its staging directory"

PATH="$tmp/bin:$PATH" bash "$repo/tools/image/build" --app >"$tmp/output" 2>&1 || fail "app-image: successful assembly" "$(cat "$tmp/output")"
[[ $(<"$IMAGE_TEST_ROOT.capacity") == 64G ]] || fail "app-image: personal disk capacity is not 64 GiB"
[[ $(<"$repo/build/app-image/Image") == kernel &&
   $(<"$repo/build/app-image/initramfs-linux.img") == initramfs &&
   $(<"$repo/build/app-image/base.qcow2") == disk ]] || fail "app-image: boot files and disk were not replaced together"
if ! grep -q '^-C ' "$IMAGE_TEST_CALLS" || ! grep -q '^+c ' "$IMAGE_TEST_CALLS"; then
  fail "app-image: btrfs scratch disk is not compressed"
fi
rm "$IMAGE_TEST_CALLS"
IMAGE_TEST_FS=ext4 PATH="$tmp/bin:$PATH" bash "$repo/tools/image/build" --app >"$tmp/output" 2>&1 || fail "app-image: ext4 scratch filesystem" "$(cat "$tmp/output")"
[[ ! -e $IMAGE_TEST_CALLS ]] || fail "app-image: btrfs flags were used on another filesystem"
pass "app-image: failed assembly preserves the previous image, cleans scratch files; success publishes matching boot files"
