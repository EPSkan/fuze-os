#!/bin/bash
# The actual Settings row keeps its value still while GTK animates the trough under repeated hover.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

build=$(mktemp)
trap 'rm -f "$build"; vm "rm -f /tmp/fuze-slider-test"' EXIT
"$ROOT/tools/cargo" settings test --no-run --message-format=json >"$build"
binary=$(jq -r 'select(.reason == "compiler-artifact" and .target.name == "fuze-settings" and .profile.test and .executable != null) | .executable' "$build")
[[ -x $binary ]] || fail "slider: no Settings test binary"
vm 'cat > /tmp/fuze-slider-test; chmod +x /tmp/fuze-slider-test' <"$binary"
vm '/tmp/fuze-slider-test slider_value_stays_put_while_the_track_changes --ignored --test-threads=1' || fail "slider: value moved while hovering"
pass "slider: Settings value stays still across 30 hover reversals"
