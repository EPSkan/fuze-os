pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Effects
import Quickshell
import "clock.js" as Clock
import "wallpaper.js" as Choice

// The lock and login screens, the same on both: the lock wallpaper blurred, the date and a large
// clock in glass at the top; at the bottom the account's picture, its name when the computer has
// several, the password field and what the system last said. Return or the arrow submits; Up and
// Down ask for another account.
Item {
  id: root

  LayoutMirroring.enabled: I18n.rtl
  LayoutMirroring.childrenInherit: true

  required property var tokens
  // The screen it covers, { name, description }: a screen can have its own wallpaper.
  property var output: ({ name: "", description: "" })
  // The name and the password field; a screen beside the one that asks shows only the time.
  property bool prompt: true
  property string name: ""
  property string picture: ""
  property string status: ""
  // A password is being checked: the field waits.
  property bool busy: false
  readonly property bool inputReady: field.input.activeFocus && field.input.enabled
  // A finger on the reader unlocks too (lock.fingerprint, a reader and an enrolled finger).
  property bool fingerprint: false
  // Coming and going, as on a Mac: the picture blurs and the glass appears, then the reverse.
  property bool shown: true
  property real presence: 0
  signal submitted(string password)
  signal previous()
  signal next()

  readonly property var look: tokens.lock
  readonly property var appearance: Settings.all.appearance ?? {}
  readonly property string ink: tokens.color.lock_ink
  readonly property string format: Settings.all.datetime?.clock ?? "24h"
  readonly property string time: Clock.time(clock.date.getHours(), clock.date.getMinutes(), format)

  anchors.fill: parent

  // A wrong password: the line shakes and empties (the status shows in it).
  function refuse() {
    field.input.text = ""
    shake.restart()
  }

  onPromptChanged: if (!prompt) field.input.text = ""
  // The dots stay while the password is checked; a verdict empties the field and takes its place.
  onStatusChanged: if (status) field.input.text = ""

  Component.onCompleted: presence = Qt.binding(() => shown ? 1 : 0)

  Behavior on presence {
    NumberAnimation {
      duration: root.tokens.animation.lock * Settings.pace
      easing.type: Easing.BezierSpline
      easing.bezierCurve: root.tokens.animation.curve.in_out.concat([1, 1])
    }
  }

  // Always a picture, blurred as on a Mac, so the white glass reads the same everywhere.
  WallpaperView {
    tokens: root.tokens
    file: Choice.lockFile(root.appearance, Settings.all.lock ?? {}, root.output, `${Quickshell.env("FUZE_PATH")}/wallpapers/${root.look.picture}`, `${Quickshell.env("FUZE_PATH")}/wallpapers`)
    fit: root.appearance.wallpaper_fit ?? "fill"
    playing: false
    layer.enabled: true
    layer.effect: MultiEffect {
      // Padding would blur transparent pixels into the edges, a fade to the surface behind.
      autoPaddingEnabled: false
      blurEnabled: true
      blur: 0.6 * root.presence
      blurMax: 48
    }
  }

  SystemClock {
    id: clock
    precision: SystemClock.Minutes
  }

  // A soft shadow under the white, so it reads on a light picture too. Text drawn into these
  // layers renders as distance fields (Text.QtRendering): subpixel text there gets colored edges.
  component Glass: MultiEffect {
    shadowEnabled: true
    shadowColor: root.tokens.color.lock_shadow
    shadowBlur: 0.2
    shadowVerticalOffset: 1
  }

  Column {
    anchors.horizontalCenter: parent.horizontalCenter
    opacity: root.presence
    y: parent.height * root.look.clock_top
    // The date sits inside the top of the clock's line, as on a Mac.
    spacing: -root.tokens.font.px.clock * 0.15

    Text {
      anchors.horizontalCenter: parent.horizontalCenter
      text: clock.date.toLocaleDateString(Qt.locale(), "dddd d MMMM")
      color: root.ink
      opacity: root.look.ink_opacity
      renderType: Text.QtRendering
      font.family: root.tokens.font.display
      font.pixelSize: root.tokens.font.px.large_title
      font.weight: Font.DemiBold
      layer.enabled: true
      layer.effect: Glass {}
    }

    // Each digit gives way to the next by itself, rising and fading, as the clock turns.
    Row {
      anchors.horizontalCenter: parent.horizontalCenter
      spacing: -root.look.digit_overlap
      opacity: root.look.ink_opacity
      layer.enabled: true
      layer.effect: Glass {}

      Repeater {
        model: root.time.length

        SwapText {
          required property int index

          text: root.time.charAt(index)
          color: root.ink
          family: root.tokens.font.display
          pixelSize: root.tokens.font.px.clock
          weight: Font.Bold
          renderType: Text.QtRendering
          travel: pixelSize * 0.2
          duration: root.tokens.animation.digit * Settings.pace
        }
      }
    }
  }

  Column {
    anchors.horizontalCenter: parent.horizontalCenter
    anchors.bottom: parent.bottom
    visible: root.prompt
    opacity: root.presence
    anchors.bottomMargin: parent.height * root.look.field_bottom
    spacing: root.tokens.island.gap

    Avatar {
      anchors.horizontalCenter: parent.horizontalCenter
      visible: root.picture !== ""
      tokens: root.tokens
      name: root.name
      picture: root.picture
    }

    Label {
      anchors.horizontalCenter: parent.horizontalCenter
      visible: Accounts.list.length > 1
      text: root.name
      renderType: Text.QtRendering
      color: root.ink
      font.pixelSize: root.tokens.font.px.title3
      font.weight: Font.DemiBold
      layer.enabled: true
      layer.effect: Glass {}
    }

    // The island's own line: its black, height and words, so the password reads as the bar's
    // password does (PolkitView). What the system says swaps in where the hint was.
    Field {
      id: field

      readonly property real inset: root.tokens.island.padding

      anchors.horizontalCenter: parent.horizontalCenter
      width: root.look.field_width
      height: root.tokens.island.height
      radius: height / 2
      color: root.tokens.color.island
      transform: Translate { id: shift }
      input.anchors.leftMargin: inset
      input.anchors.rightMargin: submit.width + inset / 2
      input.focus: root.prompt
      input.enabled: !root.busy
      input.echoMode: TextInput.Password
      input.passwordCharacter: "•"
      hint.text: ""
      onAccepted: send()
      Keys.onUpPressed: root.previous()
      Keys.onDownPressed: root.next()

      function send() {
        root.submitted(input.text)
      }

      SwapText {
        id: said

        anchors.left: parent.left
        anchors.leftMargin: field.inset
        anchors.right: submit.left
        anchors.verticalCenter: parent.verticalCenter
        visible: !field.input.text
        text: root.status || (root.fingerprint ? I18n.tr("Touch the reader or enter your password") : I18n.tr("Enter your password"))
        color: root.status ? root.tokens.color.island_text : root.tokens.color.island_text_dim
        family: root.tokens.font.ui
        pixelSize: root.tokens.font.px.body
        duration: root.tokens.animation.fade * Settings.pace
      }

      TextMetrics {
        id: whole
        font.family: root.tokens.font.ui
        font.pixelSize: root.tokens.font.px.body
        text: root.status
      }

      SequentialAnimation {
        id: shake

        readonly property real step: root.tokens.animation.shake * Settings.motion / 5
        readonly property real reach: field.height / 4

        NumberAnimation { target: shift; property: "x"; to: shake.reach; duration: shake.step }
        NumberAnimation { target: shift; property: "x"; to: -shake.reach; duration: shake.step }
        NumberAnimation { target: shift; property: "x"; to: shake.reach * 2 / 3; duration: shake.step }
        NumberAnimation { target: shift; property: "x"; to: -shake.reach * 2 / 3; duration: shake.step }
        NumberAnimation { target: shift; property: "x"; to: 0; duration: shake.step }
      }

      IconButton {
        id: submit

        anchors.right: parent.right
        anchors.rightMargin: (parent.height - height) / 2
        anchors.verticalCenter: parent.verticalCenter
        tokens: root.tokens
        icon: "arrow-right"
        opacity: field.input.text && !root.busy ? 1 : 0
        active: field.input.text !== "" && !root.busy
        onClicked: field.send()

        Behavior on opacity { NumberAnimation { duration: root.tokens.animation.fade * Settings.pace } }
      }

      // While the password is checked, the boot screen's spinner takes the arrow's place: its same
      // frames (packaging/boot-assets), still when motion is reduced.
      Image {
        id: spinner

        readonly property var boot: root.tokens.boot
        readonly property int frames: boot.frames_per_second * boot.cycle_duration
        property int frame: 0

        anchors.centerIn: submit
        width: submit.height
        height: width
        visible: root.busy
        mipmap: true
        source: `${Quickshell.env("FUZE_PATH")}/boot/spinner-${Settings.motion > 0 ? String(frame).padStart(3, "0") : "static"}.png`

        NumberAnimation on frame {
          running: spinner.visible && Settings.motion > 0
          from: 0
          to: spinner.frames - 1
          duration: spinner.boot.cycle_duration * 1000
          loops: Animation.Infinite
        }
      }

      // A drop beside the line while a finger can unlock, as the bar's capsules sit beside it.
      Rectangle {
        x: parent.width + root.tokens.island.gap
        anchors.verticalCenter: parent.verticalCenter
        width: parent.height
        height: width
        radius: width / 2
        color: root.tokens.color.island
        opacity: root.fingerprint ? 1 : 0
        scale: root.fingerprint || Settings.motion === 0 ? 1 : 0.5
        visible: opacity > 0

        Behavior on opacity { NumberAnimation { duration: root.tokens.animation.fade * Settings.pace } }
        Behavior on scale { NumberAnimation { duration: root.tokens.animation.fade * Settings.pace; easing.type: Easing.BezierSpline; easing.bezierCurve: root.tokens.animation.curve.ease_out.concat([1, 1]) } }

        Icon {
          anchors.centerIn: parent
          name: "fingerprint"
          color: root.tokens.color.island_text
          size: root.tokens.icon.size
        }
      }
    }

    // A message too long for the line (a locked account, its wait) reads whole under it.
    Label {
      anchors.horizontalCenter: parent.horizontalCenter
      width: root.look.field_width
      horizontalAlignment: Text.AlignHCenter
      text: root.status
      renderType: Text.QtRendering
      opacity: root.status && whole.width > said.width ? 1 : 0
      wrapMode: Text.Wrap
      color: root.ink
      font.pixelSize: root.tokens.font.px.callout
      layer.enabled: true
      layer.effect: Glass {}
    }
  }
}
