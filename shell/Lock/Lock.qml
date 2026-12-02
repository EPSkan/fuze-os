import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Io
import Quickshell.Services.Pam
import Quickshell.Services.UPower
import Quickshell.Wayland
import qs.AdminSeries
import qs.Commons
import "../Commons/screens.js" as Screens
import "../AdminSeries/ban.js" as BanRules

// The lock screen: a Wayland session lock (secure: the compositor keeps the screen locked even
// if the shell dies), one surface per screen with the logo and the password card. It locks on
// demand (IPC "lock", the shortcut, the launcher) and after the idle time in settings, behind a
// fade to black.
Scope {
  id: root

  required property var tokens

  property bool locked: false
  // Accepted: the lock fades out onto the desktop, drawn under it (session.lua), then unlocks.
  property bool leaving: false
  property var activeInput: null
  signal refused()
  property string status: ""
  property string pending: ""
  // Fuze's creator code, which the password field says will not work: tried anyway, it is named.
  readonly property string creatorCode: "FUZELEVRAI"
  property bool triedCode: false
  readonly property var idleTimes: (UPower.onBattery ? Settings.all.idle?.battery : Settings.all.idle?.plugged) ?? {}
  readonly property int lockAfter: (idleTimes.lock_after ?? 0) * 60
  readonly property int screenOffAfter: (idleTimes.screen_off_after ?? 0) * 60
  // A new delay (plugged in or out, even asleep) replaces its idle monitor, and the old one never
  // reports the return: without this, the fade it started stays over the desktop for good.
  onLockAfterChanged: active()
  onScreenOffAfterChanged: active()
  // A VM's host sleeps for it (fuze-hw-virtual).
  property bool virtual: true
  readonly property int sleepAfter: virtual ? 0 : (idleTimes.sleep_after ?? 0) * 60
  // Present while locked, in the session's runtime directory (gone at logout): a shell restarted
  // after a crash finds it and locks again.
  readonly property string marker: Quickshell.env("XDG_RUNTIME_DIR") + "/fuze-locked"

  function lock() {
    Accounts.reload()
    status = ""
    leaving = false
    leave.stop()
    locked = true
  }

  function unlock() {
    leaving = true
    leave.restart()
  }

  Timer {
    id: leave
    interval: root.tokens.animation.lock * Settings.pace
    onTriggered: {
      root.locked = false
      root.leaving = false
    }
  }

  // A finger unlocks too, next to the password (lock.fingerprint, pam.d/fuze-lock-fingerprint).
  // pam_fprintd fails at once without a reader or an enrolled finger: only an attempt that lasted
  // (a finger that did not match, or its timeout) starts another, three at most.
  readonly property bool fingerprint: Settings.all.lock?.fingerprint ?? false
  property int fingerTries: 0
  property double fingerStarted: 0

  function listenForFinger() {
    if (!locked || !fingerprint || fingerPam.active || fingerTries >= 3)
      return
    fingerTries += 1
    fingerStarted = Date.now()
    fingerPam.active = true
  }

  PamContext {
    id: fingerPam

    config: "fuze-lock-fingerprint"

    onCompleted: result => {
      if (result === PamResult.Success) {
        pam.active = false
        root.unlock()
      } else if (Date.now() - root.fingerStarted > 2000) {
        Qt.callLater(root.listenForFinger)
      }
    }
  }

  onLockedChanged: {
    Quickshell.execDetached(locked ? ["touch", marker] : ["rm", "-f", marker])
    fingerTries = 0
    if (locked)
      listenForFinger()
    else
      fingerPam.active = false
  }

  FileView {
    path: root.marker
    onLoaded: root.lock()
  }

  function unlockWith(password) {
    if (pam.active)
      return
    pending = password
    triedCode = password.toUpperCase() === creatorCode
    status = ""
    pam.active = true
  }

  PamContext {
    id: pam

    config: "fuze-lock"

    // PAM's question ("Password: ") arrives as a message just before responseRequired: it is
    // not news for the status.
    onResponseRequiredChanged: {
      if (responseRequired) {
        root.status = ""
        respond(root.pending)
        root.pending = ""
      }
    }
    onMessageChanged: {
      if (message && !responseRequired)
        root.status = message
    }
    onCompleted: result => {
      if (result === PamResult.Success) {
        root.unlock()
        return
      }
      if (root.triedCode)
        root.status = I18n.tr("{code} is a creator code, not your password", { code: root.creatorCode })
      else if (!root.status)
        root.status = I18n.tr("Wrong password")
      Quickshell.execDetached(["fuze", "sound", "play", "denied"])
      root.refused()
      tally.running = true
    }
  }

  // Too many wrong passwords: pam_faillock bans the account for a while, and the lock shows it as
  // the Admin Series would (ADR 0073). The wait counts down where the verdict reads.
  property int banLeft: 0
  onBanLeftChanged: status = banLeft > 0 ? I18n.tr("Try again in {time}", { time: BanRules.countdown(banLeft) }) : ""

  FileView {
    id: faillockConf
    path: "/etc/security/faillock.conf"
    blockLoading: true
  }

  Process {
    id: tally
    command: ["faillock", "--user", Quickshell.env("USER")]
    stdout: StdioCollector {
      onStreamFinished: root.banLeft = BanRules.left(text, faillockConf.text(), Math.floor(Date.now() / 1000))
    }
  }

  Timer {
    interval: 1000
    repeat: true
    running: root.banLeft > 0
    onTriggered: root.banLeft -= 1
  }

  WlSessionLock {
    locked: root.locked

    WlSessionLockSurface {
      id: surface

      color: "transparent"

      LoginScreen {
        id: screen

        tokens: root.tokens
        prompt: Window.active
        output: Screens.identity(surface.screen?.name ?? "", Hyprland.monitors.values)
        name: Accounts.me?.name ?? ""
        picture: Accounts.me?.avatar ?? ""
        status: root.status
        busy: pam.active || root.leaving
        shown: !root.leaving
        opacity: presence
        fingerprint: fingerPam.active
        onSubmitted: password => root.unlockWith(password)
        onInputReadyChanged: {
          if (inputReady)
            root.activeInput = screen
          else if (root.activeInput === screen)
            root.activeInput = null
        }
        Component.onDestruction: if (root.activeInput === screen) root.activeInput = null

        Connections {
          target: root

          function onRefused() {
            screen.refuse()
          }
        }
      }

      Ban {
        anchors.centerIn: parent
        visible: root.banLeft > 0
        opacity: screen.presence
        tokens: root.tokens
        picture: Accounts.me?.avatar ?? ""
        rules: BanRules.rules(faillockConf.text())
      }
    }
  }

  // Idle, the screens fade to black, then turn off; at lock_after they also lock, behind the
  // black, so the lock screen only shows when one comes back, as on a Mac. Any input during the
  // fade brings the desktop back; after it, any input turns the screens on (session.lua).
  property bool dimming: false
  property bool lockDue: false

  function idle(lockToo) {
    lockDue = lockDue || lockToo
    if (!dimming) {
      dimming = true
      dimmed.restart()
    }
  }

  function active() {
    dimmed.stop()
    dimming = false
    lockDue = false
  }

  // Not from inside the idle event itself: creating the session lock while Wayland is still
  // delivering that event crashed the shell ("fatal error: Invalid argument").
  Timer {
    id: dimmed
    interval: root.tokens.animation.idle_fade * Settings.pace
    onTriggered: {
      if (root.lockDue && !root.locked)
        Quickshell.execDetached(["fuze", "sound", "play", "lock"])
      if (root.lockDue)
        root.lock()
      Hyprland.dispatch(`hl.dsp.dpms({ action = "off" })`)
    }
  }

  Variants {
    model: root.dimming ? Quickshell.screens : []

    PanelWindow {
      required property var modelData

      screen: modelData
      WlrLayershell.layer: WlrLayer.Overlay
      WlrLayershell.namespace: "fuze-idle"
      exclusionMode: ExclusionMode.Ignore
      anchors { top: true; bottom: true; left: true; right: true }
      color: "transparent"

      Rectangle {
        anchors.fill: parent
        color: root.tokens.color.blackout
        opacity: 0
        Component.onCompleted: opacity = 1
        Behavior on opacity { NumberAnimation { duration: dimmed.interval } }
      }
    }
  }

  // A monitor enabled or retimed after creation never fires: each delay gets a fresh one, built
  // again whenever the setting changes (Variants recreates its delegate per model value).
  Variants {
    model: root.lockAfter > 0 ? [root.lockAfter] : []

    IdleMonitor {
      required property int modelData

      timeout: modelData
      onIsIdleChanged: isIdle ? root.idle(true) : root.active()
    }
  }

  Variants {
    model: root.screenOffAfter > 0 ? [root.screenOffAfter] : []

    IdleMonitor {
      required property int modelData

      timeout: modelData
      onIsIdleChanged: isIdle ? root.idle(false) : root.active()
    }
  }

  Process { running: true; command: ["fuze-hw-virtual"]; onExited: code => root.virtual = code === 0 }

  // Plugging in or out to another delay counts afresh, on a new monitor (ADR 0053). An app holding
  // an idle inhibitor (a video playing) keeps the computer awake.
  Variants {
    model: root.sleepAfter > 0 ? [root.sleepAfter] : []

    IdleMonitor {
      required property int modelData

      timeout: modelData
      onIsIdleChanged: if (isIdle) Quickshell.execDetached(["fuze", "session", "suspend"])
    }
  }

  IpcHandler {
    target: "lock"

    function lock(): void {
      if (!root.locked)
        Quickshell.execDetached(["fuze", "sound", "play", "lock"])
      root.lock()
    }

    // Going to sleep: the screens go black first, the lock comes up behind them.
    function sleep(): void {
      Hyprland.dispatch(`hl.dsp.dpms({ action = "off" })`)
      root.lock()
    }

    function isLocked(): bool {
      return root.locked
    }

    function focusedOutput(): string {
      return root.activeInput?.output.name ?? ""
    }

    function status(): string {
      return root.status
    }
  }
}
