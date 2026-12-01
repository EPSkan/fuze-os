#!/bin/bash
# Commands that drive the shared VM wait for each other through build/vm.lock, take back a lock
# whose holder died, and never wait for the session they run in.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

tmp=$(mktemp -d)
# On a failure, a call stuck behind its own session would wait forever.
trap 'kill "${qemu:-}" 2>/dev/null; pkill -f "$tmp/repo/tools/vm" || true; rm -rf "$tmp"' EXIT
# A copy of tools/vm: its build/ is then a temporary one, never the lock the real VM is held by.
mkdir -p "$tmp/repo/tools" "$tmp/repo/packaging" "$tmp/repo/test/vm.d" "$tmp/repo/build" "$tmp/bin"
cp "$ROOT/tools/vm" "$tmp/repo/tools/"
cp "$ROOT/packaging/lists.sh" "$tmp/repo/packaging/"
vm=$tmp/repo/tools/vm
lock=$tmp/repo/build/vm.lock
printf '#!/bin/bash\ncat >/dev/null\n' > "$tmp/bin/nc"
chmod +x "$tmp/bin/nc"
export PATH=$tmp/bin:$PATH

within() {
  local seconds=$1 pid tenths
  shift
  "$@" &
  pid=$!
  for (( tenths = seconds * 10; tenths > 0; tenths-- )); do
    kill -0 "$pid" 2>/dev/null || { wait "$pid"; return; }
    sleep 0.1
  done
  kill "$pid"
  return 1
}

session() { "$vm" session -- bash -c "echo start >> '$tmp/log'; '$vm' key a; sleep 1; echo end >> '$tmp/log'"; }
together() { session & session & wait; }
within 15 together 2>/dev/null || fail "vm lock: two sessions never finished"
[[ $(tr '\n' ' ' < "$tmp/log") == "start end start end " ]] || fail "vm lock: two sessions ran together" "$(cat "$tmp/log")"
[[ ! -e $lock ]] || fail "vm lock: a session left the lock behind"

# The copy has no tools/package: its deploy fails at once.
"$vm" session -- bash -c "'$vm' deploy; '$vm' key a" 2>/dev/null && fail "vm lock: a session went on after a failed deploy"
[[ ! -e $lock ]] || fail "vm lock: a failed deploy left the lock behind"

true &
dead=$!
wait "$dead"
mkdir "$lock"
echo "$dead" > "$lock/pid"
within 10 "$vm" key a 2>/dev/null || fail "vm lock: a lock whose holder died was not taken back"

sleep 60 &
qemu=$!
echo "$qemu" > "$tmp/repo/build/qemu.pid"
printf '"%s" key a\n' "$vm" > "$tmp/repo/test/vm.d/key-test.sh"
within 10 "$vm" test >/dev/null || fail "vm lock: an acceptance test waited for the session of tools/vm test"
pass "vm lock: sessions take turns, a dead holder's lock is taken back, nested calls go through, a failed deploy stops its session"
