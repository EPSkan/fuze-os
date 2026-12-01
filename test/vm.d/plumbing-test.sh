#!/bin/bash
# The plumbing works without setup: network through NetworkManager, audio through PipeWire.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

wait_for connected 'nmcli -t -f STATE general' 60 || fail "plumbing: NetworkManager is not connected"
vm 'wpctl status >/dev/null' || fail "plumbing: PipeWire does not answer"
wait_for 0 'wpctl inspect @DEFAULT_AUDIO_SINK@ >/dev/null 2>&1; echo $?' || fail "plumbing: no default audio output"
pass "plumbing: network connected, PipeWire with a default output"
