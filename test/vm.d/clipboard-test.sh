#!/bin/bash
# Clipboard restoration keeps the original text and image bytes, including whitespace.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
vm 'bash -s' <<'GUEST'
set -euo pipefail
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
export XDG_CACHE_HOME=$probe
printf '  clipboard test\nsecond line\tend  \n' > "$probe/text"
cliphist store < "$probe/text"
id=$(fuze clipboard list | jq -r '.[0].id')
fuze clipboard use "$id"
wl-paste --no-newline > "$probe/restored"
cmp "$probe/text" "$probe/restored"
fuze clipboard delete "$id"
test "$(fuze clipboard list)" = '[]'
CLIPBOARD_STATE=sensitive fuze clipboard store < "$probe/text"
test "$(fuze clipboard list)" = '[]'
grim -g "0,0 128x128" "$probe/image.png"
cliphist store < "$probe/image.png"
id=$(fuze clipboard list | jq -r '.[0].id')
fuze clipboard use "$id"
wl-paste --type image/png --no-newline > "$probe/restored.png"
cmp "$probe/image.png" "$probe/restored.png"
fuze clipboard clear
test "$(fuze clipboard list)" = '[]'
head -c 5000001 /dev/zero > "$probe/large"
if fuze clipboard store < "$probe/large" 2> "$probe/error"; then exit 1; fi
grep -q "5 MB" "$probe/error"
test "$(fuze clipboard list)" = '[]'
GUEST
vm 'fuze-shell ipc call launcher close; fuze-shell ipc call clipboard toggle'
wait_for clipboard 'fuze-shell ipc call island mode' || fail "clipboard: panel did not open"
key esc
wait_for idle 'fuze-shell ipc call island mode' || fail "clipboard: Escape did not close panel"
pass "clipboard: exact multiline text and image restoration, sensitive exclusion, delete, clear and panel"
