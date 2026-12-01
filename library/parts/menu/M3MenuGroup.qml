// Group of a menu (Material 3 Expressive): a surface with items, optionally with a label on top. Its shape
// follows its place among the groups (from Rust); a group the pointer has left becomes less round (Google's
// "inactive" shape), on the spring "fast, spatial". Color, shadow, blur option and content colors come from
// M3Surface (by contrast to what the menu opens on).
//
//   M3MenuGroup { label: qsTr("app.sort"); M3MenuItem { … } M3MenuItem { … } }

import QtQuick

M3Surface {
    id: group

    /// Label above the items (translated); empty: none.
    property string label
    /// The menu the group belongs to (set by M3Menu).
    property M3Menu menu: null

    default property alias items: list.data
    readonly property list<Item> entries: list.children

    readonly property var metrics: M3MenuBridge.metrics
    readonly property int menuStyle: group.menu ? group.menu.style : M3Menu.Standard
    readonly property var menuRoles: M3MenuBridge.roles(group.menuStyle)

    // Google: a group that was hovered and is no longer becomes "inactive"
    property bool wasHovered: false

    /// Radio items: selects `item` and deselects the others of this group.
    function select(item: M3MenuItem) {
        for (const entry of list.children)
            if (entry instanceof M3MenuItem && (entry as M3MenuItem).selectable)
                (entry as M3MenuItem).selected = entry === item
    }

    where: "M3MenuGroup"
    defaultColor: group.menuRoles.group
    elevation: group.metrics.groupElevation
    shape: M3MenuBridge.groupShape(group.Positioner.isFirstItem, group.Positioner.isLastItem,
                                   group.wasHovered && !hover.hovered)
    blur: group.menu !== null && group.menu.blur
    backdrop: group.menu ? group.menu.backdrop : null
    underlayRole: group.menu ? group.menu.underlay : -1

    width: parent ? parent.width : implicitWidth
    implicitWidth: {
        let w = labelText.visible ? labelText.implicitWidth + group.metrics.labelPaddingStart + group.metrics.labelPaddingEnd : 0
        for (const entry of list.children)
            w = Math.max(w, entry.implicitWidth)
        return w + 2 * group.metrics.itemMarginX
    }
    implicitHeight: 2 * group.metrics.groupPadding + (labelText.visible ? labelBox.height : 0) + list.height
    height: implicitHeight

    HoverHandler {
        id: hover
        onHoveredChanged: if (hovered) group.wasHovered = true
    }

    Item {
        id: labelBox
        y: group.metrics.groupPadding
        width: group.width
        height: Math.max(group.metrics.labelMinHeight, labelText.implicitHeight)
        visible: labelText.visible

        Text {
            id: labelText
            visible: group.label !== ""
            anchors.verticalCenter: parent.verticalCenter
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.leftMargin: group.metrics.itemMarginX + group.metrics.labelPaddingStart
            anchors.rightMargin: group.metrics.itemMarginX + group.metrics.labelPaddingEnd
            text: group.label
            color: group.contentVariantColor
            font: M3Font.font(group.metrics.labelRole)
            lineHeight: M3Font.lineHeight(group.metrics.labelRole)
            lineHeightMode: Text.FixedHeight
            elide: Text.ElideRight
        }
    }

    Column {
        id: list
        x: group.metrics.itemMarginX
        y: group.metrics.groupPadding + (labelText.visible ? labelBox.height : 0)
        width: group.width - 2 * group.metrics.itemMarginX
        spacing: group.metrics.itemMarginY
        // the items know their group (radio selection, closing the menu)
        onChildrenChanged: {
            for (const entry of list.children)
                if (entry instanceof M3MenuItem)
                    (entry as M3MenuItem).group = group
        }
    }
}
