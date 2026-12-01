#!/bin/bash
# Build-machine prerequisite checks must leave the command's stdin intact: they run here even
# under test/all, which otherwise skips them once checked (FUZE_TOOLCHAIN_READY).
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
# tools/machine leaves the user's command unbounded, but the OrbStack client has hung on this one
# (#164): a deadline keeps it from holding a commit, past the 60 s each prerequisite check may take.
deadline=120
received=$(mktemp)
trap 'rm -f "$received"' EXIT
printf '%s' 'fuze stdin probe' | env -u FUZE_TOOLCHAIN_READY "$ROOT/tools/machine" cat > "$received" &
pid=$!
for (( ticks = deadline * 10; ticks > 0; ticks-- )); do
  kill -0 "$pid" 2>/dev/null || break
  sleep 0.1
done
if kill -0 "$pid" 2>/dev/null; then
  kill "$pid"
  fail "machine: the OrbStack client hung on the command, killed after $deadline s (#164)"
fi
wait "$pid"
[[ $(< "$received") == 'fuze stdin probe' ]] || fail "machine: prerequisite check consumed stdin"
pass "machine: command receives its complete stdin"
