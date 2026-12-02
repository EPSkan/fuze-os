#!/bin/bash
# The fuze command: formatting, lints and unit tests.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo fish

export CARGO_TARGET_DIR=$ROOT/target/cargo
cd "$ROOT/cli"
output=$(cargo fmt --check 2>&1 && cargo clippy -q --all-targets -- -D warnings 2>&1 && cargo test -q 2>&1) || fail "cli" "$output"
pass "cli: fmt, clippy and tests"

# The commands that drive system tools, against stand-ins in the PATH that log every call.
cargo build -q 2>&1 || fail "cli: fuze does not build"
stubs=$(mktemp -d)
trap 'rm -rf "$stubs"' EXIT
log=$stubs/calls
stub() {
  printf '#!/bin/bash\necho "%s $*" >> %q\n%s\n' "$1" "$log" "$2" > "$stubs/$1"
  chmod +x "$stubs/$1"
}
fuze() { PATH=$stubs:$PATH HYPRLAND_INSTANCE_SIGNATURE='' "$CARGO_TARGET_DIR/debug/fuze" "$@"; }

# A new network that refuses the password is not kept: the next try asks again.
stub nmcli 'case "$*" in *"device wifi connect"*) echo "Error: Secrets were required." >&2; exit 4 ;; esac'
stub pw-play ''
error=$(FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/refused fuze network connect Home </dev/null 2>&1) && fail "cli: a refused Wi-Fi password reported success"
grep -qx "pw-play $ROOT/rootfs/usr/share/fuze/sounds/refused.ogg" "$log" || fail "cli: a refused Wi-Fi password was not booed" "$(cat "$log")"
[[ $error == *"Secrets were required."* ]] || fail "cli: nmcli's reason was lost" "$error"
grep -qx 'nmcli connection delete id Home' "$log" || fail "cli: a refused Wi-Fi network stayed saved" "$(cat "$log")"

pass "cli: a refused Wi-Fi network is forgotten"

# A network joined is cheered once it is up.
: > "$log"
stub nmcli ''
stub pw-play ''
FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/joined fuze network connect Home </dev/null || fail "cli: joining a Wi-Fi network failed" "$(cat "$log")"
[[ $(tail -n1 "$log") == "pw-play $ROOT/rootfs/usr/share/fuze/sounds/connected.ogg" ]] || fail "cli: a joined network was not cheered after nmcli" "$(cat "$log")"
pass "cli: a joined Wi-Fi network is cheered"

# Wi-Fi turned off is begged against once the radio is off, never when it is turned on.
: > "$log"
FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/joined fuze network wifi true || fail "cli: turning Wi-Fi on failed" "$(cat "$log")"
FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/joined fuze network wifi false || fail "cli: turning Wi-Fi off failed" "$(cat "$log")"
[[ $(paste -sd'|' "$log") == "nmcli radio wifi on|nmcli radio wifi off|pw-play $ROOT/rootfs/usr/share/fuze/sounds/offline.ogg" ]] ||
  fail "cli: Wi-Fi turned off was not begged against, once, after nmcli" "$(cat "$log")"
pass "cli: Wi-Fi turned off is begged against"

# Didier, once drawn, gets told off.
: > "$log"
drawn=$(FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/didier fuze didier) || fail "cli: Didier could not be drawn"
[[ $drawn == *"▀"* ]] || fail "cli: Didier was not drawn" "$drawn"
[[ $(cat "$log") == "pw-play $ROOT/rootfs/usr/share/fuze/sounds/didier.ogg" ]] || fail "cli: Didier was not told off" "$(cat "$log")"
pass "cli: Didier is drawn, then told off"

# Thirty draws all ending on the same line would mean Didier only ever has one.
said=$(for _ in {1..30}; do FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/didier fuze didier | tail -n1; done | sort -u | wc -l)
(( said > 1 )) || fail "cli: Didier always says the same line"
pass "cli: Didier says one of his lines at random"

# A command mistyped in the terminal's fish gets the answer fuze gives to one it does not know.
said=$(HOME=$stubs/home PATH=$CARGO_TARGET_DIR/debug:$PATH FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/fish \
  fish -i -C "source $ROOT/rootfs/usr/share/fish/vendor_conf.d/fuze.fish" -c nosuchcommand 2>&1) && fail "cli: fish ran a command that does not exist"
[[ $said == *"Unknown command 'nosuchcommand'"* ]] || fail "cli: fish did not answer an unknown command as fuze does" "$said"
pass "cli: an unknown command in fish is answered as fuze would"

# Didier's name typed in the terminal calls him, as it does in the launcher.
: > "$log"
drawn=$(HOME=$stubs/home PATH=$stubs:$CARGO_TARGET_DIR/debug:$PATH FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/fish \
  fish -i -C "source $ROOT/rootfs/usr/share/fish/vendor_conf.d/fuze.fish" -c didier 2>&1) || fail "cli: fish did not call Didier" "$drawn"
[[ $drawn == *"▀"* && $(cat "$log") == "pw-play $ROOT/rootfs/usr/share/fuze/sounds/didier.ogg" ]] || fail "cli: fish did not draw Didier" "$drawn"
pass "cli: Didier answers his name in fish"

# Only the performance profile, once set, warns of the heat.
profiles='{"type":"aa{sv}","data":[{"Profile":{"type":"s","data":"balanced"}},{"Profile":{"type":"s","data":"performance"}}]}'
stub busctl "[[ \$* == *Profiles* ]] && echo '$profiles'; exit 0"
for profile in balanced performance; do
  : > "$log"
  FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/profile fuze system power-profile "$profile" || fail "cli: the $profile profile was refused" "$(cat "$log")"
  if [[ $profile == performance ]]; then
    [[ $(tail -n1 "$log") == "pw-play $ROOT/rootfs/usr/share/fuze/sounds/performance.ogg" ]]
  else
    ! grep -q pw-play "$log"
  fi || fail "cli: the $profile profile, once set, must warn of the heat only for performance" "$(cat "$log")"
done
pass "cli: the performance profile warns of the heat once set"

# Pairing imported from another tool may lack trust, which reconnects need before login.
: > "$log"
objects='{"data":[{"/org/bluez/hci0":{"org.bluez.Adapter1":{"Address":{"data":"00:00:00:00:00:01"},"Powered":{"data":true}}},"/org/bluez/hci0/dev_AA_BB_CC_DD_EE_FF":{"org.bluez.Device1":{"Address":{"data":"AA:BB:CC:DD:EE:FF"},"Paired":{"data":true},"Connected":{"data":false}}}}]}'
stub busctl "[[ \$* == *GetManagedObjects* ]] && echo '$objects'; exit 0"
FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/paired fuze bluetooth connect AA:BB:CC:DD:EE:FF || fail "cli: an existing Bluetooth pairing could not connect"
order=$(grep -oE 'Pair|Trusted|Connect$' "$log" | paste -sd' ')
[[ $order == "Trusted Connect" ]] || fail "cli: an existing pairing must become trusted without pairing again" "$(cat "$log")"
[[ $(tail -n1 "$log") == "pw-play $ROOT/rootfs/usr/share/fuze/sounds/bluetooth.ogg" ]] || fail "cli: a connected Bluetooth device was not greeted after it connected" "$(cat "$log")"
pass "cli: existing Bluetooth pairings become trusted before connecting, then greeted"

# Hyprland's Lua dispatcher can report a syntax error with exit status zero.
: > "$log"
stub hyprctl 'echo ok'
XDG_RUNTIME_DIR=$stubs fuze displays ready Virtual-1 || fail "cli: desktop readiness was refused"
[[ -f $stubs/fuze-ready-/Virtual-1 ]] || fail "cli: the rendered desktop was not marked ready"
grep -Fxq "hyprctl dispatch hl.dsp.event('fuze-ready')" "$log" \
  || fail "cli: desktop readiness must use the Lua dispatcher" "$(cat "$log")"
stub hyprctl 'echo "error: invalid dispatcher"'
XDG_RUNTIME_DIR=$stubs fuze displays ready Virtual-1 >/dev/null 2>&1 && fail "cli: failed announcement reported success"
[[ ! -e $stubs/fuze-ready-/Virtual-1 ]] || fail "cli: failed announcement left a ready marker"
XDG_RUNTIME_DIR=$stubs fuze displays ready ../escape >/dev/null 2>&1 && fail "cli: invalid connector accepted"
pass "cli: only an acknowledged first frame marks the desktop ready"

# fuze update: no package moves without the snapshot it promised; pacman runs out of the
# session's scope; new servers mean databases fetched again, the keyrings first.
: > "$log"
stub sudo 'exec "$@"'
# shellcheck disable=SC2016
stub systemd-run 'while [[ $1 == --* ]]; do shift; done; exec "$@"'
stub findmnt 'echo btrfs'
stub snapper ''
# shellcheck disable=SC2016
stub pacman '[[ $1 == -Qqo ]] && printf "%s\n" archlinux-keyring fuze-keyring; exit 0'
# shellcheck disable=SC2016
stub pacman-conf '[[ $1 == --repo-list ]] && printf "%s\n" core fuze || echo "https://mirror/$2"'
stub install 'cat >/dev/null'
stub systemctl ''
# On an installed machine the real migrations would run, and be marked done in the real home.
export FUZE_PATH=$stubs/share XDG_STATE_HOME=$stubs/state
mkdir -p "$stubs/share/config" && cp "$ROOT/rootfs/usr/share/fuze/config/sound.toml" "$stubs/share/config/"
fuze update >/dev/null 2>&1 && fail "cli: an update went on without its snapshot" "$(cat "$log")"
! grep -qE '^pacman( --noconfirm)? -S' "$log" || fail "cli: packages moved without a snapshot" "$(cat "$log")"
[[ $(grep pw-play "$log" | paste -sd'|' -) == "pw-play $stubs/share/sounds/updating.ogg|pw-play $stubs/share/sounds/failed.ogg" ]] ||
  fail "cli: a failed update was not announced, then mourned" "$(cat "$log")"
: > "$log"
stub snapper '[[ $* == *create* ]] && echo 7; [[ $* == *list* ]] && printf "  #\n  0\n  7\n"; exit 0'
fuze update >/dev/null || fail "cli: fuze update failed" "$(cat "$log")"
steps=$(grep -E '^(systemd-run|pacman --noconfirm -S)' "$log" | paste -sd'|' -)
# No terminal here: pacman is told not to wait for an answer.
[[ $steps == "systemd-run --scope --quiet pacman --noconfirm -Syy|pacman --noconfirm -Syy|systemd-run --scope --quiet pacman --noconfirm -S --needed archlinux-keyring fuze-keyring|pacman --noconfirm -S --needed archlinux-keyring fuze-keyring|systemd-run --scope --quiet pacman --noconfirm -Su|pacman --noconfirm -Su" ]] ||
  fail "cli: new servers must refresh, update the keyrings, then the rest, out of the session" "$(cat "$log")"
grep -qx 'systemctl --user try-restart fuze-shell' "$log" || fail "cli: the shell was not restarted" "$(cat "$log")"
[[ $(grep pw-play "$log" | paste -sd'|' -) == "pw-play $stubs/share/sounds/updating.ogg|pw-play $stubs/share/sounds/update.ogg" ]] ||
  fail "cli: an update was not announced, then cheered once at its end" "$(cat "$log")"
rm -r "$stubs/share/config"
pass "cli: fuze update checks its snapshot, then updates out of the session, keyrings first"

# fuze session suspend: the screens go black and lock before the computer sleeps, or it stays
# awake.
: > "$log"
# shellcheck disable=SC2016
stub fuze-shell 'locked=$(dirname "$0")/locked; [[ $* == *isLocked* ]] && { [[ -e $locked ]] && echo true || echo false; }; [[ $* == *" lock sleep"* ]] && touch "$locked"; exit 0'
fuze session suspend || fail "cli: fuze session suspend failed" "$(cat "$log")"
steps=$(grep -E '^(fuze-shell|systemctl)' "$log" | paste -sd'|' -)
[[ $steps == "fuze-shell ipc call lock sleep|fuze-shell ipc call lock isLocked|systemctl suspend" ]] ||
  fail "cli: suspend must go dark and lock, see the lock, then sleep" "$(cat "$log")"
for action in "lock:fuze-shell ipc call lock lock" "logout:uwsm stop" "restart:systemctl reboot" "shutdown:systemctl poweroff"; do
  : > "$log"
  stub uwsm ''
  fuze session "${action%%:*}" || fail "cli: fuze session ${action%%:*} failed" "$(cat "$log")"
  [[ $(cat "$log") == "${action#*:}" ]] || fail "cli: fuze session ${action%%:*} must run ${action#*:}" "$(cat "$log")"
done
pass "cli: fuze session suspend locks before sleeping, each action runs its command"

# Optional apps: the catalog says what is installed. A packaged app goes through pkexec to
# fuze-root, which runs pacman on the system catalog's packages only; an AppImage lives in the
# user's home, with its own desktop entry, and a web app is only that entry. Removing an app takes
# its pads, its place in the dock and its opening at login with it.
mkdir -p "$stubs/share" "$stubs/data/fuze/apps"
cp -r "$ROOT/rootfs/usr/share/fuze/config" "$stubs/share/"
arch=$(uname -m)
printf '[[apps]]\napp = "example"\nname = "Example"\npackages = ["example"]\nconfig = "example"\ndconf = "/org/example/"\n\n[[apps]]\napp = "selfupdating"\nname = "Self"\nappimage = { %s = "https://example.org/self.AppImage" }\n\n[[apps]]\napp = "web"\nname = "Web"\npad = "web"\nclass = "brave-web"\nwebapp = { %s = "https://example.org" }\n' "$arch" "$arch" > "$stubs/share/catalog.toml"
export FUZE_PATH=$stubs/share XDG_DATA_HOME=$stubs/data XDG_CONFIG_HOME=$stubs/config
: > "$log"
# shellcheck disable=SC2016
stub pacman '[[ $1 == -Q ]] && exit 1; exit 0'
catalog=$(fuze apps catalog --json)
[[ $catalog == *'"app":"example","installed":false'* && $catalog == *'"app":"selfupdating","installed":false'* ]] || fail "cli: the catalog does not list its apps as not installed" "$catalog"
stub pkexec ''
fuze apps install example || fail "cli: installing an optional app failed" "$(cat "$log")"
grep -qx 'pkexec /usr/lib/fuze/fuze-root apps-install example' "$log" || fail "cli: install must go through fuze-root" "$(cat "$log")"
# The island shows the install while it runs, and stops once it is over.
[[ $(grep '^fuze-shell ipc call activity' "$log" | paste -sd'|' -) == "fuze-shell ipc call activity start Installing Example|fuze-shell ipc call activity finish" ]] ||
  fail "cli: an install must show in the island, then end there" "$(cat "$log")"
fuze apps install linux >/dev/null 2>&1 && fail "cli: a package outside the catalog was installed"
: > "$log"
PATH=$stubs:$CARGO_TARGET_DIR/debug:$PATH bash "$ROOT/rootfs/usr/lib/fuze/fuze-root" apps-remove example || fail "cli: fuze-root did not remove the app" "$(cat "$log")"
grep -qx 'pacman -Rns --noconfirm example' "$log" || fail "cli: fuze-root must remove the catalog's packages" "$(cat "$log")"
PATH=$stubs:$CARGO_TARGET_DIR/debug:$PATH bash "$ROOT/rootfs/usr/lib/fuze/fuze-root" apps-install linux 2>/dev/null && fail "cli: fuze-root installed a package outside the catalog"
PATH=$stubs:$CARGO_TARGET_DIR/debug:$PATH bash "$ROOT/rootfs/usr/lib/fuze/fuze-root" apps-install selfupdating 2>/dev/null && fail "cli: fuze-root installed an AppImage app as root"
touch "$stubs/data/fuze/apps/selfupdating.AppImage"
mkdir -p "$stubs/data/applications" && touch "$stubs/data/applications/selfupdating.desktop"
[[ $(fuze apps catalog --json) == *'"app":"selfupdating","installed":true'* ]] || fail "cli: an AppImage in the home is not seen as installed"
fuze apps remove selfupdating || fail "cli: removing an AppImage app failed"
[[ ! -e $stubs/data/fuze/apps/selfupdating.AppImage && ! -e $stubs/data/applications/selfupdating.desktop ]] || fail "cli: removing an AppImage app left its file or its entry"
fuze apps install web || fail "cli: installing a web app failed"
grep -qx 'Exec=brave --app=https://example.org' "$stubs/data/applications/web.desktop" || fail "cli: a web app has no entry opening it in Brave"
[[ $(fuze pads list) == *'"app": "web"'* ]] || fail "cli: installing an app did not make its pad" "$(fuze pads list)"
fuze dock pin web
mkdir -p "$stubs/config/autostart" && touch "$stubs/config/autostart/web.desktop"
fuze apps remove web || fail "cli: removing a web app failed"
[[ ! -e $stubs/data/applications/web.desktop && ! -e $stubs/config/autostart/web.desktop ]] || fail "cli: removing a web app left its entry or its opening at login"
[[ $(fuze pads list) != *'"app": "web"'* ]] || fail "cli: removing an app left its pad"
! grep -q '"web"' "$stubs/config/fuze/dock.toml" || fail "cli: removing an app left it in the dock"
# An app removed while it was a default one gives its role back, and its own settings go with it.
printf '[Desktop Entry]\nType=Application\nName=Example\nExec=example %%U\n' > "$stubs/data/applications/example.desktop"
mkdir -p "$stubs/config/example" "$stubs/config/kept"
stub xdg-mime ''
stub dconf ''
fuze default-app files example || fail "cli: an installed app could not become the files app"
: > "$log"
fuze apps remove example || fail "cli: removing a default app failed" "$(cat "$log")"
[[ $(fuze config get apps.files) == org.gnome.Nautilus.desktop ]] || fail "cli: the files app removed is still the files app" "$(fuze config get apps.files)"
! grep -q example "$stubs/config/fuze/apps.toml" || fail "cli: removing a default app left it in the settings"
grep -qx 'xdg-mime default org.gnome.Nautilus.desktop inode/directory' "$log" || fail "cli: folders did not go back to the default files app" "$(cat "$log")"
grep -qx 'dconf reset -f /org/example/' "$log" || fail "cli: removing an app left its dconf settings" "$(cat "$log")"
[[ ! -e $stubs/config/example && -d $stubs/config/kept ]] || fail "cli: removing an app must take its config folder, and only it"
unset FUZE_PATH XDG_DATA_HOME XDG_CONFIG_HOME
pass "cli: optional apps: packages through fuze-root, AppImages and web apps in the home, nothing left once removed"

# The interface language reaches every app: LANGUAGE for the sessions to come and the one running.
: > "$log"
stub systemctl ''
mkdir -p "$stubs/lang"
export FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/lang
fuze config set datetime.language en || fail "cli: the interface language was refused"
[[ $(cat "$stubs/lang/environment.d/50-fuze-interface.conf") == "LANGUAGE=en" ]] || fail "cli: the interface language did not reach the sessions to come"
grep -qx 'systemctl --user set-environment LANGUAGE=en' "$log" || fail "cli: the interface language did not reach the running session" "$(cat "$log")"
fuze config reset datetime.language
[[ ! -e $stubs/lang/environment.d/50-fuze-interface.conf ]] || fail "cli: following the system kept a language for the apps"
grep -qx 'systemctl --user unset-environment LANGUAGE' "$log" || fail "cli: following the system kept LANGUAGE in the running session" "$(cat "$log")"
unset FUZE_PATH XDG_CONFIG_HOME
pass "cli: the interface language reaches every app, now and at the next login"

# An empty XDG variable counts as unset, as the XDG base directory spec says.
mkdir -p "$stubs/home/.config/autostart"
printf '[Desktop Entry]\nName=Foot\n' > "$stubs/home/.config/autostart/foot.desktop"
listed=$(HOME=$stubs/home XDG_CONFIG_HOME='' fuze autostart list 2>/dev/null)
[[ $listed == *'"foot"'* ]] || fail "cli: an empty XDG_CONFIG_HOME was taken as a folder" "$listed"
pass "cli: an empty XDG variable falls back to the home folder"

# The login sound plays the shipped file, and nothing once the user turns it off.
: > "$log"
stub pw-play ''
stub wpctl ''
export FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/sound XDG_STATE_HOME=$stubs/state
fuze sound login || fail "cli: the login sound failed" "$(cat "$log")"
grep -qx "pw-play $FUZE_PATH/sounds/login.ogg" "$log" && [[ $(head -n1 "$log") == "wpctl inspect @DEFAULT_AUDIO_SINK@" ]] || fail "cli: the login sound did not wait for an output, then play its file" "$(cat "$log")"
[[ $(tail -n1 "$log") == "pw-play $FUZE_PATH/sounds/welcome.ogg" ]] || fail "cli: the first session was not welcomed after the login sound" "$(cat "$log")"
: > "$log"
fuze sound login || fail "cli: a second login sound failed" "$(cat "$log")"
! grep -q welcome "$log" || fail "cli: the welcome played again" "$(cat "$log")"
[[ -f $FUZE_PATH/sounds/login.ogg ]] || fail "cli: the login sound is not shipped"
: > "$log"
mkdir -p "$stubs/sound/fuze" && printf 'login = false\n' > "$stubs/sound/fuze/sound.toml"
fuze sound login || fail "cli: a login sound turned off failed"
[[ ! -s $log ]] || fail "cli: the login sound played while turned off" "$(cat "$log")"
unset FUZE_PATH XDG_CONFIG_HOME XDG_STATE_HOME
pass "cli: the login sound plays once on, never off, and welcomes the first session once"

# A desktop event plays its own line, nothing once the effects are off, and an unknown one fails.
: > "$log"
export FUZE_PATH=$ROOT/rootfs/usr/share/fuze XDG_CONFIG_HOME=$stubs/effects
fuze sound play screenshot || fail "cli: the screenshot sound failed" "$(cat "$log")"
grep -qx "pw-play $FUZE_PATH/sounds/screenshot.ogg" "$log" || fail "cli: the screenshot sound did not play its file" "$(cat "$log")"
fuze sound play nothing 2>/dev/null && fail "cli: an unknown sound event was accepted"
: > "$log"
mkdir -p "$stubs/effects/fuze" && printf 'effects = false\n' > "$stubs/effects/fuze/sound.toml"
fuze sound play screenshot || fail "cli: a sound turned off failed"
[[ ! -s $log ]] || fail "cli: a sound played while the effects are off" "$(cat "$log")"
unset FUZE_PATH XDG_CONFIG_HOME
pass "cli: a desktop event plays its sound while the effects are on"
