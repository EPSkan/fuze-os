echo "Nemo becomes the files app: Nautilus and Sushi go away, the user's Nautilus choices go to Nemo"
sudo pacman -S --needed --noconfirm nemo cinnamon-translations
for package in nautilus sushi; do
  if pacman -Q "$package" >/dev/null 2>&1; then
    sudo pacman -Rns --noconfirm "$package"
  fi
done
# The entry the removed pacman hook named Nemo, now Fichiers like the files app it is.
sudo rm -f /usr/local/share/applications/nemo.desktop
if [[ $(fuze config get apps.files) == org.gnome.Nautilus.desktop ]]; then
  fuze config reset apps.files
fi
if [[ $(xdg-mime query default inode/directory) == org.gnome.Nautilus.desktop ]]; then
  xdg-mime default nemo.desktop inode/directory
fi
place=$(fuze config get dock.pinned --json | jq 'index("org.gnome.Nautilus")')
if [[ $place != null ]]; then
  fuze dock move nemo "$place"
  fuze dock unpin org.gnome.Nautilus
fi
