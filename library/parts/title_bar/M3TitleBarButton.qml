// Button of the title bar: an icon button extra small (32 × 32, standard style) with an 18 px icon – the size
// is decided in Rust (title_bar, our decision against Google's 20). The base for the window buttons and for
// the app's buttons in the title bar.
//
//   M3TitleBarButton { icon: "history"; text: qsTr("app.history"); onActivated: … }

import QtQuick

M3IconButton {
    signal activated()

    size: M3IconButton.ExtraSmall
    iconSize: M3TitleBarBridge.iconSize
    onClicked: activated()
}
