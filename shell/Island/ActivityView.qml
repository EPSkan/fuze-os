import QtQuick
import qs.Commons

// What the system is doing: its title, then how far it is, once that is known, and a way to stop
// it. As wide as the resting field it takes over from, as a level is.
Row {
  id: root

  readonly property var tokens: Settings.theme
  readonly property real line: tokens.island.search_width - 2 * tokens.island.padding
  readonly property bool known: Activity.done >= 0

  spacing: tokens.island.gap

  Label {
    id: title

    anchors.verticalCenter: parent.verticalCenter
    width: root.known ? Math.min(implicitWidth, root.line / 2) : root.line
    text: Activity.title
    elide: Text.ElideRight
  }

  Slider {
    anchors.verticalCenter: parent.verticalCenter
    visible: root.known
    width: root.line - title.width - cancel.width - 2 * root.spacing
    interactive: false
    value: Activity.done
  }

  IconButton {
    id: cancel

    anchors.verticalCenter: parent.verticalCenter
    visible: root.known
    icon: "close"
    iconSize: root.tokens.icon.small
    onClicked: Activity.cancel()
  }
}
