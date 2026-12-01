// The main page of this app: for now an overview of the icon buttons – every style in every size,
// round and square, as toggle and disabled – and two menus (Google's standard and with blur).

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

        Row {
            spacing: 12

            M3IconButton {
                id: menuButton
                icon: "more_vert"
                onClicked: standardMenu.toggle(menuButton)
            }

            M3IconButton {
                id: blurButton
                icon: "more_vert"
                style: M3IconButton.Tonal
                onClicked: blurMenu.toggle(blurButton)
            }
        }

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

    component DemoMenu: M3Menu {
        M3MenuGroup {
            M3MenuItem { text: "Cut"; icon: "content_cut"; trailingText: "Ctrl+X" }
            M3MenuItem { text: "Copy"; icon: "content_copy"; trailingText: "Ctrl+C" }
            M3MenuItem { text: "Paste"; icon: "content_paste"; trailingText: "Ctrl+V"; enabled: false }
        }
        M3MenuGroup {
            label: "Sort by"
            M3MenuItem { text: "Name"; selectable: true; selected: true }
            M3MenuItem { text: "Date"; selectable: true }
            M3MenuItem { text: "Show hidden files"; supportingText: "Files starting with a dot"; checkable: true }
        }
        M3MenuGroup {
            M3MenuItem { text: "Delete"; icon: "delete" }
        }
    }

    DemoMenu {
        id: standardMenu
    }

    DemoMenu {
        id: blurMenu
        blur: true
    }
}
