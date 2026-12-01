#!/bin/bash
# Discovery errors must reach the caller; previewing an installation never touches a disk.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo node

build_fuze
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export INSTALL_TEST_LOG=$scratch/calls
export INSTALL_TEST_DEVICES=$scratch/devices
cat > "$scratch/lsblk" <<'STUB'
#!/bin/bash
printf 'lsblk %s\n' "$*" >> "$INSTALL_TEST_LOG"
cat "$INSTALL_TEST_DEVICES"
STUB
cat > "$scratch/fuze-hw-uefi" <<'STUB'
#!/bin/bash
echo fuze-hw-uefi >> "$INSTALL_TEST_LOG"
STUB
chmod +x "$scratch/lsblk" "$scratch/fuze-hw-uefi"
cat > "$INSTALL_TEST_DEVICES" <<'JSON'
{"blockdevices":[
  {"path":"/dev/sda","type":"disk","size":68719476736,"ro":false,"rm":true,"maj:min":"8:0","mountpoints":[],"children":[
    {"path":"/dev/sda1","type":"part","size":68719476736,"ro":false,"rm":true,"maj:min":"8:1","mountpoints":["/run/archiso/bootmnt"]}
  ]},
  {"path":"/dev/nvme0n1","type":"disk","size":137438953472,"ro":false,"rm":false,"maj:min":"259:0","mountpoints":[],"serial":"target-1"}
]}
JSON
fuze() { PATH=$scratch:$PATH "$CARGO_TARGET_DIR/debug/fuze" install "$@"; }
fuze disks > "$scratch/inventory"
node - "$scratch/inventory" <<'JS'
const fs = require('node:fs');
const assert = require('node:assert/strict');
const { disks } = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
assert.equal(disks.length, 2);
assert.equal(disks[0].available, false);
assert.deepEqual(disks[0].blocked_reasons, ['in_use']);
assert.equal(disks[1].available, true);
JS

if [[ $(uname -m) == x86_64 ]]; then
  fuze plan --disk /dev/nvme0n1 > "$scratch/plan"
  node - "$scratch/plan" <<'JS'
const fs = require('node:fs');
const assert = require('node:assert/strict');
const plan = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
assert.equal(plan.disk.serial, 'target-1');
assert.equal(plan.erases_existing_data, true);
assert.equal(plan.partitions[1].encryption, 'luks2');
JS
  if fuze plan --disk /dev/sda > "$scratch/output" 2> "$scratch/error"; then
    fail "installer: preview accepted the live USB"
  fi
  grep -q in_use "$scratch/error" || fail "installer: missing reason for protecting the USB"
else
  if fuze plan --disk /dev/nvme0n1 > "$scratch/output" 2> "$scratch/error"; then
    fail "installer: native preview accepted an unsupported architecture"
  fi
  grep -q 'x86_64 only' "$scratch/error" || fail "installer: missing architecture error"
fi
[[ ! -s $scratch/output ]] || fail "installer: a rejected preview printed a plan"
! grep -vE '^(lsblk --json --bytes --paths --tree --output |fuze-hw-uefi$)' "$INSTALL_TEST_LOG" ||
  fail "installer: preview called a tool that could modify the disk"

cat > "$scratch/fuze-hw-uefi" <<'STUB'
#!/bin/bash
exit 2
STUB
if fuze plan --disk /dev/nvme0n1 > "$scratch/output" 2> "$scratch/error"; then
  fail "installer: failed boot detection reported success"
fi
grep -q 'UEFI detection failed' "$scratch/error" || fail "installer: failed boot detection was hidden"

cat > "$scratch/lsblk" <<'STUB'
#!/bin/bash
echo 'device enumeration failed' >&2
exit 1
STUB
if fuze disks > "$scratch/output" 2> "$scratch/error"; then
  fail "installer: failed discovery reported success"
fi
[[ ! -s $scratch/output ]] || fail "installer: failed discovery printed an inventory"
grep -q 'device enumeration failed' "$scratch/error" || fail "installer: lsblk's error was lost"
pass "installer: live USB protected, explicit target, read-only preview, discovery errors preserved"
