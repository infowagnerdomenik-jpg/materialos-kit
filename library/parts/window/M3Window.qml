// Standard window: the foundation of every app. Standard layout: the title bar on top, the main page below.
// The system's title bar is hidden – the app's own title bar (part "title_bar") replaces it.
//
// Title bar and main page sit in a shared frame: its corners are round (radius from Rust) and become
// square when the window fills the screen. The frame will be extended further.
//
// Android: no window of its own – the app fills the screen and draws under the transparent system bars
// (edge to edge); title bar and main page keep clear of them (SafeArea), their background runs underneath.
// The icons of the system bars follow the app's light or dark colors.

import QtQuick
import QtQuick.Effects

Window {
    id: window

    /// The app's title bar (its own file, e.g. app/TitleBar.qml); without one, the default title bar.
    property Component titleBar: M3TitleBar {}
    /// The app's main page.
    property Component page

    readonly property bool fillsScreen: window.visibility === Window.Maximized
                                        || window.visibility === Window.FullScreen
    readonly property real cornerRadius: M3WindowBridge.cornerRadius(window.fillsScreen)
    /// What the window shows (title bar and main page) – e.g. the source of a blurred background.
    readonly property Item content: contentLayer
    /// Layer above everything, inside the frame: pop-ups (menus) put themselves here.
    readonly property Item overlay: overlayLayer

    title: M3App.name
    visible: true
    color: "transparent"
    flags: M3WindowBridge.framed ? (Qt.Window | Qt.FramelessWindowHint)
                                 : (Qt.Window | Qt.ExpandedClientAreaHint | Qt.NoTitleBarBackgroundHint)

    Component.onCompleted: {
        M3WindowBridge.setSystemBarsDark(M3Color.dark)
        M3Overlay.attach(window, contentLayer, overlayLayer)
    }
    Connections {
        target: M3Color
        function onChanged() { M3WindowBridge.setSystemBarsDark(M3Color.dark) }
    }

    /// The shared frame of title bar and main page.
    Item {
        id: frame
        anchors.fill: parent
        // right-to-left languages: everything mirrored (the title bar arranges its buttons itself)
        LayoutMirroring.enabled: Qt.application.layoutDirection === Qt.RightToLeft
        LayoutMirroring.childrenInherit: true
        layer.enabled: window.cornerRadius > 0
        layer.effect: MultiEffect {
            maskEnabled: true
            maskSource: frameMask
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }

        /// Title bar and main page.
        Item {
            id: contentLayer
            anchors.fill: parent

            // background of title bar and main page: Google's "surface"
            Rectangle {
                anchors.fill: parent
                color: M3Color.surface
            }

            Loader {
                anchors.top: titleBarSlot.bottom
                anchors.bottom: parent.bottom
                anchors.left: parent.left
                anchors.right: parent.right
                // keep clear of the system bars and cutouts (Android; 0 on the desktop)
                anchors.bottomMargin: frame.SafeArea.margins.bottom
                anchors.leftMargin: frame.SafeArea.margins.left
                anchors.rightMargin: frame.SafeArea.margins.right
                sourceComponent: window.page
            }

            // after the main page: tooltips of the title bar lie above it
            Loader {
                id: titleBarSlot
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.topMargin: frame.SafeArea.margins.top
                anchors.leftMargin: frame.SafeArea.margins.left
                anchors.rightMargin: frame.SafeArea.margins.right
                sourceComponent: window.titleBar
            }
        }

        /// Pop-ups above title bar and main page (see `overlay`).
        Item {
            id: overlayLayer
            anchors.fill: parent
        }
    }

    /// Shape of the frame (invisible, only used as a mask).
    Item {
        id: frameMask
        width: frame.width
        height: frame.height
        visible: false
        layer.enabled: true
        layer.smooth: true

        Rectangle {
            anchors.fill: parent
            radius: window.cornerRadius
            color: "black"
            antialiasing: true
        }
    }
}
