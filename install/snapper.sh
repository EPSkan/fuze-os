# Snapshots of / before every `fuze update` (ADR 0026), when / is on btrfs. Numbered snapshots
# only, the last ten kept. Idempotent, run as root on the target.
# shellcheck source=rootfs/usr/share/fuze/i18n.sh
source "${FUZE_PATH:?}/i18n.sh"
fuze_tr "Snapshots of / before each update"
if [[ $(findmnt -no FSTYPE /) == btrfs && ! -f /etc/snapper/configs/root ]] &&
    btrfs subvolume show / >/dev/null 2>&1; then
  snapper --no-dbus -c root create-config /
  snapper --no-dbus -c root set-config TIMELINE_CREATE=no NUMBER_LIMIT=10
fi
