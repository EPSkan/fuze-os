echo "Lock the screen before every sleep, and turn the screens on when waking"
systemctl --user daemon-reload
systemctl --user enable fuze-sleep-guard.service
if systemctl --user is-active --quiet graphical-session.target; then
  systemctl --user start fuze-sleep-guard.service
fi
