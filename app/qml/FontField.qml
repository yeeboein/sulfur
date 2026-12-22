import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

/// Edits a font in the form KDE stores it: "Family,size,-1,5,weight,italic,…".
RowLayout {
    id: field

    property string value
    property string source
    signal chosen(string value)

    readonly property var parts: value.split(",")
    readonly property bool bold: Number(parts[4] ?? 400) >= 600

    function emit(family, size, bold) {
        const p = parts.length >= 10 ? [...parts] : [family, size, "-1", "5", "400", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "1"];
        if (family !== parts[0] || bold !== field.bold) {
            // A named style such as "Bold Condensed" would override the new choice.
            p.length = Math.min(p.length, 16);
        }
        p[0] = family;
        p[1] = size;
        p[4] = bold === field.bold ? p[4] : bold ? "700" : "400";
        chosen(p.join(","));
    }

    ChoiceField {
        id: family
        implicitWidth: Kirigami.Units.gridUnit * 10
        value: field.parts[0]
        onChosen: value => field.emit(value, field.parts[1], field.bold)
        Component.onCompleted: app.ask("choices", { source: field.source }, list => family.choices = list)
    }
    QQC2.SpinBox {
        from: 4
        to: 96
        value: Number(field.parts[1])
        onValueModified: field.emit(field.parts[0], String(value), field.bold)
    }
    QQC2.ToolButton {
        icon.name: "format-text-bold"
        text: "Bold"
        display: QQC2.AbstractButton.IconOnly
        checkable: true
        checked: field.bold
        onToggled: field.emit(field.parts[0], field.parts[1], checked)
    }
}
