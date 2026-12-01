echo "Discord, Spotify and Obsidian become optional apps: where installed, they stay, with their pads"
if pacman -Q fuze-webapps >/dev/null 2>&1; then
  fuze apps install discord
  fuze apps install spotify-launcher
  sudo pacman -Rns --noconfirm fuze-webapps
fi
if [[ -d /opt/obsidian ]]; then
  fuze apps install obsidian
  sudo rm -rf /opt/obsidian /usr/local/bin/obsidian /usr/local/share/applications/obsidian.desktop \
    /usr/local/share/icons/hicolor/512x512/apps/obsidian.png
fi
# The pads were defaults: an installed app gets its own back.
for app in discord spotify-launcher; do
  if pacman -Q "$app" >/dev/null 2>&1; then
    fuze apps install "$app"
  fi
done
