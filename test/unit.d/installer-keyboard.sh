#!/bin/bash
# The selected boot keyboard is preserved and validated, never silently replaced by US.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools xkbcli
source "$ROOT/rootfs/usr/lib/initcpio/install/fuze-keyboard"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export BUILDROOT=$scratch
mkdir -p "$scratch/etc"
for keyboard in 'XKBLAYOUT=be' $'XKBLAYOUT=be\nXKBVARIANT=oss' 'XKBLAYOUT=ru' 'XKBLAYOUT=gr,us' $'XKBLAYOUT=fr\nXKBVARIANT=bepo'; do
  printf '%s\n' "$keyboard" > "$scratch/etc/vconsole.conf"
  build || fail "installer keyboard: valid layout rejected"
  [[ $(cat "$scratch/etc/vconsole.conf") == "$keyboard" ]] || fail "installer keyboard: selected layout discarded"
done
printf '%s\n' 'XKBLAYOUT=invalid-fuze-layout' > "$scratch/etc/vconsole.conf"
if build 2> "$scratch/error"; then
  fail "installer keyboard: invalid layout accepted"
fi
pass "installer keyboard: Belgian, Cyrillic, Greek and variants preserved; invalid layout rejected"
