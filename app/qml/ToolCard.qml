import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

QQC2.AbstractButton {
    id: card

    required property string tool
    readonly property var info: app.toolsById[tool]
    readonly property string problem: app.system.problems[tool] ?? ""
    readonly property bool starred: app.prefs.favourites.includes(tool)

    implicitHeight: Kirigami.Units.gridUnit * 5.5
    padding: Kirigami.Units.largeSpacing * 1.5
    onClicked: app.go("tool", tool)
    Accessible.name: info.name
    Accessible.description: info.summary

    Kirigami.Theme.inherit: false
    Kirigami.Theme.colorSet: Kirigami.Theme.View

    background: Rectangle {
        radius: Kirigami.Units.cornerRadius * 1.5
        color: card.down ? Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.highlightColor, 0.2)
            : card.hovered ? Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.highlightColor, 0.08)
            : Kirigami.Theme.backgroundColor
        border.width: 1
        border.color: card.visualFocus || card.hovered ? Kirigami.Theme.highlightColor
            : Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.15)
        Behavior on color { ColorAnimation { duration: Kirigami.Units.shortDuration } }
        Behavior on border.color { ColorAnimation { duration: Kirigami.Units.shortDuration } }
    }

    contentItem: RowLayout {
        spacing: Kirigami.Units.largeSpacing * 1.5
        opacity: card.problem ? 0.55 : 1

        Kirigami.Icon {
            source: card.info.icon
            Layout.preferredWidth: Kirigami.Units.iconSizes.large
            Layout.preferredHeight: Kirigami.Units.iconSizes.large
        }
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2
            RowLayout {
                Layout.fillWidth: true
                QQC2.Label {
                    text: card.info.name
                    font.weight: Font.DemiBold
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
                Kirigami.Icon {
                    source: "data-warning"
                    visible: card.info.risk !== "safe"
                    Layout.preferredWidth: Kirigami.Units.iconSizes.small
                    Layout.preferredHeight: Kirigami.Units.iconSizes.small
                }
                Kirigami.Icon {
                    source: "lock-symbolic"
                    visible: card.info.root
                    Layout.preferredWidth: Kirigami.Units.iconSizes.small
                    Layout.preferredHeight: Kirigami.Units.iconSizes.small
                }
            }
            QQC2.Label {
                text: card.problem || card.info.summary
                opacity: 0.75
                font: Kirigami.Theme.smallFont
                wrapMode: Text.Wrap
                maximumLineCount: 2
                elide: Text.ElideRight
                Layout.fillWidth: true
                Layout.fillHeight: true
                verticalAlignment: Text.AlignTop
            }
        }
        QQC2.ToolButton {
            icon.name: card.starred ? "starred-symbolic" : "non-starred-symbolic"
            text: card.starred ? "Remove from favourites" : "Add to favourites"
            display: QQC2.AbstractButton.IconOnly
            opacity: card.starred || card.hovered || hovered || visualFocus ? 1 : 0
            onClicked: app.toggleFavourite(card.tool)
            QQC2.ToolTip.text: text
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
        }
    }
}
