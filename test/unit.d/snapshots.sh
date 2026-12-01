#!/bin/bash
# A root staged in a btrfs directory is not a subvolume Snapper can snapshot.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin"
export SNAPSHOT_TEST_LOG=$tmp/calls
export FUZE_PATH=$ROOT/rootfs/usr/share/fuze
cat >"$tmp/bin/findmnt" <<'SH'
#!/bin/bash
echo btrfs
SH
cat >"$tmp/bin/btrfs" <<'SH'
#!/bin/bash
exit "${SNAPSHOT_TEST_SUBVOLUME:-1}"
SH
cat >"$tmp/bin/snapper" <<'SH'
#!/bin/bash
echo "$*" >>"$SNAPSHOT_TEST_LOG"
SH
chmod +x "$tmp/bin/"*
PATH="$tmp/bin:$PATH" bash "$ROOT/install/snapper.sh"
[[ ! -f $SNAPSHOT_TEST_LOG ]] || fail "snapshots: a staged directory is not a snapshot root"
if [[ ! -f /etc/snapper/configs/root ]]; then
  SNAPSHOT_TEST_SUBVOLUME=0 PATH="$tmp/bin:$PATH" bash "$ROOT/install/snapper.sh"
  if ! grep -q 'create-config /$' "$SNAPSHOT_TEST_LOG" ||
      ! grep -q 'TIMELINE_CREATE=no NUMBER_LIMIT=10' "$SNAPSHOT_TEST_LOG"; then
    fail "snapshots: a real root subvolume gets its snapshot configuration"
  fi
fi
pass "snapshots: only a real btrfs subvolume gets a Snapper configuration"
