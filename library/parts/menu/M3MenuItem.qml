// Item of a menu (Material 3 Expressive): text, optionally an icon in front, supporting text below, text
// (e.g. a shortcut) or an icon behind. An action, a check box (`checkable`) or a radio button
// (`selectable`, one per group). Selected: its surface fills (secondary container) and becomes round
// ("fast, spatial"); without an icon of its own, a check slides in. Colors and corners from Rust.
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
    readonly property int menuStyle: item.group && item.group.menu ? item.group.menu.style : M3Menu.Standard
    readonly property var colors: M3MenuBridge.itemColors(item.menuStyle, item.marked, item.enabled)
    readonly property var corners: M3MenuBridge.itemCorners(item.Positioner.isFirstItem, item.Positioner.isLastItem,
                                                            item.marked)
    readonly property color textColor: M3Color.roles[item.colors.textRole]
    readonly property color iconColor: M3Color.roles[item.colors.iconRole]

    function activate() {
        if (!item.enabled)
            return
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
        item.metrics.itemPaddingStart + leading.width + Math.max(label.implicitWidth, support.visible ? support.implicitWidth : 0) + trailing.spaceNeeded + item.metrics.itemPaddingEnd))
    implicitHeight: Math.max(item.metrics.itemMinHeight, texts.height + 2 * item.metrics.itemPaddingY)
    height: implicitHeight
    activeFocusOnTab: true

    Accessible.role: item.checkable ? Accessible.CheckBox : item.selectable ? Accessible.RadioButton : Accessible.MenuItem
    Accessible.name: item.text
    Accessible.description: item.supportingText
    Accessible.checkable: item.checkable || item.selectable
    Accessible.checked: item.marked
    Accessible.onPressAction: item.activate()

    Keys.onReturnPressed: item.activate()
    Keys.onEnterPressed: item.activate()
    Keys.onSpacePressed: item.activate()

    M3Spring {
        id: top
        target: M3Theme.cornerRadius(item.corners.top, item.width, item.height)
        speed: M3Motion.Fast
        kind: M3Motion.Spatial
        threshold: 0.05
    }

    M3Spring {
        id: bottom
        target: M3Theme.cornerRadius(item.corners.bottom, item.width, item.height)
        speed: M3Motion.Fast
        kind: M3Motion.Spatial
        threshold: 0.05
    }

    // surface: filled when selected, fading on "fast, effects"
    Rectangle {
        anchors.fill: parent
        topLeftRadius: top.value
        topRightRadius: top.value
        bottomLeftRadius: bottom.value
        bottomRightRadius: bottom.value
        color: item.colors.containerRole >= 0 ? M3Color.roles[item.colors.containerRole] : "transparent"
        opacity: fill.value

        M3Spring {
            id: fill
            target: item.colors.containerOpacity
            speed: M3Motion.Fast
            kind: M3Motion.Effects
            threshold: 0.001
        }
    }

    // state layer in the text's color
    Rectangle {
        anchors.fill: parent
        topLeftRadius: top.value
        topRightRadius: top.value
        bottomLeftRadius: bottom.value
        bottomRightRadius: bottom.value
        color: item.textColor
        opacity: stateLayer.value

        M3Spring {
            id: stateLayer
            target: item.enabled ? M3Theme.stateLayerOpacity(hover.hovered, item.activeFocus, tap.pressed, false) : 0
            speed: M3Motion.Fast
            kind: M3Motion.Effects
            threshold: 0.001
        }
    }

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
            color: item.iconColor
            opacity: (leading.hasIcon ? 1 : checkFade.value) * item.colors.contentOpacity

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
            color: item.textColor
            opacity: item.colors.contentOpacity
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
            color: M3Color.roles[item.colors.supportingRole]
            opacity: item.colors.contentOpacity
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
            color: M3Color.roles[item.colors.supportingRole]
            opacity: item.colors.contentOpacity
            font: M3Font.font(item.metrics.trailingTextRole)
        }

        M3Icon {
            id: trailingIcon
            visible: item.trailingIcon !== ""
            anchors.verticalCenter: parent.verticalCenter
            name: item.trailingIcon
            size: item.metrics.trailingIconSize
            color: item.iconColor
            opacity: item.colors.contentOpacity
        }
    }

    HoverHandler {
        id: hover
        enabled: item.enabled
    }

    TapHandler {
        id: tap
        enabled: item.enabled
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: item.activate()
    }
}
