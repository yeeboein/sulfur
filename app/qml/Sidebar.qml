import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Rectangle {
    id: sidebar

    Kirigami.Theme.inherit: false
    Kirigami.Theme.colorSet: Kirigami.Theme.View
    color: Kirigami.Theme.backgroundColor

    function focusSearch() {
        search.forceActiveFocus();
        search.selectAll();
    }

    component Entry: QQC2.ItemDelegate {
        id: entry
        property int count: 0
        Layout.fillWidth: true
        contentItem: RowLayout {
            spacing: Kirigami.Units.largeSpacing
            Kirigami.Icon {
                source: entry.icon.name
                Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
            }
            QQC2.Label {
                text: entry.text
                Layout.fillWidth: true
                elide: Text.ElideRight
                color: entry.highlighted || entry.down ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor
            }
            QQC2.Label {
                text: entry.count
                visible: entry.count > 0
                opacity: 0.55
                font: Kirigami.Theme.smallFont
                color: entry.highlighted || entry.down ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.textColor
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Kirigami.Units.smallSpacing
        spacing: Kirigami.Units.smallSpacing

        Kirigami.SearchField {
            id: search
            Layout.fillWidth: true
            Layout.margins: Kirigami.Units.smallSpacing
            placeholderText: "Search " + app.catalog.tools.length + " tools"
            onTextChanged: {
                app.query = text;
                if (text.trim() !== "") {
                    app.trail = [];
                    app.view = "search";
                } else if (app.view === "search") {
                    app.go("home");
                }
            }
        }

        Entry {
            text: "Home"
            icon.name: "go-home"
            highlighted: app.view === "home"
            onClicked: app.go("home")
        }

        QQC2.ScrollView {
            id: scroll
            Layout.fillWidth: true
            Layout.fillHeight: true
            QQC2.ScrollBar.horizontal.policy: QQC2.ScrollBar.AlwaysOff
            contentWidth: availableWidth

            ColumnLayout {
                width: scroll.availableWidth
                spacing: 0
                Repeater {
                    model: app.catalog.categories
                    delegate: Entry {
                        required property var modelData
                        text: modelData.name
                        icon.name: modelData.icon
                        count: app.catalog.tools.filter(t => t.category === modelData.id).length
                        highlighted: (app.view === "category" && app.category === modelData.id)
                            || (app.view === "tool" && app.toolsById[app.toolId].category === modelData.id)
                        onClicked: app.go("category", modelData.id)
                    }
                }
            }
        }

        Kirigami.Separator {
            Layout.fillWidth: true
        }
        Entry {
            text: "Profiles"
            icon.name: "bookmarks"
            highlighted: app.view === "profiles"
            onClicked: app.go("profiles")
        }
        Entry {
            text: "History"
            icon.name: "view-history"
            highlighted: app.view === "history"
            onClicked: app.go("history")
        }
        Entry {
            text: "Settings"
            icon.name: "configure"
            highlighted: app.view === "settings"
            onClicked: app.go("settings")
        }
    }
}
