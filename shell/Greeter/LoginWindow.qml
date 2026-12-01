import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Greetd
import Quickshell.Wayland
import qs.Commons

// The login card: who logs in (Up and Down, or the list in the corner when there are several
// accounts), the password, and greetd's answer. Return logs in; on success greetd starts the
// Fuze session and the greeter quits.
PanelWindow {
  id: window

  required property var tokens

  readonly property var users: Accounts.list
  property int selected: 0
  // After a failed attempt the card starts again (greeter/hyprland.lua): it shows what PAM said
  // last ("account locked…"), or that the password was wrong.
  property string status: ""
  property string lastMessage: ""
  readonly property string statusFile: Quickshell.env("XDG_RUNTIME_DIR") + "/fuze-greeter-status"
  property string pending: ""
  readonly property var user: users[selected] ?? null
  // The command greetd runs once the password is accepted, the same one every way into the session uses.
  readonly property var session: ["fuze-login"]

  color: "transparent"
  anchors {
    top: true
    bottom: true
    left: true
    right: true
  }
  exclusionMode: ExclusionMode.Ignore
  WlrLayershell.layer: WlrLayer.Overlay
  WlrLayershell.namespace: "fuze-greeter"
  WlrLayershell.keyboardFocus: WlrKeyboardFocus.Exclusive

  function login(password) {
    if (!user || Greetd.state !== GreetdState.Inactive)
      return
    status = ""
    pending = password
    Greetd.createSession(user.login)
  }

  FileView {
    path: Quickshell.env("FUZE_GREETER_RETRY") ? window.statusFile : ""
    onLoaded: window.status = text().trim() || I18n.tr("Wrong password")
    onLoadFailed: window.status = I18n.tr("Wrong password")
  }

  // Leave the reason for the next card, then exit with an error so it starts. Never an empty
  // reason: FileView skips writing an empty text, and the card would wait forever.
  FileView {
    id: fail
    path: window.statusFile
    preload: false
    onSaved: Qt.exit(1)
    onSaveFailed: Qt.exit(1)
  }

  Connections {
    target: Greetd

    function onAuthMessage(message, error, responseRequired, echoResponse) {
      if (responseRequired) {
        Greetd.respond(window.pending)
        window.pending = ""
      } else {
        window.lastMessage = window.lastMessage ? `${window.lastMessage} ${message}` : message
        window.status = window.lastMessage
      }
    }

    // greetd closes its connection after a failure: exit with an error, fuze-greeter starts a
    // fresh card that says why (greeter/hyprland.lua).
    function onAuthFailure(message) {
      fail.setText(window.lastMessage || I18n.tr("Wrong password"))
    }

    function onError(error) {
      fail.setText(window.lastMessage || I18n.tr("Wrong password"))
    }

    // Accepted: the screens stay, the spinner turning, until the greeter hands over to the session.
    function onReadyToLaunch() {
      Greetd.launch(window.session)
    }

    function onLaunched() {
      Qt.quit()
    }
  }

  LoginScreen {
    id: screen

    tokens: window.tokens
    opacity: presence
    output: ({ name: window.screen?.name ?? "", description: "" })
    name: window.user?.name ?? ""
    picture: window.user?.avatar ?? ""
    status: window.status
    busy: Greetd.state !== GreetdState.Inactive
    onSubmitted: password => window.login(password)
    onPrevious: window.selected = Math.max(0, window.selected - 1)
    onNext: window.selected = Math.min(window.users.length - 1, window.selected + 1)
  }

  Column {
    anchors.left: parent.left
    anchors.bottom: parent.bottom
    anchors.margins: window.tokens.island.padding * 2
    visible: window.users.length > 1
    opacity: screen.presence
    spacing: window.tokens.island.gap

    Repeater {
      model: window.users

      Rectangle {
        id: account

        required property var modelData
        required property int index

        width: row.implicitWidth + window.tokens.island.padding * 2
        height: window.tokens.lock.picker_avatar + window.tokens.island.gap
        radius: height / 2
        color: window.tokens.color.lock_field
        opacity: index === window.selected ? 1 : window.tokens.lock.ink_opacity

        Row {
          id: row

          anchors.verticalCenter: parent.verticalCenter
          x: window.tokens.island.gap / 2
          spacing: window.tokens.island.gap

          Avatar {
            tokens: window.tokens
            size: window.tokens.lock.picker_avatar
            name: account.modelData.name
            picture: account.modelData.avatar
          }

          Label {
            anchors.verticalCenter: parent.verticalCenter
            text: account.modelData.name
            color: window.tokens.color.lock_ink
            font.pixelSize: window.tokens.font.px.callout
          }
        }

        MouseArea {
          anchors.fill: parent
          cursorShape: Qt.PointingHandCursor
          onClicked: window.selected = account.index
        }
      }
    }
  }
}
