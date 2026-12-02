import QtQuick
import qs.Commons

// The history, grouped by app with the newest first, behind the bell: each app shows its newest
// notification and opens on the rest. Do not disturb and clearing sit in the header; Escape
// closes.
Column {
  id: root

  required property var tokens
  property real screenHeight: 0
  property var expanded: ({})
  signal done()

  width: tokens.island.notification_width
  spacing: tokens.island.gap / 2
  topPadding: tokens.island.gap / 2
  bottomPadding: tokens.island.gap / 2
  focus: true
  Keys.onEscapePressed: root.done()

  Item {
    width: parent.width
    height: root.tokens.island.row_height

    Row {
      anchors.right: parent.right
      anchors.verticalCenter: parent.verticalCenter
      spacing: root.tokens.island.gap / 2

      TextButton {
        anchors.verticalCenter: parent.verticalCenter
        visible: Notifications.history.length > 0
        tokens: root.tokens
        text: I18n.tr("Clear all")
        onClicked: Notifications.clear()
      }

      Icon {
        anchors.verticalCenter: parent.verticalCenter
        name: "moon"
        color: root.tokens.color.island_text_dim
        size: root.tokens.icon.size
      }

      Toggle {
        anchors.verticalCenter: parent.verticalCenter
        tokens: root.tokens
        checked: Notifications.doNotDisturb
        onToggled: Notifications.setDoNotDisturb(!Notifications.doNotDisturb)
      }
    }
  }

  Label {
    width: parent.width
    visible: Notifications.history.length === 0
    horizontalAlignment: Text.AlignHCenter
    wrapMode: Text.WordWrap
    topPadding: root.tokens.island.gap
    bottomPadding: root.tokens.island.gap
    text: Notifications.doNotDisturb ? I18n.tr("Do not disturb") : I18n.tr("No notifications")
    color: root.tokens.color.island_text_dim
  }

  Flickable {
    width: parent.width
    height: Math.min(groups.implicitHeight, root.screenHeight * root.tokens.island.list_share)
    visible: Notifications.history.length > 0
    contentHeight: groups.implicitHeight
    clip: true
    boundsBehavior: Flickable.StopAtBounds

    Column {
      id: groups

      width: parent.width
      spacing: root.tokens.island.gap

      Repeater {
        model: Notifications.groups

        Column {
          id: group

          required property var modelData
          readonly property bool open: root.expanded[modelData.app] === true

          width: groups.width
          spacing: root.tokens.island.gap / 2
          onOpenChanged: {
            for (let i = 1; open && i < cards.count; i++)
              cards.itemAt(i).arrive((i - 1) * root.tokens.animation.card_stagger)
          }

          // Every card is made once and only hidden while the group is closed: opening it shows
          // them without making them again, so they can arrive in turn.
          Repeater {
            id: cards
            model: group.modelData.entries

            NotificationCard {
              required property var modelData
              required property int index

              width: group.width
              visible: group.open || index === 0
              tokens: root.tokens
              notification: modelData.notification
              showApp: index === 0
            }
          }

          Label {
            visible: group.modelData.entries.length > 1
            text: group.open ? I18n.tr("Show less") : I18n.trn("Show {count} notification", "Show all {count} notifications", group.modelData.entries.length)
            color: root.tokens.color.island_text_dim
            font.pixelSize: root.tokens.font.px.subheadline

            MouseArea {
              anchors.fill: parent
              cursorShape: Qt.PointingHandCursor
              onClicked: root.expanded = Object.assign({}, root.expanded, { [group.modelData.app]: !group.open })
            }
          }
        }
      }
    }
  }
}
