echo "Play the intro jingle when a session opens"
systemctl --user daemon-reload
systemctl --user enable fuze-login-sound.service
