import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

Page {
    id: page

    readonly property var tool: app.toolsById[app.toolId]
    readonly property bool starred: app.prefs.favourites.includes(app.toolId)
    property var scope: null
    property var current: null
    maximumWidth: Kirigami.Units.gridUnit * 40

    function load() {
        const wanted = app.toolId;
        app.ask("tool", { tool: wanted, scope: scope }, s => {
            if (s.tool === app.toolId) {
                page.current = s;
                page.scope = s.scope;
            }
        });
    }
    /// What an option will be: the waiting choice, or what's set now.
    function valueOf(option) {
        const waiting = app.pending[app.key(app.toolId, option, scope)];
        return waiting ? waiting.value : current?.options[option]?.value ?? "";
    }

    Connections {
        target: app
        function onToolIdChanged() {
            page.current = null;
            page.scope = null;
            page.load();
        }
        function onRevisionChanged() {
            page.load();
        }
    }
    Component.onCompleted: load()

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing * 1.5
        QQC2.ToolButton {
            icon.name: "go-previous"
            text: "Back"
            display: QQC2.AbstractButton.IconOnly
            onClicked: app.back()
        }
        Kirigami.Icon {
            source: page.tool.icon
            Layout.preferredWidth: Kirigami.Units.iconSizes.huge
            Layout.preferredHeight: Kirigami.Units.iconSizes.huge
        }
        ColumnLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing
            Kirigami.Heading {
                text: page.tool.name
                level: 1
                font.weight: Font.DemiBold
                Layout.fillWidth: true
                wrapMode: Text.Wrap
            }
            QQC2.Label {
                text: page.tool.summary
                opacity: 0.7
                Layout.fillWidth: true
                wrapMode: Text.Wrap
            }
        }
        QQC2.ToolButton {
            icon.name: page.starred ? "starred-symbolic" : "non-starred-symbolic"
            text: page.starred ? "Remove from favourites" : "Add to favourites"
            display: QQC2.AbstractButton.IconOnly
            onClicked: app.toggleFavourite(app.toolId)
            QQC2.ToolTip.text: text
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
        }
        QQC2.Button {
            icon.name: "edit-reset"
            text: "Restore defaults"
            enabled: !app.busy && Object.values(page.current?.options ?? {}).some(o => o.set)
            onClicked: {
                app.busy = true;
                app.ask("restoreDefaults", { tool: app.toolId, scope: page.scope }, r => {
                    app.busy = false;
                    app.forget(app.toolId);
                    app.changed(r, "Defaults restored");
                }, e => {
                    app.busy = false;
                    app.say(e, true);
                });
            }
        }
    }

    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: (page.current?.problem ?? "") !== ""
        type: Kirigami.MessageType.Information
        text: page.current?.problem ?? ""
    }
    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: page.tool.risk !== "safe" && !page.current?.problem
        type: page.tool.risk === "danger" ? Kirigami.MessageType.Error : Kirigami.MessageType.Warning
        text: page.tool.warning
    }
    Kirigami.InlineMessage {
        Layout.fillWidth: true
        visible: page.tool.recovery !== "" && !page.current?.problem
        type: Kirigami.MessageType.Information
        icon.source: "help-contents"
        text: "If something goes wrong: " + page.tool.recovery
    }

    QQC2.TabBar {
        visible: (page.current?.scopes.length ?? 0) > 1
        Layout.fillWidth: true
        Repeater {
            model: page.current?.scopes ?? []
            delegate: QQC2.TabButton {
                required property var modelData
                text: modelData.label
                checked: page.scope === modelData.value
                onClicked: {
                    page.scope = modelData.value;
                    page.load();
                }
            }
        }
    }

    Loader {
        id: preview
        Layout.fillWidth: true
        active: page.current !== null && page.tool.preview !== ""
        visible: active
        source: ({
            window: "WindowPreview.qml", panel: "PanelPreview.qml", colors: "ColorsPreview.qml",
            fonts: "FontsPreview.qml", prompt: "PromptPreview.qml"
        })[page.tool.preview] ?? ""
        onLoaded: item.valueOf = Qt.binding(() => (tool, option) => {
            if (tool === app.toolId) {
                return page.valueOf(option);
            }
            return app.pending[app.key(tool, option, null)]?.value ?? app.toolsById[tool].options.find(o => o.id === option).default;
        })
    }

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: rows.implicitHeight
        radius: Kirigami.Units.cornerRadius * 1.5
        Kirigami.Theme.inherit: false
        Kirigami.Theme.colorSet: Kirigami.Theme.View
        color: Kirigami.Theme.backgroundColor
        border.width: 1
        border.color: Kirigami.ColorUtils.linearInterpolation(Kirigami.Theme.backgroundColor, Kirigami.Theme.textColor, 0.15)

        ColumnLayout {
            id: rows
            width: parent.width
            spacing: 0
            Repeater {
                model: page.current ? page.tool.options : []
                delegate: OptionRow {
                    required property var modelData
                    required property int index
                    option: modelData
                    first: index === 0
                    explained: page.current.problem !== "" && info.problem === page.current.problem
                    info: page.current.options[modelData.id]
                    value: page.valueOf(modelData.id)
                    waiting: app.key(app.toolId, modelData.id, page.scope) in app.pending
                    Layout.fillWidth: true
                    onChosen: value => app.choose(app.toolId, modelData.id, page.scope, value, page.current.options[modelData.id].value)
                }
            }
        }
    }

    QQC2.Label {
        visible: page.tool.note !== ""
        text: page.tool.note
        opacity: 0.7
        Layout.fillWidth: true
        wrapMode: Text.Wrap
    }
}
