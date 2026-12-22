import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

/// The same words in each chosen font.
ColumnLayout {
    id: preview

    property var valueOf: () => ""
    spacing: Kirigami.Units.smallSpacing

    Repeater {
        model: [["title", "Window title"], ["general", "The quick brown fox jumps over the lazy dog"], ["menu", "File   Edit   View   Help"],
            ["fixed", "let answer = 42; // fixed width"], ["small", "Small print, 0123456789"]]
        delegate: QQC2.Label {
            required property var modelData
            readonly property var parts: preview.valueOf("fonts", modelData[0]).split(",")
            text: modelData[1]
            font.family: parts[0]
            font.pointSize: Math.max(4, Number(parts[1]) || 10)
            font.weight: Math.max(100, Number(parts[4]) || 400)
            Layout.fillWidth: true
            elide: Text.ElideRight
        }
    }
}
