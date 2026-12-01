import QtQuick
import qs.Commons
import "status.js" as Status

// A level that just changed: its icon and the level, which the pointer can drag or scroll.
Row {
  id: root

  required property var tokens

  spacing: tokens.island.gap

  Icon {
    anchors.verticalCenter: parent.verticalCenter
    name: Osd.kind === "brightness" ? Status.brightnessIcon(Osd.level) : Status.volumeIcon(Osd.muted, Osd.level)
    color: root.tokens.color.island_text
    size: root.tokens.icon.size
  }

  // As wide as the resting field it takes over from: the island keeps its width, the level
  // gets the room.
  Slider {
    anchors.verticalCenter: parent.verticalCenter
    width: root.tokens.island.search_width - 2 * root.tokens.island.padding - root.tokens.icon.size - root.spacing
    tokens: root.tokens
    value: Osd.muted ? 0 : Osd.level
    onMoved: value => Osd.kind === "brightness" ? Osd.setBrightness(value) : Osd.setVolume(value)
  }
}
