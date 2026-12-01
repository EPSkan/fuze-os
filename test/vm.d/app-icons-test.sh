#!/bin/bash
# A real desktop entry draws its packaged icon, else the icon it declares, without the app running or
# any network request.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

reference=/tmp/fuze-app-icons-slot
cleanup() {
  vm 'sudo rm -f /usr/share/applications/be.fuze.IconProbe.desktop' >/dev/null 2>&1 || true
  vm "for key in enabled pinned show_running show_trash autohide position background; do fuze config reset dock.\$key; done" >/dev/null 2>&1 || true
  vm "rm -f $reference $reference.new" >/dev/null 2>&1 || true
}
trap cleanup EXIT
cleanup
vm "pacman -Q fuze-app-icons; test -f \"\$FUZE_PATH/app-icons/brave-desktop.svg\"; test -f /usr/share/licenses/fuze-app-icons/COPYING" >/dev/null
vm 'bash -s' <<'GUEST'
set -euo pipefail
probe=$(mktemp -d)
trap 'rm -rf "$probe"' EXIT
for component in Commons Island Spotlight Dock; do
  ln -s "$FUZE_PATH/shell/$component" "$probe/$component"
done
cat > "$probe/shell.qml" <<'QML'
import QtQuick
import Quickshell
import qs.Commons
import "Dock/dock.js" as Dock

ShellRoot {
  Timer {
    interval: 50
    running: Settings.ready && AppIcons.names.size > 0 && DesktopEntries.applications.values.length > 0
    onTriggered: {
      Settings.all = Object.assign({}, Settings.all, { theme: Object.assign({}, Settings.theme, { app_icons: {
        "org.gnome.Nautilus": "folder", "be.fuze.Settings": "cog"
      } }) })
      const entries = ["org.gnome.Nautilus", "be.fuze.Settings"].map(id => DesktopEntries.byId(id))
      entries.push(Dock.items([], [], [], false, [], "Trash")[0])
      entries.push({ id: "spotify-launcher", icon: "spotify-launcher" })
      for (const entry of entries) {
        if (!entry || !AppIcons.source(entry)) {
          console.error("missing Tahoe drawing", entry?.id); Qt.exit(1); return
        }
      }
      // Outside the pack, the icon the entry declares: gcr's is in hicolor only.
      const declared = AppIcons.source({ id: "gcr-prompter", icon: "gcr-smart-card" })
      if (!declared.startsWith("image://icon/")) {
        console.error("declared icon not used", declared); Qt.exit(1); return
      }
      console.log("base app drawings passed")
      Qt.quit()
    }
  }
}
QML
timeout 10 quickshell -p "$probe" > "$probe/log" 2>&1 || { cat "$probe/log"; exit 1; }
grep -q 'base app drawings passed' "$probe/log" || { cat "$probe/log"; exit 1; }
GUEST
wait_for "'FuzeApps-red-fuze'" 'gsettings get org.gnome.desktop.interface icon-theme' || fail "app icons: GTK is not using the packaged theme"
vm 'fuze-shell ipc call launcher close; fuze config set dock.pinned "[\"be.fuze.IconProbe\"]"; fuze config set dock.show_running false; fuze config set dock.show_trash false; fuze config set dock.autohide false; fuze config set dock.position bottom; fuze config set dock.background true; fuze config set dock.enabled true' >/dev/null
wait_for 1 "hyprctl layers -j | jq '[.. | objects | select(.namespace? == \"fuze-dock\")] | length'" || fail "app icons: dock did not appear"
read -r width height < <(vm "hyprctl monitors -j | jq -r '.[0] | \"\((.width / .scale) | floor) \((.height / .scale) | floor)\"'")
size=$(vm 'fuze config get dock.icon_size')
padding=$(vm 'fuze config get theme.dock.padding')
margin=$(vm 'fuze config get theme.window.gap_outer')
x=$(( (width - size) / 2 ))
y=$(( height - margin - padding - size ))
slot="grim -g '$x,$y ${size}x$size' -t ppm - | tail -c $(( size * size * 3 )) | od -An -v -tu1 -w3"
# The slot with nothing pinned there yet, as the wallpaper and the dock leave it, once two frames agree.
wait_for same "$slot > $reference.new; cmp -s $reference.new $reference && echo same; mv $reference.new $reference" \
  || fail "app icons: the empty dock did not settle"
# Fuze's fallback tiles are neutral. Brave's lion must contribute colored pixels the empty slot did not have.
colored_pixels() {
  vm "$slot | paste -d' ' $reference - | awk '(\$1 != \$4 || \$2 != \$5 || \$3 != \$6) && (\$4 != \$5 || \$5 != \$6) { n++ } END { print n + 0 }'"
}
check_drawing() {
  local colored=0
  for _attempt in {1..20}; do
    colored=$(colored_pixels)
    (( colored > 100 )) && return 0
    sleep 0.3
  done
  fail "app icons: $1 did not draw its declared icon ($colored colored pixels)"
}
vm 'fuze config set dock.pinned "[\"brave-browser\"]"' >/dev/null
check_drawing Brave
vm 'fuze config set dock.pinned "[\"org.gnome.Nautilus\"]"' >/dev/null
check_drawing Files
# A newly installed entry must appear without restarting the shell or invoking an install hook.
vm 'fuze config set dock.pinned "[\"be.fuze.IconProbe\"]"' >/dev/null
for _attempt in {1..20}; do
  colored=$(colored_pixels)
  (( colored == 0 )) && break
  sleep 0.3
done
(( colored == 0 )) || fail "app icons: the previous drawing has not disappeared"
vm 'printf "[Desktop Entry]\nType=Application\nName=Icon probe\nExec=true\nIcon=brave-desktop\n" | sudo tee /usr/share/applications/be.fuze.IconProbe.desktop >/dev/null'
check_drawing "new desktop entry"
pass "app icons: Files, Settings and Trash resolve Tahoe, an app outside the pack its own icon; drawings render for Files, Brave and newly installed apps"
