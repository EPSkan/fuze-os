import QtQuick
import Quickshell
import Quickshell.Hyprland
import qs.Commons
import "model.js" as Model

// The pad row shown while a pad is open: the open one is highlighted, a click switches pads,
// a right click removes the pad from the list.
Row {
  id: root

  required property var tokens
  required property string openPad

  spacing: tokens.island.gap / 2
  // Hyprland sends no event when a tag changes: read them again whenever the row shows a pad.
  Component.onCompleted: Hyprland.refreshToplevels()
  onOpenPadChanged: Hyprland.refreshToplevels()

  Repeater {
    model: Model.padItems(Settings.all.scratchpads?.pads, root.openPad,
      [].concat(...Hyprland.toplevels.values.map(window => window.lastIpcObject?.tags ?? [])))

    TextButton {
      required property var modelData

      anchors.verticalCenter: parent.verticalCenter
      tokens: root.tokens
      checked: modelData.active
      image: AppIcons.forApp([modelData.app])
      text: I18n.applicationName(modelData.app, DesktopEntries.byId(modelData.app)?.name ?? modelData.name)
      acceptedButtons: Qt.LeftButton | Qt.RightButton
      onClicked: mouse => Quickshell.execDetached(mouse.button === Qt.RightButton
        ? ["fuze", "pads", "remove", modelData.name]
        : ["hyprctl", "eval", `fuze.pads.toggle("${modelData.name}")`])
    }
  }
}
