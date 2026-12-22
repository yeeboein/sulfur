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
    // Not from currentIndex, which the list resets to 0 whenever it's filled in.
    displayText: choices.find(c => c.value === value)?.label ?? (value || "Not set")
    onActivated: index => chosen(choices[index].value)
    function sync() {
        currentIndex = choices.findIndex(c => c.value === value);
    }
    onValueChanged: Qt.callLater(sync)
    onChoicesChanged: Qt.callLater(sync)
    Component.onCompleted: sync()
}
