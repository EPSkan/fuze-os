#!/bin/bash
# The selected layout and variants must survive into the disk password prompt.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

vm 'sudo cp -a /etc/vconsole.conf /tmp/vconsole.conf.saved'
trap "vm 'sudo mv /tmp/vconsole.conf.saved /etc/vconsole.conf; sudo rm -f /tmp/initramfs-test.img'" EXIT

# Whether the image built with this vconsole.conf carries it.
carried() {
  vm "echo '$1' | sudo tee /etc/vconsole.conf >/dev/null && sudo mkinitcpio -c /etc/mkinitcpio.conf.d/10-fuze.conf -g /tmp/initramfs-test.img >/dev/null 2>&1" ||
    fail "initramfs: mkinitcpio failed with $1"
  vm 'sudo lsinitcpio /tmp/initramfs-test.img | grep -qx etc/vconsole.conf'
}

carried 'XKBLAYOUT=fr' || fail "initramfs: a Latin layout is left out of the boot screen"
carried $'XKBLAYOUT=be\nXKBVARIANT=oss' || fail "initramfs: a variant without a console mapping was discarded"
# shellcheck disable=SC2016
vm 'scratch=$(mktemp -d); trap '\''sudo rm -rf "$scratch"'\'' EXIT; cd "$scratch"; sudo lsinitcpio --extract /tmp/initramfs-test.img >/dev/null; grep -qx XKBVARIANT=oss etc/vconsole.conf' || fail "initramfs: the exact keyboard variant changed"
carried 'XKBLAYOUT=ru' || fail "initramfs: the Cyrillic keyboard was discarded"
carried 'XKBLAYOUT=gr,us' || fail "initramfs: the Greek and US keyboards were discarded"
pass "initramfs: Latin and non-Latin layouts reach the disk passphrase prompt"
