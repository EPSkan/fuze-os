// Dock logic, kept free of QML so Node can test it (test/unit.d/shell).
const SCROLL_PIXELS = 40
const SCROLL_ANGLE = 120
const TARGET_REFRESH = 100
const TARGET_HEARTBEAT = 1000

function animationTargets(output, slots, edge, screenWidth, screenHeight, width, height, enabled, duration, genie) {
  const side = edge === "left" ? 1 : edge === "right" ? 2 : 0
  const originX = edge === "right" ? screenWidth - width : 0
  const originY = edge === "bottom" ? screenHeight - height : 0
  const targets = []
  for (const slot of enabled ? slots : []) {
    const x = Math.max(0, Math.min(screenWidth - slot.size, originX + slot.x))
    const y = Math.max(0, Math.min(screenHeight - slot.size, originY + slot.y))
    for (const address of slot.windows) {
      const id = String(address).replace(/^0x/, "")
      if (/^[0-9a-f]+$/i.test(id))
        targets.push(`["0x${id}"]={${x},${y},${slot.size},${slot.size}}`)
    }
  }
  return `fuze.windows.targets(${JSON.stringify(output)},{${targets.join(",")}},${side},${duration},${genie})`
}

// Only declared identities link a window to an app (ADR 0017): its exact id, else the one app
// declaring its class (its id when it declares none), case ignored as Hyprland does. A shared class
// is ambiguous, not a match. `fuze` applies the same rule (apps.rs, app-cases.json).
function appFor(appId, apps) {
  if (!appId) return null
  const exact = apps.filter(app => app.id === appId)
  if (exact.length) return exact.length === 1 ? exact[0] : null
  const lower = appId.toLowerCase()
  const declared = apps.filter(app => (app.class || app.id).toLowerCase() === lower)
  return declared.length === 1 ? declared[0] : null
}

// The open window of the launcher's `entry`, judged against every app: another app's window that
// shares its class is not its own.
function windowOf(entry, toplevels, apps) {
  return toplevels.find(toplevel => appFor(toplevel.appId, apps)?.id === entry.id)
}

// The app id each open window counts for, as `items` groups them.
function windowAppId(window, apps) {
  return appFor(window.appId, apps)?.id ?? window.appId ?? ""
}

// The open apps in the order they were opened, as macOS and Windows keep them: apps still open
// keep their place, closed ones leave, newly opened ones join at the end (on the right).
function byOpening(previous, windows, apps) {
  const open = new Set((windows || []).map(window => windowAppId(window, apps)).filter(id => id))
  const kept = (previous || []).filter(id => open.has(id))
  for (const id of open) if (!kept.includes(id)) kept.push(id)
  return kept
}

// What the dock shows, in order: the pinned apps that are installed, then, when `showRunning`,
// the open apps that are not pinned, in the order they were opened (`opened`), then the trash.
// Each item carries its windows, so the dock can tell running from not and focus or list them.
// A window of no known app gets an item of its own.
function items(pinned, apps, windows, showRunning, opened, trash) {
  const byId = new Map()
  const order = []
  const add = (id, app, isPinned) => {
    if (byId.has(id)) return byId.get(id)
    const item = { id, name: app?.name ?? id, icon: app?.icon ?? "", pinned: isPinned, windows: [], focused: false }
    byId.set(id, item)
    order.push(item)
    return item
  }
  for (const id of pinned || []) {
    const app = apps.find(app => app.id === id)
    if (app) add(id, app, true)
  }
  const rank = id => {
    const index = (opened || []).indexOf(id)
    return index < 0 ? Infinity : index
  }
  const sorted = (windows || []).slice().sort((a, b) => rank(windowAppId(a, apps)) - rank(windowAppId(b, apps)))
  for (const window of sorted) {
    const app = appFor(window.appId, apps)
    const id = app?.id ?? window.appId
    if (!id) continue
    if (!byId.has(id) && !showRunning) continue
    const item = add(id, app, false)
    item.windows.push(window)
    if (window.activated) item.focused = true
  }
  const list = order.map(item => Object.assign({}, item, { running: item.windows.length > 0 }))
  if (trash) list.push({ id: "trash", icon: "user-trash", trash: true, name: trash, pinned: false, windows: [], running: false, focused: false })
  return list
}

// How much an icon grows with the pointer `distance` away from its centre, in icon sizes: full
// `magnification` right under it, back to 1 at `reach` icons away, along a cosine so the row
// swells smoothly (macOS). `distance` is null when the pointer is not over the dock.
function scale(distance, magnification, reach) {
  if (distance === null || distance === undefined || magnification <= 1) return 1
  const d = Math.abs(distance)
  if (d >= reach) return 1
  return 1 + (magnification - 1) * (1 + Math.cos(Math.PI * d / reach)) / 2
}

// The pad (scratchpad) that holds an app, by its name, or "": a click on the app then shows or
// hides the pad, as its shortcut does, instead of opening a window the pad would swallow.
function padOf(id, pads) {
  const lower = (id || "").toLowerCase()
  return (pads || []).find(pad => (pad.app || "").toLowerCase() === lower)?.name ?? ""
}

// What a click on an item does: open the app when it has no window, bring its window forward,
// or, when one of its windows already has the focus, go to its next window.
function clickTarget(item, direction = 1) {
  if (!item.windows.length) return { action: "launch" }
  const focused = item.windows.findIndex(window => window.activated)
  if (focused < 0) return { action: "focus", window: item.windows[direction < 0 ? item.windows.length - 1 : 0] }
  return { action: "focus", window: item.windows[(focused + direction + item.windows.length) % item.windows.length] }
}

// Trackpads send small deltas: a complete step cycles once, reversing cancels the partial step.
function scrollTarget(item, pending, pixels, angles) {
  if (item.windows.length < 2) return { pending: 0 }
  const precise = pixels.x !== 0 || pixels.y !== 0
  const delta = precise ? pixels : angles
  const along = Math.abs(delta.x) > Math.abs(delta.y) ? delta.x : -delta.y
  const total = (pending * along < 0 ? 0 : pending) + along
  if (Math.abs(total) < (precise ? SCROLL_PIXELS : SCROLL_ANGLE)) return { pending: total }
  return { pending: 0, window: clickTarget(item, Math.sign(total)).window }
}

// The trash's right-click menu: open it, empty it.
function trashMenu(labels) {
  return [{ id: "open", label: labels.open }, { id: "empty", label: labels.empty }]
}

// The right-click menu of an item, top to bottom. `atLogin` lists the apps that open at login;
// `labels` holds the translated texts (new, pin, login, quit, quitAll).
function menu(item, atLogin, labels) {
  const entries = item.windows.map((window, index) => ({ id: "window", index, label: window.title || item.name, checked: window.activated }))
  if (entries.length) entries.push({ id: "separator" })
  entries.push({ id: "new", label: labels.new })
  entries.push({ id: "pin", label: labels.pin, checked: item.pinned })
  entries.push({ id: "login", label: labels.login, checked: (atLogin || []).includes(item.id) })
  if (item.running) {
    entries.push({ id: "separator" })
    entries.push({ id: "quit", label: item.windows.length > 1 ? labels.quitAll : labels.quit })
  }
  return entries
}

// Whether the dock shows on this screen: on all of them, on the one with the focus, on the main
// one, or on those chosen in `outputs` (each named by its description, or by its connector when
// screens share a description).
function shownOn(mode, outputs, screen, focusedName, isMain) {
  if (mode === "focused") return screen.name === focusedName
  if (mode === "main") return isMain
  if (mode === "chosen") return (outputs || []).some(output => output === screen.description || output === screen.name)
  return true
}

// The icon nearest the pointer (both in icon sizes along the row), or -1 when the pointer is away.
// Any point of the dock has one, gaps included: a name that vanished over a gap and came back on
// the next icon made the pill blink as the pointer crossed.
function nearest(centers, pointer) {
  if (pointer === null || pointer === undefined) return -1
  let best = -1
  centers.forEach((centre, index) => {
    if (best < 0 || Math.abs(pointer - centre) < Math.abs(pointer - centers[best])) best = index
  })
  return best
}

// The launches still waiting (`launching`: app id -> start time in ms): those whose app has no
// window yet and that started less than `guard` ms ago. More clicks on them do nothing.
function stillLaunching(launching, list, now, guard) {
  const running = new Set(list.filter(item => item.running).map(item => item.id))
  const kept = {}
  for (const id in launching)
    if (!running.has(id) && now - launching[id] < guard) kept[id] = launching[id]
  return kept
}

// How much the icons before the pointer have grown, in icon sizes: whole icons before it, and the
// part of the icon it is over that lies before it. Moving the row back by that much keeps the
// point under the pointer where it was.
function growthBefore(centers, grows, pointer) {
  if (pointer === null || pointer === undefined) return 0
  return centers.reduce((sum, centre, index) => {
    const before = Math.max(0, Math.min(1, pointer - (centre - 0.5)))
    return sum + (grows[index] - 1) * before
  }, 0)
}

if (typeof module !== "undefined") module.exports = { TARGET_REFRESH, TARGET_HEARTBEAT, animationTargets, appFor, windowOf, padOf, items, scale, clickTarget, scrollTarget, menu, shownOn, byOpening, trashMenu, nearest, stillLaunching, growthBefore }
