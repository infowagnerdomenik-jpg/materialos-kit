// The main page of this app: for now an overview of the icon buttons – every style in every size,
// round and square, as toggle and disabled.

pragma ComponentBehavior: Bound

import QtQuick
import M3E

Flickable {
    id: page

    contentWidth: width
    contentHeight: column.height + 48
    clip: true

    Column {
        id: column
        x: 24
        y: 24
        spacing: 16

        Repeater {
            model: [M3IconButton.Standard, M3IconButton.Filled, M3IconButton.Tonal, M3IconButton.Outlined]

            delegate: Row {
                id: styleRow
                required property int modelData
                spacing: 12

                Repeater {
                    model: [M3IconButton.ExtraSmall, M3IconButton.Small, M3IconButton.Medium,
                        M3IconButton.Large, M3IconButton.ExtraLarge]

                    delegate: M3IconButton {
                        required property int modelData
                        anchors.verticalCenter: parent.verticalCenter
                        icon: "settings"
                        style: styleRow.modelData
                        size: modelData
                    }
                }

                M3IconButton {
                    anchors.verticalCenter: parent.verticalCenter
                    icon: "palette"
                    style: styleRow.modelData
                    shape: M3IconButton.Square
                    widthOption: M3IconButton.Wide
                }

                M3IconButton {
                    anchors.verticalCenter: parent.verticalCenter
                    icon: "favorite"
                    style: styleRow.modelData
                    toggle: true
                }

                M3IconButton {
                    anchors.verticalCenter: parent.verticalCenter
                    icon: "edit"
                    style: styleRow.modelData
                    enabled: false
                }
            }
        }
    }
}
