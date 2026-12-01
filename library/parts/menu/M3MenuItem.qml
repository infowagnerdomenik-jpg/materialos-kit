// Item of a menu (Material 3 Expressive): text, optionally an icon in front, supporting text below, text
// (e.g. a shortcut) or an icon behind. An action, a check box (`checkable`) or a radio button
// (`selectable`, one per group). Built from the building blocks: M3Surface (no color of its own; selected:
// the menu's selection role, by contrast to the group; shape by its place, rounder when selected),
// M3Interaction (pointer, keyboard, accessibility). Without an icon of its own, a check slides in when
// selected.
//
//   M3MenuItem { text: qsTr("app.copy"); icon: "content_copy"; trailingText: "Ctrl+C"; onClicked: … }
//   M3MenuItem { text: qsTr("app.grid"); checkable: true; selected: true }

import QtQuick

Item {
    id: item

    /// Text (translated).
    property string text
    /// Icon in front (Material Symbols, registered); empty: none.
    property string icon
    /// Supporting text below the text; empty: none.
    property string supportingText
    /// Text behind, e.g. a keyboard shortcut; empty: none.
    property string trailingText
    /// Icon behind; empty: none.
    property string trailingIcon
    /// Switches on and off (check box).
    property bool checkable: false
    /// One of the group (radio button); selecting it deselects the others.
    property bool selectable: false
    property bool selected: false
    /// Keeps the menu open after a click (default: it closes).
    property bool keepOpen: false
    /// The group the item belongs to (set by M3MenuGroup).
    property M3MenuGroup group: null

    signal clicked()

    readonly property var metrics: M3MenuBridge.metrics
    readonly property bool marked: (item.checkable || item.selectable) && item.selected
    readonly property var menuRoles: M3MenuBridge.roles(item.group ? item.group.menuStyle : M3Menu.Standard)
    readonly property bool focused: interaction.activeFocus

    function takeFocus() {
        interaction.forceActiveFocus(Qt.TabFocusReason)
    }

    function activate() {
        if (item.selectable && item.group)
            item.group.select(item)
        else if (item.selectable)
            item.selected = true
        else if (item.checkable)
            item.selected = !item.selected
        item.clicked()
        if (!item.keepOpen && item.group && item.group.menu)
            item.group.menu.close()
    }

    width: parent ? parent.width : implicitWidth
    implicitWidth: Math.min(item.metrics.itemMaxWidth, Math.max(item.metrics.itemMinWidth,
        item.metrics.itemPaddingStart + leading.width + Math.max(label.implicitWidth, support.visible ? support.implicitWidth : 0)
        + trailing.spaceNeeded + item.metrics.itemPaddingEnd))
    implicitHeight: Math.max(item.metrics.itemMinHeight, texts.height + 2 * item.metrics.itemPaddingY)
    height: implicitHeight

    M3Surface {
        id: surface
        anchors.fill: parent
        where: "M3MenuItem"
        defaultColor: item.marked ? item.menuRoles.selected : "none"
        shape: M3MenuBridge.itemShape(item.Positioner.isFirstItem, item.Positioner.isLastItem, false)
        selectedShape: M3MenuBridge.itemShape(item.Positioner.isFirstItem, item.Positioner.isLastItem, true)
        selected: item.marked
        interaction: interaction

        // in front: the item's icon, or the check that slides in when selected
        Item {
            id: leading

            readonly property bool hasIcon: item.icon !== ""
            readonly property real full: item.metrics.leadingIconSize + item.metrics.iconSpacing

            x: item.metrics.itemPaddingStart
            anchors.verticalCenter: parent.verticalCenter
            width: hasIcon ? full : slide.value * full
            height: item.metrics.leadingIconSize
            clip: !hasIcon

            M3Spring {
                id: slide
                target: item.marked ? 1 : 0
                speed: M3Motion.Fast
                kind: M3Motion.Spatial
                threshold: 0.001
            }

            M3Icon {
                name: leading.hasIcon ? item.icon : "check"
                size: item.metrics.leadingIconSize
                color: surface.contentVariantColor
                opacity: (leading.hasIcon ? 1 : checkFade.value) * surface.contentOpacity

                M3Spring {
                    id: checkFade
                    target: item.marked ? 1 : 0
                    speed: M3Motion.Fast
                    kind: M3Motion.Effects
                    threshold: 0.001
                }
            }
        }

        Column {
            id: texts
            x: item.metrics.itemPaddingStart + leading.width
            anchors.verticalCenter: parent.verticalCenter
            width: Math.max(0, item.width - x - trailing.spaceNeeded - item.metrics.itemPaddingEnd)

            Text {
                id: label
                width: texts.width
                text: item.text
                color: surface.contentColor
                opacity: surface.contentOpacity
                font: M3Font.font(item.metrics.textRole)
                lineHeight: M3Font.lineHeight(item.metrics.textRole)
                lineHeightMode: Text.FixedHeight
                wrapMode: Text.Wrap
            }

            Text {
                id: support
                visible: item.supportingText !== ""
                width: texts.width
                text: item.supportingText
                color: surface.contentVariantColor
                opacity: surface.contentOpacity
                font: M3Font.font(item.metrics.supportingRole)
                lineHeight: M3Font.lineHeight(item.metrics.supportingRole)
                lineHeightMode: Text.FixedHeight
                wrapMode: Text.Wrap
            }
        }

        // behind: text (e.g. a shortcut) or icon
        Row {
            id: trailing

            readonly property real spaceNeeded: (trailingLabel.visible || trailingIcon.visible) ? implicitWidth + item.metrics.iconSpacing : 0

            anchors.right: parent.right
            anchors.rightMargin: item.metrics.itemPaddingEnd
            anchors.verticalCenter: parent.verticalCenter
            spacing: item.metrics.iconSpacing

            Text {
                id: trailingLabel
                visible: item.trailingText !== ""
                anchors.verticalCenter: parent.verticalCenter
                text: item.trailingText
                color: surface.contentVariantColor
                opacity: surface.contentOpacity
                font: M3Font.font(item.metrics.trailingTextRole)
            }

            M3Icon {
                id: trailingIcon
                visible: item.trailingIcon !== ""
                anchors.verticalCenter: parent.verticalCenter
                name: item.trailingIcon
                size: item.metrics.trailingIconSize
                color: surface.contentVariantColor
                opacity: surface.contentOpacity
            }
        }
    }

    M3Interaction {
        id: interaction
        role: item.checkable ? Accessible.CheckBox : item.selectable ? Accessible.RadioButton : Accessible.MenuItem
        name: item.text
        description: item.supportingText
        // check boxes report on/off; radio buttons are a choice (our haptic assignment: SegmentTick)
        checkable: item.checkable
        checked: item.checkable && item.selected
        selected: item.selectable && item.selected
        haptic: item.selectable ? M3Interaction.SegmentTick : M3Interaction.None
        onActivated: item.activate()
    }
}
