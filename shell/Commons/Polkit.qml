pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Services.Polkit

// The polkit agent: when an app asks for administrator rights, the island turns into the prompt.
Singleton {
  readonly property var flow: agent.flow
  readonly property bool active: agent.isActive

  PolkitAgent {
    id: agent
  }
}
