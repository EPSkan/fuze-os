#!/bin/bash
# The Settings dropdown shows a value it does not offer as it is, and moves back when a pick
# is not stored: every dropdown of Settings relies on it.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

build=$(mktemp)
trap 'rm -f "$build"; vm "rm -f /tmp/fuze-combo-test"' EXIT
"$ROOT/tools/cargo" settings test --lib --no-run --message-format=json >"$build"
binary=$(jq -r 'select(.reason == "compiler-artifact" and .target.name == "fuze_settings" and .profile.test and .executable != null) | .executable' "$build")
[[ -x $binary ]] || fail "combo: no Settings test binary"
vm 'cat > /tmp/fuze-combo-test; chmod +x /tmp/fuze-combo-test' <"$binary"
vm '/tmp/fuze-combo-test a_value_not_offered_shows_itself_and_a_pick_not_stored_moves_back --ignored --test-threads=1' || fail "combo: hid a value not offered, or kept a pick not stored"
pass "combo: a value not offered shows itself, a pick not stored moves back"
