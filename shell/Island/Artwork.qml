import QtQuick
import Quickshell.Widgets
import qs.Commons

// Album art, rounded (Media.artwork). The art before stays until the next is decoded, so a new
// track never flashes the note, which shows only when there is no art at all.
ClippingRectangle {
  id: root

  readonly property var tokens: Settings.theme
  required property string source
  required property real size

  implicitWidth: size
  implicitHeight: size
  radius: tokens.radius.small
  color: tokens.color.island_highlight
  onSourceChanged: if (!source) shown.source = ""

  Image {
    id: shown
    anchors.fill: parent
    sourceSize.width: root.size * 2
    sourceSize.height: root.size * 2
    fillMode: Image.PreserveAspectCrop
  }

  Image {
    id: next
    anchors.fill: parent
    visible: status === Image.Ready
    source: root.source
    sourceSize.width: root.size * 2
    sourceSize.height: root.size * 2
    fillMode: Image.PreserveAspectCrop
    asynchronous: true
    onStatusChanged: if (status === Image.Ready) shown.source = source
  }

  Icon {
    anchors.centerIn: parent
    visible: next.status !== Image.Ready && shown.status !== Image.Ready
    name: "music"
    color: root.tokens.color.island_text_dim
    size: root.size / 2
  }
}
