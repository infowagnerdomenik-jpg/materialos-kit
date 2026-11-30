// A window button of the title bar (minimize, maximize/restore, close): icon and text come from Rust; what
// it does is decided by the title bar.

import QtQuick

M3TitleBarButton {
    /// Value of M3TitleBarBridge.WindowButton.
    property int kind
    property bool maximized: false

    icon: M3TitleBarBridge.buttonIcon(kind, maximized)
    text: qsTr(M3TitleBarBridge.buttonTextKey(kind, maximized))
}
