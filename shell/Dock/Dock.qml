import QtQuick
import QtQuick.Effects
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import Quickshell.Hyprland
import qs.Commons
import "dock.js" as Dock
import "../Commons/screens.js" as Screens

// The dock of one screen: pinned apps, then open ones, on the bottom, left or right edge. Icons
// swell under the pointer, a click opens or brings an app forward, a right click opens its menu,
// dragging reorders the pinned apps and dragging one away unpins it. Black like the island.
// On a screen it is not meant for (screens setting), it stays loaded and slides away, so following
// the focus from screen to screen is a slide, not a window popping up.
PanelWindow {
  id: window

  readonly property var tokens: Settings.theme
  readonly property var config: Settings.all.dock
  readonly property var look: tokens.dock
  // The same distance from the screen edges as the bar and the windows.
  readonly property real margin: tokens.window.gap_outer
  readonly property string edge: config.position
  readonly property bool vertical: edge !== "bottom"
  readonly property real iconSize: config.icon_size
  readonly property real thickness: iconSize + 2 * look.padding
  // Room for the swollen icons, their name and the menu. Fixed: a layer that changes size makes
  // the compositor lay every window out again.
  readonly property real headroom: Math.max(iconSize * (config.magnification - 1) + tokens.island.row_height, look.menu_height)
  // An unplugged screen is gone before Variants drops its dock, and this binding runs again in
  // between, as Quickshell.screens changes.
  readonly property bool here: screen !== null && Dock.shownOn(config.screens, config.outputs,
                                                                 Screens.identity(screen.name, Hyprland.monitors.values),
                                                                 Hyprland.focusedMonitor?.name ?? "", Quickshell.screens[0]?.name === screen.name)
  readonly property bool shown: config.enabled && here
  // A dock that follows the focus keeps its room on every screen: windows do not jump each time
  // another screen takes the focus.
  readonly property bool reserves: config.enabled && !config.autohide && (here || config.screens === "focused")
  // False for the first frames, so a dock just turned on slides in instead of popping up.
  property bool entered: false
  readonly property bool revealed: entered && shown && (!config.autohide || hover.hovered || edgeHover.hovered || menu.visible || reorder.active || hideDelay.running)
  readonly property real slide: revealed ? 0 : margin + thickness + look.gap

  readonly property var windows: ToplevelManager.toplevels.values.map(toplevel => ({
    appId: toplevel.appId, title: toplevel.title, activated: toplevel.activated, toplevel: toplevel,
  }))
  readonly property var apps: I18n.applications.map(entry => ({
    id: entry.id, name: entry.name, icon: entry.icon, class: entry.startupClass,
  }))
  // Open apps in the order they were opened, kept across window changes.
  property var opened: []
  onWindowsChanged: opened = Dock.byOpening(opened, windows, apps)
  // The list stays as it is while an icon is dragged: rebuilding it would drop the press.
  readonly property var items: Dock.items(config.pinned, apps, windows, config.show_running, opened,
                                          config.show_trash ? I18n.tr("Trash") : "")
  readonly property var itemsById: items.reduce((byId, item) => {
    byId[item.id] = item
    return byId
  }, {})
  // The icons are built from the ids alone, and an app that comes or goes touches its own icon
  // only: a rebuilt icon grows from nothing, and the whole row would zoom in.
  property var ids: []
  onItemsChanged: {
    const next = items.map(item => item.id)
    if (next.join("\n") !== ids.join("\n"))
      ids = next
    if (Object.keys(launching).length)
      launching = Dock.stillLaunching(launching, items, Date.now(), look.launch_guard)
  }
  readonly property var grows: centers.map(centre => Dock.scale(pointer === null ? null : pointer - centre, config.magnification, look.reach))
  // How far the row moves back as the icons before the pointer swell, so the icon under the
  // pointer stays under it (macOS) instead of sliding away from a click. The same spring as the
  // icons: together they keep that icon in place while both move.
  SpringValue {
    id: shift
    to: Dock.growthBefore(window.centers, window.grows, window.pointer) * window.iconSize
    spring: window.tokens.animation.spring.grow
    pace: Settings.motion
  }

  // The icon under the pointer, -1 for none.
  readonly property int hovered: Dock.nearest(centers, pointer)
  // Apps clicked to open whose window has not come yet: their icon bounces, and more clicks wait.
  property var launching: ({})
  // Where each icon's centre sits at rest, in icons (with their gap) from the row's start.
  readonly property var centers: items.map((item, index) => index + 0.5)
  readonly property real restLength: items.length * iconSize + Math.max(0, items.length - 1) * look.gap + 2 * look.padding
  readonly property var curve: tokens.animation.curve.out.concat([1, 1])
  readonly property real settle: tokens.animation.settle * Settings.motion
  readonly property var slideCurve: (revealed ? tokens.animation.curve.enter : tokens.animation.curve.out).concat([1, 1])
  readonly property real slideDuration: (revealed ? tokens.animation.morph : tokens.animation.hide) * Settings.motion
  // Where the row starts when nothing is swollen, along the edge, in window coordinates.
  readonly property real restStart: ((vertical ? height : width) - restLength) / 2
  // Pointer along the edge, in icon sizes from the row's start, or null when away.
  // While an icon's menu is open the row stays as it was when it opened, swollen around that
  // icon, as macOS keeps it: the pointer goes to the menu, the dock does not fall back.
  readonly property var pointer: menu.visible ? heldPointer
    : hover.hovered ? ((vertical ? hover.point.position.y : hover.point.position.x) - look.padding) / (iconSize + look.gap)
    : null
  property var heldPointer: null

  function pin(verb, id, ...rest) {
    Quickshell.execDetached(["fuze", "dock", verb, id, ...rest])
  }

  function activate(item) {
    if (item.trash) {
      Quickshell.execDetached(["gio", "open", "trash:///"])
      return
    }
    const pad = Dock.padOf(item.id, Settings.all.scratchpads?.pads)
    if (pad && !item.windows.some(entry => Windows.minimized(entry.toplevel))) {
      Quickshell.execDetached(["hyprctl", "eval", `fuze.pads.toggle("${pad}")`])
      return
    }
    const target = Dock.clickTarget(item)
    if (target.action === "launch")
      launch(item)
    else
      Windows.activate(target.window.toplevel)
  }

  function launch(item) {
    if (!window.apps.some(app => app.id === item.id) || launching[item.id])
      return
    launching = Object.assign({}, launching, { [item.id]: Date.now() })
    launchGuard.restart()
    Quickshell.execDetached(["uwsm", "app", "--", item.id + ".desktop"])
  }

  // A launch is over when its app shows a window, or after the guard time.
  Timer {
    id: launchGuard
    interval: window.look.launch_guard
    onTriggered: window.launching = Dock.stillLaunching(window.launching, window.items, Date.now(), interval)
  }

  color: "transparent"
  anchors {
    bottom: edge === "bottom" || vertical
    top: vertical
    left: edge !== "right"
    right: edge !== "left"
  }
  implicitWidth: vertical ? margin + thickness + headroom : 0
  implicitHeight: vertical ? 0 : margin + thickness + headroom
  exclusionMode: reserves ? ExclusionMode.Normal : ExclusionMode.Ignore
  exclusiveZone: reserves ? margin + thickness : 0
  mask: Region {
    item: window.shown ? body : null
    Region { item: window.shown && window.config.autohide ? trigger : null }
    Region { item: window.revealed ? zone : null }
    Region { item: menu.visible ? menu : null }
  }

  WlrLayershell.namespace: "fuze-dock"
  DockTargets { dock: window; slots: repeater }
  WlrLayershell.layer: WlrLayer.Top
  WlrLayershell.keyboardFocus: menu.visible ? WlrKeyboardFocus.OnDemand : WlrKeyboardFocus.None

  HyprlandFocusGrab {
    windows: [window]
    active: menu.visible
    onCleared: menu.item = null
  }

  Timer {
    running: true
    interval: 50
    onTriggered: window.entered = true
  }

  // Keeps an autohidden dock out a moment after the pointer leaves it.
  Timer {
    id: hideDelay
    interval: window.look.hide_delay
  }

  // The strip along the edge that brings an autohidden dock back.
  Item {
    id: trigger
    x: window.edge === "right" ? window.width - width : 0
    y: window.vertical ? 0 : window.height - height
    width: window.vertical ? 2 : window.width
    height: window.vertical ? window.height : 2
    visible: window.shown && window.config.autohide

    HoverHandler {
      id: edgeHover
    }
  }

  // Where the dock sits at rest, down to the screen edge: a pointer thrown against the edge is on
  // the dock (macOS). The pointer is measured here, not on the dock itself, which grows with the
  // icons under the pointer: measuring on it would feed the growth back into itself.
  Item {
    id: zone
    x: window.vertical ? (window.edge === "left" ? 0 : window.width - depth) : window.restStart
    y: window.vertical ? window.restStart : window.height - depth
    // Once the icons swell, the pointer may follow them up: the zone grows with them, so it does
    // not lose the pointer at the top of a swollen icon and drop the whole row back at once.
    readonly property real depth: window.margin + window.thickness + (hover.hovered ? window.iconSize * (window.config.magnification - 1) : 0)
    width: window.vertical ? depth : window.restLength
    height: window.vertical ? window.restLength : depth

    HoverHandler {
      id: hover
      onHoveredChanged: if (!hovered) hideDelay.restart()
    }
  }

  Rectangle {
    id: body

    readonly property real length: (window.vertical ? row.height : row.width) + 2 * window.look.padding

    width: window.vertical ? window.thickness : length
    height: window.vertical ? length : window.thickness
    x: window.vertical
      ? (window.edge === "left" ? window.margin - window.slide : window.width - window.margin - width + window.slide)
      : window.restStart - shift.value
    y: window.vertical ? window.restStart - shift.value : window.height - window.margin - height + window.slide
    radius: window.tokens.radius.large
    color: window.config.background ? window.tokens.color.island : "transparent"
    opacity: window.revealed ? 1 : 0

    // Comes in with a slight overshoot, leaves quicker and eased out, fading as it goes.
    Behavior on x { enabled: window.vertical; NumberAnimation { duration: window.slideDuration; easing.type: Easing.BezierSpline; easing.bezierCurve: window.slideCurve } }
    Behavior on y { enabled: !window.vertical; NumberAnimation { duration: window.slideDuration; easing.type: Easing.BezierSpline; easing.bezierCurve: window.slideCurve } }
    Behavior on opacity { NumberAnimation { duration: window.tokens.animation.morph * Settings.pace / 2 } }

    Grid {
      id: row

      // Icons sit on the dock's floor and swell away from the screen edge.
      x: window.vertical ? (window.edge === "left" ? window.look.padding : parent.width - width - window.look.padding) : window.look.padding
      y: window.vertical ? window.look.padding : parent.height - height - window.look.padding
      rows: window.vertical ? -1 : 1
      columns: window.vertical ? 1 : -1
      spacing: window.look.gap
      verticalItemAlignment: Grid.AlignBottom
      horizontalItemAlignment: window.edge === "right" ? Grid.AlignRight : Grid.AlignLeft

      Repeater {
        id: repeater
        model: ScriptModel { values: window.ids }

        Item {
          id: slot

          required property string modelData
          readonly property var item: window.itemsById[modelData] ?? ({ id: modelData, name: "", windows: [], running: false, focused: false })
          readonly property bool bouncing: window.launching[modelData] !== undefined
          required property int index

          // Springs toward the size the pointer asks for, as it comes, moves along the row and goes.
          readonly property real size: grow.value

          SpringValue {
            id: grow
            to: window.iconSize * (window.grows[slot.index] ?? 1)
            spring: window.tokens.animation.spring.grow
            pace: Settings.motion
          }

          width: size
          height: size

          // Darker while held, as on macOS. A shade, so it stays with reduced motion.
          property real dim: area.pressed ? window.look.press_dim : 0
          Press on dim { pace: Settings.pace }

          Rectangle {
            id: icon

            readonly property string drawingSource: AppIcons.source(slot.item)
            readonly property bool drawn: drawing.status === Image.Ready

            width: slot.size
            height: slot.size
            radius: slot.size * window.look.tile_radius
            // Hops away from the edge while its app opens, as macOS does: the click was heard.
            transform: Translate {
              id: hop
              x: window.edge === "left" ? -hop.lift : window.edge === "right" ? hop.lift : 0
              y: window.vertical ? 0 : hop.lift
              property real lift: 0
            }

            SequentialAnimation {
              running: slot.bouncing && Settings.motion > 0
              loops: Animation.Infinite
              alwaysRunToEnd: true
              NumberAnimation { target: hop; property: "lift"; to: -window.iconSize * window.look.hop; duration: window.settle * 1.5; easing.type: Easing.BezierSpline; easing.bezierCurve: window.tokens.animation.curve.rise.concat([1, 1]) }
              NumberAnimation { target: hop; property: "lift"; to: 0; duration: window.settle * 1.5; easing.type: Easing.BezierSpline; easing.bezierCurve: window.tokens.animation.curve.fall.concat([1, 1]) }
            }
            // The bar's black, as its capsules; on the dock's own black band, a step lighter.
            color: drawn ? "transparent" : window.config.background ? window.tokens.color.island_highlight : window.tokens.color.island
            opacity: reorder.active && reorder.id === slot.item.id ? 0.5 : 1
            layer.enabled: slot.dim > 0
            layer.effect: MultiEffect { brightness: -slot.dim }

            Image {
              id: drawing
              anchors.fill: parent
              visible: icon.drawn
              source: icon.drawingSource
              sourceSize.width: window.iconSize * window.config.magnification * 2
              sourceSize.height: window.iconSize * window.config.magnification * 2
              smooth: true
            }

          }

          // Open apps, and those opening, carry a dot on the screen edge side; the app in front, a
          // longer bar. The dot shows at the click: with reduced motion the icon does not hop. Without
          // the dock's background it sits on the wallpaper, so it takes the mode's text color.
          Rectangle {
            readonly property real along: window.look.indicator * (slot.item.focused ? 3 : 1)

            visible: slot.item.running || slot.bouncing
            width: window.vertical ? window.look.indicator : along
            height: window.vertical ? along : window.look.indicator
            radius: window.look.indicator / 2
            color: window.config.background ? window.tokens.color.island_text : window.tokens.color.text
            x: window.vertical
              ? (window.edge === "left" ? -window.look.padding / 2 - width / 2 : slot.width + window.look.padding / 2 - width / 2)
              : icon.x + slot.size / 2 - width / 2
            y: window.vertical ? icon.y + slot.size / 2 - height / 2 : slot.height + window.look.padding / 2 - height / 2

            Behavior on width { NumberAnimation { duration: window.settle; easing.type: Easing.BezierSpline; easing.bezierCurve: window.curve } }
            Behavior on height { NumberAnimation { duration: window.settle; easing.type: Easing.BezierSpline; easing.bezierCurve: window.curve } }
          }

          MouseArea {
            id: area
            property real scrollPending: 0
            // Down to the screen edge: a click thrown against it lands on the icon above (macOS).
            readonly property real reach: window.margin + window.look.padding
            anchors.fill: icon
            anchors.bottomMargin: window.vertical ? 0 : -reach
            anchors.leftMargin: window.edge === "left" ? -reach : 0
            anchors.rightMargin: window.edge === "right" ? -reach : 0
            acceptedButtons: Qt.LeftButton | Qt.MiddleButton | Qt.RightButton
            onPressed: mouse => {
              if (mouse.button === Qt.LeftButton && slot.item.pinned)
                reorder.press(slot.item.id, slot.index, mapToItem(null, mouse.x, mouse.y))
            }
            onPositionChanged: mouse => reorder.move(mapToItem(null, mouse.x, mouse.y))
            onWheel: wheel => {
              const target = Dock.scrollTarget(slot.item, scrollPending, wheel.pixelDelta, wheel.angleDelta)
              scrollPending = target.pending
              if (target.window)
                Windows.activate(target.window.toplevel)
            }
            onReleased: mouse => {
              if (reorder.release())
                return
              if (mouse.button === Qt.RightButton) {
                window.heldPointer = window.pointer
                menu.open(slot.item, slot)
              } else if (mouse.button === Qt.MiddleButton)
                window.launch(slot.item)
              else
                window.activate(slot.item)
            }
          }
        }
      }
    }
  }

  // The name of the icon under the pointer, over the swelling row.
  DockLabel {
    readonly property Item slot: window.hovered >= 0 && !reorder.active && !menu.visible ? repeater.itemAt(window.hovered) : null
    readonly property real away: window.look.gap + window.iconSize * window.config.magnification

    tokens: window.tokens
    look: window.look
    settle: window.settle
    curve: window.curve
    vertical: window.vertical
    edge: window.edge
    target: !slot ? NaN : window.vertical
      ? body.y + row.y + slot.y + slot.size / 2
      : body.x + row.x + slot.x + slot.size / 2
    targetText: slot ? slot.item.name : ""
    // Left dock: the pill's left side; right dock: its right side is `across`, so it is moved by
    // its width; bottom dock: its bottom.
    across: window.vertical
      ? (window.edge === "left" ? body.x + window.look.padding + away : body.x + body.width - window.look.padding - away - width)
      : body.y + body.height - window.look.padding - away
  }

  // Dragging a pinned app: along the dock it moves, away from the dock it is unpinned on release.
  QtObject {
    id: reorder

    property string id: ""
    property int index: 0
    property bool active: false
    property point start
    property real away: 0

    function press(id, index, at) {
      reorder.id = id
      reorder.index = index
      reorder.start = at
      reorder.away = 0
    }

    function move(at) {
      if (!reorder.id)
        return
      const along = window.vertical ? at.y : at.x
      const across = window.vertical ? at.x - reorder.start.x : at.y - reorder.start.y
      if (!reorder.active && Math.abs(along - (window.vertical ? reorder.start.y : reorder.start.x)) + Math.abs(across) < window.iconSize / 4)
        return
      reorder.active = true
      reorder.away = Math.abs(across)
      const slot = Math.round((along - window.restStart - window.look.padding - window.iconSize / 2) / (window.iconSize + window.look.gap))
      reorder.index = Math.max(0, Math.min(slot, window.config.pinned.length - 1))
    }

    // True when the press was a drag, so it is not a click.
    function release() {
      const wasDrag = reorder.active
      if (wasDrag) {
        if (reorder.away > window.thickness * 1.5)
          window.pin("unpin", reorder.id)
        else
          window.pin("move", reorder.id, String(reorder.index))
      }
      reorder.id = ""
      reorder.active = false
      return wasDrag
    }
  }

  DockMenu {
    id: menu

    tokens: window.tokens
    look: window.look
    maxHeight: window.headroom - window.look.gap
    edge: window.edge
    dockBody: body
    onChosen: (entry, item) => {
      if (entry.id === "open")
        Quickshell.execDetached(["gio", "open", "trash:///"])
      else if (entry.id === "empty") {
        Quickshell.execDetached(["gio", "trash", "--empty"])
        Quickshell.execDetached(["fuze", "sound", "play", "trash"])
      }
      else if (entry.id === "window")
        Windows.activate(item.windows[entry.index].toplevel)
      else if (entry.id === "new")
        window.launch(item)
      else if (entry.id === "pin")
        window.pin(entry.checked ? "unpin" : "pin", item.id)
      else if (entry.id === "login")
        Quickshell.execDetached(["fuze", "autostart", entry.checked ? "remove" : "add", item.id])
      else if (entry.id === "quit")
        item.windows.forEach(window => window.toplevel.close())
    }
  }
}
