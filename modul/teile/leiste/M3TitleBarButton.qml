// Knopf der Leiste: Symbol, Hover-Kreis, Hinweis nach längerem Zeigen und Name für Bedienungshilfen.
// Grundlage für die Fensterknöpfe und die Knöpfe der App in der Leiste.
//
//   M3TitleBarButton { icon: "history"; text: qsTr("app.history"); onActivated: … }

import QtQuick

Item {
    id: button

    /// Symbol (Material Symbols, muss angemeldet sein).
    property string icon
    property bool filled: false
    /// Text für Hinweis und Bedienungshilfen (übersetzt, z. B. qsTr("leiste.close")).
    property string text

    signal activated()

    width: M3TitleBarBridge.buttonSize
    height: M3TitleBarBridge.buttonSize

    Accessible.role: Accessible.Button
    Accessible.name: button.text
    Accessible.onPressAction: button.activated()

    Rectangle {
        anchors.fill: parent
        radius: width / 2
        color: M3TitleBarBridge.contentColor
        opacity: M3TitleBarBridge.stateOpacity(hover.hovered, tap.pressed)
    }

    M3Icon {
        anchors.centerIn: parent
        name: button.icon
        filled: button.filled
        size: M3TitleBarBridge.iconSize
        color: M3TitleBarBridge.contentColor
    }

    HoverHandler {
        id: hover
    }

    TapHandler {
        id: tap
        // nimmt den Druck ganz für sich: Ziehen und Doppelklick der Leiste reagieren auf Knöpfen nicht
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: button.activated()
    }

    M3Tooltip {
        text: button.text
        active: hover.hovered && !tap.pressed
    }
}
