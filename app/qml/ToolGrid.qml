import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

/// The tools in a category, or matching a search.
Page {
    id: page

    readonly property bool searching: app.view === "search"
    readonly property var category: app.catalog.categories.find(c => c.id === app.category)
    readonly property var tools: searching
        ? app.askNow("search", { query: app.query }) ?? []
        : app.catalog.tools.filter(t => t.category === app.category).map(t => t.id)

    title: searching ? "Results for \"" + app.query.trim() + "\"" : category?.name ?? ""
    subtitle: searching ? "" : category?.summary ?? ""

    GridLayout {
        Layout.fillWidth: true
        columns: Math.max(1, Math.floor(width / (Kirigami.Units.gridUnit * 17)))
        rowSpacing: Kirigami.Units.largeSpacing
        columnSpacing: Kirigami.Units.largeSpacing
        uniformCellWidths: true
        Repeater {
            model: page.tools
            delegate: ToolCard {
                required property string modelData
                tool: modelData
                Layout.fillWidth: true
            }
        }
    }

    Kirigami.PlaceholderMessage {
        visible: page.tools.length === 0
        Layout.fillWidth: true
        Layout.topMargin: Kirigami.Units.gridUnit * 4
        icon.name: "search"
        text: "Nothing found"
        explanation: "Try another word, such as \"panel\", \"font\" or \"battery\""
    }
}
