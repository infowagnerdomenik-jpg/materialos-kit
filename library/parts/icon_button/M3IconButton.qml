// Icon button (Material 3 Expressive): one icon, five sizes, three widths, round or square, four styles,
// optionally a toggle. Size, corner style per state and colors come from Rust (mod.rs); the change of shape
// moves on the spring "default, effects" (Google: on purpose without overshoot).
//
//   M3IconButton { icon: "settings"; text: qsTr("app.settings"); onClicked: … }
//   M3IconButton { icon: "favorite"; text: qsTr("app.favorite"); style: M3IconButton.Tonal; toggle: true }
//
// Everything has Google's default; set only what differs.

import QtQuick

Item {
    id: button

    enum Size { ExtraSmall, Small, Medium, Large, ExtraLarge }
    enum Width { Narrow, Uniform, Wide }
    enum Shape { Round, Square }
    enum Style { Standard, Filled, Tonal, Outlined }

    /// Icon (Material Symbols, must be registered).
    property string icon
    /// Filled icon (Google: filled when selected, for toggles).
    property bool filled: toggle && selected
    /// Text for tooltip and accessibility (translated, e.g. qsTr("app.settings")).
    property string text

    property int size: M3IconButton.Small
    property int widthOption: M3IconButton.Uniform
    property int shape: M3IconButton.Round
    property int style: M3IconButton.Standard
    /// A toggle switches on and off with every click (then `selected` counts and `toggled` reports it).
    property bool toggle: false
    property bool selected: false
    /// Replaces the icon size of the size (px); below 0: Google's.
    property real iconSize: -1
    /// Replace corner styles (M3Theme.Corner) at rest, pressed and selected; −1: Google's. Setting the pressed
    /// style to the one at rest turns the change of shape off.
    property int corner: -1
    property int pressedCorner: -1
    property int selectedCorner: -1

    signal clicked()
    signal toggled(bool selected)

    readonly property var look: M3IconButtonBridge.look(button.size, button.widthOption, button.shape, button.style,
                                                        button.toggle, button.selected, button.enabled,
                                                        hover.hovered, button.activeFocus, tap.pressed,
                                                        button.corner, button.pressedCorner, button.selectedCorner)

    function activate() {
        if (!button.enabled)
            return
        if (button.toggle) {
            button.selected = !button.selected
            button.toggled(button.selected)
        }
        button.clicked()
    }

    implicitWidth: look.targetWidth
    implicitHeight: look.targetHeight
    activeFocusOnTab: true

    Accessible.role: button.toggle ? Accessible.CheckBox : Accessible.Button
    Accessible.name: button.text
    Accessible.checkable: button.toggle
    Accessible.checked: button.toggle && button.selected
    Accessible.onPressAction: button.activate()
    Accessible.onToggleAction: button.activate()

    Keys.onSpacePressed: button.activate()
    Keys.onReturnPressed: button.activate()
    Keys.onEnterPressed: button.activate()

    // the visible button, centered in the area that reacts to input
    Item {
        id: visual
        anchors.centerIn: parent
        width: button.look.width
        height: button.look.height

        readonly property real radius: cornerSpring.value

        M3Spring {
            id: cornerSpring
            target: M3Theme.cornerRadius(button.look.corner, visual.width, visual.height)
            speed: M3Motion.Default
            kind: M3Motion.Effects
            threshold: 0.05
        }

        // container
        Rectangle {
            anchors.fill: parent
            radius: visual.radius
            visible: button.look.containerRole >= 0
            color: visible ? M3Color.roles[button.look.containerRole] : "transparent"
            opacity: button.look.containerOpacity
        }

        // outline (style outlined)
        Rectangle {
            anchors.fill: parent
            radius: visual.radius
            visible: button.look.outlineRole >= 0
            color: "transparent"
            border.width: button.look.outlineWidth
            border.color: visible ? M3Color.roles[button.look.outlineRole] : "transparent"
            opacity: button.look.outlineOpacity
        }

        // state layer in the content's color; it fades on the fast effects spring
        Rectangle {
            anchors.fill: parent
            radius: visual.radius
            color: content.color
            opacity: stateLayer.value

            M3Spring {
                id: stateLayer
                target: button.look.stateLayerOpacity
                speed: M3Motion.Fast
                kind: M3Motion.Effects
                threshold: 0.001
            }
        }

        M3Icon {
            id: content
            anchors.centerIn: parent
            name: button.icon
            filled: button.filled
            size: button.iconSize >= 0 ? button.iconSize : button.look.iconSize
            color: M3Color.roles[button.look.contentRole]
            opacity: button.look.contentOpacity
        }
    }

    HoverHandler {
        id: hover
        enabled: button.enabled
    }

    TapHandler {
        id: tap
        enabled: button.enabled
        // takes the press entirely for itself (e.g. dragging the title bar does not react on buttons)
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: button.activate()
    }

    M3Tooltip {
        text: button.text
        active: hover.hovered && !tap.pressed
    }
}
