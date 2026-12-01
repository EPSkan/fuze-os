# The system speaks English until someone picks another language in Settings (Language & Region),
# which generates it then: one install for every country. A language already set stays. Idempotent.
# shellcheck source=rootfs/usr/share/fuze/i18n.sh
source "${FUZE_PATH:?}/i18n.sh"
fuze_tr "English as the system language, others added from Settings"
sed -i 's/^#\(en_US.UTF-8 UTF-8\)/\1/' /etc/locale.gen
grep -qx "en_US.UTF-8 UTF-8" /etc/locale.gen || echo "en_US.UTF-8 UTF-8" >>/etc/locale.gen
locale-gen >/dev/null
grep -q '^LANG=' /etc/locale.conf 2>/dev/null || echo "LANG=en_US.UTF-8" >/etc/locale.conf
