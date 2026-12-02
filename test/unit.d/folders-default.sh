#!/bin/bash
# Another app that opens folders installed, none chosen: folders open with the files app of apps.toml.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
files=$(sed -n 's/^files = "\(.*\)"$/\1/p' "$ROOT/rootfs/usr/share/fuze/config/apps.toml")
grep -qx "inode/directory=$files" "$ROOT/rootfs/usr/share/applications/mimeapps.list" ||
  fail "folders default: the system's default for folders is not the files app ($files)"
pass "folders default: folders open with the files app"
