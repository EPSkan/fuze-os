#!/bin/bash
# A connection waits for BlueZ's reply instead of giving up first, automatic or manual.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo timeout
build_fuze
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
export FUZE_TEST_ROOT=$scratch PATH=$scratch:$PATH
cat > "$scratch/busctl" <<'SH'
#!/bin/bash
case "$*" in
  *GetManagedObjects*) cat "$FUZE_TEST_ROOT/objects" ;;
  *Connect) timeout "${1#--timeout=}" sleep "$FUZE_TEST_CONNECT_DELAY" ;;
esac
SH
chmod +x "$scratch/busctl"
cat > "$scratch/objects" <<'JSON'
{"data":[{"/org/bluez/hci0":{"org.bluez.Adapter1":{"Powered":{"data":true}}},"/org/bluez/hci0/dev_AA_BB_CC_DD_EE_FF":{"org.bluez.Device1":{"Address":{"data":"AA:BB:CC:DD:EE:FF"},"Paired":{"data":true},"Trusted":{"data":true},"Connected":{"data":false}}}}]}
JSON
FUZE_TEST_CONNECT_DELAY=6 "$CARGO_TARGET_DIR/debug/fuze" bluetooth reconnect ||
  fail "bluetooth: automatic connection abandoned before BlueZ replied"
FUZE_TEST_CONNECT_DELAY=31 "$CARGO_TARGET_DIR/debug/fuze" bluetooth connect AA:BB:CC:DD:EE:FF ||
  fail "bluetooth: manual connection abandoned before BlueZ replied"
pass "bluetooth: automatic and manual connections wait for BlueZ"
