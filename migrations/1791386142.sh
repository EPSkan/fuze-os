echo "Reload the compatible Bluetooth audio session manager"
systemctl --user daemon-reload
systemctl --user try-restart wireplumber.service
