#!/bin/bash
# The PC's power key wakes locked screens; the VM's ACPI shutdown policy is restored afterwards.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

power='busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager HandlePowerKey'
vm_policy=/etc/systemd/logind.conf.d/90-vm.conf
scratch=$(vm 'sudo mktemp -d')
restore() {
  vm "if sudo test -f '$scratch/vm.conf'; then sudo mv '$scratch/vm.conf' '$vm_policy'; fi; sudo rmdir '$scratch'; sudo systemctl kill -s HUP systemd-logind"
}
trap restore EXIT
virtual=$(vm "[[ -f '$vm_policy' ]] && echo true || echo false")
if [[ $virtual == true ]]; then
  wait_for 's "poweroff"' "$power" || fail "power: the VM cannot accept its ACPI shutdown request"
  # The image's ACPI override belongs to the Mac launcher, not the native wake-up policy.
  vm "sudo mv '$vm_policy' '$scratch/vm.conf'"
fi
vm 'sudo systemctl kill -s HUP systemd-logind'
wait_for 's "ignore"' "$power" || fail "power: the wake-up key can shut down or suspend"

boot=$(vm 'cat /proc/sys/kernel/random/boot_id')
suspends='journalctl -b -k --no-pager -q -g "^PM: suspend entry" | wc -l'
before=$(vm "$suspends")
locked='fuze-shell ipc call lock isLocked'
on='hyprctl monitors -j | jq "all(.[]; .dpmsStatus)"'
vm 'echo "dev:dev" | sudo chpasswd; sudo faillock --user dev --reset; fuze-shell ipc call lock lock'
wait_for true "$locked" || fail "power: could not lock"
sleep 2
vm 'hyprctl dispatch "hl.dsp.dpms({ action = \"off\" })" >/dev/null'
wait_for false "$on" || fail "power: the screens did not turn off"
key power
wait_for true "$on" || fail "power: the locked screens did not wake"
[[ $(vm "$locked") == true ]] || fail "power: the wake-up key unlocked"
[[ $(vm 'cat /proc/sys/kernel/random/boot_id') == "$boot" ]] || fail "power: the machine rebooted"
[[ $(vm "$suspends") == "$before" ]] || fail "power: the wake-up key suspended"
type_password d e v
wait_for false "$locked" 30 || fail "power: the password did not unlock"
restore
trap - EXIT
if [[ $virtual == true ]]; then
  wait_for 's "poweroff"' "$power" || fail "power: the VM's ACPI shutdown policy was not restored"
fi
pass "power: wakes locked screens, no shutdown, reboot or suspend"
