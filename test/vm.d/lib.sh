# Helpers for acceptance tests run by `tools/vm test` against the running dev VM. Sourced.
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

vm() { "$ROOT/tools/vm" ssh "$@"; }
key() { "$ROOT/tools/vm" key "$@"; }

# Poll a guest command until its output equals the expected value, so tests do not sleep blindly.
wait_for() {
  local expected=$1 command=$2 tries=${3:-30} actual=""
  while (( tries-- > 0 )); do
    actual=$(vm "$command" 2>/dev/null) || true
    [[ $actual == "$expected" ]] && return 0
    sleep 0.3
  done
  echo "expected '$expected', got '$actual' from: $command" >&2
  return 1
}

option() { vm "hyprctl getoption $1 -j | jq -r '.$2'"; }

# Close the windows of a class that were not there before, by address: the active window may be another one.
close_new() {
  local class=$1 before=$2
  vm "hyprctl clients -j | jq -r '.[] | select(.class == \"$class\") | .address'" | while read -r address; do
    grep -qx "$address" <<<"$before" || vm "hyprctl dispatch 'hl.dsp.window.close({ window = \"address:$address\" })' >/dev/null" </dev/null
  done
}

addresses() { vm "hyprctl clients -j | jq -r '.[] | select(.class == \"$1\") | .address'"; }
# The guest command that counts the windows of a class, for wait_for.
count_of() { echo "hyprctl clients -j | jq '[.[] | select(.class == \"$1\")] | length'"; }

type_password() {
  local letter
  for letter in "$@"; do
    key "$letter"
    sleep 0.5
  done
  key ret
}

# Run the QML read on stdin as a Quickshell shell in the guest, beside the shell's components,
# and fail unless it logs <marker>, saying so when it ran out of time. Further arguments are
# VAR=value for it.
qml_probe() {
  local marker=$1 qml
  shift
  qml=$(cat)
  vm "$* bash -s" <<GUEST
set -euo pipefail
probe=\$(mktemp -d)
trap 'rm -rf "\$probe"' EXIT
for component in Commons Island Spotlight Dock; do
  ln -s "\$FUZE_PATH/shell/\$component" "\$probe/\$component"
done
cat > "\$probe/shell.qml" <<'QML'
$qml
QML
timeout 10 quickshell -p "\$probe" > "\$probe/log" 2>&1 || {
  status=\$?
  cat "\$probe/log"
  (( status != 124 )) || echo "the probe did not finish within 10 s" >&2
  exit 1
}
grep -q '$marker' "\$probe/log" || { cat "\$probe/log"; echo "the probe never logged '$marker'" >&2; exit 1; }
GUEST
}

input_start() {
  "$ROOT/tools/machine" rustc --edition=2024 "$ROOT/test/vm.d/input.rs" -o "$ROOT/build/test-input"
  vm 'sudo modprobe uinput'
  input_dir=$(vm 'mktemp -d')
  vm "mkfifo '$input_dir/events'; nohup bash -c 'exec 3<>\"$input_dir/events\"; sudo /srv/fuze-os/build/test-input $1 <&3' > '$input_dir/log' 2>&1 &"
  wait_for ready "cat '$input_dir/log'" 40 || fail "input: the virtual $1 did not start"
}

input_send() { vm "timeout 5 bash -c \"printf '%s\\\\n' '$*' > '$input_dir/events'\""; }

input_stop() {
  [[ -n ${input_dir:-} ]] || return 0
  input_send quit || true
  vm "rm -rf '$input_dir'"
}
