import QtQuick
import Quickshell.Widgets

// An account's picture, always round; its initial on the frosted field when it has none.
ClippingRectangle {
  id: root

  readonly property var tokens: Settings.theme
  property string name: ""
  property string picture: ""
  property real size: tokens.lock.avatar

  implicitWidth: size
  implicitHeight: size
  radius: size / 2
  color: tokens.color.lock_field

  Image {
    id: image
    anchors.fill: parent
    visible: root.picture !== ""
    source: visible ? "file://" + root.picture : ""
    cache: false
    sourceSize.width: root.size * 2
    sourceSize.height: root.size * 2
    fillMode: Image.PreserveAspectCrop
    asynchronous: true
  }

  Label {
    anchors.centerIn: parent
    visible: image.status !== Image.Ready
    text: root.name.charAt(0).toUpperCase()
    color: root.tokens.color.lock_ink
    font.pixelSize: root.tokens.font.px.callout
    font.weight: Font.DemiBold
  }
}
