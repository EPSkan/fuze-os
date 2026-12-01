#!/bin/bash
# A rejected native installation never reaches disk-writing tools, even after package verification.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo node
[[ $(uname -m) == x86_64 ]] || { skip "installer apply: x86_64 required"; exit 0; }
if (( EUID != 0 )); then
  build_fuze
  exec sudo env CARGO_TARGET_DIR="$CARGO_TARGET_DIR" bash "${BASH_SOURCE[0]}"
fi
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export INSTALL_TEST_LOG=$scratch/calls INSTALL_TEST_DEVICES=$scratch/devices
: > "$INSTALL_TEST_LOG"
cat > "$INSTALL_TEST_DEVICES" <<'JSON'
{"blockdevices":[{"path":"/dev/nvme0n1","type":"disk","size":137438953472,"ro":false,"rm":false,"maj:min":"259:0","mountpoints":[],"serial":"target-1"}]}
JSON
cat > "$scratch/lsblk" <<'STUB'
#!/bin/bash
cat "$INSTALL_TEST_DEVICES"
STUB
cat > "$scratch/fuze-hw-uefi" <<'STUB'
#!/bin/bash
exit 0
STUB
cat > "$scratch/fuze-hw-secure-boot" <<'STUB'
#!/bin/bash
exit 1
STUB
cat > "$scratch/btrfs" <<'STUB'
#!/bin/bash
case ${INSTALL_TEST_BTRFS:-empty} in
  mounted) printf 'mounted filesystem\n'; exit 0 ;;
  failed) printf 'cannot inspect mounted filesystems\n' >&2 ;;
esac
exit 1
STUB
cat > "$scratch/pacman" <<'STUB'
#!/bin/bash
printf '%s\n' pacman >> "$INSTALL_TEST_LOG"
[[ ${INSTALL_TEST_PASS:-0} == 1 ]] && exit 0
[[ ${INSTALL_TEST_CHANGE:-0} == 1 ]] || exit 1
sed -i 's/target-1/target-2/' "$INSTALL_TEST_DEVICES"
STUB
cat > "$scratch/write-tool" <<'STUB'
#!/bin/bash
printf 'write: %s\n' "$0" >> "$INSTALL_TEST_LOG"
exit 1
STUB
for tool in pacstrap sfdisk udevadm blockdev cryptsetup mkfs.btrfs mkfs.fat mount umount arch-chroot genfstab blkid; do
  ln -s write-tool "$scratch/$tool"
done
chmod +x "$scratch/"{lsblk,fuze-hw-uefi,fuze-hw-secure-boot,btrfs,pacman,write-tool}
export PATH=$scratch:$PATH
binary=$CARGO_TARGET_DIR/debug/fuze
"$binary" install plan --disk /dev/nvme0n1 > "$scratch/plan"
node - "$scratch/plan" "$scratch/request" <<'JS'
const fs = require('node:fs');
fs.writeFileSync(process.argv[3], JSON.stringify({confirmed:true,plan:JSON.parse(fs.readFileSync(process.argv[2])),settings:{disk:'/dev/nvme0n1',login:'alex',hostname:'fuze-pc',locale:'fr_FR.UTF-8',keyboard:'fr',variant:'',console_keymap:'fr',encrypted:true,timezone:'UTC',password:'test password 123',password_confirmation:'test password 123'}}));
JS
rejected() {
  if "$binary" install apply --source "$ROOT" --repo file:///nonexistent --update-repo https://packages.example.test < "$scratch/request" > "$scratch/output" 2> "$scratch/error"; then
    fail "installer apply: invalid installation succeeded"
  fi
  grep -q "$1" "$scratch/error" || fail "installer apply: wrong rejection" "$(cat "$scratch/error")"
  ! grep -q 'write:' "$INSTALL_TEST_LOG" || fail "installer apply: rejection wrote to disk"
  ! grep -q 'test password' "$scratch/"{calls,output,error} || fail "installer apply: exposed a secret"
}
export INSTALL_TEST_BTRFS=mounted
rejected 'unmount existing Btrfs filesystems'
export INSTALL_TEST_BTRFS=failed
rejected 'btrfs failed'
unset INSTALL_TEST_BTRFS
rejected 'pacman failed'
export INSTALL_TEST_CHANGE=1
rejected 'disk changed during package verification'
unset INSTALL_TEST_CHANGE
node - "$scratch/request" <<'JS'
const fs=require('node:fs');const p=process.argv[2];const r=JSON.parse(fs.readFileSync(p));r.confirmed=false;fs.writeFileSync(p,JSON.stringify(r));
JS
rejected 'explicit disk-erasure confirmation'
pass "installer apply: signatures and changed target abort before writes; secrets stay private"

cat > "$INSTALL_TEST_DEVICES" <<'JSON'
{"blockdevices":[{"path":"/dev/nvme0n1","type":"disk","pttype":"gpt","size":137438953472,"ro":false,"rm":false,"maj:min":"259:0","mountpoints":[],"serial":"target-1","children":[
{"path":"/dev/nvme0n1p1","type":"part","fstype":"vfat","parttype":"c12a7328-f81f-11d2-ba4b-00a0c93ec93b","size":1073741824,"ro":false,"rm":false,"maj:min":"259:1","mountpoints":[]},
{"path":"/dev/nvme0n1p2","type":"part","fstype":"ntfs","size":34359738368,"ro":false,"rm":false,"maj:min":"259:2","mountpoints":[]},
{"path":"/dev/nvme0n1p3","type":"part","fstype":"ext4","size":68719476736,"ro":false,"rm":false,"maj:min":"259:3","mountpoints":[]}
]}]}
JSON
"$binary" install plan --root /dev/nvme0n1p3 --efi /dev/nvme0n1p1 --no-encryption > "$scratch/plan"
node - "$scratch/plan" "$scratch/request" <<'JS'
const fs=require('node:fs');fs.writeFileSync(process.argv[3],JSON.stringify({confirmed:true,plan:JSON.parse(fs.readFileSync(process.argv[2])),settings:{mode:'existing_partitions',root:'/dev/nvme0n1p3',efi:'/dev/nvme0n1p1',login:'alex',hostname:'fuze',locale:'fr_FR.UTF-8',keyboard:'be',variant:'',console_keymap:'be-latin1',timezone:'UTC',encrypted:false,password:'',password_confirmation:''}}));
JS
rm "$scratch/"{mount,umount,mkfs.btrfs}
cat > "$scratch/mount" <<'STUB'
#!/bin/bash
printf 'mount: %s\n' "$*" >> "$INSTALL_TEST_LOG"
[[ ${INSTALL_TEST_EFI_CONFLICT:-0} == 1 ]] || exit 0
destination=${@: -1}
file=$destination/${INSTALL_TEST_EFI_FILE:-EFI/BOOT/BOOTX64.EFI}
mkdir -p "$(dirname "$file")"
echo existing > "$file"
STUB
cat > "$scratch/umount" <<'STUB'
#!/bin/bash
exit 0
STUB
cat > "$scratch/mkfs.btrfs" <<'STUB'
#!/bin/bash
printf 'format: %s\n' "$*" >> "$INSTALL_TEST_LOG"
exit 1
STUB
chmod +x "$scratch/"{mount,umount,mkfs.btrfs}
export INSTALL_TEST_PASS=1
rejected 'mkfs.btrfs failed'
grep -q 'format: --force /dev/nvme0n1p3' "$INSTALL_TEST_LOG" || fail "installer apply: wrong partition formatted"
grep -q 'mount: --read-only -t vfat /dev/nvme0n1p1' "$INSTALL_TEST_LOG" || fail "installer apply: EFI was not inspected as FAT read-only"
! grep -qE '(sfdisk|cryptsetup|mkfs.fat|nvme0n1p2)' "$INSTALL_TEST_LOG" || fail "installer apply: changed partitions or encrypted a plaintext root"
export INSTALL_TEST_EFI_CONFLICT=1
for file in EFI/BOOT/BOOTX64.EFI EFI/systemd/systemd-boot-fallbackx64.efi; do
  export INSTALL_TEST_EFI_FILE=$file
  : > "$INSTALL_TEST_LOG"
  rejected 'already contains conflicting boot files'
  ! grep -q 'format:' "$INSTALL_TEST_LOG" || fail "installer apply: EFI conflict was discovered after formatting"
done
pass "installer apply: only the selected root is formatted; EFI conflicts stop before formatting"
