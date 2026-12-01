// Title bar: the app's own window bar at the top of the standard layout. Every app has its title bar in its
// own file (e.g. app/TitleBar.qml) and puts it into the window (M3Window.titleBar).
//
// What goes into the bar is set in config/title_bar.toml (text key and icon per button). Rust arranges it:
// window buttons by system, system setting and writing direction (none on Android), the app's buttons in
// reading order next to them, mirrored for right-to-left languages, and the overflow menu ⋮ for buttons that
// do not fit (Google's app bar rules). The app's file only attaches the actions:
//
//   M3TitleBar {
//       onTriggered: id => { if (id === "app.history") … }
//   }
//
// Moving (drag), maximize/restore (double click), tooltips and accessible names in 80 languages included.

pragma ComponentBehavior: Bound

import QtQuick

Item {
    id: bar

    /// An app button was clicked (in the bar or in the overflow menu): its id from title_bar.toml (without
    /// one: its text key).
    signal triggered(string id)

    readonly property Window window: bar.Window.window
    readonly property bool maximized: bar.window !== null
                                      && (bar.window.visibility === Window.Maximized
                                          || bar.window.visibility === Window.FullScreen)
    // writing direction of the language (the part "language" sets it at startup)
    readonly property bool rtl: Qt.application.layoutDirection === Qt.RightToLeft

    function windowAction(kind: int) {
        switch (kind) {
        case M3TitleBarBridge.Minimize:
            bar.window.showMinimized()
            break
        case M3TitleBarBridge.Maximize:
            if (bar.maximized)
                bar.window.showNormal()
            else
                bar.window.showMaximized()
            break
        case M3TitleBarBridge.Close:
            bar.window.close()
            break
        }
    }

    /// A place of the bar was clicked.
    function activate(place: var, button: Item) {
        switch (place.kind) {
        case M3TitleBarBridge.Window:
            bar.windowAction(place.index)
            break
        case M3TitleBarBridge.Overflow:
            overflowMenu.toggle(button)
            break
        default:
            bar.triggered(place.id)
        }
    }

    implicitHeight: M3TitleBarBridge.height
    // Rust delivers the groups ready-made (mirrored as well) – Qt must not mirror them again.
    LayoutMirroring.enabled: false
    LayoutMirroring.childrenInherit: true

    DragHandler {
        target: null
        onActiveChanged: if (active) bar.window.startSystemMove()
    }

    TapHandler {
        onDoubleTapped: bar.windowAction(M3TitleBarBridge.Maximize)
    }

    component Group: Row {
        id: group

        required property int which

        spacing: M3TitleBarBridge.buttonSpacing
        anchors.verticalCenter: parent.verticalCenter

        Repeater {
            model: M3TitleBarBridge.places(group.which, bar.rtl, bar.width, bar.maximized)
            delegate: M3TitleBarButton {
                id: button
                required property var modelData
                icon: modelData.icon
                text: qsTr(modelData.textKey)
                onActivated: bar.activate(button.modelData, button)
            }
        }
    }

    Group {
        which: M3TitleBarBridge.Left
        anchors.left: parent.left
        anchors.leftMargin: M3TitleBarBridge.edgePadding
    }

    Group {
        which: M3TitleBarBridge.Center
        anchors.horizontalCenter: parent.horizontalCenter
    }

    Group {
        which: M3TitleBarBridge.Right
        anchors.right: parent.right
        anchors.rightMargin: M3TitleBarBridge.edgePadding
    }

    // the overflow menu ⋮: the app buttons that do not fit, in reading order
    M3Menu {
        id: overflowMenu
        M3MenuGroup {
            Repeater {
                model: M3TitleBarBridge.overflow(bar.rtl, bar.width)
                delegate: M3MenuItem {
                    id: entry
                    required property var modelData
                    text: qsTr(modelData.textKey)
                    icon: modelData.icon
                    onClicked: bar.triggered(entry.modelData.id)
                }
            }
        }
    }
}
