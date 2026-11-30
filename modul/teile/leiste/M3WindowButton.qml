// Ein Fensterknopf der Leiste (verkleinern, vergrößern/wiederherstellen, schließen). Was er tut, entscheidet
// die Leiste; hier nur Fläche und Symbol. Aussehen (Zustände, Farben) folgt.

import QtQuick

Item {
    id: button

    /// Wert von M3TitleBarBridge.WindowButton.
    property int kind
    property bool maximized: false

    signal activated()

    width: M3TitleBarBridge.buttonSize
    height: M3TitleBarBridge.buttonSize

    M3Icon {
        anchors.centerIn: parent
        name: M3TitleBarBridge.buttonIcon(button.kind, button.maximized)
    }

    TapHandler {
        onTapped: button.activated()
    }
}
