// Tooltip (M3 "plain tooltip"): appears when `active` holds long enough (e.g. the pointer rests on the
// element), centered below the element, stays inside the window. Goes as a child into the element it explains.
//
//   M3Tooltip { text: qsTr("title_bar.close"); active: hover.hovered }

import QtQuick

Item {
    id: tooltip

    property string text
    property bool active: false

    readonly property Item anchorItem: parent
    readonly property bool shown: delay.elapsed && tooltip.active && tooltip.text !== ""

    z: 1000
    visible: tooltip.shown
    width: label.implicitWidth + 2 * M3TooltipBridge.padding
    height: Math.max(M3TooltipBridge.minHeight, label.implicitHeight)

    onShownChanged: if (tooltip.shown) tooltip.place()
    onActiveChanged: {
        delay.elapsed = false
        if (tooltip.active)
            delay.restart()
        else
            delay.stop()
    }

    /// Position in the window (Rust) → position in the element.
    function place() {
        const root = tooltip.Window.window ? tooltip.Window.window.contentItem : null
        if (!root || !tooltip.anchorItem)
            return
        const a = tooltip.anchorItem.mapToItem(root, 0, 0)
        const p = M3TooltipBridge.position(Qt.rect(a.x, a.y, tooltip.anchorItem.width, tooltip.anchorItem.height),
                                           Qt.size(tooltip.width, tooltip.height), Qt.size(root.width, root.height))
        const local = tooltip.anchorItem.mapFromItem(root, p.x, p.y)
        tooltip.x = local.x
        tooltip.y = local.y
    }

    Timer {
        id: delay
        property bool elapsed: false
        interval: M3TooltipBridge.delay
        onTriggered: delay.elapsed = true
    }

    Rectangle {
        anchors.fill: parent
        radius: M3TooltipBridge.radius
        // Google's plain tooltip: container "inverse surface", text "inverse on surface"
        color: M3Color.inverseSurface
    }

    Text {
        id: label
        anchors.centerIn: parent
        text: tooltip.text
        color: M3Color.inverseOnSurface
        font: M3Font.font(M3TooltipBridge.textRole)
        lineHeight: M3Font.lineHeight(M3TooltipBridge.textRole)
        lineHeightMode: Text.FixedHeight
    }
}
