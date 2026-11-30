// Leiste: die eigene Fensterleiste oben im Standardlayout. Jede App hat ihre Leiste in einer eigenen Datei
// (z. B. app/Leiste.qml) und setzt sie ins Fenster (M3Window.titleBar).
// Bisher: Höhe (aus Rust) und Verschieben des Fensters. Knöpfe, Menüs und Fensterknöpfe folgen.

import QtQuick

Item {
    implicitHeight: M3TitleBarBridge.height

    DragHandler {
        target: null
        onActiveChanged: if (active) Window.window.startSystemMove()
    }
}
