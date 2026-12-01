#!/bin/bash
# The real Settings window displays requests, accepts keyboard input and sends cancellation.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

scratch=$(vm 'mktemp -d')
cleanup() {
  vm "pkill -x fuze-settings || true; rm -rf '$scratch'" >/dev/null
}
trap cleanup EXIT
vm "cat > '$scratch/fuze' <<'SH'
#!/bin/bash
set -euo pipefail
case \"\$*\" in
  'bluetooth list')
    echo '{\"present\":true,\"powered\":true,\"devices\":[{\"address\":\"AA:BB:CC:DD:EE:FF\",\"name\":\"Test keyboard\",\"icon\":\"keyboard\",\"paired\":false,\"connected\":false}]}' ;;
  'bluetooth connect '*)
    touch \"\$FUZE_PAIRING_TEST_ROOT/started\"
    mode=\$(cat \"\$FUZE_PAIRING_TEST_ROOT/mode\")
    case \$mode in
      pin) echo '{\"event\":\"request_pin\",\"id\":1}' ;;
      passkey) echo '{\"event\":\"request_passkey\",\"id\":1}' ;;
      confirm) echo '{\"event\":\"confirm\",\"id\":1,\"code\":\"000042\"}' ;;
      display) echo '{\"event\":\"display_code\",\"code\":\"000042\",\"entered\":0}'; echo '{\"event\":\"display_code\",\"code\":\"000042\",\"entered\":3}' ;;
    esac
    IFS= read -r answer
    echo \"\$answer\" > \"\$FUZE_PAIRING_TEST_ROOT/answer\"
    echo '{\"event\":\"complete\"}' ;;
  'bluetooth power '*) ;;
  *) exec /usr/bin/fuze \"\$@\" ;;
esac
SH
chmod +x '$scratch/fuze'"

count=$(count_of be.fuze.Settings)
for mode in pin passkey confirm display; do
  vm "pkill -x fuze-settings || true; rm -f '$scratch/started' '$scratch/answer'; echo '$mode' > '$scratch/mode'; nohup env PATH='$scratch':\"\$PATH\" FUZE_PAIRING_TEST_ROOT='$scratch' fuze-settings bluetooth > '$scratch/window.log' 2>&1 &"
  wait_for 1 "$count" 60 || fail "bluetooth pairing: no Settings window"
  sleep 1
  read -r x y width < <(vm 'hyprctl clients -j | jq -r ".[] | select(.class == \"be.fuze.Settings\") | [.at[0], .at[1], .size[0]] | @tsv"')
  "$ROOT/tools/vm" click $(( x + width - 120 )) $(( y + 200 ))
  wait_for yes "test -f '$scratch/started' && echo yes || true" || fail "bluetooth pairing: Connect did not start"
  sleep 1
  case $mode in
    pin) for letter in a b c d; do key "$letter"; done; key ret; expected='"abcd"' ;;
    passkey) for letter in 0 0 0 0 4 2; do key "$letter"; done; key ret; expected='"000042"' ;;
    confirm) key ret; expected=true ;;
    display) "$ROOT/tools/vm" shot > /dev/null; cp "$ROOT/build/shot.png" "$ROOT/build/bluetooth-pairing-display.png"; key esc; expected=true ;;
  esac
  wait_for yes "test -f '$scratch/answer' && echo yes || true" || fail "bluetooth pairing: $mode did not answer"
  field=value
  [[ $mode == display ]] && field=cancel
  [[ $(vm "cat '$scratch/answer' | jq -c '.$field'") == "$expected" ]] || fail "bluetooth pairing: $mode sent the wrong answer" "$(vm "cat '$scratch/answer'")"
done
pass "bluetooth pairing: PIN, passkey, confirmation, displayed code and Escape cancellation"
