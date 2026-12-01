#!/bin/bash
# A hung OrbStack client makes tools/machine fail within its deadline, not wait forever.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cat > "$scratch/orb" <<'SH'
#!/bin/bash
exec sleep 600
SH
cat > "$scratch/uname" <<'SH'
#!/bin/bash
if [[ $1 == -s ]]; then echo Darwin; else exec /usr/bin/uname "$@"; fi
SH
chmod +x "$scratch/orb" "$scratch/uname"
start=$SECONDS
if output=$(env -u FUZE_TOOLCHAIN_READY PATH="$scratch:$PATH" FUZE_ORB_TIMEOUT=1 "$ROOT/tools/machine" true 2>&1); then
  fail "machine: succeeded with a hung orb"
fi
(( SECONDS - start < 5 )) || fail "machine: took $(( SECONDS - start )) s to give up on a hung orb"
[[ $output == *"OrbStack stopped responding"* ]] || fail "machine: no clear message for a hung orb" "$output"
pass "machine: a hung orb call fails within its deadline"
