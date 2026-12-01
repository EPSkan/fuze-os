#!/bin/bash
# The packaged session manager starts with PipeWire and loads its private compatible library.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
version=$(source "$ROOT/packaging/wireplumber/PKGBUILD"; echo "$pkgver")
wait_for active 'systemctl --user is-active wireplumber' || fail "audio runtime: session manager did not start with PipeWire"
reported=$(vm 'wireplumber --version')
[[ $reported == *"Compiled with libwireplumber $version"* && $reported == *"Linked with libwireplumber $version"* ]] \
  || fail "audio runtime: incompatible session manager library" "$reported"
vm "pid=\$(systemctl --user show wireplumber -p MainPID --value); grep -qF /usr/lib/fuze-wireplumber/libwireplumber-0.5.so /proc/\$pid/maps" \
  || fail "audio runtime: active process loads a different client library"
vm 'systemctl --user cat wireplumber | grep -qx ExecStart=/usr/bin/wireplumber' \
  || fail "audio runtime: a test executable overrides the package"
pass "audio runtime: compatible package starts automatically and loads its own library"
