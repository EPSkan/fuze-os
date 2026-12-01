#!/bin/bash
# The sleep guard migration can run twice without changing anything outside the user session.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
migration_home=$probe
systemctl() {
  [[ $1 == --user ]] || return 1
  case $2 in
    daemon-reload) ;;
    enable) mkdir -p "$migration_home/.config/systemd/user"; touch "$migration_home/.config/systemd/user/$3" ;;
    is-active) return 0 ;;
    start) [[ -f $migration_home/.config/systemd/user/$3 ]] ;;
    *) return 1 ;;
  esac
}
for _attempt in 1 2; do
  source "$ROOT/migrations/1791646472.sh"
done
[[ -f $migration_home/.config/systemd/user/fuze-sleep-guard.service ]] || fail "sleep guard migration did not enable the service"
pass "sleep guard migration: idempotent in a temporary HOME"
