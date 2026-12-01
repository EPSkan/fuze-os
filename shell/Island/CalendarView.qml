pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import "calendar.js" as Calendar
import "../Commons/clock.js" as Clock

// The status card's first tab: this month, weeks starting on the locale's first day, today on
// a light disc.
Column {
  id: root

  required property var tokens
  signal done()
  focus: true
  Keys.onEscapePressed: done()
  readonly property var now: clock.date
  property int offset: 0
  readonly property var month: new Date(now.getFullYear(), now.getMonth() + offset, 1)
  readonly property int firstDay: Qt.locale().firstDayOfWeek % 7
  readonly property real cell: width / 7
  property var selected: now
  readonly property var events: Calendar.eventsOnDay(Calendars.data.events, selected)
  readonly property var upcoming: Calendar.dateKey(selected) === Calendar.dateKey(now) ? Calendar.upcoming(Calendars.data.events, now) : []
  readonly property string format: Settings.all.datetime?.clock ?? "24h"
  Component.onCompleted: { Calendars.activeViews++; if (Calendars.activeViews === 1) Calendars.synchronize() }
  Component.onDestruction: Calendars.activeViews--

  function time(date) {
    const meridiem = Clock.meridiem(date.getHours(), format)
    return Clock.time(date.getHours(), date.getMinutes(), format) + (meridiem ? " " + meridiem : "")
  }

  width: tokens.island.panel_width - 2 * tokens.island.padding
  spacing: tokens.island.gap / 2
  topPadding: tokens.island.gap / 2
  bottomPadding: tokens.island.gap / 2

  SystemClock {
    id: clock
    precision: SystemClock.Minutes
  }

  Row {
    width: parent.width
    Label {
      width: parent.width - navigation.width
      text: {
        const month = root.month.toLocaleDateString(Qt.locale(), "MMMM yyyy")
        return month.charAt(0).toUpperCase() + month.slice(1)
      }
      font.pixelSize: root.tokens.font.px.title3
      font.weight: Font.DemiBold
    }
    Row {
      id: navigation
      IconButton { tokens: root.tokens; icon: "chevron-right"; rotation: 180; onClicked: root.offset-- }
      IconButton { tokens: root.tokens; icon: "chevron-right"; onClicked: root.offset++ }
    }
  }

  Row {
    Repeater {
      model: 7

      Label {
        required property int index
        width: root.cell
        horizontalAlignment: Text.AlignHCenter
        text: Qt.locale().dayName((root.firstDay + index) % 7, Locale.NarrowFormat)
        color: root.tokens.color.island_text_dim
        font.pixelSize: root.tokens.font.px.caption
      }
    }
  }

  Grid {
    columns: 7

    Repeater {
      model: Calendar.monthGrid(root.month.getFullYear(), root.month.getMonth(), root.firstDay, root.now)

      Item {
        id: day

        required property var modelData
        MouseArea {
          anchors.fill: parent
          cursorShape: Qt.PointingHandCursor
          onClicked: root.selected = new Date(day.modelData.year, day.modelData.month, day.modelData.day)
        }

        width: root.cell
        height: root.cell * 0.8

        Rectangle {
          anchors.centerIn: parent
          width: Math.min(parent.width, parent.height) * 0.9
          height: width
          radius: width / 2
          visible: day.modelData.today
          color: root.tokens.color.island_text
        }

        Label {
          anchors.centerIn: parent
          text: day.modelData.day
          color: day.modelData.today ? root.tokens.color.island : day.modelData.inMonth ? root.tokens.color.island_text : root.tokens.color.island_text_dim
          font.pixelSize: root.tokens.font.px.callout
          font.weight: day.modelData.today ? Font.DemiBold : Font.Normal
          font.features: { "tnum": 1 }
        }
      }
    }
  }

  Row {
    width: parent.width
    Label {
      width: parent.width - accounts.width
      text: root.selected.toLocaleDateString(Qt.locale(), "dddd d MMMM")
      font.weight: Font.DemiBold
      elide: Text.ElideRight
    }
    IconButton {
      id: accounts
      tokens: root.tokens
      icon: "users"
      onClicked: Quickshell.execDetached(["fuze-settings", "accounts"])
    }
  }
  Label {
    width: parent.width
    visible: Calendars.failed || Calendars.data.accounts.some(account => account.error)
    text: I18n.tr("Synchronization failed")
    color: root.tokens.color.island_text_dim
    font.pixelSize: root.tokens.font.px.caption
    wrapMode: Text.Wrap
  }
  Label {
    visible: root.events.length === 0
    text: Calendars.loading ? I18n.tr("Synchronizing…") : I18n.tr("No events on this day")
    color: root.tokens.color.island_text_dim
    font.pixelSize: root.tokens.font.px.callout
  }
  Flickable {
    width: parent.width
    height: Math.min(items.height, root.tokens.dock.menu_height / 2)
    contentHeight: items.height
    clip: true
    Column {
      id: items
      width: parent.width
      spacing: root.tokens.island.gap / 2
      Repeater {
        model: root.events.concat(root.upcoming)
        Column {
          id: event
          required property var modelData
          required property int index
          width: items.width
          Label {
            visible: event.index === root.events.length && root.upcoming.length > 0
            text: I18n.tr("Upcoming")
            font.weight: Font.DemiBold
          }
          Label {
            width: parent.width
            text: event.modelData.title || I18n.tr("Untitled event")
            elide: Text.ElideRight
            font.pixelSize: root.tokens.font.px.callout
            MouseArea {
              anchors.fill: parent
              cursorShape: Qt.PointingHandCursor
              onClicked: {
                const url = Calendar.providerUrl(event.modelData.url)
                if (url) Quickshell.execDetached(["xdg-open", url])
              }
            }
          }
          Label {
            width: parent.width
            text: (event.index >= root.events.length ? new Date(event.modelData.start + (event.modelData.all_day ? "T12:00:00" : "")).toLocaleDateString(Qt.locale(), "d MMM") + " · " : "") + (event.modelData.all_day ? I18n.tr("All day") : root.time(new Date(event.modelData.start))) + " · " + event.modelData.calendar_name
            elide: Text.ElideRight
            color: root.tokens.color.island_text_dim
            font.pixelSize: root.tokens.font.px.caption
          }
        }
      }
    }
  }
}
