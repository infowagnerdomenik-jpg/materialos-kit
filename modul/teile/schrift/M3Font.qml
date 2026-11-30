// Schrift Google Sans Flex: lädt die Datei des Teils und nennt ihren Familiennamen.
//
//   Text { font.family: M3Font.family }

pragma Singleton

import QtQuick

QtObject {
    readonly property string family: loader.name
    readonly property bool ready: loader.status === FontLoader.Ready

    readonly property FontLoader loader: FontLoader {
        source: Qt.resolvedUrl("GoogleSansFlex.ttf")
    }
}
