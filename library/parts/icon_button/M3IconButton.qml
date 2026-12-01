// Icon button (Material 3 Expressive): one icon, five sizes, three widths, round or square, four styles,
// optionally a toggle. Built only from the building blocks: what it is (size, shapes per state, roles) comes
// from Rust (mod.rs); M3Surface draws it (color by contrast, state layer, ripples, focus, disabled),
// M3Interaction handles pointer, keyboard and accessibility. The change of shape moves on the spring
// "default, effects" (Google: on purpose without overshoot).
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
    /// A color role written down for the button's surface ("" = Google's for the style).
    property string color: ""
    property bool acceptLowContrast: false

    signal clicked()
    signal toggled(bool selected)

    readonly property var look: M3IconButtonBridge.look(button.size, button.widthOption, button.shape, button.style,
                                                        button.toggle, button.selected, button.corner,
                                                        button.pressedCorner, button.selectedCorner)

    implicitWidth: look.targetWidth
    implicitHeight: look.targetHeight

    M3Surface {
        id: surface
        anchors.centerIn: parent
        width: button.look.width
        height: button.look.height
        where: "M3IconButton"
        defaultColor: button.look.container
        color: button.color
        acceptLowContrast: button.acceptLowContrast
        contentColorRole: button.look.content
        outline: button.look.outline
        outlineWidth: button.look.outlineWidth
        shape: button.look.shape
        pressedShape: button.look.pressedShape
        selectedShape: button.look.selectedShape
        shapeSpeed: M3Motion.Default
        shapeKind: M3Motion.Effects
        selected: button.toggle && button.selected
        interaction: interaction

        M3Icon {
            anchors.centerIn: parent
            name: button.icon
            filled: button.filled
            size: button.iconSize >= 0 ? button.iconSize : button.look.iconSize
            color: surface.contentColor
            opacity: surface.contentOpacity
        }
    }

    M3Interaction {
        id: interaction
        role: button.toggle ? Accessible.CheckBox : Accessible.Button
        name: button.text
        checkable: button.toggle
        checked: button.toggle && button.selected
        onActivated: {
            if (button.toggle) {
                button.selected = !button.selected
                button.toggled(button.selected)
            }
            button.clicked()
        }
    }

    M3Tooltip {
        text: button.text
        active: interaction.hovered && !interaction.pressed
    }
}
