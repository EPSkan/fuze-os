echo "Files leaves the scratchpads: its shortcut opens a window"
if [[ $(fuze pads list) == *'"app": "org.gnome.Nautilus"'* ]]; then
  fuze pads remove files
fi
