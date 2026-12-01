echo "Enable connected-account synchronization without waking the computer"
systemctl --user daemon-reload
systemctl --user enable --now fuze-accounts.timer
if [[ -n ${HYPRLAND_INSTANCE_SIGNATURE:-} ]]; then hyprctl reload; fi
