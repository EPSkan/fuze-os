# shellcheck shell=bash
# Leaving the installer drops to a shell, for a repair by hand.
if [[ $(tty) == /dev/tty1 ]]; then
  fuze-iso-install || true
fi
