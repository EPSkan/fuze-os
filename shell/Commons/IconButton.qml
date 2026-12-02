import QtQuick

// A glyph that does something on click: dim at rest, lit on a round fill under the pointer, faint
// while unavailable. Lit, not only filled: on a lit row (Spotlight's) the fill does not show.
// On a tile it keeps its disc at rest (`disc`); `on`, what it stands for is on and the disc takes
// the accent.
Rectangle {
  id: root

  readonly property var tokens: Settings.theme
  required property string icon
  property real iconSize: tokens.icon.size
  property bool active: true
  property bool disc: false
  property bool on: false
  readonly property alias hovered: area.containsMouse
  signal clicked()

  implicitWidth: iconSize * 1.75
  implicitHeight: iconSize * 1.75
  radius: width / 2
  color: on ? tokens.color.accent : disc || area.containsMouse ? tokens.color.island_highlight : "transparent"
  scale: area.pressed && Settings.motion > 0 ? tokens.animation.press_scale : 1

  Behavior on color { ColorAnimation { duration: root.tokens.animation.hover_fade * Settings.pace } }
  Press on scale {}

  Icon {
    anchors.centerIn: parent
    name: root.icon
    color: root.on ? root.tokens.color.accent_text : area.containsMouse ? root.tokens.color.island_text : root.tokens.color.island_text_dim
    opacity: root.active ? 1 : root.tokens.icon.dim
    size: root.iconSize
  }

  MouseArea {
    id: area
    anchors.fill: parent
    hoverEnabled: true
    enabled: root.active
    cursorShape: Qt.PointingHandCursor
    onClicked: root.clicked()
  }
}
