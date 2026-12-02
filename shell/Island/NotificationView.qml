import QtQuick
import Quickshell
import qs.Commons

// The notification whose turn it is, on one line of the island: who sent it, then what it says,
// cut short past the island's widest. A click runs its default action, or opens the history when
// it has actions or a reply to offer; a right click puts it away into the history.
Item {
  id: root

  readonly property var tokens: Settings.theme
  // Its own notification, taken as it is made: the next one gets a view of its own (the island's
  // key), and this one keeps its words while it fades out.
  property var notification: null
  Component.onCompleted: notification = Notifications.current
  readonly property real line: tokens.island.height - tokens.island.padding
  readonly property bool rich: (notification?.hasInlineReply ?? false) || (notification?.actions ?? []).some(action => action.identifier !== "default")
  signal openHistory()

  // A pixel past its width: given exactly that, Qt cuts the words short (native rendering draws
  // them a little wider than it measures).
  implicitWidth: Math.min(tokens.island.line_width, mark.width + tokens.island.gap / 1.5 + Math.ceil(words.implicitWidth) + 1)
  implicitHeight: line

  Item {
    id: mark
    anchors.verticalCenter: parent.verticalCenter
    width: root.tokens.icon.size
    height: width

    Image {
      id: drawing
      anchors.fill: parent
      source: AppIcons.forApp([root.notification?.desktopEntry, root.notification?.appName], root.notification?.appIcon || root.notification?.image)
      sourceSize.width: root.tokens.icon.size
      sourceSize.height: root.tokens.icon.size
    }

    Icon {
      anchors.centerIn: parent
      visible: drawing.status !== Image.Ready
      name: "bell"
      color: root.tokens.color.island_text
      size: root.tokens.icon.size
    }
  }

  Label {
    id: words
    anchors.left: mark.right
    anchors.leftMargin: root.tokens.island.gap / 1.5
    anchors.right: parent.right
    anchors.verticalCenter: parent.verticalCenter
    textFormat: Text.StyledText
    elide: Text.ElideRight
    maximumLineCount: 1
    // The summary in the text colour, the body after it dimmed; both plain text, escaped.
    text: `<b>${plain(root.notification?.summary ?? "")}</b>`
      + ((root.notification?.body ?? "") ? `&nbsp;&nbsp;<font color="${root.tokens.color.island_text_dim}">${plain(root.notification.body.replace(/\s+/g, " "))}</font>` : "")

    function plain(text) {
      return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    }
  }

  MouseArea {
    anchors.fill: parent
    acceptedButtons: Qt.LeftButton | Qt.RightButton
    cursorShape: Qt.PointingHandCursor
    onClicked: mouse => {
      if (mouse.button === Qt.RightButton)
        Notifications.hide(root.notification)
      else if (root.rich)
        root.openHistory()
      else
        Notifications.activate(root.notification)
    }
  }
}
