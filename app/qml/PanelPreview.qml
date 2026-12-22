import QtQuick
import org.kde.kirigami as Kirigami

/// A small screen with a panel on it.
Item {
    id: preview

    property var valueOf: () => ""
    implicitHeight: Kirigami.Units.gridUnit * 12

    readonly property string edge: valueOf("panel-shape", "edge") || "bottom"
    readonly property bool upright: edge === "left" || edge === "right"
    readonly property bool floating: valueOf("panel-shape", "floating") === "true"
    readonly property string hiding: valueOf("panel-visibility", "hiding")
    readonly property real alpha: ({ opaque: 1, translucent: 0.6 })[valueOf("panel-visibility", "opacity")] ?? 0.85

    Rectangle {
        id: screen
        anchors.centerIn: parent
        height: parent.height
        width: height * 16 / 9
        radius: Kirigami.Units.cornerRadius
        clip: true
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.highlightColor, "#000000", 0.35) }
            GradientStop { position: 1; color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.highlightColor, "#ffffff", 0.2) }
        }

        Rectangle {
            id: panel
            readonly property real thickness: Math.max(6, Number(preview.valueOf("panel-shape", "thickness") || 44) * screen.height / 1080)
            readonly property real gap: preview.floating ? 6 : 0
            readonly property real room: (preview.upright ? screen.height : screen.width) - gap * 2
            readonly property real length: ({ fit: room * 0.45, custom: room * 0.7 })[preview.valueOf("panel-shape", "length-mode")] ?? room
            readonly property real offset: gap + (room - length) * (({ left: 0, right: 1 })[preview.valueOf("panel-shape", "align")] ?? 0.5)

            width: preview.upright ? thickness : length
            height: preview.upright ? length : thickness
            x: preview.edge === "left" ? gap : preview.edge === "right" ? screen.width - width - gap : offset
            y: preview.edge === "top" ? gap : preview.edge === "bottom" ? screen.height - height - gap : offset
            radius: preview.floating ? 5 : 0
            color: Qt.alpha(Kirigami.Theme.backgroundColor, preview.alpha)
            opacity: preview.hiding === "autohide" ? 0.35 : 1
            Behavior on x { NumberAnimation { duration: Kirigami.Units.longDuration } }
            Behavior on y { NumberAnimation { duration: Kirigami.Units.longDuration } }
            Behavior on width { NumberAnimation { duration: Kirigami.Units.longDuration } }

            Grid {
                anchors.centerIn: parent
                rows: preview.upright ? -1 : 1
                columns: preview.upright ? 1 : -1
                spacing: 4
                Repeater {
                    model: ["start-here-kde", "system-file-manager", "internet-web-browser", "utilities-terminal"]
                    delegate: Kirigami.Icon {
                        required property string modelData
                        source: modelData
                        width: panel.thickness * 0.7
                        height: width
                    }
                }
            }
        }
    }
}
