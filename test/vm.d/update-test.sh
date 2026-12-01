#!/bin/bash
# fuze update updates the system and comes back to a running desktop: databases fetched again the
# first time (no servers known yet), a plain -Syu after. The VM's / is not btrfs: no snapshot, said.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

last_pacman="grep -ao \"Running '[^']*'\" /var/log/pacman.log | tail -n1"
output=$(vm 'fuze update </dev/null 2>&1') || fail "update: fuze update failed" "$output"
[[ $output == *"No snapshot: / is not on btrfs."* ]] || fail "update: no word about the missing snapshot" "$output"
vm 'test -s /var/lib/fuze/servers' || fail "update: the servers were not kept"
output=$(vm 'fuze update </dev/null 2>&1') || fail "update: a second fuze update failed" "$output"
[[ $(vm "$last_pacman") == "Running '/usr/bin/pacman -Syu'" ]] || fail "update: known servers should mean a plain -Syu" "$(vm "$last_pacman")"
wait_for active 'systemctl --user is-active fuze-shell' 60 || fail "update: the shell did not come back"
pass "update: packages updated, servers kept, the shell back"
