// Ein Fensterknopf der Leiste (verkleinern, vergrößern/wiederherstellen, schließen): Symbol und Text
// kommen aus Rust; was er tut, entscheidet die Leiste.

import QtQuick

M3TitleBarButton {
    /// Wert von M3TitleBarBridge.WindowButton.
    property int kind
    property bool maximized: false

    icon: M3TitleBarBridge.buttonIcon(kind, maximized)
    text: qsTr(M3TitleBarBridge.buttonTextKey(kind, maximized))
}
