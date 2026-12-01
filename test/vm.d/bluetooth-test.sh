#!/bin/bash
# Bluetooth on two virtual controllers: one is the computer's, the other plays a speaker. The
# speaker shows up in a scan, pairs, powers off and on with the computer's, and is forgotten.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

vm 'command -v btvirt >/dev/null' || { skip "bluetooth: no btvirt in this image, rebuild it (tools/vm build)"; exit 0; }

# btvirt controllers always get the same addresses: BlueZ would remember the last run's pairing.
forget_runs='sudo sh -c "rm -rf /var/lib/bluetooth/00:AA:01:*"'
cleanup() {
  # The controllers go first: BlueZ would start again for one still there. A switch left blocked
  # would be restored by systemd-rfkill onto the next run's controllers.
  # shellcheck disable=SC2016 # expands in the guest
  vm 'systemctl --user stop fuze-test-agent; rfkill unblock bluetooth; sudo pkill -x btvirt; while [ -n "$(ls /sys/class/bluetooth)" ]; do sleep 0.2; done; sudo systemctl stop bluetooth' >/dev/null 2>&1 || true
  vm "$forget_runs" || true
}
trap cleanup EXIT

cleanup  # a run that was cut short
# BlueZ starts by itself once a controller appears, as on a real computer.
vm 'sudo modprobe hci_vhci && sudo sh -c "btvirt -l2 >/dev/null 2>&1 &"'
# Both controllers, as BlueZ sees them: the first one alone is enough for `list`, not for the test.
wait_for 2 'busctl --list tree org.bluez 2>/dev/null | grep -c "^/org/bluez/hci[0-9]*$"' 50 \
  || fail "bluetooth: the virtual controllers were not found"

ours=$(vm 'fuze bluetooth list | jq -r .adapter')
speaker=$(vm "ls /sys/class/bluetooth | grep -v '^${ours##*/}$' | head -n1")
address=$(vm "busctl get-property org.bluez /org/bluez/$speaker org.bluez.Adapter1 Address | cut -d'\"' -f2")
# The speaker's side accepts pairing without a code, like a real one.
vm 'systemd-run --user --quiet --unit=fuze-test-agent sh -c "(echo default-agent; sleep 600) | bluetoothctl --agent NoInputNoOutput >/dev/null"'
vm "for property in 'Powered b true' 'Alias s Speaker' 'Pairable b true' 'DiscoverableTimeout u 0' 'Discoverable b true'; do
  busctl set-property org.bluez /org/bluez/$speaker org.bluez.Adapter1 \$property; done"

device="fuze bluetooth list | jq -c '[.devices[] | select(.address == \"$address\") | {name, paired}]'"
# Discovery lasts as long as the bluetoothctl that started it, and searches from our adapter.
# shellcheck disable=SC2016 # expands in the guest
vm '{ printf "select %s\nscan on\n" "$(fuze bluetooth list | jq -r .address)"; sleep 10; printf "scan off\nquit\n"; } | bluetoothctl >/dev/null'
[[ $(vm "$device") == '[{"name":"Speaker","paired":false}]' ]] || fail "bluetooth: the speaker was not found by a scan" "$(vm 'fuze bluetooth list')"

# An open page searches through `watch`; the search ends with its reader.
discovering="busctl get-property org.bluez $ours org.bluez.Adapter1 Discovering"
vm '(sleep 4 | fuze bluetooth watch) >/dev/null 2>&1 &'
wait_for 'b true' "$discovering" || fail "bluetooth: watch did not search"
wait_for 'b false' "$discovering" 50 || fail "bluetooth: the search outlived watch"

path="$ours/dev_${address//:/_}"
vm "busctl set-property org.bluez '$path' org.bluez.Device1 Alias s '${address//:/-}'"
[[ $(vm "$device") == '[]' ]] || fail "bluetooth: anonymous discovery exposed an address as a device name"

# Pairing must hold; connecting has no audio profile to reach on a virtual speaker.
vm "busctl set-property org.bluez '$ours' org.bluez.Adapter1 Pairable b false"
connected=$(vm "
  coproc pairing { fuze bluetooth connect '$address' --json 2>&1; }
  pairing_pid=\$pairing_PID
  exec 3<&\${pairing[0]} 4>&\${pairing[1]}
  while IFS= read -r line <&3; do
    printf '%s\\n' \"\$line\"
    if [[ \$line == *'\"event\":\"confirm\"'* ]]; then
      jq -cn --argjson id \"\$(jq -r .id <<<\"\$line\")\" '{id:\$id,value:true}' >&4
    fi
  done
  wait \"\$pairing_pid\"
" 2>&1) || true
[[ $(vm "$device") == "[{\"name\":\"${address//:/-}\",\"paired\":true}]" ]] \
  || fail "bluetooth: an associated device without a human name became inaccessible" "$connected"
vm "busctl set-property org.bluez '$path' org.bluez.Device1 Alias s Speaker"
[[ $(vm "$device") == '[{"name":"Speaker","paired":true}]' ]] || fail "bluetooth: the speaker did not pair" "$connected"
[[ $(vm "busctl get-property org.bluez '$path' org.bluez.Device1 Bonded") == 'b true' ]] \
  || fail "bluetooth: pairing did not retain the link key"
[[ $(vm "busctl get-property org.bluez '$ours' org.bluez.Adapter1 Pairable") == 'b false' ]] \
  || fail "bluetooth: pairing left the adapter pairable"

# A saved pairing without trust must be repaired without asking to pair again.
vm "busctl set-property org.bluez '$path' org.bluez.Device1 Trusted b false"
vm "fuze bluetooth connect $address" >/dev/null 2>&1 || true
[[ $(vm "busctl get-property org.bluez '$path' org.bluez.Device1 Trusted") == 'b true' ]] \
  || fail "bluetooth: an existing pairing was left untrusted"
wait_for active 'systemctl is-active fuze-bluetooth-reconnect' || fail "bluetooth: system reconnection did not start with BlueZ"

vm 'fuze bluetooth power false'
wait_for false 'fuze bluetooth list | jq .powered' || fail "bluetooth: did not power off"
# BlueZ powers every adapter up when it starts, as at each boot: off has to outlive it.
vm 'sudo systemctl restart bluetooth'
wait_for "$ours" 'fuze bluetooth list | jq -r .adapter' 50 || fail "bluetooth: BlueZ did not come back"
# What BlueZ does with a new adapter takes a moment: off must still be off after it.
sleep 3
[[ $(vm 'fuze bluetooth list | jq .powered') == false ]] || fail "bluetooth: off did not survive BlueZ starting again"
[[ $(vm "busctl get-property org.bluez '$path' org.bluez.Device1 Trusted") == 'b true' ]] \
  || fail "bluetooth: trust did not survive restarting BlueZ"
wait_for active 'systemctl is-active fuze-bluetooth-reconnect' || fail "bluetooth: system reconnection did not return with BlueZ"
vm 'fuze bluetooth power true'
wait_for true 'fuze bluetooth list | jq .powered' || fail "bluetooth: did not power back on"

bash "$ROOT/test/vm.d/greeter-test.sh"
[[ $(vm "busctl get-property org.bluez '$path' org.bluez.Device1 Trusted") == 'b true' ]] \
  || fail "bluetooth: trust depended on the graphical session"

vm "fuze bluetooth forget $address"
wait_for '[]' "$device" || fail "bluetooth: forget kept the speaker"
pass "bluetooth: scan, pair, power off and on, forget"
