echo "Enable Bluetooth reconnection before login and after resume"
sudo systemctl daemon-reload
sudo systemctl enable fuze-bluetooth-reconnect.service
if systemctl is-active --quiet bluetooth.service; then
  sudo systemctl start fuze-bluetooth-reconnect.service
fi
