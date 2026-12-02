import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.Commons
import Quickshell.Hyprland
import Quickshell.Io
import QtQuick.Window
import "../Commons/wallpaper.js" as Choice
import "../Commons/screens.js" as Screens

// The desktop of one screen: the picture or video chosen in Settings, Wallpaper.
PanelWindow {
  id: window

  required property var tokens

  color: tokens.brand.paper
  anchors {
    top: true
    bottom: true
    left: true
    right: true
  }
  exclusionMode: ExclusionMode.Ignore
  WlrLayershell.layer: WlrLayer.Background
  WlrLayershell.namespace: "fuze-wallpaper"

  readonly property var appearance: Settings.all.appearance ?? {}
  property bool presented: false

  Connections {
    target: window.contentItem.Window.window
    function onFrameSwapped() {
      if (!window.presented) {
        window.presented = true
        ready.running = true
      }
    }
  }

  Process {
    id: ready
    command: ["fuze", "displays", "ready", window.screen?.name ?? ""]
  }

  WallpaperView {
    tokens: window.tokens
    file: Choice.desktopFile(window.appearance, Screens.identity(window.screen?.name ?? "", Hyprland.monitors.values),
      `${Quickshell.env("FUZE_PATH")}/wallpapers`)
    fit: window.appearance.wallpaper_fit ?? "fill"
  }
}
