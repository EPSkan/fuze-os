#!/bin/bash
# Real terminal input must reject an empty user before offering a password or installation.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

scratch=$(vm 'mktemp -d')
cleanup() {
  vm "systemctl --user stop fuze-installer-test; rm -rf '$scratch'" >/dev/null 2>&1 || true
}
trap cleanup EXIT
vm "systemd-run --user --unit=fuze-installer-test --collect ghostty --title=Fuze-installer-test -e script -q -f -c 'env LANG=C.UTF-8 fuze install tui --simulate' '$scratch/terminal'" >/dev/null
seen() { wait_for yes "grep -Fq '$1' '$scratch/terminal' && echo yes" 60; }
seen 'Hi everyone' || fail "installer: no terminal wizard"
key ret
seen 'System language' || fail "installer: no language step after the welcome"
for _ in {1..7}; do
  key ret
  sleep 0.2
done
seen 'Enter a username.' || fail "installer: an empty username advanced"
vm "! grep -Fq 'optional' '$scratch/terminal'" || fail "installer: password offered before a valid user"
for letter in t o m a s; do key "$letter"; done
key ret
seen 'optional' || fail "installer: a valid username did not advance"
key ret
seen 'deleted.' || fail "installer: missing disk-erasure warning"
key ret
vm "! grep -Fq 'Simulation completed' '$scratch/terminal'" || fail "installer: Enter confirmed erasure by default"
key ret
key ret
key right
key ret
seen 'Simulation completed' || fail "installer: the confirmed simulation did not finish"
pass "installer: native keyboard input, local user validation, optional password and safe erasure confirmation"
