#!/bin/bash
# The morph toggle moves back when its change is not stored: every Settings switch relies on it.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

build=$(mktemp)
trap 'rm -f "$build"; vm "rm -f /tmp/fuze-toggle-test"' EXIT
"$ROOT/tools/cargo" settings test --no-run --message-format=json >"$build"
binary=$(jq -r 'select(.reason == "compiler-artifact" and .target.name == "fuze-settings" and .profile.test and .executable != null) | .executable' "$build")
[[ -x $binary ]] || fail "toggle: no Settings test binary"
vm 'cat > /tmp/fuze-toggle-test; chmod +x /tmp/fuze-toggle-test' <"$binary"
vm '/tmp/fuze-toggle-test a_change_that_does_not_hold_moves_back --ignored --test-threads=1' || fail "toggle: stayed on a change that was not stored"
pass "toggle: a change that is not stored moves the toggle back"
