// Leiste: die eigene Fensterleiste oben im Standardlayout. Jede App hat ihre Leiste in einer eigenen Datei
// (z. B. app/Leiste.qml) und setzt sie ins Fenster (M3Window.titleBar).
//
// Bisher: Höhe, Verschieben (ziehen), vergrößern/wiederherstellen (doppelt klicken) und die Fensterknöpfe
// (mit Hover-Kreis, Hinweis und Namen für Bedienungshilfen in 80 Sprachen).
// Welche Knöpfe auf welcher Seite stehen, entscheidet Rust (mod.rs) – nach System, Systemeinstellung und
// Schreibrichtung; auf Android gibt es keine. Knöpfe und Menüs der App folgen.

import QtQuick

Item {
    id: bar

    readonly property Window window: bar.Window.window
    readonly property bool maximized: bar.window !== null
                                      && (bar.window.visibility === Window.Maximized
                                          || bar.window.visibility === Window.FullScreen)
    // Schreibrichtung der Sprache (der Teil „sprache“ setzt sie beim Start)
    readonly property bool rtl: Qt.application.layoutDirection === Qt.RightToLeft

    function windowAction(kind: int) {
        switch (kind) {
        case M3TitleBarBridge.Minimize:
            bar.window.showMinimized()
            break
        case M3TitleBarBridge.Maximize:
            if (bar.maximized)
                bar.window.showNormal()
            else
                bar.window.showMaximized()
            break
        case M3TitleBarBridge.Close:
            bar.window.close()
            break
        }
    }

    implicitHeight: M3TitleBarBridge.height
    // Rust liefert die Seiten schon fertig (auch gespiegelt) – Qt soll nicht noch einmal spiegeln.
    LayoutMirroring.enabled: false
    LayoutMirroring.childrenInherit: true

    DragHandler {
        target: null
        onActiveChanged: if (active) bar.window.startSystemMove()
    }

    TapHandler {
        onDoubleTapped: bar.windowAction(M3TitleBarBridge.Maximize)
    }

    Row {
        spacing: M3TitleBarBridge.buttonSpacing
        anchors.left: parent.left
        anchors.leftMargin: M3TitleBarBridge.edgePadding
        anchors.verticalCenter: parent.verticalCenter

        Repeater {
            model: M3TitleBarBridge.leftWindowButtons(bar.rtl)
            delegate: M3WindowButton {
                required property int modelData
                kind: modelData
                maximized: bar.maximized
                onActivated: bar.windowAction(kind)
            }
        }
    }

    Row {
        spacing: M3TitleBarBridge.buttonSpacing
        anchors.right: parent.right
        anchors.rightMargin: M3TitleBarBridge.edgePadding
        anchors.verticalCenter: parent.verticalCenter

        Repeater {
            model: M3TitleBarBridge.rightWindowButtons(bar.rtl)
            delegate: M3WindowButton {
                required property int modelData
                kind: modelData
                maximized: bar.maximized
                onActivated: bar.windowAction(kind)
            }
        }
    }
}
