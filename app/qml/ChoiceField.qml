import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

/// A drop-down that keeps showing the current value even when it isn't in the list.
QQC2.ComboBox {
    id: field

    property var choices: []
    property string value
    signal chosen(string value)

    implicitWidth: Kirigami.Units.gridUnit * 14
    model: choices
    textRole: "label"
    valueRole: "value"
    currentIndex: choices.findIndex(c => c.value === value)
    displayText: currentIndex >= 0 ? choices[currentIndex].label : value || "Not set"
    onActivated: index => chosen(choices[index].value)
    // Picking an entry breaks the binding above, so put it back.
    onValueChanged: currentIndex = Qt.binding(() => choices.findIndex(c => c.value === value))
}
