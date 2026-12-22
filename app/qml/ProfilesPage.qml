import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami

Page {
    id: page

    property var profiles: []
    property string selected: ""
    property var plan: ({ count: 0, skipped: [], commands: [] })

    title: "Profiles"
    subtitle: "Save how things look now, switch between setups and share them as a file"
    maximumWidth: Kirigami.Units.gridUnit * 40

    function load() {
        app.ask("profiles", {}, list => page.profiles = list);
    }
    function look(name) {
        selected = name;
        app.ask("planProfile", { name: name, commands: false }, p => {
            page.plan = p;
            allow.checked = false;
            switcher.open();
        });
    }
    Component.onCompleted: load()

    headerItem: [
        QQC2.Button {
            text: "Import"
            icon.name: "document-import"
            onClicked: importDialog.open()
        },
        QQC2.Button {
            text: "Save current setup"
            icon.name: "document-save"
            highlighted: true
            onClicked: saver.open()
        }
    ]

    Repeater {
        model: page.profiles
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
                    QQC2.Label {
                        text: entry.modelData.name
                        font.weight: Font.DemiBold
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                    }
                    QQC2.Label {
                        text: [entry.modelData.description,
                            entry.modelData.categories.map(c => app.catalog.categories.find(k => k.id === c)?.name ?? c).join(", ")].filter(s => s).join("\n")
                        font: Kirigami.Theme.smallFont
                        opacity: 0.7
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                    }
                }
                QQC2.Button {
                    text: "Switch"
                    icon.name: "dialog-ok-apply"
                    enabled: !app.busy
                    onClicked: page.look(entry.modelData.name)
                }
                QQC2.ToolButton {
                    icon.name: "document-export"
                    text: "Export"
                    display: QQC2.AbstractButton.IconOnly
                    onClicked: {
                        page.selected = entry.modelData.name;
                        exportDialog.open();
                    }
                    QQC2.ToolTip.text: text
                    QQC2.ToolTip.visible: hovered
                }
                QQC2.ToolButton {
                    icon.name: "edit-delete"
                    text: "Delete"
                    display: QQC2.AbstractButton.IconOnly
                    onClicked: {
                        page.selected = entry.modelData.name;
                        remover.open();
                    }
                    QQC2.ToolTip.text: text
                    QQC2.ToolTip.visible: hovered
                }
            }
        }
    }

    Kirigami.PlaceholderMessage {
        visible: page.profiles.length === 0
        Layout.fillWidth: true
        Layout.topMargin: Kirigami.Units.gridUnit * 4
        icon.name: "bookmarks"
        text: "No profiles yet"
        explanation: "Save your current setup to come back to it any time"
    }

    Kirigami.Dialog {
        id: saver
        title: "Save current setup"
        preferredWidth: Kirigami.Units.gridUnit * 24
        padding: Kirigami.Units.largeSpacing * 2
        standardButtons: Kirigami.Dialog.NoButton
        property var chosen: ["looks", "windows", "effects", "panels", "desktop"]
        customFooterActions: Kirigami.Action {
            text: "Save"
            icon.name: "document-save"
            enabled: nameField.text.trim() !== "" && saver.chosen.length > 0
            onTriggered: {
                app.busy = true;
                app.ask("saveProfile", { name: nameField.text, description: descriptionField.text, categories: saver.chosen }, () => {
                    app.busy = false;
                    app.say("Saved " + nameField.text);
                    nameField.clear();
                    descriptionField.clear();
                    page.load();
                }, e => {
                    app.busy = false;
                    app.say(e, true);
                });
                saver.close();
            }
        }
        ColumnLayout {
            spacing: Kirigami.Units.largeSpacing
            QQC2.TextField {
                id: nameField
                placeholderText: "Name"
                Layout.fillWidth: true
            }
            QQC2.TextField {
                id: descriptionField
                placeholderText: "Description (optional)"
                Layout.fillWidth: true
            }
            QQC2.Label {
                text: "Include"
                font.weight: Font.DemiBold
            }
            GridLayout {
                columns: 2
                Repeater {
                    // Boot settings always belong to the computer, never to a profile.
                    model: app.catalog.categories.filter(c => app.catalog.tools.some(t => t.category === c.id && !t.root))
                    delegate: QQC2.CheckBox {
                        required property var modelData
                        text: modelData.name
                        checked: saver.chosen.includes(modelData.id)
                        onToggled: saver.chosen = checked ? [...saver.chosen, modelData.id] : saver.chosen.filter(c => c !== modelData.id)
                    }
                }
            }
            QQC2.Label {
                text: "Settings that need admin rights aren't saved in profiles."
                font: Kirigami.Theme.smallFont
                opacity: 0.7
                Layout.fillWidth: true
                wrapMode: Text.Wrap
            }
        }
    }

    Kirigami.Dialog {
        id: switcher
        title: "Switch to " + page.selected + "?"
        preferredWidth: Kirigami.Units.gridUnit * 28
        padding: Kirigami.Units.largeSpacing * 2
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: Kirigami.Action {
            text: "Switch"
            icon.name: "dialog-ok-apply"
            enabled: page.plan.count > 0 || allow.checked
            onTriggered: {
                switcher.close();
                app.busy = true;
                app.ask("switchProfile", { name: page.selected, commands: allow.checked }, r => {
                    app.busy = false;
                    app.changed(r, "Switched to " + page.selected);
                }, e => {
                    app.busy = false;
                    app.say(e, true);
                });
            }
        }
        ColumnLayout {
            spacing: Kirigami.Units.largeSpacing
            QQC2.Label {
                text: page.plan.count === 0 ? "This already matches your setup."
                    : page.plan.count === 1 ? "1 setting will change. You can undo it from History."
                    : page.plan.count + " settings will change. You can undo them all at once from History."
                Layout.fillWidth: true
                wrapMode: Text.Wrap
            }
            QQC2.CheckBox {
                id: allow
                visible: page.plan.commands.length > 0
                text: "Also use these commands, which run on your computer:\n" + page.plan.commands.join("\n")
                Layout.fillWidth: true
            }
            QQC2.Label {
                visible: page.plan.skipped.length > 0
                text: "Not included:\n" + page.plan.skipped.join("\n")
                opacity: 0.7
                Layout.fillWidth: true
                wrapMode: Text.Wrap
            }
        }
    }

    Kirigami.PromptDialog {
        id: remover
        title: "Delete " + page.selected + "?"
        subtitle: "Your current settings stay as they are, but the saved profile can't be brought back."
        standardButtons: Kirigami.Dialog.Cancel
        customFooterActions: Kirigami.Action {
            text: "Delete"
            icon.name: "edit-delete"
            onTriggered: {
                remover.close();
                app.ask("deleteProfile", { name: page.selected }, () => page.load());
            }
        }
    }

    FileDialog {
        id: importDialog
        title: "Import a profile"
        nameFilters: ["Sulfur profiles (*.sulfur *.json)"]
        onAccepted: app.ask("importProfile", { path: decodeURIComponent(String(selectedFile)) }, name => {
            page.load();
            page.look(name);
        })
    }
    FileDialog {
        id: exportDialog
        title: "Export " + page.selected
        fileMode: FileDialog.SaveFile
        defaultSuffix: "sulfur"
        nameFilters: ["Sulfur profiles (*.sulfur)"]
        onAccepted: app.ask("exportProfile", { name: page.selected, path: decodeURIComponent(String(selectedFile)) }, () => app.say("Exported " + page.selected))
    }
}
