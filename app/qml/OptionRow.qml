import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami

/// One option: its label, and a control that suits its kind.
QQC2.Control {
    id: row

    property var option
    property var info
    property string value
    property bool waiting: false
    property bool first: false
    /// Already explained at the top of the page.
    property bool explained: false
    readonly property bool usable: !info.problem
    signal chosen(string value)

    padding: Kirigami.Units.largeSpacing
    leftPadding: Kirigami.Units.largeSpacing * 2
    rightPadding: leftPadding

    background: Item {
        Kirigami.Separator {
            visible: !row.first
            anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: row.leftPadding; rightMargin: row.rightPadding }
            opacity: 0.6
        }
        Rectangle {
            visible: row.waiting
            width: 3
            radius: 1.5
            anchors { left: parent.left; top: parent.top; bottom: parent.bottom; margins: Kirigami.Units.smallSpacing }
            color: Kirigami.Theme.highlightColor
        }
    }

    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing * 2
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2
            QQC2.Label {
                text: row.option.label
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                opacity: row.usable ? 1 : 0.6
            }
            QQC2.Label {
                text: (row.explained ? "" : row.info.problem) || row.option.help
                visible: text !== ""
                font: Kirigami.Theme.smallFont
                opacity: 0.65
                Layout.fillWidth: true
                wrapMode: Text.Wrap
            }
        }
        Loader {
            id: control
            enabled: row.usable
            Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
            Layout.maximumWidth: row.width * 0.6
            sourceComponent: ({
                bool: toggleEditor, int: numberEditor, float: numberEditor, enum: choiceEditor, color: colorEditor, font: fontEditor,
                text: textEditor, path: pathEditor, dynamic: dynamicEditor, keys: keysEditor, action: actionEditor
            })[row.option.kind]
        }
    }

    Component {
        id: toggleEditor
        QQC2.Switch {
            checked: row.value === "true"
            Accessible.name: row.option.label
            onToggled: row.chosen(checked ? "true" : "false")
        }
    }

    Component {
        id: numberEditor
        RowLayout {
            id: numberRow
            readonly property real step: row.option.step ?? (row.option.kind === "int" ? 1 : 0.1)
            readonly property bool sliding: (row.option.max - row.option.min) / step <= 400
            // Steps start from a round number, so 1000–6500 in hundreds stays tidy.
            readonly property int decimals: row.option.kind === "int" ? 0 : step < 0.1 ? (step * 100 % 1 ? 3 : 2) : 1
            function tidy(n) {
                return String(Number(n.toFixed(decimals)));
            }
            spacing: Kirigami.Units.smallSpacing
            QQC2.Slider {
                visible: numberRow.sliding
                from: row.option.min
                to: row.option.max
                // No stepSize: the desktop style would draw a tick for each one.
                value: Number(row.value)
                Layout.preferredWidth: Kirigami.Units.gridUnit * 9
                Accessible.name: row.option.label
                onMoved: row.chosen(numberRow.tidy(Math.min(to, from + Math.round((value - from) / numberRow.step) * numberRow.step)))
            }
            QQC2.TextField {
                id: field
                Layout.preferredWidth: Kirigami.Units.gridUnit * (numberRow.sliding ? 4 : 6)
                horizontalAlignment: Text.AlignRight
                text: row.value
                inputMethodHints: Qt.ImhFormattedNumbersOnly
                Accessible.name: row.option.label
                Binding on text { value: row.value; when: !field.activeFocus; restoreMode: Binding.RestoreNone }
                onEditingFinished: {
                    const n = Number(text.replace(",", "."));
                    if (text.trim() === "" || Number.isNaN(n)) {
                        text = row.value;
                    } else {
                        text = numberRow.tidy(Math.min(row.option.max, Math.max(row.option.min, n)));
                        row.chosen(text);
                    }
                }
            }
            QQC2.Label {
                text: row.option.unit
                visible: text !== ""
                opacity: 0.7
            }
        }
    }

    Component {
        id: choiceEditor
        ChoiceField {
            choices: row.option.choices
            value: row.value
            Accessible.name: row.option.label
            onChosen: value => row.chosen(value)
        }
    }

    Component {
        id: dynamicEditor
        ChoiceField {
            id: dynamicField
            value: row.value
            Accessible.name: row.option.label
            onChosen: value => row.chosen(value)
            Component.onCompleted: app.ask("choices", { source: row.option.source }, list => dynamicField.choices = list)
        }
    }

    Component {
        id: colorEditor
        QQC2.Button {
            id: colorButton
            text: row.value
            Accessible.name: row.option.label
            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing
                Rectangle {
                    color: row.value === "" ? "transparent" : row.value.length === 9 ? "#" + row.value.slice(7) + row.value.slice(1, 7) : row.value
                    radius: height / 2
                    border.width: 1
                    border.color: Qt.alpha(Kirigami.Theme.textColor, 0.3)
                    Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                    Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                }
                QQC2.Label {
                    text: colorButton.text
                    font.family: "monospace"
                }
            }
            onClicked: colorDialog.open()
            ColorDialog {
                id: colorDialog
                selectedColor: row.value.slice(0, 7) || "#000000"
                onAccepted: row.chosen(String(selectedColor).slice(-6).replace(/^/, "#"))
            }
        }
    }

    Component {
        id: fontEditor
        FontField {
            value: row.value
            source: row.option.source
            onChosen: value => row.chosen(value)
        }
    }

    Component {
        id: textEditor
        QQC2.TextField {
            id: textField
            implicitWidth: Kirigami.Units.gridUnit * 14
            Accessible.name: row.option.label
            Binding on text { value: row.value; when: !textField.activeFocus; restoreMode: Binding.RestoreNone }
            onEditingFinished: row.chosen(text)
        }
    }

    Component {
        id: pathEditor
        RowLayout {
            QQC2.TextField {
                id: pathField
                Layout.preferredWidth: Kirigami.Units.gridUnit * 12
                Accessible.name: row.option.label
                Binding on text { value: row.value; when: !pathField.activeFocus; restoreMode: Binding.RestoreNone }
                onEditingFinished: row.chosen(text)
            }
            QQC2.Button {
                icon.name: "document-open"
                text: "Browse"
                display: QQC2.AbstractButton.IconOnly
                onClicked: row.option.id === "folder" ? folderDialog.open() : fileDialog.open()
            }
            FileDialog {
                id: fileDialog
                nameFilters: ["Pictures (*.png *.jpg *.jpeg *.webp *.avif *.jxl *.svg *.tga)", "All files (*)"]
                onAccepted: row.chosen(decodeURIComponent(String(selectedFile)).replace("file://", ""))
            }
            FolderDialog {
                id: folderDialog
                onAccepted: row.chosen(decodeURIComponent(String(selectedFolder)).replace("file://", ""))
            }
        }
    }

    Component {
        id: keysEditor
        KeysField {
            value: row.value
            onChosen: value => row.chosen(value)
        }
    }

    Component {
        id: actionEditor
        QQC2.Button {
            text: "Run"
            icon.name: "system-run"
            enabled: !app.busy
            Accessible.name: row.option.label
            onClicked: {
                app.busy = true;
                app.ask("runAction", { tool: app.toolId, option: row.option.id }, message => {
                    app.busy = false;
                    app.say(message || "Done");
                }, error => {
                    app.busy = false;
                    app.say(error, true);
                });
            }
        }
    }
}
