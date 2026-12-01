echo "Enable clipboard history for the graphical session"
systemctl --user daemon-reload
systemctl --user enable fuze-clipboard.service
if systemctl --user is-active --quiet graphical-session.target; then
  systemctl --user start fuze-clipboard.service
fi
