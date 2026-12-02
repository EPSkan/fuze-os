pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Services.Notifications
import "../Island/model.js" as Model

// The notification server. Each notification shows in the island for a while (unless do not
// disturb holds it back), then stays in the history, grouped by app, until dismissed or acted
// on. Transient ones, which their sender says are not worth keeping, leave with their banner.
Singleton {
  id: root

  readonly property int historyLimit: 50

  // [{ notification, appName, time }], in arrival order.
  property var history: []
  // The island's notifications, the newest first: it shows, a critical one waits behind it.
  property var banners: []
  readonly property var current: banners.length > 0 ? banners[0] : null
  readonly property var groups: Model.groupByApp(history)
  // The pointer is on the banner: it stays until the pointer leaves.
  property bool pinned: false
  readonly property bool doNotDisturb: Settings.all.notifications?.do_not_disturb ?? false

  function dismiss(notification) {
    notification?.dismiss()
  }

  // The banner leaves the island; the notification stays in the history.
  function hide(notification) {
    banners = banners.filter(other => other !== notification)
  }

  // Run the sender's default action when it has one, else just dismiss.
  function activate(notification) {
    const action = notification?.actions.find(candidate => candidate.identifier === "default") ?? notification?.actions[0]
    if (action)
      action.invoke()
    else
      dismiss(notification)
  }

  function clear() {
    for (const entry of history.slice())
      entry.notification.dismiss()
  }

  function setDoNotDisturb(on) {
    Quickshell.execDetached(["fuze", "config", "set", "notifications.do_not_disturb", on ? "true" : "false"])
  }

  onCurrentChanged: expiry.restart()
  onPinnedChanged: if (!pinned) expiry.restart()

  NotificationServer {
    bodySupported: true
    actionsSupported: true
    inlineReplySupported: true
    imageSupported: true
    keepOnReload: true

    onNotification: notification => {
      notification.tracked = true
      notification.closed.connect(() => {
        root.history = root.history.filter(entry => entry.notification !== notification)
        root.hide(notification)
      })
      root.history = root.history.concat([{ notification: notification, appName: notification.appName, time: Date.now() }])
      for (const entry of Model.overflow(root.history, root.historyLimit))
        entry.notification.dismiss()
      if (Model.shouldShow(NotificationUrgency.toString(notification.urgency), root.doNotDisturb)) {
        // The newest shows at once: the ones before it are old news and stay in the history. A
        // critical one waits its turn again after it, as it stays until dismissed.
        const banners = [notification].concat(root.banners.filter(other => NotificationUrgency.toString(other.urgency) === "Critical"))
        // A transient one pushed out of the island has had its moment: it leaves, as at its timeout.
        for (const other of root.banners.filter(other => !banners.includes(other) && other.transient))
          other.expire()
        root.banners = banners
        Quickshell.execDetached(["fuze", "sound", "play", "notification"])
      } else if (notification.transient)
        notification.expire()
    }
  }

  Timer {
    id: expiry

    // Quickshell gives the sender's timeout in seconds.
    interval: root.current ? Model.notificationTimeout(NotificationUrgency.toString(root.current.urgency), root.current.expireTimeout * 1000, Settings.all.notifications?.timeout ?? 0) : 0
    running: root.current !== null && interval > 0 && !root.pinned
    onTriggered: root.current.transient ? root.current.expire() : root.hide(root.current)
  }
}
