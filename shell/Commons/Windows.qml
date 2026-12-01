pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Hyprland

Singleton {
  property var deferredActivation: null
  Component.onCompleted: Hyprland.refreshToplevels()

  function minimized(toplevel) {
    return Hyprland.toplevels.values.some(window => window.address === toplevel.HyprlandToplevel.address && window.workspace?.name === "special:minimized")
  }

  function activate(toplevel, afterLayer = false) {
    if (afterLayer) {
      deferredActivation = toplevel
      return
    }
    const window = toplevel.HyprlandToplevel
    if (window.address)
      Quickshell.execDetached(["hyprctl", "eval", `fuze.windows.activate("address:0x${window.address}")`])
    else
      toplevel.activate()
  }

  Connections {
    target: Hyprland
    function onRawEvent(event) {
      // The compositor refuses window focus until the exclusive layer's release is committed.
      if (event.name === "activewindowv2" && deferredActivation) {
        const toplevel = deferredActivation
        deferredActivation = null
        Windows.activate(toplevel)
      }
      if (event.name !== "minimized")
        return
      const parts = event.data.split(",")
      if (/^[0-9a-f]+$/.test(parts[0]) && (parts[1] === "0" || parts[1] === "1"))
        Quickshell.execDetached(["hyprctl", "eval", `fuze.windows.${parts[1] === "1" ? "minimize" : "activate"}("address:0x${parts[0]}")`])
    }
  }
}
