#!/bin/bash
# Updating the session manager replaces active code without starting an inactive session.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/home"
export HOME=$scratch/home
systemctl() {
  [[ $1 == --user ]] || return 1
  case $2 in
    daemon-reload) ;;
    try-restart)
      [[ $3 == wireplumber.service ]] || return 1
      [[ ! -f $scratch/active ]] || printf 'restarted\n' >> "$scratch/restarts"
      ;;
    *) return 1 ;;
  esac
}
touch "$scratch/active"
for _attempt in 1 2; do
  source "$ROOT/migrations/1791386142.sh"
done
(( $(wc -l < "$scratch/restarts") == 2 )) || fail "wireplumber migration: active code was not replaced"
rm "$scratch/active"
source "$ROOT/migrations/1791386142.sh"
(( $(wc -l < "$scratch/restarts") == 2 )) || fail "wireplumber migration: inactive service was started"
[[ -z $(ls -A "$HOME") ]] || fail "wireplumber migration: user configuration was copied"
pass "wireplumber migration: idempotent, active code replaced, inactive service preserved"
