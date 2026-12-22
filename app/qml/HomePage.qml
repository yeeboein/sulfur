import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Page {
    id: page

    readonly property var suggested: ["global-theme", "accent-color", "wallpaper", "panel-shape", "titlebar-buttons", "animation-speed"]

    title: "Make it yours"
    subtitle: "Every change can be previewed, is backed up first and can be undone"

    component Section: ColumnLayout {
        id: section
        property string heading
        property var tools: []
        visible: tools.length > 0
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing
        Kirigami.Heading {
            text: section.heading
            level: 3
        }
        GridLayout {
            Layout.fillWidth: true
            columns: Math.max(1, Math.floor(width / (Kirigami.Units.gridUnit * 17)))
            rowSpacing: Kirigami.Units.largeSpacing
            columnSpacing: Kirigami.Units.largeSpacing
            uniformCellWidths: true
            Repeater {
                model: section.tools
                delegate: ToolCard {
                    required property string modelData
                    tool: modelData
                    Layout.fillWidth: true
                }
            }
        }
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: !app.system.live
        type: Kirigami.MessageType.Warning
        text: "Plasma doesn't seem to be running, so panel, wallpaper and shortcut tools won't work."
    }

    Section {
        heading: "Favourites"
        tools: app.prefs.favourites.filter(t => app.toolsById[t])
    }
    Section {
        heading: "Good places to start"
        tools: page.suggested
    }
    Section {
        heading: "Recently opened"
        tools: app.prefs.recent.filter(t => app.toolsById[t] && !page.suggested.includes(t) && !app.prefs.favourites.includes(t)).slice(0, 6)
    }
}
