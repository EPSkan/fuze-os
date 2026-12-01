import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import Quickshell.Io
import qs.Commons
import qs.Spotlight
import "model.js" as Model
import "../Dock/dock.js" as Dock

// The top of one screen: workspaces on the left, the island in the centre, status on the right.
// The island morphs between its states (Morph); all looks come from tokens.
PanelWindow {
  id: window

  property var islandState: Model.rest
  function send(event, value) { islandState = Model.next(islandState, event, value) }
  // Bound, not read-only: the acceptance probes open the history, the card and a tab by setting them.
  property bool centerOpen: islandState.open === "center"
  property bool controlOpen: islandState.open === "control"
  property string tab: islandState.tab

  readonly property var tokens: Settings.theme
  readonly property var monitor: Hyprland.monitorFor(screen)
  readonly property string openPad: Model.padFromWorkspace(monitor?.lastIpcObject?.specialWorkspace?.name)
  // Before Hyprland names a focused monitor, every bar counts as focused: an alert shown on every
  // screen beats one shown on none.
  readonly property bool focused: (Hyprland.focusedMonitor?.name ?? screen.name) === screen.name
  // Alerts and prompts show on the screen the user is working on, not on every screen.
  readonly property string mode: Model.mode({
    authenticating: focused && Polkit.active,
    launcherOpen: islandState.open === "launcher",
    centerOpen: centerOpen,
    clipboardOpen: islandState.open === "clipboard",
    // The control panel's own sliders already show the level.
    osd: focused && Osd.visible && !controlOpen,
    notification: focused && Notifications.current !== null,
    activity: focused && Activity.active,
    openPad: openPad,
    mediaOpen: islandState.open === "media" && Media.player !== null,
  })
  // The resting field is Spotlight (shell/Spotlight); it shows while idle, as the launcher and as
  // the clipboard history.
  readonly property bool searching: mode === "idle" || mode === "launcher" || mode === "clipboard"
  readonly property real groupLeft: Math.round((width - tokens.island.search_width) / 2)
  readonly property var shortcuts: [
    { label: I18n.tr("Screenshot"), icon: "camera", command: ["fuze-screenshot", "area"] },
    { label: I18n.tr("Notifications"), icon: "bell", open: "center" },
    { label: I18n.tr("Clipboard"), icon: "clipboard", open: "clipboard" },
    { label: I18n.tr("Settings"), icon: "cog", command: ["uwsm", "app", "--", "fuze-settings"] },
  ]
  readonly property var actions: [
    { action: true, id: "pad", name: I18n.tr("Make this window a pad"), icon: "pin", keywords: ["scratchpad", "attach"], command: ["fuze", "pads", "attach"] },
    { action: true, id: "clipboard", name: I18n.tr("Clear the clipboard"), icon: "trash", keywords: ["clipboard"], command: ["fuze", "clipboard", "clear"] },
    { action: true, id: "suspend", name: I18n.tr("Sleep"), icon: "moon", keywords: ["suspend"], command: ["fuze", "session", "suspend"] },
    { action: true, id: "lock", name: I18n.tr("Lock"), icon: "lock", keywords: ["screen"], command: ["fuze", "session", "lock"] },
    { action: true, id: "logout", name: I18n.tr("Log out"), icon: "logout", keywords: ["session", "sign out"], command: ["fuze", "session", "logout"] },
    { action: true, id: "restart", name: I18n.tr("Restart"), icon: "reboot", keywords: ["reboot"], command: ["fuze", "session", "restart"] },
    { action: true, id: "shutdown", name: I18n.tr("Shut down"), icon: "shutdown", keywords: ["power off"], command: ["fuze", "session", "shutdown"] },
    { action: true, id: "memes", name: I18n.tr("Fuze's memes"), icon: "image", keywords: ["reddit", "memes", "fuzelevrai"], command: ["gio", "open", "https://www.reddit.com/r/FuzeLeVrai/"] },
    { action: true, id: "fiouze", name: I18n.tr("Fiouze, Fuze's gaming channel"), icon: "gamepad", keywords: ["fiouze", "minecraft", "gaming"], command: ["gio", "open", "https://www.youtube.com/channel/UCBIVKUsOGwCg8RNpucEGp_g"] },
    { action: true, id: "fuzay", name: I18n.tr("Fuzay², behind the scenes of FuzeCorp"), icon: "rocket", keywords: ["fuzay", "entreprise", "business"], command: ["gio", "open", "https://www.youtube.com/channel/UCzTTYntJHARp5YCxakwUepA"] },
    { action: true, id: "clips", name: I18n.tr("Fuze Clips, the fails"), icon: "play", keywords: ["clips", "fail", "shorts"], command: ["gio", "open", "https://www.youtube.com/channel/UCeWCGCbF7zq_zaTDE2QG35w"] },
    { action: true, id: "ninjaxx", name: I18n.tr("Ninjaxx & Fuze"), icon: "users", keywords: ["ninjaxx", "duo"], command: ["gio", "open", "https://www.youtube.com/@NinjaxxEtFuze"] },
    { action: true, id: "vod", name: I18n.tr("Fuze's streams, uncut"), icon: "clock", keywords: ["vod", "twitch", "stream", "live", "rediffusion"], command: ["gio", "open", "https://www.youtube.com/@FuzeVOD"] },
    { action: true, id: "fuzecorp", name: I18n.tr("Jobs at FuzeCorp"), icon: "users", keywords: ["fuzecorp", "fuze corp", "recrute", "jobs"], command: ["gio", "open", "https://jobs.fuzeiii.fr/"] },
    { action: true, id: "song", name: I18n.tr("Fuze's song"), icon: "music", keywords: ["on m'appelle", "chanson", "song"], command: ["gio", "open", "https://www.youtube.com/watch?v=xMphjszBWhA"] },
    { action: true, id: "didier", name: I18n.tr("Didier"), icon: "terminal", keywords: ["blockling"], command: ["uwsm", "app", "--", "ghostty", "--wait-after-command=true", "-e", "fuze", "didier"] },
    { action: true, id: "objectively", name: I18n.tr("Objectively"), icon: "check", keywords: ["100 %"], command: ["fuze", "sound", "play", "objectively"] },
  ].filter(action => action.id !== "suspend" || !virtual)
  // A VM's host sleeps for it: no sleep there (fuze-hw-virtual).
  property bool virtual: false
  Process { running: true; command: ["fuze-hw-virtual"]; onExited: code => window.virtual = code === 0 }
  readonly property var found: mode !== "launcher" ? []
    : Model.launcherResults(actions, I18n.applications, spotlight.query, tokens.island.launcher_rows, Settings.all.launcher?.hidden)
  readonly property bool pointerInside: hover.hovered || spotlight.hovered || overStatus
  onPointerInsideChanged: send("inside", pointerInside)
  readonly property bool hoverTyping: Model.hoverTyping(mode, islandState.field, islandState.parked)
  readonly property string keyHolder: Model.keyHolder(islandState, mode)

  // Back to rest from another state: the field starts as the island's shape is now. Leaving
  // rest, the island starts where the field is and drifts to the centre while it resizes.
  onSearchingChanged: {
    if (searching) {
      // The island is centred: its left edge moves at the shift's speed less half the width's.
      spotlight.takeOver(island.x - groupLeft, island.width, island.height,
        { x: islandShift.velocity - island.widthSpeed / 2, width: island.widthSpeed, height: island.heightSpeed })
    } else {
      islandShift.jump(groupLeft + spotlight.fieldItem.x - (width - spotlight.fieldItem.width) / 2,
        spotlight.shiftSpeed + spotlight.widthSpeed / 2)
      islandShift.go(0)
    }
  }

  SpringValue {
    id: islandShift
    to: 0
    spring: window.tokens.animation.spring.morph
    pace: Settings.motion
  }

  Timer {
    interval: window.tokens.animation.leave_delay
    running: !window.pointerInside
    onTriggered: window.send("leave")
  }

  function runShortcut(shortcut) {
    if (shortcut.open) {
      window.send("open", shortcut.open)
    } else {
      Quickshell.execDetached(shortcut.command)
      window.send("close", "launcher")
    }
  }

  function launch(entry) {
    const apps = I18n.applications.map(app => ({ id: app.id, class: app.startupClass }))
    const target = entry && !entry.action && Dock.windowOf(entry, ToplevelManager.toplevels.values, apps)
    if (target) Windows.activate(target, true)
    else if (entry)
      Quickshell.execDetached(entry.action ? entry.command : ["uwsm", "app", "--", entry.id + ".desktop"])
    window.send("close", "launcher")
  }

  // The same space as between windows and the screen's edge (window.gap_outer): the capsules
  // line up with the windows' sides, and the bar sits as far below the top as the windows sit
  // below it.
  readonly property real margin: tokens.window.gap_outer

  color: "transparent"
  anchors {
    top: true
    left: true
    right: true
  }
  // Fixed, as tall as the tallest the bar shows (island.reach, the full search), never the whole
  // screen: Hyprland redraws all of it at each frame of the island, and a surface that resizes
  // blinks its capsules. The mask passes every click outside them through.
  implicitHeight: Math.ceil(Math.max(screen.height * tokens.island.reach,
    spotlight.y + spotlight.fieldHeight + spotlight.listCap + 2 * tokens.island.gap))
  // Hyprland adds gap_outer under the zone itself.
  exclusiveZone: tokens.island.height + margin
  mask: catching ? null : capsules

  Region {
    id: capsules
    x: island.x - window.tokens.island.hover_margin; y: island.y - window.tokens.island.hover_margin
    width: island.width + 2 * window.tokens.island.hover_margin; height: island.height + 2 * window.tokens.island.hover_margin
    Region { x: spotlight.x - window.tokens.island.hover_margin; y: spotlight.y - window.tokens.island.hover_margin; width: spotlight.width + 2 * window.tokens.island.hover_margin; height: spotlight.height + 2 * window.tokens.island.hover_margin }
    Region { item: left }
    Region { item: right }
    Region { x: statusRow.x - window.tokens.island.hover_margin; y: statusRow.y - window.tokens.island.hover_margin; width: statusRow.width + 2 * window.tokens.island.hover_margin; height: statusRow.height + 2 * window.tokens.island.hover_margin }
    Region { x: card.x - window.tokens.island.hover_margin; y: card.y - window.tokens.island.hover_margin; width: card.visible ? card.width + 2 * window.tokens.island.hover_margin : 0; height: card.visible ? card.height + 2 * window.tokens.island.hover_margin : 0 }
  }

  WlrLayershell.namespace: "fuze-bar"
  WlrLayershell.layer: WlrLayer.Top
  readonly property int keyboard: ({
    exclusive: WlrKeyboardFocus.Exclusive,
    onDemand: WlrKeyboardFocus.OnDemand,
    none: WlrKeyboardFocus.None,
  })[Model.keyboard(mode, hoverTyping, controlOpen)]
  WlrLayershell.keyboardFocus: keyboard

  // Hyprland moves the keyboard to or from a layer only on the next input event, so the first
  // key after the field takes the keyboard went to the window. Focusing this screen again makes
  // it look at once. Only the bar focused when the timer ends does: the bar losing the focus also
  // changes keyboard (a banner shows on the focused screen alone), and the focus can move during
  // the wait, so taking it back would make the two bars trade it forever.
  onKeyboardChanged: refocus.restart()

  Timer {
    id: refocus
    interval: 50
    onTriggered: if (window.focused) Hyprland.dispatch(`hl.dsp.focus({ monitor = "${window.screen.name}" })`)
  }

  // A click anywhere else closes what the user opened from the island, as the component's
  // full-screen backdrop does: while something is open the bar's mask covers its surface and
  // every click outside the capsules lands here, and a transparent surface takes the rest of the
  // screen.
  readonly property bool catching: Model.catchesClicks(mode, controlOpen)

  PanelWindow {
    id: backdrop
    screen: window.screen
    visible: window.catching
    color: "transparent"
    anchors {
      top: true
      bottom: true
      left: true
      right: true
    }
    exclusionMode: ExclusionMode.Ignore
    // Under the bar's surface the bar takes the clicks, whichever surface Hyprland stacks first.
    mask: Region { y: window.height; width: backdrop.width; height: backdrop.height - window.height }
    WlrLayershell.namespace: "fuze-backdrop"
    WlrLayershell.layer: WlrLayer.Top

    MouseArea {
      anchors.fill: parent
      onPressed: window.send("close")
    }
  }

  function inside(item, point) {
    return item.visible && item.contains(item.mapFromItem(null, point.x, point.y))
  }

  MouseArea {
    anchors.fill: parent
    z: -1
    enabled: window.catching
    // Clicks that land on the island, the field or a capsule but on nothing clickable still
    // reach this area: those keep what is open.
    onPressed: mouse => {
      if (![island, spotlight.fieldItem, left, right, card, statusRow].some(item => window.inside(item, mouse)))
        window.send("close")
    }
  }

  // The special workspace shown on a monitor only arrives in Hyprland's monitor snapshot.
  Connections {
    target: Hyprland

    function onRawEvent(event) {
      if (event.name.startsWith("activespecial"))
        Hyprland.refreshMonitors()
    }
  }

  Workspaces {
    id: left
    x: window.margin
    y: window.margin
    tokens: window.tokens
    monitor: window.monitor
  }

  StatusItems { id: statusItems }

  readonly property bool overStatus: statusHover.hovered || cardHover.hovered
  readonly property real tabGap: tokens.island.gap

  Row {
    id: statusRow
    x: window.width - width - window.margin
    y: window.margin
    spacing: window.tokens.island.gap

    HoverHandler { id: statusHover; margin: window.tokens.island.hover_margin }

    Rectangle {
      width: statusIcons.width + window.tokens.workspaces.padding * 2
      height: window.tokens.island.height
      radius: height / 2
      color: window.tokens.color.island

      Row {
        id: statusIcons
        anchors.centerIn: parent
        spacing: window.tokens.island.gap

        Repeater {
          id: statusButtons
          model: statusItems.items

          Item {
            id: statusButton
            required property var modelData
            width: window.tokens.icon.size
            height: window.tokens.island.height

            Icon {
              anchors.centerIn: parent
              name: statusButton.modelData.icon
              color: area.containsMouse || (window.controlOpen && window.tab === statusButton.modelData.id) ? window.tokens.color.island_text : window.tokens.color.island_text_dim
              size: window.tokens.icon.size
            }
            MouseArea {
              id: area
              anchors.fill: parent
              anchors.margins: -window.tokens.island.gap / 2
              hoverEnabled: true
              cursorShape: Qt.PointingHandCursor
              onClicked: window.send("status", statusButton.modelData.id)
            }
          }
        }
      }
    }

    // The level always in sight: in a capsule of its own, its changing width never moves the
    // status icons.
    Rectangle {
      id: batteryCapsule
      readonly property bool lit: batteryArea.containsMouse || (window.controlOpen && window.tab === "battery")
      visible: statusItems.battery.isLaptopBattery
      width: batteryRow.width + window.tokens.workspaces.padding * 2
      height: window.tokens.island.height
      radius: height / 2
      color: window.tokens.color.island

      Row {
        id: batteryRow
        anchors.centerIn: parent
        spacing: window.tokens.island.gap / 2

        Icon {
          anchors.verticalCenter: parent.verticalCenter
          name: statusItems.batteryIcon
          color: batteryCapsule.lit ? window.tokens.color.island_text : window.tokens.color.island_text_dim
          size: window.tokens.icon.size
        }
        Label {
          anchors.verticalCenter: parent.verticalCenter
          text: statusItems.batteryLevel
          color: batteryCapsule.lit ? window.tokens.color.island_text : window.tokens.color.island_text_dim
          font.features: { "tnum": 1 }
        }
      }
      MouseArea { id: batteryArea; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: window.send("status", "battery") }
    }

    Rectangle {
      id: right
      width: statusLabel.implicitWidth + window.tokens.island.padding * 2
      height: window.tokens.island.height
      radius: height / 2
      color: window.tokens.color.island

      StatusView { id: statusLabel; anchors.centerIn: parent; tokens: window.tokens; active: clockArea.containsMouse || (window.controlOpen && window.tab === "calendar") }
      MouseArea { id: clockArea; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: window.send("status", "calendar") }
    }
  }

  Morph {
    id: card
    readonly property Item anchor: ({ calendar: right, battery: batteryCapsule })[window.tab]
      ?? statusButtons.itemAt(statusItems.items.findIndex(item => item.id === window.tab))
    // mapToItem does not track ancestor positions when the row is laid out or the screen resizes.
    readonly property real originRight: anchor ? statusRow.x + anchor.x + anchor.width / 2 + window.tokens.island.height / 2
      + (anchor.parent === statusRow ? 0 : statusIcons.parent.x + statusIcons.x) : window.width - window.margin
    x: cardEdge.value - width
    y: window.margin + window.tokens.island.height + window.tabGap
    destination: window.controlOpen ? Qt.size(targetWidth, targetHeight) : Qt.size(window.tokens.island.height, window.tokens.island.height)
    tokens: window.tokens
    takesFocus: window.keyHolder === "control"
    contentOpacity: window.controlOpen ? 1 : 0
    visible: window.controlOpen || opacity > 0
    opacity: window.controlOpen ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: card.fadeDuration } }
    Behavior on contentOpacity { NumberAnimation { duration: card.fadeDuration } }
    // Nothing while closed: the section left over from the last opening (or the whole panel)
    // would show for a frame and fade out before the new one fades in.
    content: !window.controlOpen ? null : window.tab === "calendar" ? calendar : section
    key: window.tab
    SpringValue {
      id: cardEdge
      to: window.controlOpen ? window.width - window.margin : card.originRight
      spring: window.tokens.animation.spring.card
      pace: Settings.motion
    }
    HoverHandler { id: cardHover; margin: window.tokens.island.hover_margin }
  }

  // A card taller than the room under the bar scrolls instead of being cut: the surface never
  // resizes, and the springs' overshoot keeps its room.
  readonly property real cardRoom: height - card.y - card.verticalPadding - 2 * tokens.island.gap

  Component {
    id: calendar
    Flickable {
      implicitWidth: calendarView.width
      implicitHeight: Math.min(calendarView.implicitHeight, window.cardRoom)
      contentHeight: calendarView.implicitHeight
      clip: true
      boundsBehavior: Flickable.StopAtBounds
      CalendarView { id: calendarView; tokens: window.tokens; onDone: window.send("close", "control") }
    }
  }
  Component {
    id: section
    Flickable {
      implicitWidth: controlView.width
      implicitHeight: Math.min(controlView.implicitHeight, window.cardRoom)
      contentHeight: controlView.implicitHeight
      clip: true
      boundsBehavior: Flickable.StopAtBounds
      ControlView { id: controlView; tokens: window.tokens; section: window.tab; virtual: window.virtual; onDone: window.send("close", "control") }
    }
  }

  MouseArea {
    anchors.fill: statusRow
    acceptedButtons: Qt.NoButton
    onWheel: wheel => Osd.setVolume(Model.wheelLevel(Osd.sink?.audio?.volume ?? 0, wheel.angleDelta.y, wheel.pixelDelta.y))
  }

  Morph {
    id: island

    // The one black shape of the centre. At rest and as the launcher it is the search field's,
    // frame by frame (the field only draws what is on it); in every other state it is its own,
    // centred, resizing from wherever it was: no two shapes ever crossfade.
    x: window.searching ? window.groupLeft + spotlight.fieldItem.x : (window.width - width) / 2 + islandShift.value
    tracking: window.searching
    track: Qt.size(spotlight.fieldItem.width, spotlight.fieldItem.height)
    trackSpeed: Qt.size(spotlight.widthSpeed, spotlight.heightSpeed)
    // Deaf to the pointer while the field is on it.
    enabled: !window.searching

    Behavior on opacity { NumberAnimation { duration: window.tokens.animation.fade * Settings.pace } }
    y: window.margin
    tokens: window.tokens
    takesFocus: window.keyHolder === "island"
    // A row of full-height buttons sits as far from the sides as from the top and bottom: the
    // selected pad's corner is then concentric with the island's.
    horizontalPadding: window.mode === "pads" ? window.tokens.island.padding / 2 : window.tokens.island.padding
    key: window.mode === "notification" ? Notifications.current : null
    content: ({
      polkit: polkit,
      launcher: null,
      osd: osd,
      notification: notification,
      activity: activity,
      pads: pads,
      media: media,
      center: center,
      clipboard: null,
      idle: null,
    })[window.mode]

    // A level or a notification under the pointer stays until the pointer leaves it.
    Binding {
      target: Osd
      property: "pinned"
      value: hover.hovered
      when: window.mode === "osd"
    }

    Binding {
      target: Notifications
      property: "pinned"
      value: hover.hovered
      when: window.mode === "notification"
    }

    HoverHandler {
      id: hover
      enabled: !window.searching
      margin: window.tokens.island.hover_margin
    }
  }

  // Out of the way while the island shows something else; the island takes over from the
  // field's own shape, so nothing jumps.
  Item {
    anchors.fill: parent
    opacity: window.searching ? 1 : 0
    visible: opacity > 0

    Behavior on opacity { NumberAnimation { duration: window.tokens.animation.fade * Settings.pace } }

    Spotlight {
      id: spotlight

      x: window.groupLeft
      y: window.margin
      tokens: window.tokens
      unit: window.tokens.island.height / 64
      rowWidth: window.tokens.island.search_width
      placeholder: I18n.tr("Search")
      shortcuts: window.shortcuts
      active: window.searching
      query: window.islandState.query
      typing: window.keyHolder === "field"
      focus: typing
      results: window.mode === "clipboard" ? clipboardHistory.rows : window.found.map(entry => ({
        label: entry.name,
        description: entry.action ? "" : entry.genericName || entry.comment || "",
        icon: entry.action ? entry.icon : "",
        drawing: entry.action ? "" : AppIcons.source(entry),
      }))
      leading: Media.player !== null ? track : null
      leadingShown: window.mode === "idle"
      glyph: window.mode === "clipboard" ? "clipboard" : "search"
      browsing: window.mode === "clipboard"
      onHoveredChanged: window.send("field", hovered)
      onQueryChanged: window.send("type", query)
      onFieldClicked: window.send("open", "launcher")
      onShortcutActivated: index => window.runShortcut(window.shortcuts[index])
      onResultActivated: index => window.mode === "clipboard" ? clipboardHistory.use(index) : window.launch(window.found[index])
      onResultRemoved: index => clipboardHistory.remove(index)
      onEscapePressed: window.send("close")
    }
  }

  // The playing track at the resting field's start: its art opens it, the glyph plays.
  Component {
    id: track

    Row {
      spacing: window.tokens.island.gap / 2

      Artwork {
        anchors.verticalCenter: parent.verticalCenter
        tokens: window.tokens
        source: Media.artwork

        MouseArea {
          anchors.fill: parent
          cursorShape: Qt.PointingHandCursor
          onClicked: window.send("open", "media")
        }
      }

      IconButton {
        anchors.verticalCenter: parent.verticalCenter
        tokens: window.tokens
        icon: Media.player?.isPlaying ? "pause" : "play"
        iconSize: window.tokens.icon.small
        active: Media.player?.canTogglePlaying ?? false
        onClicked: Media.player.togglePlaying()
      }
    }
  }

  Component {
    id: center

    NotificationCenterView {
      tokens: window.tokens
      screenHeight: window.screen.height
      onDone: window.send("close", "center")
    }
  }

  Clipboard {
    id: clipboardHistory
    open: window.mode === "clipboard"
    query: spotlight.query
    onUsed: window.send("close", "clipboard")
  }

  Component {
    id: media

    MediaView {
      tokens: window.tokens
    }
  }

  Component {
    id: pads

    PadsView {
      tokens: window.tokens
      openPad: window.openPad
    }
  }

  Component {
    id: polkit

    PolkitView {
      tokens: window.tokens
    }
  }

  Component {
    id: activity

    ActivityView {
      tokens: window.tokens
    }
  }

  Component {
    id: osd

    OsdView {
      tokens: window.tokens
    }
  }

  Component {
    id: notification

    NotificationView {
      tokens: window.tokens
      onOpenHistory: window.send("open", "center")
    }
  }
}
