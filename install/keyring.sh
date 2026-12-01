# The login keyring opens with the password typed at login (ADR 0025) only when PAM starts the
# daemon itself: started first by its socket, a login keyring PAM creates on a first login stays
# off D-Bus until the next one. Idempotent, run as root on the target.
# shellcheck source=rootfs/usr/share/fuze/i18n.sh
source "${FUZE_PATH:?}/i18n.sh"
fuze_tr "Keyring started by the login, not by its socket"
systemctl --global mask gnome-keyring-daemon.socket >/dev/null 2>&1
