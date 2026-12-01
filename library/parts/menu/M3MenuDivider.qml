// Divider between items of a menu group (Google: horizontal divider, 12 aside, 2 above and below).

import QtQuick

Item {
    id: divider

    readonly property var metrics: M3MenuBridge.metrics

    width: parent ? parent.width : 0
    implicitWidth: 0
    implicitHeight: divider.metrics.dividerThickness + 2 * divider.metrics.dividerPaddingY

    Rectangle {
        x: divider.metrics.dividerPaddingX
        y: divider.metrics.dividerPaddingY
        width: divider.width - 2 * divider.metrics.dividerPaddingX
        height: divider.metrics.dividerThickness
        color: M3Color.roles[M3MenuBridge.groupColors(M3Menu.Standard, false).dividerRole]
    }
}
