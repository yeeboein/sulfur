import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

/// What the shell prompt will look like.
Rectangle {
    id: preview

    property var valueOf: () => ""
    readonly property string style: valueOf("prompt", "style")
    readonly property string tint: ({ cyan: "#1cdc9a", blue: "#3daee9", green: "#11d116", yellow: "#fdbc4b", red: "#ed1515", magenta: "#9b59b6", white: "#fcfcfc" })[valueOf("prompt", "color")] ?? "#1cdc9a"
    readonly property var on: option => valueOf("prompt", option) === "true"

    implicitHeight: prompt.implicitHeight + Kirigami.Units.gridUnit * 2
    radius: Kirigami.Units.cornerRadius
    color: "#232627"

    Text {
        id: prompt
        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter; margins: Kirigami.Units.gridUnit }
        color: "#fcfcfc"
        font.family: "monospace"
        textFormat: Text.RichText
        text: preview.style === "off" || preview.style === "" ? "Your own prompt stays as it is"
            : (preview.on("time") ? "<font color='#7f8c8d'>14:05</font> " : "")
            + (preview.on("user") ? "<b><font color='#11d116'>me@computer</font></b> " : "")
            + "<b><font color='" + preview.tint + "'>" + (preview.style === "minimal" ? "project" : "~/code/project") + "</font></b>"
            + (preview.on("git") ? " <font color='#7f8c8d'>main</font>" : "")
            + (preview.style === "two-line" ? "<br>" : " ")
            + "<b><font color='" + preview.tint + "'>" + preview.valueOf("prompt", "symbol").replace("<", "&lt;").replace(">", "&gt;") + "</font></b> ls"
    }
}
