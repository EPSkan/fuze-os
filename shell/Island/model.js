// Island logic, kept free of QML so Node can test it (test/unit.d/shell).

// What the island shows, most urgent first: a password request, the launcher or the notification
// history the user asked for, a level that just changed, a notification, what the system is doing
// (an app installing), the open pad's row, the track the pointer opened, then the time. A long
// activity never holds a notification back. The pad row beats the track: the pointer rests there
// to pick a pad.
function mode(state) {
  if (state.authenticating) return "polkit"
  if (state.launcherOpen) return "launcher"
  if (state.clipboardOpen) return "clipboard"
  if (state.centerOpen) return "center"
  if (state.osd) return "osd"
  if (state.notification) return "notification"
  if (state.activity) return "activity"
  if (state.openPad) return "pads"
  if (state.mediaOpen) return "media"
  return "idle"
}

// How the island takes the keyboard: all of it while the launcher, a password prompt or the
// field under the pointer waits for typing; on demand while something open can be clicked into
// (the history, a notification, the status card); none at rest, so typing goes to the windows.
function keyboard(mode, hoverTyping, controlOpen) {
  if (mode === "launcher" || mode === "polkit" || mode === "clipboard" || hoverTyping) return "exclusive"
  if (mode === "center" || mode === "notification" || controlOpen) return "onDemand"
  return "none"
}

// What the user opened from the island and a click elsewhere closes.
function catchesClicks(mode, controlOpen) {
  return mode === "launcher" || mode === "center" || mode === "media" || mode === "clipboard" || controlOpen
}

// The field under the pointer takes the keyboard, so typing opens the launcher. When the launcher
// closes with the pointer still on the field, the field is parked: it waits for the pointer to
// leave before taking the keyboard again, or Escape would open the launcher back at once.
function parked(wasParked, previousMode, mode, hovered) {
  if (!hovered) return false
  if (previousMode === "launcher" && mode !== "launcher") return true
  return wasParked
}

function hoverTyping(mode, hovered, isParked) {
  return mode === "idle" && hovered && !isParked
}

// Leaving closes an empty search or transient centre content; click-opened status menus stay.
function closedOnLeave(mode, query) {
  return {
    media: true,
    center: mode === "center",
    launcher: mode === "launcher" && query === "",
  }
}

// The island of one screen between events. What the user opened there is one thing at most, so
// opening one closes the other: "" (nothing), "launcher", "clipboard", "center" (the
// notification history), "media" (the track its art opened) or "control" (the status card, on
// `tab`). `field` and `inside` say whether the pointer is on the field or on any of the bar's
// shapes, `query` what the field holds.
const rest = { open: "", tab: "calendar", query: "", field: false, inside: false, parked: false }

// The state after an event: "open", "toggle" or "close" a thing ("close" with none closes
// whatever is open: Escape, a click elsewhere), "status" for a click on a status tab, "field"
// and "inside" as the pointer comes and goes, "leave" once it has been away for the theme's
// grace period, "type" as the field's text changes.
function next(state, event, value) {
  const after = Object.assign({}, state)
  if (event === "open") after.open = value
  else if (event === "toggle") after.open = state.open === value ? "" : value
  else if (event === "close" && (!value || state.open === value)) after.open = ""
  else if (event === "status") {
    after.open = state.open === "control" && state.tab === value ? "" : "control"
    after.tab = value
  } else if (event === "field") after.field = value
  else if (event === "inside") after.inside = value
  // The pointer may be back by the time the delay ends.
  else if (event === "leave" && !state.inside && closedOnLeave(state.open, state.query)[state.open]) after.open = ""
  else if (event === "type") {
    after.query = value
    if (value !== "" && state.open !== "clipboard") after.open = "launcher"
  }
  // Only the launcher keeps what was typed: the field opens empty as anything else.
  if (after.open !== state.open && after.open !== "launcher") after.query = ""
  after.parked = parked(state.parked, state.open, after.open, after.field)
  return after
}

// Which of the bar's shapes holds the keys, one at a time or they reach none: a password prompt
// first, then the status card the user opened, then the field while it takes typing.
function keyHolder(state, mode) {
  if (mode === "polkit") return "island"
  if (state.open === "control") return "control"
  if (mode === "launcher" || mode === "clipboard" || hoverTyping(mode, state.field, state.parked)) return "field"
  return mode === "idle" ? "" : "island"
}

// How long a notification stays, in ms; 0 keeps it until dismissed. Critical ones always stay;
// a sender's own timeout wins over the setting.
function notificationTimeout(urgency, expireTimeout, settingSeconds) {
  if (urgency === "Critical") return 0
  if (expireTimeout > 0) return expireTimeout
  return settingSeconds * 1000
}

// Do not disturb holds every notification back from the island, except critical ones.
function shouldShow(urgency, doNotDisturb) {
  return !doNotDisturb || urgency === "Critical"
}

// The island's banners once `incoming` arrives: it shows at once, rather than after the ones
// before it, which are old news by then and stay in the history. A critical one waits its turn
// again after it, as it stays until dismissed.
function bannersWith(banners, incoming, critical) {
  return [incoming].concat(banners.filter(critical))
}

// The history grouped by app, the app with the newest notification first, newest first within.
// entries: [{ appName, time }] in arrival order.
function groupByApp(entries) {
  const groups = new Map()
  for (const entry of [...(entries || [])].sort((a, b) => b.time - a.time)) {
    const app = entry.appName || ""
    if (!groups.has(app)) groups.set(app, [])
    groups.get(app).push(entry)
  }
  return [...groups].map(([app, list]) => ({ app, entries: list }))
}

// The entries past `limit`, oldest first: the history drops them.
function overflow(entries, limit) {
  return (entries || []).slice(0, Math.max(0, (entries || []).length - limit))
}

// `brightnessctl -m -e4` prints "device,class,current,percent%,max": the level as 0 to 1.
function parseBrightness(line) {
  const percent = parseFloat(((line || "").trim().split(",")[3] || "").replace("%", ""))
  return isNaN(percent) ? -1 : percent / 100
}

// "special:music" -> "music"; anything else -> "".
function padFromWorkspace(name) {
  const match = /^special:(.+)$/.exec(name || "")
  return match ? match[1] : ""
}

// The island's pad row: each pad with the app it holds, the open one active. A pad whose window
// was freed into the tiling carries "fuze-freed:<pad>" among the windows' tags and leaves the row.
function padItems(pads, openPad, tags) {
  const freed = (tags || []).filter(tag => tag.startsWith("fuze-freed:")).map(tag => tag.slice("fuze-freed:".length))
  return (pads || []).filter(pad => !freed.includes(pad.name))
    .map(pad => ({ name: pad.name, app: pad.app, active: pad.name === openPad }))
}

// Rank launcher entries for a query: name prefix, then word start, then anywhere in name, generic
// name or keywords. Entries marked NoDisplay or listed in `hidden` (desktop ids) never show.
// An empty query lists everything alphabetically.
function rankApps(entries, query, limit, hidden) {
  const needle = fold(query)
  const skip = new Set(hidden || [])
  const scored = []
  for (const entry of entries) {
    if (entry.noDisplay || skip.has(entry.id)) continue
    const name = fold(entry.name)
    let score = 0
    if (!needle) score = 1
    else if (name.startsWith(needle)) score = 4
    else if (name.split(/\s+/).some(word => word.startsWith(needle))) score = 3
    else if (name.includes(needle)) score = 2
    else if ([entry.genericName, ...(entry.keywords || [])].some(text => fold(text).includes(needle))) score = 1
    if (score > 0) scored.push({ entry, score, name })
  }
  scored.sort((a, b) => b.score - a.score || a.name.localeCompare(b.name))
  return scored.slice(0, limit).map(item => item.entry)
}

// What the launcher lists: the apps, ranked by the query (all of them before anything is typed).
// A system action (restart, shut down, lock…) only joins when the query is its whole name or one
// of its keywords: nobody stumbles on "Shut down" while looking for an app.
function launcherResults(actions, apps, query, limit, hidden) {
  const needle = fold(query)
  const called = actions.filter(action => needle && [action.name, ...(action.keywords || [])].some(name => fold(name) === needle))
  return called.concat(rankApps(apps, query, Math.max(0, limit - called.length), hidden))
}

// Lower case, accents and surrounding spaces dropped: "Redémarrer " finds "redemarrer".
function fold(text) {
  return (text || "").trim().toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "")
}

// Whether `text` holds what is typed, whatever its case and accents ("regl" finds "Réglages").
function contains(text, query) {
  return fold(text).includes(fold(query))
}

// Level under the pointer on a slider track, 0 to 1.
function sliderValue(x, width) {
  return width > 0 ? Math.max(0, Math.min(1, x / width)) : 0
}

// A wheel notch moves a level as much as a volume key; a trackpad moves it continuously, this
// many pixels for the whole range.
const WHEEL_STEP = 0.05
const PIXELS_PER_RANGE = 300

// Level after a wheel or trackpad scroll. A trackpad reports pixels, a wheel 120 units a notch.
// Scrolling up raises.
function wheelLevel(level, angleDelta, pixelDelta) {
  const change = pixelDelta !== 0 ? pixelDelta / PIXELS_PER_RANGE : angleDelta / 120 * WHEEL_STEP
  return Math.max(0, Math.min(1, level + change))
}

if (typeof module !== "undefined") module.exports = { rest, next, keyHolder, keyboard, catchesClicks, parked, hoverTyping, closedOnLeave, shouldShow, bannersWith, groupByApp, overflow, sliderValue, wheelLevel, mode, notificationTimeout, parseBrightness, padFromWorkspace, padItems, rankApps, launcherResults, contains }
