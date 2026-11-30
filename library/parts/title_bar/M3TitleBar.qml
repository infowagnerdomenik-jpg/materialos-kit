// Title bar: the app's own window bar at the top of the standard layout. Every app has its title bar in its
// own file (e.g. app/TitleBar.qml) and puts it into the window (M3Window.titleBar).
//
// So far: height, moving (drag), maximize/restore (double click) and the window buttons
// (with hover circle, tooltip and accessible names in 80 languages).
// Which buttons sit on which side is decided by Rust (mod.rs) – by system, system setting and writing
// direction; on Android there are none. The app's own buttons and menus will follow.

import QtQuick

Item {
    id: bar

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

    implicitHeight: M3TitleBarBridge.height
    // Rust delivers the sides ready-made (mirrored as well) – Qt must not mirror them again.
    LayoutMirroring.enabled: false
    LayoutMirroring.childrenInherit: true

    DragHandler {
        target: null
        onActiveChanged: if (active) bar.window.startSystemMove()
    }

    TapHandler {
        onDoubleTapped: bar.windowAction(M3TitleBarBridge.Maximize)
    }

    Row {
        spacing: M3TitleBarBridge.buttonSpacing
        anchors.left: parent.left
        anchors.leftMargin: M3TitleBarBridge.edgePadding
        anchors.verticalCenter: parent.verticalCenter

        Repeater {
            model: M3TitleBarBridge.leftWindowButtons(bar.rtl)
            delegate: M3WindowButton {
                required property int modelData
                kind: modelData
                maximized: bar.maximized
                onActivated: bar.windowAction(kind)
            }
        }
    }

    Row {
        spacing: M3TitleBarBridge.buttonSpacing
        anchors.right: parent.right
        anchors.rightMargin: M3TitleBarBridge.edgePadding
        anchors.verticalCenter: parent.verticalCenter

        Repeater {
            model: M3TitleBarBridge.rightWindowButtons(bar.rtl)
            delegate: M3WindowButton {
                required property int modelData
                kind: modelData
                maximized: bar.maximized
                onActivated: bar.windowAction(kind)
            }
        }
    }
}
