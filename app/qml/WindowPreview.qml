import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

/// A pretend Breeze window that follows the title bar, button and shadow options.
Item {
    id: preview

    property var valueOf: () => ""
    implicitHeight: Kirigami.Units.gridUnit * 11

    readonly property int buttonSize: ({ ButtonTiny: 12, ButtonSmall: 15, ButtonDefault: 18, ButtonLarge: 22, ButtonVeryLarge: 28 })[valueOf("breeze-titlebar", "button-size")] ?? 18
    readonly property string align: valueOf("breeze-titlebar", "align")
    readonly property int shadowSize: ({ ShadowNone: 0, ShadowSmall: 10, ShadowMedium: 18, ShadowLarge: 28, ShadowVeryLarge: 40 })[valueOf("window-shadows", "size")] ?? 28
    readonly property color shadowColor: valueOf("window-shadows", "color") || "#000000"
    readonly property int border: valueOf("window-decoration", "border-auto") === "true" ? 0
        : ({ None: 0, NoSides: 0, Tiny: 1, Normal: 3, Large: 5, VeryLarge: 8, Huge: 12, VeryHuge: 16, Oversized: 22 })[valueOf("window-decoration", "border")] ?? 0

    component Buttons: Row {
        id: buttons
        property string spec
        spacing: 5
        Repeater {
            model: buttons.spec.split("")
            delegate: Rectangle {
                required property string modelData
                readonly property bool isClose: modelData === "X"
                width: modelData === "_" ? preview.buttonSize / 2 : preview.buttonSize
                height: preview.buttonSize
                radius: height / 2
                color: isClose && preview.valueOf("breeze-titlebar", "close-circle") === "true" ? Kirigami.Theme.textColor : "transparent"
                Kirigami.Icon {
                    anchors.fill: parent
                    anchors.margins: 2
                    visible: parent.modelData !== "_"
                    isMask: true
                    color: parent.color.a > 0 ? Kirigami.Theme.backgroundColor : Kirigami.Theme.textColor
                    source: ({
                        M: "application-menu-symbolic", S: "window-pin", H: "help-contextual", I: "window-minimize", A: "window-maximize",
                        X: "window-close", F: "window-keep-above", B: "window-keep-below", L: "window-shade", N: "application-menu", E: "view-hidden"
                    })[parent.modelData] ?? "window-close"
                }
            }
        }
    }

    Kirigami.ShadowedRectangle {
        id: frame
        anchors.centerIn: parent
        width: Math.min(parent.width - Kirigami.Units.gridUnit * 5, Kirigami.Units.gridUnit * 24)
        height: parent.height - Kirigami.Units.gridUnit * 3
        Kirigami.Theme.inherit: false
        Kirigami.Theme.colorSet: Kirigami.Theme.Header
        color: Kirigami.Theme.backgroundColor
        corners.topLeftRadius: 6
        corners.topRightRadius: 6
        corners.bottomLeftRadius: preview.valueOf("breeze-titlebar", "rounded") === "true" ? 6 : 0
        corners.bottomRightRadius: corners.bottomLeftRadius
        border.width: preview.valueOf("breeze-titlebar", "outline") === "true" ? 1 : 0
        border.color: Qt.alpha(Kirigami.Theme.textColor, 0.25)
        shadow.size: preview.shadowSize
        shadow.yOffset: preview.shadowSize / 5
        shadow.color: Qt.alpha(preview.shadowColor, 0.7 * Number(preview.valueOf("window-shadows", "strength") || 255) / 255)

        Item {
            id: titlebar
            width: parent.width
            height: preview.buttonSize + 14
            Rectangle {
                anchors.fill: parent
                radius: 6
                visible: preview.valueOf("breeze-titlebar", "gradient") === "true"
                gradient: Gradient {
                    GradientStop { position: 0; color: Qt.rgba(1, 1, 1, 0.18) }
                    GradientStop { position: 1; color: "transparent" }
                }
            }
            Buttons {
                id: left
                spec: preview.valueOf("titlebar-buttons", "left")
                anchors { left: parent.left; leftMargin: 8; verticalCenter: parent.verticalCenter }
            }
            Buttons {
                id: right
                spec: preview.valueOf("titlebar-buttons", "right")
                anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
            }
            QQC2.Label {
                readonly property bool full: preview.align === "AlignCenterFullWidth"
                text: "Window title"
                anchors.verticalCenter: parent.verticalCenter
                x: full ? 0 : left.x + left.width + 8
                width: full ? parent.width : right.x - x - 8
                horizontalAlignment: preview.align === "AlignLeft" ? Text.AlignLeft : preview.align === "AlignRight" ? Text.AlignRight : Text.AlignHCenter
            }
        }
        Rectangle {
            Kirigami.Theme.inherit: false
            Kirigami.Theme.colorSet: Kirigami.Theme.View
            color: Kirigami.Theme.backgroundColor
            anchors { left: parent.left; right: parent.right; top: titlebar.bottom; bottom: parent.bottom; margins: Math.max(1, preview.border); topMargin: 0 }
            bottomLeftRadius: frame.corners.bottomLeftRadius
            bottomRightRadius: frame.corners.bottomLeftRadius
        }
    }
}
