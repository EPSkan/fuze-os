# Boot screen: make the Fuze Plymouth theme the default. Idempotent, run as root on the target
# (dev image build, installer). The initramfs is rebuilt afterwards by whoever runs the steps.
# shellcheck source=rootfs/usr/share/fuze/i18n.sh
source "${FUZE_PATH:?}/i18n.sh"
fuze_tr "Use the Fuze boot screen"
plymouth-set-default-theme fuze
