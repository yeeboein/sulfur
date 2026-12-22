import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

/// Shows exactly what will change, and makes sure risky changes are understood.
Kirigami.Dialog {
    id: dialog

    property var items: []
    readonly property var risky: [...new Set(app.pendingList.map(c => c.tool))].map(t => app.toolsById[t]).filter(t => t.risk !== "safe")
    readonly property bool dangerous: risky.some(t => t.risk === "danger")

    title: "Review changes"
    preferredWidth: Kirigami.Units.gridUnit * 34
    maximumHeight: app.height * 0.85
    padding: Kirigami.Units.largeSpacing * 2

    function start() {
        understood.checked = false;
        app.ask("preview", { changes: app.pendingList }, list => {
            items = list;
            open();
        });
    }

    standardButtons: Kirigami.Dialog.NoButton
    customFooterActions: [
        Kirigami.Action {
            text: "Cancel"
            icon.name: "dialog-cancel"
            onTriggered: dialog.close()
        },
        Kirigami.Action {
            id: apply
            text: "Apply"
            icon.name: "dialog-ok-apply"
            enabled: !dialog.dangerous || understood.checked
            onTriggered: {
                dialog.close();
                app.applyPending();
            }
        }
    ]

    ColumnLayout {
        spacing: Kirigami.Units.largeSpacing

        Shortcut {
            sequences: ["Ctrl+Return", "Ctrl+Enter"]
            enabled: dialog.visible && apply.enabled
            onActivated: apply.trigger()
        }

        Repeater {
            model: dialog.risky
            delegate: Kirigami.InlineMessage {
                required property var modelData
                Layout.fillWidth: true
                visible: true
                type: modelData.risk === "danger" ? Kirigami.MessageType.Error : Kirigami.MessageType.Warning
                text: modelData.name + ": " + modelData.warning
            }
        }

        Repeater {
            model: dialog.items
            delegate: ColumnLayout {
                id: item
                required property var modelData
                Layout.fillWidth: true
                spacing: 2
                RowLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.largeSpacing
                    QQC2.Label {
                        text: item.modelData.tool + ": " + item.modelData.option
                        font.weight: Font.DemiBold
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                    }
                    Kirigami.Icon {
                        source: "lock-symbolic"
                        visible: item.modelData.root
                        Layout.preferredWidth: Kirigami.Units.iconSizes.small
                        Layout.preferredHeight: Kirigami.Units.iconSizes.small
                    }
                }
                QQC2.Label {
                    text: item.modelData.before + "  →  " + item.modelData.after
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                }
                QQC2.Label {
                    text: item.modelData.place
                    font: Kirigami.Theme.smallFont
                    opacity: 0.6
                    Layout.fillWidth: true
                    elide: Text.ElideMiddle
                }
                Kirigami.Separator {
                    Layout.fillWidth: true
                    Layout.topMargin: Kirigami.Units.smallSpacing
                    opacity: 0.5
                }
            }
        }

        QQC2.Label {
            visible: dialog.items.some(i => i.root)
            text: "You'll be asked for your password, because some of these change system files."
            Layout.fillWidth: true
            wrapMode: Text.Wrap
        }
        QQC2.Label {
            text: "Your current settings are backed up first. You can undo this from History."
            opacity: 0.7
            Layout.fillWidth: true
            wrapMode: Text.Wrap
        }
        QQC2.CheckBox {
            id: understood
            visible: dialog.dangerous
            text: "I've read the warning and know how to recover"
            Layout.fillWidth: true
        }
    }
}
