import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import Quickshell.Io
import qs.Commons
import "model.js" as Model
import "status.js" as Status
import "../Dock/dock.js" as Dock

// The top of one screen: the island, one shape hung from the middle of the top edge. At rest it
// shows the desks and the time; it morphs into whatever it has to say (Morph) and, on a click
// or the launcher's shortcut, into its panel. All looks come from tokens.
PanelWindow {
  id: window

  property var islandState: Model.rest
  function send(event, value) { islandState = Model.next(islandState, event, value) }
  // Bound, not read-only: an acceptance probe opens the history by setting it.
  property bool centerOpen: islandState.open === "center"
  readonly property string tab: islandState.tab

  readonly property var tokens: Settings.theme
  readonly property var monitor: Hyprland.monitorFor(screen)
  readonly property string openPad: Model.padFromWorkspace(monitor?.lastIpcObject?.specialWorkspace?.name)
  // Before Hyprland names a focused monitor, every bar counts as focused: an alert shown on every
  // screen beats one shown on none.
  readonly property bool focused: (Hyprland.focusedMonitor?.name ?? screen.name) === screen.name
  // Alerts and prompts show on the screen the user is working on, not on every screen.
  readonly property string mode: Model.mode({
    authenticating: focused && Polkit.active,
    homeOpen: islandState.open === "home",
    launcherOpen: islandState.open === "launcher",
    centerOpen: centerOpen,
    controlOpen: islandState.open === "control",
    clipboardOpen: islandState.open === "clipboard",
    osd: focused && Osd.visible,
    notification: focused && Notifications.current !== null,
    activity: focused && Activity.active,
    openPad: openPad,
  })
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
    { action: true, id: "xray", name: I18n.tr("X-ray hunt"), icon: "search", keywords: ["xray", "admin series", "cheat"], command: ["fuze-shell", "ipc", "call", "xray", "hunt"] },
  ].filter(action => action.id !== "suspend" || !virtual)
  // A VM's host sleeps for it: no sleep there (fuze-hw-virtual).
  property bool virtual: false
  Process { running: true; command: ["fuze-hw-virtual"]; onExited: code => window.virtual = code === 0 }
  readonly property var found: mode !== "launcher" ? []
    : Model.launcherResults(actions, I18n.applications, islandState.query, tokens.island.launcher_rows, Settings.all.launcher?.hidden)

  function launch(entry) {
    const apps = I18n.applications.map(app => ({ id: app.id, class: app.startupClass }))
    const target = entry && !entry.action && Dock.windowOf(entry, ToplevelManager.toplevels.values, apps)
    if (target) Windows.activate(target, true)
    else if (entry)
      Quickshell.execDetached(entry.action ? entry.command : ["uwsm", "app", "--", entry.id + ".desktop"])
    window.send("close")
  }

  color: "transparent"
  anchors {
    top: true
    left: true
    right: true
  }
  // Fixed, as tall as the tallest the island gets (island.reach), never the whole screen:
  // Hyprland redraws all of it at each frame of the island, and a surface that resizes blinks.
  // The mask passes every click outside the island through.
  implicitHeight: Math.ceil(screen.height * tokens.island.reach)
  // The windows start under the island, or it would cover their titles. Hyprland adds gap_outer
  // under the zone itself.
  exclusiveZone: tokens.island.height
  mask: catching ? null : shape

  Region {
    id: shape
    x: island.x - window.tokens.island.hover_margin; y: 0
    width: island.width + 2 * window.tokens.island.hover_margin; height: island.height + window.tokens.island.hover_margin
  }

  WlrLayershell.namespace: "fuze-bar"
  WlrLayershell.layer: WlrLayer.Top
  readonly property int keyboard: ({
    exclusive: WlrKeyboardFocus.Exclusive,
    onDemand: WlrKeyboardFocus.OnDemand,
    none: WlrKeyboardFocus.None,
  })[Model.keyboard(mode)]
  WlrLayershell.keyboardFocus: keyboard

  // Hyprland moves the keyboard to or from a layer only on the next input event, so the first
  // key after the panel opens went to the window. Focusing this screen again makes it look at
  // once. Only the bar focused when the timer ends does: the bar losing the focus also changes
  // keyboard (a banner shows on the focused screen alone), and the focus can move during the
  // wait, so taking it back would make the two bars trade it forever.
  onKeyboardChanged: refocus.restart()

  Timer {
    id: refocus
    interval: 50
    onTriggered: if (window.focused) Hyprland.dispatch(`hl.dsp.focus({ monitor = "${window.screen.name}" })`)
  }

  // A click anywhere else closes what the user opened: while something is open the bar's mask
  // covers its surface and every click outside the island lands here, and a transparent surface
  // takes the rest of the screen.
  readonly property bool catching: Model.catchesClicks(islandState)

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

  MouseArea {
    anchors.fill: parent
    z: -1
    enabled: window.catching
    // A click on the island but on nothing clickable still reaches this area: it keeps what is
    // open.
    onPressed: mouse => {
      if (!island.contains(island.mapFromItem(null, mouse.x, mouse.y)))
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

  StatusItems { id: statusItems }

  // A section taller than the room under the top edge scrolls instead of being cut: the surface
  // never resizes, and the springs' overshoot keeps its room.
  readonly property real room: height - island.verticalPadding - 2 * tokens.island.gap

  Morph {
    id: island

    x: (window.width - width) / 2
    y: -tokens.island.edge
    tokens: window.tokens
    // Lighter under the pointer at rest: a click opens it.
    color: window.mode === "idle" && hover.hovered ? tokens.color.island_highlight : tokens.color.island
    Behavior on color { ColorAnimation { duration: window.tokens.animation.hover_fade * Settings.pace } }
    // A row of full-height buttons sits as far from the sides as from the top and bottom: the
    // selected pad's corner is then concentric with the island's.
    horizontalPadding: window.mode === "pads" ? window.tokens.island.padding / 2 : window.tokens.island.padding
    key: window.mode === "notification" ? Notifications.current : window.mode === "control" ? window.tab : null
    content: ({
      polkit: polkit,
      home: panel,
      launcher: panel,
      clipboard: panel,
      center: center,
      control: window.tab === "calendar" ? calendar : section,
      osd: osd,
      notification: notification,
      activity: activity,
      pads: pads,
      idle: rest,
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
      margin: window.tokens.island.hover_margin
    }

    // Under the resting content: the desks' drops keep their own clicks.
    MouseArea {
      anchors.fill: parent
      z: -1
      enabled: window.mode === "idle"
      cursorShape: Qt.PointingHandCursor
      onClicked: window.send("toggle", "home")
      onWheel: wheel => Osd.setVolume(Model.wheelLevel(Osd.sink?.audio?.volume ?? 0, wheel.angleDelta.y, wheel.pixelDelta.y))
    }
  }

  // Hidden above the screen with the island's top stroke, they show the same fill under it.
  Ear {
    x: island.x - width + window.tokens.island.edge
    tokens: window.tokens
    fill: island.color
  }
  Ear {
    x: island.x + island.width - window.tokens.island.edge
    tokens: window.tokens
    fill: island.color
    mirrored: true
  }

  Component {
    id: rest

    RestView {
      tokens: window.tokens
      monitor: window.monitor
      status: statusItems
    }
  }

  Component {
    id: panel

    HomeView {
      tokens: window.tokens
      mode: window.mode
      room: window.room
      monitor: window.monitor
      buttons: Status.buttons(statusItems.items, window.shortcuts)
      query: window.islandState.query
      results: window.mode === "clipboard" ? clipboardHistory.rows : window.found.map(entry => ({
        label: entry.name,
        description: entry.action ? "" : entry.genericName || entry.comment || "",
        icon: entry.action ? entry.icon : "",
        drawing: entry.action ? "" : AppIcons.source(entry),
      }))
      onQueryChanged: window.send("type", query)
      onStatus: tab => window.send("status", tab)
      onOpened: what => window.send("open", what)
      onRan: command => {
        Quickshell.execDetached(command)
        window.send("close")
      }
      onBack: window.send("back")
      onResultActivated: index => window.mode === "clipboard" ? clipboardHistory.use(index) : window.launch(window.found[index])
      onResultRemoved: index => clipboardHistory.remove(index)
      onEscapePressed: window.send("close")
    }
  }

  Clipboard {
    id: clipboardHistory
    open: window.mode === "clipboard"
    query: window.islandState.query
    onUsed: window.send("close", "clipboard")
  }

  // A section opened from the panel: the way back to it, then the section.
  component Section: Column {
    default property alias content: body.data
    readonly property real room: window.room - back.height

    IconButton {
      id: back
      tokens: window.tokens
      icon: "arrow-right"
      rotation: 180
      onClicked: window.send("back")
    }
    Item {
      id: body
      implicitWidth: childrenRect.width
      implicitHeight: childrenRect.height
    }
  }

  Component {
    id: center

    Section {
      NotificationCenterView {
        tokens: window.tokens
        screenHeight: window.screen.height
        onDone: window.send("close", "center")
      }
    }
  }

  Component {
    id: calendar

    Section {
      id: calendarSection
      Flickable {
        width: calendarView.width
        height: Math.min(calendarView.implicitHeight, calendarSection.room)
        contentHeight: calendarView.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        CalendarView { id: calendarView; tokens: window.tokens; onDone: window.send("close", "control") }
      }
    }
  }

  Component {
    id: section

    Section {
      id: controlSection
      Flickable {
        width: controlView.width
        height: Math.min(controlView.implicitHeight, controlSection.room)
        contentHeight: controlView.implicitHeight
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ControlView { id: controlView; tokens: window.tokens; section: window.tab; virtual: window.virtual; onDone: window.send("close", "control") }
      }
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
