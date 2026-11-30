// Icon from Material Symbols Rounded, in any color and size (path from Rust, drawn as a shape).
//
//   M3Icon { name: "close"; color: "black" }
//   M3Icon { name: "favorite"; filled: true; size: 32 }

import QtQuick
import QtQuick.Shapes

Item {
    id: icon

    /// Name as used by Google (e.g. `close_fullscreen`); must be registered (ICONS).
    property string name
    property bool filled: false
    property color color: "black"
    property real size: M3IconsBridge.defaultSize

    implicitWidth: size
    implicitHeight: size

    Shape {
        width: M3IconsBridge.viewBox
        height: M3IconsBridge.viewBox
        preferredRendererType: Shape.CurveRenderer
        // original drawing area 0 −960 960 960 → 0 … size
        transform: [
            Translate { y: M3IconsBridge.viewBox },
            Scale { xScale: icon.width / M3IconsBridge.viewBox; yScale: icon.height / M3IconsBridge.viewBox }
        ]

        ShapePath {
            fillColor: icon.color
            strokeColor: "transparent"
            PathSvg { path: M3IconsBridge.path(icon.name, icon.filled) }
        }
    }
}
