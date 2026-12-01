#!/bin/bash
# The Fluent emoji package leaves the machines that got it, and only those.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
# shellcheck disable=SC2032
pacman() { [[ $1 == -Q && -e $scratch/installed ]]; }
sudo() { echo "$*" >> "$scratch/calls"; rm -f "$scratch/installed"; }
touch "$scratch/installed"
for _attempt in 1 2; do source "$ROOT/migrations/1791996858.sh" >/dev/null; done
[[ $(cat "$scratch/calls") == "pacman -Rns --noconfirm fuze-emoji" ]] || fail "emoji migration: Fluent not removed once" "$(cat "$scratch/calls")"
rm "$scratch/calls"
source "$ROOT/migrations/1791996858.sh" >/dev/null
[[ ! -e $scratch/calls ]] || fail "emoji migration: ran pacman on a machine without Fluent"
pass "emoji migration: Fluent removed where installed, twice, nothing elsewhere"
