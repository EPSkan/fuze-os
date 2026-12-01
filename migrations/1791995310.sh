echo "Update Spotify in the background, its download shown in the island"
systemctl --user daemon-reload
systemctl --user enable --now fuze-spotify-update.timer
