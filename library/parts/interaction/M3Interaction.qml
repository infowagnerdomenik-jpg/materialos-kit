// Interaction of an element: pointer, touch and keyboard (Space, Enter), long press, accessibility, the
// ripple when pressed and haptic feedback (Android) – in one place for every element. Rust (mod.rs) decides
// the states, whether the focus is shown (keyboard only), the ripple and which feedback is given; the
// element only says what it is. The surface (part "surface") draws state layer, ripples and focus.
//
//   M3Interaction {
//       id: interaction
//       name: qsTr("app.save")
//       onActivated: …
//   }
//   // drawing: interaction.stateLayer, interaction.ripples, interaction.focusVisible

import QtQuick

M3InteractionArea {
    id: interaction

    /// Feedback when activated (Android); toggles report on/off by themselves.
    enum Haptic { None, ToggleOn, ToggleOff, LongPress, SegmentTick, Confirm, Reject }

    /// What the element is for accessibility (Accessible.Button, .CheckBox, .RadioButton, .MenuItem …).
    property int role: Accessible.Button
    /// Name and description for screen readers (translated).
    property string name
    property string description
    /// Switches on and off (check box, toggle button); `checked` is its state.
    property bool checkable: false
    property bool checked: false
    property bool selected: false
    property bool dragged: false
    /// Feedback on activation when it is not a toggle.
    property int haptic: M3Interaction.None
    /// Ripples cut to the element's shape (Google: bounded).
    property bool bounded: true

    readonly property bool hovered: hover.hovered
    readonly property bool pressed: tap.pressed
    readonly property bool focusVisible: interaction.activeFocus && M3InteractionBridge.focusVisible(interaction.focusReason)
    /// Opacity of the state layer in the content's color.
    readonly property real stateLayer: M3InteractionBridge.stateLayer(interaction.hovered, interaction.focusVisible,
                                                                      interaction.pressed, interaction.dragged,
                                                                      interaction.enabled)
    /// The ripples to draw: x, y, radius, opacity (of the content's color).
    readonly property var ripples: rippleSet.ripples

    signal activated()
    signal longPressed()

    function activate() {
        if (!interaction.enabled)
            return
        M3InteractionBridge.activationFeedback(interaction.checkable, !interaction.checked, interaction.haptic)
        interaction.activated()
    }

    anchors.fill: parent
    activeFocusOnTab: interaction.enabled

    Accessible.role: interaction.role
    Accessible.name: interaction.name
    Accessible.description: interaction.description
    Accessible.checkable: interaction.checkable
    Accessible.checked: interaction.checked
    Accessible.selected: interaction.selected
    Accessible.focusable: true
    Accessible.onPressAction: interaction.activate()
    Accessible.onToggleAction: interaction.activate()

    Keys.onSpacePressed: interaction.activate()
    Keys.onReturnPressed: interaction.activate()
    Keys.onEnterPressed: interaction.activate()

    HoverHandler {
        id: hover
        enabled: interaction.enabled
    }

    TapHandler {
        id: tap
        enabled: interaction.enabled
        // takes the press entirely (e.g. dragging the title bar does not react on buttons)
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onPressedChanged: {
            if (tap.pressed)
                rippleSet.press(tap.point.position.x, tap.point.position.y, interaction.width, interaction.height,
                                interaction.bounded)
            else
                rippleSet.release()
        }
        onTapped: interaction.activate()
        onLongPressed: {
            M3InteractionBridge.feedback(M3Interaction.LongPress)
            interaction.longPressed()
        }
    }

    M3Ripples {
        id: rippleSet
    }
}
