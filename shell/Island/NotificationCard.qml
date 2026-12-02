import QtQuick
import qs.Commons

// One notification: who sent it, what it says, its actions, and a reply field when the sender
// takes one. A click runs its default action, the cross dismisses it.
Column {
  id: root

  required property var tokens
  required property var notification
  property bool showApp: true
  // Dismissed, it fades out and folds up before it leaves the history: the cards under it slide
  // into its place as the island shrinks with them.
  property real fold: 0
  readonly property var curve: tokens.animation.curve.out.concat([1, 1])

  spacing: tokens.island.gap / 4
  height: implicitHeight * (1 - fold)
  clip: true

  // Shown by "Show all", this long after the click: the cards arrive one after the other.
  function arrive(delay) {
    arriving.delay = delay
    arriving.restart()
  }

  SequentialAnimation {
    id: arriving
    property int delay: 0
    PropertyAction { target: root; property: "opacity"; value: 0 }
    PauseAnimation { duration: arriving.delay * Settings.pace }
    NumberAnimation { target: root; property: "opacity"; to: 1; duration: root.tokens.animation.fade * Settings.pace; easing.type: Easing.BezierSpline; easing.bezierCurve: root.curve }
  }

  SequentialAnimation {
    id: leaving
    ParallelAnimation {
      NumberAnimation { target: root; property: "opacity"; to: 0; duration: root.tokens.animation.fade * Settings.pace; easing.type: Easing.BezierSpline; easing.bezierCurve: root.curve }
      NumberAnimation { target: root; property: "fold"; to: 1; duration: root.tokens.animation.fade * Settings.motion; easing.type: Easing.BezierSpline; easing.bezierCurve: root.curve }
    }
    ScriptAction { script: Notifications.dismiss(root.notification) }
  }

  Item {
    width: parent.width
    height: dismiss.implicitHeight

    Label {
      anchors.verticalCenter: parent.verticalCenter
      width: parent.width - dismiss.width
      text: root.showApp ? root.notification?.appName ?? "" : ""
      elide: Text.ElideRight
      color: root.tokens.color.island_text_dim
      font.pixelSize: root.tokens.font.px.subheadline
    }

    IconButton {
      id: dismiss
      anchors.right: parent.right
      anchors.verticalCenter: parent.verticalCenter
      tokens: root.tokens
      icon: "close"
      iconSize: root.tokens.icon.small
      onClicked: {
        arriving.stop()
        leaving.start()
      }
    }
  }

  Label {
    width: parent.width
    text: root.notification?.summary ?? ""
    textFormat: Text.PlainText
    elide: Text.ElideRight
    font.weight: Font.DemiBold

    MouseArea {
      anchors.fill: parent
      cursorShape: Qt.PointingHandCursor
      onClicked: Notifications.activate(root.notification)
    }
  }

  Label {
    width: parent.width
    text: root.notification?.body ?? ""
    visible: text !== ""
    textFormat: Text.PlainText
    wrapMode: Text.Wrap
    maximumLineCount: 3
    elide: Text.ElideRight

    MouseArea {
      anchors.fill: parent
      cursorShape: Qt.PointingHandCursor
      onClicked: Notifications.activate(root.notification)
    }
  }

  // The sender's actions, the default one aside: a click on the text already runs it.
  Flow {
    width: parent.width
    spacing: root.tokens.island.gap / 2
    topPadding: root.tokens.island.gap / 4
    visible: children.length > 1

    Repeater {
      model: (root.notification?.actions ?? []).filter(action => action.identifier !== "default")

      TextButton {
        required property var modelData

        tokens: root.tokens
        text: modelData.text
        onClicked: modelData.invoke()
      }
    }
  }

  Field {
    id: reply

    width: parent.width
    visible: root.notification?.hasInlineReply ?? false
    input.anchors.rightMargin: send.width + root.tokens.island.gap / 2
    hint.text: root.notification?.inlineReplyPlaceholder || I18n.tr("Reply")
    onAccepted: submit()

    function submit() {
      if (!input.text)
        return
      root.notification.sendInlineReply(input.text)
      input.text = ""
    }

    IconButton {
      id: send
      anchors.right: parent.right
      anchors.verticalCenter: parent.verticalCenter
      tokens: root.tokens
      icon: "send"
      active: reply.input.text !== ""
      onClicked: reply.submit()
    }
  }
}
