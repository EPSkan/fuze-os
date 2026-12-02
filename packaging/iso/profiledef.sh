# shellcheck shell=bash disable=SC2034
# The x86_64 installer ISO (ADR 0049): read by archiso's mkarchiso, through tools/iso, which adds
# pacman.conf, the package repository and the source tree.
iso_name="fuze"
iso_label="FUZE"
iso_publisher="Fuze OS"
iso_application="Fuze OS installer"
iso_version="$(date +%Y.%m.%d)"
install_dir="arch"
buildmodes=('iso')
# UEFI only, as the installer (docs/install.md): a USB key or a disc.
bootmodes=('uefi.systemd-boot')
arch="x86_64"
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'xz' '-Xbcj' 'x86' '-b' '1M' '-Xdict-size' '1M')
file_permissions=(
  ["/root"]="0:0:750"
  ["/usr/bin/fuze"]="0:0:755"
  ["/usr/bin/fuze-hw-secure-boot"]="0:0:755"
  ["/usr/bin/fuze-hw-uefi"]="0:0:755"
  ["/usr/local/bin/fuze-iso-install"]="0:0:755"
  ["/usr/local/bin/fuze-iso-keys"]="0:0:755"
)
