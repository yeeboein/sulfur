import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import org.kde.kquickcontrols as KQuickControls

/// Records a shortcut. Extra combinations for the same action are kept.
RowLayout {
    id: field

    property string value
    signal chosen(string value)
    readonly property var all: value === "" ? [] : value.split("; ")

    KQuickControls.KeySequenceItem {
        id: recorder
        showClearButton: true
        multiKeyShortcutsAllowed: false
        checkForConflictsAgainst: 0 // the engine checks when applying
        keySequence: field.all[0] ?? ""
        onCaptureFinished: field.chosen([String(keySequence), ...field.all.slice(1)].filter(k => k !== "").join("; "))
    }
    QQC2.Label {
        visible: field.all.length > 1
        text: "or " + field.all.slice(1).join(", ")
        opacity: 0.7
    }
}
