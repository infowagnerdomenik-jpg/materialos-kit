// The four corner radii of a shape, animated: give the shape as text ("large", "12",
// "large large small small" = top-left, top-right, bottom-right, bottom-left) and the size; Rust resolves it
// (theme scale or own px, never more than half the shorter side). A change of shape moves on the spring
// the element names.
//
//   M3Corners { id: corners; shape: pressed ? "small" : "full"; width: w; height: h }
//   Rectangle { topLeftRadius: corners.topLeft; … }

import QtQuick

QtObject {
    id: corners

    property string shape: "none"
    property real width: 0
    property real height: 0
    property int speed: M3Motion.Fast
    property int kind: M3Motion.Spatial

    readonly property var target: M3ShapeBridge.radii(corners.shape, corners.width, corners.height)
    // a spatial spring overshoots – a radius never goes below 0
    readonly property real topLeft: Math.max(0, tl.value)
    readonly property real topRight: Math.max(0, tr.value)
    readonly property real bottomRight: Math.max(0, br.value)
    readonly property real bottomLeft: Math.max(0, bl.value)

    readonly property M3Spring tl: M3Spring { target: corners.target[0]; speed: corners.speed; kind: corners.kind; threshold: 0.05 }
    readonly property M3Spring tr: M3Spring { target: corners.target[1]; speed: corners.speed; kind: corners.kind; threshold: 0.05 }
    readonly property M3Spring br: M3Spring { target: corners.target[2]; speed: corners.speed; kind: corners.kind; threshold: 0.05 }
    readonly property M3Spring bl: M3Spring { target: corners.target[3]; speed: corners.speed; kind: corners.kind; threshold: 0.05 }
}
