import QtQuick
import QtQuick.Effects
import Quickshell
import qs.Commons

// The island at rest: the mark, this screen's desks, the time, and the battery where there is
// one. The bar opens the panel on a click anywhere on it.
Item {
  id: root

  required property var tokens
  required property var monitor
  required property StatusItems status

  implicitWidth: row.implicitWidth
  // One line of the island, whatever the row's own height: the desks' drops take clicks over
  // the whole line.
  implicitHeight: tokens.island.height - tokens.island.padding

  Row {
    id: row
    anchors.centerIn: parent
    spacing: root.tokens.island.padding * 2

    // The brand's own file, inked in the accent: a copy of its outline would drift from it.
    Image {
      anchors.verticalCenter: parent.verticalCenter
      width: root.tokens.icon.size
      height: width
      source: `file://${Quickshell.env("FUZE_PATH")}/brand/fuze-head.svg`
      sourceSize.width: width * 2
      sourceSize.height: height * 2
      fillMode: Image.PreserveAspectFit
      layer.enabled: true
      // The file is black: raised to white first, or the tint would keep its darkness.
      layer.effect: MultiEffect {
        brightness: 1
        colorization: 1
        colorizationColor: root.tokens.color.accent
      }
    }

    Workspaces {
      anchors.verticalCenter: parent.verticalCenter
      tokens: root.tokens
      monitor: root.monitor
    }

    StatusView {
      anchors.verticalCenter: parent.verticalCenter
      tokens: root.tokens
    }

    Row {
      anchors.verticalCenter: parent.verticalCenter
      visible: root.status.battery.isLaptopBattery
      spacing: root.tokens.island.gap / 2

      Icon {
        anchors.verticalCenter: parent.verticalCenter
        name: root.status.batteryIcon
        color: root.tokens.color.island_text_dim
        size: root.tokens.icon.size
      }
      Label {
        anchors.verticalCenter: parent.verticalCenter
        text: root.status.batteryLevel
        color: root.tokens.color.island_text_dim
        font.features: { "tnum": 1 }
      }
    }
  }
}
