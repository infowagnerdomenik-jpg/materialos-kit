// Standardfenster: die Grundlage jeder App. Standardlayout: oben die Leiste, darunter die Hauptseite.
// Die Leiste des Systems ist ausgeblendet – die eigene Leiste (Teil „leiste“) ersetzt sie.
//
// Leiste und Hauptseite liegen in einem gemeinsamen Rahmen: Seine Ecken sind rund (Radius aus Rust) und
// werden eckig, wenn das Fenster den Bildschirm füllt. Der Rahmen wird noch weiter ausgebaut.

import QtQuick
import QtQuick.Effects

Window {
    id: window

    /// Leiste der App (eigene Datei, z. B. app/Leiste.qml); ohne Angabe die Standardleiste.
    property Component titleBar: M3TitleBar {}
    /// Hauptseite der App.
    property Component page

    readonly property bool fillsScreen: window.visibility === Window.Maximized
                                        || window.visibility === Window.FullScreen
    readonly property real cornerRadius: M3WindowBridge.cornerRadius(window.fillsScreen)

    visible: true
    color: "transparent"
    flags: Qt.Window | Qt.FramelessWindowHint

    /// Der gemeinsame Rahmen von Leiste und Hauptseite.
    Item {
        id: frame
        anchors.fill: parent
        // Sprachen von rechts nach links: alles gespiegelt (die Leiste ordnet ihre Knöpfe selbst)
        LayoutMirroring.enabled: Qt.application.layoutDirection === Qt.RightToLeft
        LayoutMirroring.childrenInherit: true
        layer.enabled: window.cornerRadius > 0
        layer.effect: MultiEffect {
            maskEnabled: true
            maskSource: frameMask
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }

        Rectangle {
            anchors.fill: parent
            color: M3WindowBridge.backgroundColor
        }

        Loader {
            anchors.top: titleBarSlot.bottom
            anchors.bottom: parent.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            sourceComponent: window.page
        }

        // nach der Hauptseite: Hinweise der Leiste liegen über ihr
        Loader {
            id: titleBarSlot
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            sourceComponent: window.titleBar
        }
    }

    /// Form des Rahmens (unsichtbar, nur als Maske).
    Item {
        id: frameMask
        width: frame.width
        height: frame.height
        visible: false
        layer.enabled: true
        layer.smooth: true

        Rectangle {
            anchors.fill: parent
            radius: window.cornerRadius
            color: "black"
            antialiasing: true
        }
    }
}
