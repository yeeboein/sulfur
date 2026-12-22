import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Page {
    id: page

    property var entries: []

    title: "History"
    subtitle: "Everything Sulfur has changed. Undo one change, or put it all back"
    maximumWidth: Kirigami.Units.gridUnit * 40

    function load() {
        app.ask("history", {}, list => page.entries = list);
    }
    Component.onCompleted: load()
    Connections {
        target: app
        function onRevisionChanged() {
            page.load();
        }
    }

    headerItem: QQC2.Button {
        text: "Put everything back"
        icon.name: "edit-undo-history"
        enabled: !app.busy && page.entries.some(e => !e.undone)
        onClicked: confirm.open()
    }

    Repeater {
        model: page.entries
        delegate: QQC2.Control {
            id: entry
            required property var modelData
            Layout.fillWidth: true
            padding: Kirigami.Units.largeSpacing * 1.5
            Kirigami.Theme.inherit: false
            Kirigami.Theme.colorSet: Kirigami.Theme.View
            background: Rectangle {
                color: Kirigami.Theme.backgroundColor
                radius: Kirigami.Units.cornerRadius * 1.5
                border.width: 1
                border.color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.15)
            }
            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 2
                    opacity: entry.modelData.undone ? 0.5 : 1
                    QQC2.Label {
                        text: entry.modelData.label
                        font.weight: Font.DemiBold
                        font.strikeout: entry.modelData.undone
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                    }
                    QQC2.Label {
                        text: new Date(entry.modelData.time * 1000).toLocaleString(Qt.locale(), Locale.ShortFormat)
                            + (entry.modelData.count === 1 ? " · 1 setting" : " · " + entry.modelData.count + " settings")
                            + (entry.modelData.conflicts.length > 0 ? " · Changed again since: " + entry.modelData.conflicts.join(", ") : "")
                        font: Kirigami.Theme.smallFont
                        opacity: 0.7
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                    }
                }
                QQC2.Button {
                    text: entry.modelData.undone ? "Undone" : "Undo"
                    icon.name: "edit-undo"
                    enabled: !entry.modelData.undone && !app.busy
                    onClicked: app.undo(entry.modelData.id)
                }
            }
        }
    }

    Kirigami.PlaceholderMessage {
        visible: page.entries.length === 0
        Layout.fillWidth: true
        Layout.topMargin: Kirigami.Units.gridUnit * 4
        icon.name: "view-history"
        text: "No changes yet"
        explanation: "Changes you make appear here, ready to undo"
    }

    Kirigami.PromptDialog {
        id: confirm
        title: "Put everything back?"
        subtitle: "Every setting Sulfur has changed goes back to what it was before. Settings you've changed elsewhere since are put back too."
        standardButtons: Kirigami.Dialog.Cancel
        customFooterActions: Kirigami.Action {
            text: "Put everything back"
            icon.name: "edit-undo-history"
            onTriggered: {
                confirm.close();
                app.busy = true;
                app.ask("restoreAll", {}, r => {
                    app.busy = false;
                    app.changed(r, "Everything is back to how it was");
                }, e => {
                    app.busy = false;
                    app.say(e, true);
                });
            }
        }
    }
}
