import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Page {
    title: "Settings"
    maximumWidth: Kirigami.Units.gridUnit * 40

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing
        Kirigami.Heading {
            text: "Sulfur's appearance"
            level: 3
        }
        Repeater {
            model: [
                { id: "", name: "Follow my desktop" },
                { id: "light", name: "Light" },
                { id: "dark", name: "Dark" },
            ]
            delegate: QQC2.RadioButton {
                required property var modelData
                text: modelData.name
                checked: app.prefs.theme === modelData.id
                onToggled: app.setTheme(modelData.id)
            }
        }
        QQC2.Label {
            text: "This only changes Sulfur. To change your whole desktop, use the Global theme tool."
            font: Kirigami.Theme.smallFont
            opacity: 0.7
            Layout.fillWidth: true
            wrapMode: Text.Wrap
        }
    }

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing
        Kirigami.Heading {
            text: "Backups"
            level: 3
        }
        QQC2.Label {
            text: "Files are copied to ~/.local/share/sulfur/backups before each change, and system files to /var/lib/sulfur/backups."
            Layout.fillWidth: true
            wrapMode: Text.Wrap
        }
    }

    ColumnLayout {
        spacing: Kirigami.Units.smallSpacing
        Kirigami.Heading {
            text: "About"
            level: 3
        }
        QQC2.Label {
            text: "Sulfur " + (app.system.version ?? "") + ", with " + app.catalog.tools.length + " tools"
                + "\nPlasma " + (app.system.plasma ?? "not found") + (app.system.session ? " on " + (app.system.session === "x11" ? "X11" : "Wayland") : "")
        }
        Kirigami.UrlButton {
            text: "Source code and help"
            url: "https://github.com/yeeboein/sulfur"
        }
    }
}
