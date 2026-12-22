import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

/// A mock window painted with the chosen scheme's own colours.
Item {
    id: preview

    property var valueOf: () => ""
    readonly property string scheme: valueOf("color-scheme", "scheme")
    // Window, text, accent, view, button, title bar.
    readonly property var colors: (scheme !== "" ? app.askNow("schemeColors", { name: scheme }) : null) ?? ["#eff0f1", "#232629", "#3daee9", "#ffffff", "#fcfcfc", "#dee0e2"]
    implicitHeight: Kirigami.Units.gridUnit * 10

    Rectangle {
        anchors.centerIn: parent
        height: parent.height
        width: Math.min(parent.width, Kirigami.Units.gridUnit * 24)
        radius: Kirigami.Units.cornerRadius
        color: preview.colors[0]
        border.width: 1
        border.color: Qt.alpha(preview.colors[1], 0.3)
        clip: true

        ColumnLayout {
            anchors.fill: parent
            anchors.margins: 1
            spacing: 0
            Rectangle {
                color: preview.colors[5]
                Layout.fillWidth: true
                Layout.preferredHeight: Kirigami.Units.gridUnit * 2
                Text {
                    anchors.centerIn: parent
                    text: preview.scheme
                    color: preview.colors[1]
                }
            }
            Rectangle {
                color: preview.colors[3]
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.margins: Kirigami.Units.largeSpacing
                radius: 4
                Column {
                    anchors { fill: parent; margins: Kirigami.Units.smallSpacing }
                    spacing: 2
                    Repeater {
                        model: ["Some text", "Selected text", "More text"]
                        delegate: Rectangle {
                            required property string modelData
                            required property int index
                            width: parent.width
                            height: Kirigami.Units.gridUnit * 1.4
                            radius: 3
                            color: index === 1 ? preview.colors[2] : "transparent"
                            Text {
                                anchors { left: parent.left; leftMargin: 8; verticalCenter: parent.verticalCenter }
                                text: parent.modelData
                                color: parent.index === 1 ? "white" : preview.colors[1]
                            }
                        }
                    }
                }
            }
            Rectangle {
                Layout.alignment: Qt.AlignRight
                Layout.margins: Kirigami.Units.largeSpacing
                Layout.topMargin: 0
                implicitWidth: Kirigami.Units.gridUnit * 5
                implicitHeight: Kirigami.Units.gridUnit * 1.6
                radius: 4
                color: preview.colors[4]
                border.color: preview.colors[2]
                Text {
                    anchors.centerIn: parent
                    text: "Button"
                    color: preview.colors[1]
                }
            }
        }
    }
}
