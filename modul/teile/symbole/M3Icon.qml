// Symbol aus Material Symbols Rounded, in beliebiger Farbe und Größe (Pfad aus Rust, gezeichnet als Form).
//
//   M3Icon { name: "close"; color: "black" }
//   M3Icon { name: "favorite"; filled: true; size: 32 }

import QtQuick
import QtQuick.Shapes

Item {
    id: icon

    /// Name wie bei Google (z. B. `close_fullscreen`); muss angemeldet sein (SYMBOLS).
    property string name
    property bool filled: false
    property color color: "black"
    property real size: M3SymbolsBridge.defaultSize

    implicitWidth: size
    implicitHeight: size

    Shape {
        width: M3SymbolsBridge.viewBox
        height: M3SymbolsBridge.viewBox
        preferredRendererType: Shape.CurveRenderer
        // Original-Zeichenbereich 0 −960 960 960 → 0 … Größe
        transform: [
            Translate { y: M3SymbolsBridge.viewBox },
            Scale { xScale: icon.width / M3SymbolsBridge.viewBox; yScale: icon.height / M3SymbolsBridge.viewBox }
        ]

        ShapePath {
            fillColor: icon.color
            strokeColor: "transparent"
            PathSvg { path: M3SymbolsBridge.path(icon.name, icon.filled) }
        }
    }
}
