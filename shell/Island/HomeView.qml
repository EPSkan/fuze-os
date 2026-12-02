pragma ComponentBehavior: Bound

import QtQuick
import qs.Commons
import qs.Spotlight
import "status.js" as Status

// The open island: the search field, and under it, until something is typed, the playing track,
// the round buttons with the volume, then the time and the date. Typing turns it into the
// launcher, the clipboard button into the clipboard's history: the field stays where it is.
FocusScope {
  id: root

  required property var tokens
  // "home", "launcher" or "clipboard".
  required property string mode
  property alias query: field.query
  property alias results: field.results
  // [{ icon, label, lit, tab | open | command }] (status.js, buttons).
  property var buttons: []
  // The height the island may take on this screen.
  property real room: 0
  required property var monitor
  signal status(string tab)
  signal opened(string what)
  signal ran(var command)
  signal back()
  signal resultActivated(int index)
  signal resultRemoved(int index)
  signal escapePressed()

  readonly property bool searching: mode !== "home"
  property string hint: ""

  implicitWidth: tokens.island.home_width
  focus: true
  implicitHeight: column.implicitHeight

  Column {
    id: column

    width: parent.width
    spacing: root.tokens.island.gap
    topPadding: root.tokens.island.gap / 2
    bottomPadding: root.tokens.island.gap / 2

    Row {
      spacing: root.tokens.island.gap / 2

      IconButton {
        id: leave
        anchors.top: parent.top
        anchors.topMargin: (field.fieldHeight - height) / 2
        visible: root.mode === "clipboard"
        tokens: root.tokens
        icon: "arrow-right"
        rotation: 180
        onClicked: root.back()
      }

      Spotlight {
        id: field

        width: column.width - (leave.visible ? leave.width + parent.spacing : 0)
        tokens: root.tokens
        unit: root.tokens.island.height / 64
        focus: true
        room: root.room - fieldHeight - column.topPadding - column.bottomPadding
        glyph: root.mode === "clipboard" ? "clipboard" : "search"
        browsing: root.mode === "clipboard"
        // A button under the pointer says its name where the hint was.
        placeholder: root.hint || I18n.tr("Search")
        onResultActivated: index => root.resultActivated(index)
        onResultRemoved: index => root.resultRemoved(index)
        onEscapePressed: root.escapePressed()
      }
    }

    Row {
      visible: !root.searching
      spacing: root.tokens.island.gap

      Tile {
        id: player
        visible: Media.player !== null
        width: column.width - controls.width - root.tokens.island.gap
        height: Math.max(implicitHeight, controls.implicitHeight)

        MediaView {
          width: parent.width
          tokens: root.tokens
        }
      }

      Tile {
        id: controls
        // Beside the player it keeps the room its row of buttons needs, never less than half.
        width: player.visible ? Math.max((column.width - root.tokens.island.gap) / 2, buttonRow.implicitWidth + 2 * root.tokens.island.padding) : column.width
        height: player.visible ? player.height : implicitHeight

        Column {
          width: parent.width
          spacing: root.tokens.island.gap

          Row {
            id: buttonRow
            spacing: root.tokens.island.gap

            Repeater {
              model: root.buttons

              IconButton {
                required property var modelData
                tokens: root.tokens
                icon: modelData.icon
                disc: true
                on: modelData.lit
                onHoveredChanged: {
                  if (hovered) root.hint = modelData.label
                  else if (root.hint === modelData.label) root.hint = ""
                }
                onClicked: modelData.tab ? root.status(modelData.tab) : modelData.open ? root.opened(modelData.open) : root.ran(modelData.command)
              }
            }
          }

          Row {
            width: parent.width
            spacing: root.tokens.island.gap

            Icon {
              id: speaker
              anchors.verticalCenter: parent.verticalCenter
              name: Status.volumeIcon(Osd.sink?.audio?.muted ?? true, Osd.sink?.audio?.volume ?? 0)
              color: root.tokens.color.island_text_dim
              size: root.tokens.icon.size
            }
            Slider {
              anchors.verticalCenter: parent.verticalCenter
              width: parent.width - speaker.width - parent.spacing
              tokens: root.tokens
              value: Osd.sink?.audio?.muted ? 0 : Math.min(1, Osd.sink?.audio?.volume ?? 0)
              onMoved: value => Osd.setVolume(value)
            }
          }
        }
      }
    }

    Item {
      visible: !root.searching
      width: parent.width
      height: Math.max(foot.height, desks.height)

      DesksView {
        id: desks
        anchors.bottom: parent.bottom
        tokens: root.tokens
        monitor: root.monitor
        room: parent.width - foot.width - root.tokens.island.gap
        onChosen: root.escapePressed()
      }

      Column {
        id: foot
        anchors.right: parent.right
        anchors.bottom: parent.bottom

        StatusView {
          id: time
          anchors.right: parent.right
          tokens: root.tokens
          family: root.tokens.font.display
          pixelSize: root.tokens.font.px.title1
          weight: Font.Bold
        }
        TextButton {
          // Its words under the time's last figure, not its fill.
          anchors.right: parent.right
          anchors.rightMargin: -root.tokens.island.padding / 2
          tokens: root.tokens
          text: time.now.toLocaleDateString(Qt.locale(), "dddd d MMMM")
          onClicked: root.status("calendar")
        }
      }
    }
  }

  component Tile: Rectangle {
    default property alias content: inside.data
    implicitHeight: inside.childrenRect.height + 2 * root.tokens.island.padding
    radius: root.tokens.radius.large
    color: root.tokens.color.island_card

    Item {
      id: inside
      x: root.tokens.island.padding
      y: root.tokens.island.padding
      width: parent.width - 2 * root.tokens.island.padding
    }
  }
}
