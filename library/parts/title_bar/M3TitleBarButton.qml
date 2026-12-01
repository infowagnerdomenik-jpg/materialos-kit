// Button of the title bar: icon, hover circle, tooltip after hovering for a while and accessible name.
// The base for the window buttons and for the app's buttons in the title bar.
//
//   M3TitleBarButton { icon: "history"; text: qsTr("app.history"); onActivated: … }

import QtQuick

Item {
    id: button

    /// Icon (Material Symbols, must be registered).
    property string icon
    property bool filled: false
    /// Text for tooltip and accessibility (translated, e.g. qsTr("title_bar.close")).
    property string text

    signal activated()

    width: M3TitleBarBridge.buttonSize
    height: M3TitleBarBridge.buttonSize

    Accessible.role: Accessible.Button
    Accessible.name: button.text
    Accessible.onPressAction: button.activated()

    /// Color of the icon and its state layer: Google's standard icon button uses "on surface variant".
    readonly property color contentColor: M3Color.onSurfaceVariant

    // state layer: a circle in the content's color (Google), opacity of the strongest state; it fades on
    // the fast effects spring
    Rectangle {
        anchors.fill: parent
        radius: M3Theme.cornerRadius(M3Theme.Full, width, height)
        color: button.contentColor
        opacity: stateLayer.value

        M3Spring {
            id: stateLayer
            target: M3Theme.stateLayerOpacity(hover.hovered, button.activeFocus, tap.pressed, false)
            speed: M3Motion.Fast
            kind: M3Motion.Effects
            threshold: 0.001
        }
    }

    M3Icon {
        anchors.centerIn: parent
        name: button.icon
        filled: button.filled
        size: M3TitleBarBridge.iconSize
        color: button.contentColor
    }

    HoverHandler {
        id: hover
    }

    TapHandler {
        id: tap
        // takes the press entirely for itself: dragging and double click of the title bar do not react on buttons
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: button.activated()
    }

    M3Tooltip {
        text: button.text
        active: hover.hovered && !tap.pressed
    }
}
