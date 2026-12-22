import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.yeeboein.sulfur

Kirigami.AbstractApplicationWindow {
    id: app

    title: "Sulfur"
    width: Kirigami.Units.gridUnit * 62
    height: Kirigami.Units.gridUnit * 42
    minimumWidth: Kirigami.Units.gridUnit * 34
    minimumHeight: Kirigami.Units.gridUnit * 24

    // ---- Talking to the engine ----

    readonly property Backend backend: Backend {
        onReplied: (id, ok, json) => {
            const waiting = app.callbacks[id];
            delete app.callbacks[id];
            if (!waiting) {
                return;
            }
            if (ok) {
                waiting.done(JSON.parse(json));
            } else if (waiting.failed) {
                waiting.failed(json);
            } else {
                app.say(json, true);
            }
        }
    }
    property var callbacks: ({})
    property int nextRequest: 1

    function ask(method, args, done, failed) {
        const id = nextRequest++;
        callbacks[id] = { done: done ?? (() => {}), failed: failed };
        backend.request(id, method, JSON.stringify(args));
    }
    function askNow(method, args) {
        const text = backend.now(method, JSON.stringify(args));
        return text === "" ? null : JSON.parse(text);
    }

    // ---- State shared by the pages ----

    readonly property var catalog: askNow("catalog", {})
    readonly property var toolsById: catalog.tools.reduce((all, t) => {
        all[t.id] = t;
        return all;
    }, {})
    property var prefs: askNow("prefs", {})
    property var system: ({ problems: {}, live: true })
    /// Changes chosen but not applied yet, by "tool/option/scope".
    property var pending: ({})
    readonly property var pendingList: Object.values(pending)
    property bool busy: false
    /// Goes up whenever settings change, so open pages reload.
    property int revision: 0

    /// "home", "category", "search", "tool", "profiles", "history" or "settings"
    property string view: "home"
    property string category: ""
    property string toolId: ""
    property string query: ""
    property var trail: []

    readonly property bool wide: width > Kirigami.Units.gridUnit * 48

    function go(view, detail) {
        if (view === "tool") {
            trail = [...trail, { view: app.view, category: app.category }];
            toolId = detail;
            prefs = askNow("visited", { tool: detail }) ?? prefs;
        } else {
            trail = [];
            category = view === "category" ? detail : "";
        }
        app.view = view;
    }
    function back() {
        const last = trail[trail.length - 1] ?? { view: "home", category: "" };
        trail = trail.slice(0, -1);
        category = last.category;
        view = last.view;
    }
    function key(tool, option, scope) {
        return tool + "/" + option + "/" + (scope ?? "");
    }
    /// Remembers a choice, or forgets it if it matches what's already set.
    function choose(tool, option, scope, value, current) {
        const next = Object.assign({}, pending);
        const k = key(tool, option, scope);
        if (value === current) {
            delete next[k];
        } else {
            next[k] = { tool: tool, option: option, scope: scope, value: value };
        }
        pending = next;
    }
    function forget(tool) {
        const next = {};
        for (const k in pending) {
            if (pending[k].tool !== tool) {
                next[k] = pending[k];
            }
        }
        pending = next;
    }
    function applyPending() {
        const changes = pendingList;
        const names = [...new Set(changes.map(c => toolsById[c.tool].name))];
        busy = true;
        ask("apply", { changes: changes, label: names.join(", ") }, result => {
            busy = false;
            pending = {};
            changed(result, names.length === 1 ? names[0] + " updated" : names.length + " tools updated");
        }, error => {
            busy = false;
            say(error, true);
        });
    }
    /// After anything that changed settings.
    function changed(result, message) {
        revision++;
        const notes = result?.notes ?? [];
        say([message, ...notes].join(". "), false, result?.id ?? null);
    }
    function undo(id) {
        busy = true;
        ask("undo", { id: id }, result => {
            busy = false;
            changed(result, "Undone");
        }, error => {
            busy = false;
            say(error, true);
        });
    }
    function runAction(tool, option) {
        busy = true;
        ask("runAction", { tool: tool, option: option }, message => {
            busy = false;
            say(message || "Done");
        }, error => {
            busy = false;
            say(error, true);
        });
    }
    /// For actions that delete something undo can't bring back.
    function confirmAction(tool, option) {
        confirmation.tool = tool;
        confirmation.option = option;
        confirmation.open();
    }
    function toggleFavourite(tool) {
        prefs = askNow("favourite", { tool: tool }) ?? prefs;
    }
    function setTheme(theme) {
        prefs = askNow("theme", { theme: theme }) ?? prefs;
        backend.setTheme(["light", "dark"].indexOf(theme) + 1);
    }
    function say(text, isError, undoId) {
        toast.text = text;
        toast.isError = isError ?? false;
        toast.undoId = undoId ?? null;
        toast.open = true;
        toastTimer.interval = isError ? 12000 : 7000;
        toastTimer.restart();
    }

    Component.onCompleted: {
        backend.setTheme(["light", "dark"].indexOf(prefs.theme) + 1);
        ask("system", {}, s => app.system = s);
        // `sulfur <tool>` opens straight at that tool. `sulfur <tool>/<option>=<value>` also fills in a
        // change, but only the person using it can apply it.
        const [, wanted, option, value] = (Qt.application.arguments[1] ?? "").match(/^([^/]*)(?:\/([^=]*)=(.*))?$/) ?? [];
        if (toolsById[wanted]?.options.some(o => o.id === option) && !toolsById[wanted].scope) {
            choose(wanted, option, null, value, null);
        }
        if (wanted && toolsById[wanted]) {
            go("tool", wanted);
        } else if (wanted && catalog.categories.some(c => c.id === wanted)) {
            go("category", wanted);
        } else if (["profiles", "history", "settings"].includes(wanted)) {
            go(wanted);
        }
    }

    Shortcut {
        sequences: [StandardKey.Find]
        onActivated: sidebar.focusSearch()
    }
    Shortcut {
        sequences: [StandardKey.Back, "Escape"]
        enabled: app.view === "tool" && !review.visible
        onActivated: app.back()
    }

    Shortcut {
        sequences: ["Ctrl+Return", "Ctrl+Enter"]
        enabled: app.pendingList.length > 0 && !app.busy && !review.visible
        onActivated: review.start()
    }
    Shortcut {
        sequences: [StandardKey.Undo]
        enabled: toast.open && toast.undoId !== null && !app.busy
        onActivated: {
            toast.open = false;
            app.undo(toast.undoId);
        }
    }

    // ---- Layout ----

    RowLayout {
        anchors.fill: parent
        spacing: 0

        Sidebar {
            id: sidebar
            Layout.fillHeight: true
            Layout.preferredWidth: Kirigami.Units.gridUnit * (app.wide ? 13 : 11)
        }

        Kirigami.Separator {
            Layout.fillHeight: true
        }

        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true

            Loader {
                id: page
                anchors {
                    left: parent.left
                    right: parent.right
                    top: parent.top
                    bottom: bar.top
                }
                source: ({
                    home: "HomePage.qml", category: "ToolGrid.qml", search: "ToolGrid.qml", tool: "ToolPage.qml",
                    profiles: "ProfilesPage.qml", history: "HistoryPage.qml", settings: "SettingsPage.qml"
                })[app.view]
                focus: true
            }

            // Toast
            QQC2.Pane {
                id: toast
                property alias text: toastText.text
                property bool isError: false
                property var undoId: null
                property bool open: false

                visible: opacity > 0
                opacity: open ? 1 : 0
                Behavior on opacity { NumberAnimation { duration: Kirigami.Units.shortDuration } }
                z: 10
                anchors.horizontalCenter: parent.horizontalCenter
                anchors.bottom: bar.top
                anchors.bottomMargin: Kirigami.Units.largeSpacing * 2
                width: Math.min(implicitWidth, parent.width - Kirigami.Units.gridUnit * 2)
                Kirigami.Theme.inherit: false
                Kirigami.Theme.colorSet: Kirigami.Theme.Complementary
                background: Kirigami.ShadowedRectangle {
                    color: Kirigami.Theme.backgroundColor
                    radius: Kirigami.Units.cornerRadius * 2
                    shadow.size: Kirigami.Units.gridUnit
                    shadow.color: Qt.rgba(0, 0, 0, 0.35)
                    shadow.yOffset: 2
                }
                contentItem: RowLayout {
                    spacing: Kirigami.Units.largeSpacing
                    Kirigami.Icon {
                        source: toast.isError ? "dialog-warning" : "emblem-ok-symbolic"
                        Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                        Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                    }
                    QQC2.Label {
                        id: toastText
                        Layout.fillWidth: true
                        Layout.maximumWidth: Kirigami.Units.gridUnit * 28
                        wrapMode: Text.Wrap
                    }
                    QQC2.Button {
                        text: "Undo"
                        icon.name: "edit-undo"
                        visible: toast.undoId !== null
                        onClicked: {
                            toast.open = false;
                            app.undo(toast.undoId);
                        }
                    }
                    QQC2.ToolButton {
                        icon.name: "window-close-symbolic"
                        text: "Close"
                        display: QQC2.AbstractButton.IconOnly
                        onClicked: toast.open = false
                    }
                }
                Timer {
                    id: toastTimer
                    onTriggered: toast.open = false
                }
            }

            // Waiting changes
            QQC2.ToolBar {
                id: bar
                readonly property bool shown: app.pendingList.length > 0 || app.busy
                anchors.left: parent.left
                anchors.right: parent.right
                y: parent.height - (shown ? height : 0)
                visible: y < parent.height
                position: QQC2.ToolBar.Footer
                Behavior on y { NumberAnimation { duration: Kirigami.Units.longDuration; easing.type: Easing.OutCubic } }

                contentItem: RowLayout {
                    spacing: Kirigami.Units.largeSpacing
                    QQC2.BusyIndicator {
                        running: app.busy
                        visible: running
                        Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                        Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                    }
                    QQC2.Label {
                        Layout.fillWidth: true
                        Layout.leftMargin: Kirigami.Units.largeSpacing
                        elide: Text.ElideRight
                        text: app.busy ? "Applying…" : app.pendingList.length === 1 ? "1 change ready" : app.pendingList.length + " changes ready"
                    }
                    QQC2.Button {
                        text: "Discard"
                        icon.name: "edit-clear-history"
                        enabled: !app.busy
                        onClicked: app.pending = {}
                    }
                    QQC2.Button {
                        text: "Review and apply"
                        icon.name: "dialog-ok-apply"
                        highlighted: true
                        enabled: !app.busy
                        onClicked: review.start()
                    }
                }
            }
        }
    }

    ReviewDialog {
        id: review
    }

    Kirigami.PromptDialog {
        id: confirmation
        property string tool
        property var option: null
        title: option?.label ?? ""
        subtitle: "This can't be undone."
        standardButtons: Kirigami.Dialog.NoButton
        customFooterActions: [
            Kirigami.Action {
                text: "Cancel"
                icon.name: "dialog-cancel"
                onTriggered: confirmation.close()
            },
            Kirigami.Action {
                text: "Delete"
                icon.name: "edit-delete"
                onTriggered: {
                    confirmation.close();
                    app.runAction(confirmation.tool, confirmation.option.id);
                }
            }
        ]
    }

    onClosing: close => {
        if (busy) {
            close.accepted = false;
            say("Still applying your changes. Try again in a moment", true);
        }
    }
}
