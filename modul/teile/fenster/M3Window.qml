// Standardfenster: die Grundlage jeder App. Standardlayout: oben die Leiste, darunter die Hauptseite.
// Die Leiste des Systems ist ausgeblendet – die eigene Leiste (Teil „leiste“) ersetzt sie.

import QtQuick

Window {
    /// Leiste der App (eigene Datei, z. B. app/Leiste.qml); ohne Angabe die Standardleiste.
    property Component titleBar: M3TitleBar {}
    /// Hauptseite der App.
    property Component page

    visible: true
    flags: Qt.Window | Qt.FramelessWindowHint

    Loader {
        id: titleBarSlot
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        sourceComponent: titleBar
    }

    Loader {
        anchors.top: titleBarSlot.bottom
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        sourceComponent: page
    }
}
