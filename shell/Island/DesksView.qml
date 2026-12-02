pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Widgets
import qs.Commons
import "workspaces.js" as Places
import "../Commons/wallpaper.js" as Choice
import "../Commons/screens.js" as Screens

// The screen's desks as thumbnails: the wallpaper and where each window sits, not what it
// shows (a live picture of every window costs too much on a virtual GPU). The active desk is
// ringed in the accent; a click goes to a desk.
Row {
  id: root

  required property var tokens
  required property var monitor
  // The width the row may take: with many desks the thumbnails narrow rather than overflow.
  required property real room
  signal chosen()

  readonly property var mine: Hyprland.workspaces.values.filter(space => space.id > 0 && space.monitor === root.monitor)
  readonly property var spaces: Places.places(mine.map(space => space.id), (monitor?.id ?? 0) * 10)
  readonly property int active: mine.find(space => space.active)?.id ?? -1
  // The screen in the layout's pixels, as the windows' places are given.
  readonly property var frame: ({
    x: monitor?.x ?? 0,
    y: monitor?.y ?? 0,
    width: (monitor?.width ?? 1) / (monitor?.scale ?? 1),
    height: (monitor?.height ?? 1) / (monitor?.scale ?? 1),
  })
  readonly property real thumbWidth: Math.floor(Math.min(tokens.workspaces.thumb_width,
    (room - (spaces.length - 1) * spacing) / Math.max(1, spaces.length)))
  readonly property real thumbHeight: Math.round(thumbWidth * frame.height / frame.width)

  spacing: tokens.island.gap
  // A window's place only comes with Hyprland's snapshot of the windows.
  Component.onCompleted: Hyprland.refreshToplevels()

  // Drawn once, shown in every thumbnail: one decoded picture, a video held on its first frame.
  Item {
    id: picture
    width: root.thumbWidth
    height: root.thumbHeight
    visible: false

    WallpaperView {
      tokens: root.tokens
      file: Choice.desktopFile(Settings.all.appearance ?? {}, Screens.identity(root.monitor?.name ?? "", Hyprland.monitors.values),
        `${Quickshell.env("FUZE_PATH")}/wallpapers`)
      fit: Settings.all.appearance?.wallpaper_fit ?? "fill"
      playing: false
    }
  }

  Repeater {
    model: ScriptModel { values: root.spaces }

    ClippingRectangle {
      id: desk
      required property int modelData

      width: root.thumbWidth
      height: root.thumbHeight
      radius: root.tokens.radius.small
      color: root.tokens.color.island_card
      border.width: root.tokens.island.edge * (modelData === root.active ? 2 : 1)
      border.color: modelData === root.active ? root.tokens.color.accent : root.tokens.color.island_edge

      ShaderEffectSource {
        anchors.fill: parent
        sourceItem: picture
      }

      Repeater {
        model: Hyprland.toplevels.values.filter(toplevel => toplevel.workspace?.id === desk.modelData && toplevel.lastIpcObject?.at)

        Rectangle {
          required property var modelData
          readonly property var place: Places.outline({
            x: modelData.lastIpcObject.at[0], y: modelData.lastIpcObject.at[1],
            width: modelData.lastIpcObject.size[0], height: modelData.lastIpcObject.size[1],
          }, root.frame, root.thumbWidth)

          x: place.x
          y: place.y
          width: place.width
          height: place.height
          color: root.tokens.color.island
          border.width: root.tokens.island.edge
          border.color: root.tokens.color.island_edge
        }
      }

      MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: {
          Hyprland.dispatch(`hl.dsp.focus({ workspace = ${desk.modelData} })`)
          root.chosen()
        }
      }
    }
  }
}
