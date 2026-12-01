#!/bin/bash
# Reconnection backs off without giving up; explicit disconnects remain respected.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo timeout
build_fuze
scratch=$(mktemp -d)
worker=""
cleanup() {
  if [[ -n $worker ]]; then printf 'quit\n' >&3; wait "$worker" || true; fi
  rm -rf "$scratch"
}
trap cleanup EXIT
export FUZE_TEST_ROOT=$scratch PATH=$scratch:$PATH
cat > "$scratch/busctl" <<'SH'
#!/bin/bash
case "$*" in
  *GetManagedObjects*) cat "$FUZE_TEST_ROOT/objects" ;;
  *monitor*) while IFS= read -r line; do [[ $line == quit ]] && exit 0; echo "$line"; done < "$FUZE_TEST_ROOT/events" ;;
  *Connect) echo Connect >> "$FUZE_TEST_ROOT/calls"; exit 1 ;;
esac
SH
chmod +x "$scratch/busctl"
cat > "$scratch/objects" <<'JSON'
{"data":[{"/org/bluez/hci0":{"org.bluez.Adapter1":{"Powered":{"data":true}}},"/org/bluez/hci0/dev_keyboard":{"org.bluez.Device1":{"Paired":{"data":true},"Trusted":{"data":true},"UUIDs":{"data":["00001812-0000-1000-8000-00805f9b34fb"]}}}}]}
JSON
: > "$scratch/calls"
mkfifo "$scratch/events"
exec 3<> "$scratch/events"
"$CARGO_TARGET_DIR/debug/fuze" bluetooth reconnect --watch > "$scratch/output" 2>&1 &
worker=$!
sleep 13
[[ $(wc -l < "$scratch/calls") == 4 ]] || fail "bluetooth: startup attempts did not back off" "$(cat "$scratch/output")"
sleep 30
[[ $(wc -l < "$scratch/calls") == 5 ]] || fail "bluetooth: attempts stopped after the initial retries"
printf '%s\n' '{"interface":"org.bluez.Device1","member":"Disconnect","path":"/org/bluez/hci0/dev_keyboard"}' >&3
printf '%s\n' '{"interface":"org.freedesktop.DBus.Properties","member":"PropertiesChanged","payload":{"data":["org.bluez.Device1",{"Connected":{"data":false}},[]]}}' >&3
sleep 1
[[ $(wc -l < "$scratch/calls") == 5 ]] || fail "bluetooth: a manual disconnect restarted attempts"
printf '%s\n' '{"interface":"org.freedesktop.login1.Manager","member":"PrepareForSleep","payload":{"data":[false]}}' >&3
for (( retry = 0; retry < 20; retry++ )); do
  [[ $(wc -l < "$scratch/calls") -ge 6 ]] && break
  sleep 0.1
done
[[ $(wc -l < "$scratch/calls") -ge 6 ]] || fail "bluetooth: resume did not restart attempts"
cleanup
worker=""
exec 3>&-
scratch=$(mktemp -d)
export FUZE_TEST_ROOT=$scratch PATH=$scratch:$PATH
cat > "$scratch/sudo" <<'SH'
#!/bin/bash
exec "$@"
SH
cat > "$scratch/systemctl" <<'SH'
#!/bin/bash
echo "$*" >> "$FUZE_TEST_ROOT/calls"
case "$1" in
  is-active) [[ -f $FUZE_TEST_ROOT/active ]] ;;
  enable) touch "$FUZE_TEST_ROOT/enabled" ;;
esac
SH
chmod +x "$scratch/sudo" "$scratch/systemctl"
touch "$scratch/active"
HOME=$scratch bash -euo pipefail "$ROOT/migrations/1791314100.sh" >/dev/null
HOME=$scratch bash -euo pipefail "$ROOT/migrations/1791314100.sh" >/dev/null
[[ -f $scratch/enabled && $(grep -c '^start ' "$scratch/calls") == 2 ]] || fail "bluetooth: migration did not enable and start reconnection"
rm "$scratch/active"
HOME=$scratch bash -euo pipefail "$ROOT/migrations/1791314100.sh" >/dev/null
[[ $(grep -c '^start ' "$scratch/calls") == 2 ]] || fail "bluetooth: migration started an inactive radio"
pass "bluetooth: continued attempts, resume, manual disconnect and idempotent migration"
