echo "Emoji draw in Noto Color Emoji: the Fluent font goes away"
if pacman -Q fuze-emoji >/dev/null 2>&1; then
  sudo pacman -Rns --noconfirm fuze-emoji
fi
