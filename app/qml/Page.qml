import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

/// A scrolling page with a heading and a centred column of content.
QQC2.ScrollView {
    id: page

    property string title
    property string subtitle
    property real maximumWidth: Kirigami.Units.gridUnit * 52
    default property alias content: column.data
    property alias headerItem: header.data

    contentWidth: availableWidth
    QQC2.ScrollBar.horizontal.policy: QQC2.ScrollBar.AlwaysOff

    Flickable {
        contentHeight: column.implicitHeight + Kirigami.Units.gridUnit * 3
        clip: true

        ColumnLayout {
            id: column
            x: Math.max(Kirigami.Units.gridUnit * 1.5, (page.availableWidth - width) / 2)
            y: Kirigami.Units.gridUnit * 1.5
            width: Math.min(page.maximumWidth, page.availableWidth - Kirigami.Units.gridUnit * 3)
            spacing: Kirigami.Units.largeSpacing * 2

            RowLayout {
                visible: page.title !== ""
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing
                    Kirigami.Heading {
                        text: page.title
                        level: 1
                        font.weight: Font.DemiBold
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                    }
                    QQC2.Label {
                        text: page.subtitle
                        visible: text !== ""
                        opacity: 0.7
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                    }
                }
                RowLayout {
                    id: header
                }
            }
        }
    }
}
