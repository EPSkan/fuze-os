#!/bin/bash
# Wi-Fi end to end on a simulated radio: a secured network shows up, a wrong password is refused
# and not kept, the right one joins, disconnect and forget work, and Wi-Fi turns off and on.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

ssid="Fuze Test"
# NetworkManager lets the user in the active session change networks, as the Settings app does;
# a plain ssh command is another session and would be refused.
session() { vm "systemd-run --user --quiet --wait --pipe $1"; }

cleanup() {
  session "fuze network forget '$ssid'" >/dev/null 2>&1 || true
  # The bracket pattern excludes the SSH shell itself, so cleanup reaches module removal.
  vm 'sudo pkill -x hostapd; sudo pkill -f "[d]nsmasq --conf-file=/dev/null --interface=wlan1"; sudo modprobe -r mac80211_hwsim' || true
  wait_for 0 '[[ ! -d /sys/module/mac80211_hwsim ]]; echo $?' || fail "network: the simulated radios survived cleanup"
}
trap cleanup EXIT

# Two simulated radios: wlan1 is the access point, wlan0 the computer's Wi-Fi. NetworkManager
# grabs a new radio first: wlan1 must be out of its hands before hostapd can take it.
vm 'sudo modprobe mac80211_hwsim radios=2'
wait_for wlan1 'nmcli -g GENERAL.DEVICE device show wlan1 2>/dev/null' || fail "network: no simulated radio"
vm 'sudo nmcli device set wlan1 managed no'
wait_for "10 (unmanaged)" 'nmcli -g GENERAL.STATE device show wlan1' || fail "network: wlan1 stayed managed"
vm "sudo ip addr replace 10.42.0.1/24 dev wlan1
printf 'interface=wlan1\nctrl_interface=/run/hostapd\ndriver=nl80211\nssid=$ssid\nhw_mode=g\nchannel=6\nwpa=2\nwpa_key_mgmt=WPA-PSK\nrsn_pairwise=CCMP\nwpa_passphrase=secret123\n' >/tmp/ap.conf
sudo hostapd -B /tmp/ap.conf >/dev/null
sudo dnsmasq --conf-file=/dev/null --interface=wlan1 --bind-interfaces --dhcp-range=10.42.0.10,10.42.0.50"
wait_for state=ENABLED 'sudo hostapd_cli -p /run/hostapd -i wlan1 status | grep ^state=' || fail "network: the access point did not start"

networks="fuze network list | jq -c '[.wifi.networks[] | select(.ssid == \"$ssid\") | {secure, active, saved}]'"
# The access point takes a moment to start beaconing: search again until it shows.
wait_for '[{"secure":true,"active":false,"saved":false}]' \
  "systemd-run --user --quiet --wait --pipe nmcli device wifi rescan >/dev/null 2>&1; $networks" \
  || fail "network: the simulated network is not listed"

if refused=$(session "fuze network connect '$ssid'" <<<"wrong-password" 2>&1); then
  fail "network: a wrong password joined"
fi
[[ $(vm "$networks") == '[{"secure":true,"active":false,"saved":false}]' ]] || fail "network: a wrong password stayed saved" "$refused"
session "fuze network connect '$ssid'" <<<"secret123" >/dev/null || fail "network: joining with the password failed"
wait_for '[{"secure":true,"active":true,"saved":true}]' "$networks" || fail "network: not connected after joining"

session "fuze network disconnect '$ssid'"
wait_for '[{"secure":true,"active":false,"saved":true}]' "$networks" || fail "network: still connected after disconnect"
# Saved now: joining again needs no password.
session "fuze network connect '$ssid'" </dev/null || fail "network: a saved network asked for its password again"
wait_for true "$networks | jq '.[0].active'" || fail "network: rejoining a saved network failed"

session "fuze network forget '$ssid'"
wait_for false "$networks | jq '.[0].saved'" || fail "network: forget kept the network"

session 'fuze network wifi false'
wait_for false 'fuze network list | jq .wifi.on' || fail "network: Wi-Fi did not turn off"
session 'fuze network wifi true'
wait_for true 'fuze network list | jq .wifi.on' || fail "network: Wi-Fi did not turn back on"
pass "network: list, join with a password, disconnect, rejoin, forget, Wi-Fi off and on"
