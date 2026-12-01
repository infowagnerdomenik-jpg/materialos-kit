// Group of a menu (Material 3 Expressive): a surface with items, optionally with a label on top. Its
// corners follow its place among the groups (from Rust); a group the pointer has left becomes less round
// (Google's "inactive" shape), on the spring "fast, spatial".
//
//   M3MenuGroup { label: qsTr("app.sort"); M3MenuItem { … } M3MenuItem { … } }

import QtQuick
import QtQuick.Effects

Item {
    id: group

    /// Label above the items (translated); empty: none.
    property string label
    /// The menu the group belongs to (set by M3Menu).
    property M3Menu menu: null

    default property alias items: list.data
    readonly property list<Item> entries: list.children

    readonly property var metrics: M3MenuBridge.metrics
    readonly property int menuStyle: group.menu ? group.menu.style : M3Menu.Standard
    readonly property var colors: M3MenuBridge.groupColors(group.menuStyle, group.menu !== null && group.menu.blur)

    // Google: a group that was hovered and is no longer becomes "inactive"
    property bool wasHovered: false
    readonly property var corners: M3MenuBridge.groupCorners(group.Positioner.isFirstItem, group.Positioner.isLastItem,
                                                             group.wasHovered && !hover.hovered)

    /// Radio items: selects `item` and deselects the others of this group.
    function select(item: M3MenuItem) {
        for (const entry of list.children)
            if (entry instanceof M3MenuItem && (entry as M3MenuItem).selectable)
                (entry as M3MenuItem).selected = entry === item
    }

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

    M3Spring {
        id: top
        target: M3Theme.cornerRadius(group.corners.top, group.width, group.height)
        speed: M3Motion.Fast
        kind: M3Motion.Spatial
        threshold: 0.05
    }

    M3Spring {
        id: bottom
        target: M3Theme.cornerRadius(group.corners.bottom, group.width, group.height)
        speed: M3Motion.Fast
        kind: M3Motion.Spatial
        threshold: 0.05
    }

    // Google's two shadows (key and ambient) of the group's elevation, under the surface
    Repeater {
        model: M3Theme.shadows(group.metrics.groupElevation, group.width, group.height)
        delegate: Item {
            id: shadowLayer
            required property var modelData
            anchors.fill: parent
            visible: shadowLayer.modelData.opacity > 0
            layer.enabled: shadowLayer.visible
            layer.effect: MultiEffect {
                shadowEnabled: true
                shadowColor: M3Color.shadow
                shadowOpacity: shadowLayer.modelData.opacity
                shadowVerticalOffset: shadowLayer.modelData.offsetY
                shadowHorizontalOffset: 0
                shadowScale: shadowLayer.modelData.scale
                shadowBlur: 1.0
                blurMax: Math.max(1, Math.round(shadowLayer.modelData.blur))
            }

            Rectangle {
                anchors.fill: parent
                color: M3Color.roles[group.colors.containerRole]
                topLeftRadius: top.value
                topRightRadius: top.value
                bottomLeftRadius: bottom.value
                bottomRightRadius: bottom.value
                antialiasing: true
            }
        }
    }

    // option: blurred background under the see-through surface (never glass)
    M3Blur {
        anchors.fill: parent
        visible: group.menu !== null && group.menu.blur
        source: group.menu ? group.menu.backdrop : null
        topLeftRadius: top.value
        topRightRadius: top.value
        bottomLeftRadius: bottom.value
        bottomRightRadius: bottom.value
    }

    // the surface
    Rectangle {
        id: surface

        readonly property color role: M3Color.roles[group.colors.containerRole]

        anchors.fill: parent
        color: Qt.rgba(surface.role.r, surface.role.g, surface.role.b, group.colors.containerOpacity)
        topLeftRadius: top.value
        topRightRadius: top.value
        bottomLeftRadius: bottom.value
        bottomRightRadius: bottom.value
        antialiasing: true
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
            color: M3Color.roles[group.colors.labelRole]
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
        // the items know their group (colors, radio selection, closing the menu)
        onChildrenChanged: {
            for (const entry of list.children)
                if (entry instanceof M3MenuItem)
                    (entry as M3MenuItem).group = group
        }
    }
}
