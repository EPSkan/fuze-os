pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import "translation.js" as Translation

Singleton {
  id: root

  property bool ready: false
  property var catalog: ({})
  property var appNames: ({})
  // Read once the event is over: every scan of the desktop entries drops an id two files share
  // (ADR 0040) and adds it back within one event, which would flash the app out of the dock.
  property var applications: []
  function readApplications() {
    applications = Translation.localizedApps(DesktopEntries.applications.values, appNames)
  }
  onAppNamesChanged: readApplications()
  Component.onCompleted: readApplications()
  Connections {
    target: DesktopEntries.applications
    function onValuesChanged() { Qt.callLater(root.readApplications) }
  }
  property var metadata: ({ plural: { one: ["eq", "n", 1] }, direction: "ltr" })
  readonly property bool rtl: metadata.direction === "rtl"

  function applicationName(id, fallback): string {
    return Translation.applicationName(appNames, id, fallback)
  }

  function tr(text, args): string {
    return Translation.translate(catalog, text, args)
  }

  function trn(one, other, count): string {
    return Translation.plural(catalog, metadata.plural, one, other, count)
  }

  // A new interface language reads at once: the catalog is fetched again, every text with it.
  readonly property string language: Settings.all.datetime?.language ?? ""
  onLanguageChanged: catalogLoad.running = true

  Process {
    id: catalogLoad
    command: ["fuze", "i18n", "catalog"]
    running: true
    stdout: StdioCollector {
      onStreamFinished: {
        const result = JSON.parse(text)
        root.catalog = result.messages
        root.appNames = result.application_names
        root.metadata = result.metadata
        root.ready = true
      }
    }
  }
}
