echo "Install Orca as an AppImage that updates itself, where the orca-ide package was installed"
if pacman -Q orca-ide >/dev/null 2>&1 && [[ ! -e ${XDG_DATA_HOME:-$HOME/.local/share}/fuze/apps/orca-ide.AppImage ]]; then
  fuze apps install orca-ide
fi
