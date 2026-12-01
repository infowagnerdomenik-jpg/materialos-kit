// Blurred background: shows the part of `source` that lies behind this item, softened, cut to the item's
// shape (corner radii). Goes under the element's own see-through surface. Only ever an option of an element
// (e.g. M3Menu { blur: true }) – never glass (see mod.rs).
//
//   M3Blur { anchors.fill: parent; source: window.content; topLeftRadius: 16; … }

import QtQuick
import QtQuick.Effects

Item {
    id: blur

    /// What lies behind (e.g. M3Window.content); must not contain this item.
    property Item source
    property real topLeftRadius: 0
    property real topRightRadius: 0
    property real bottomLeftRadius: 0
    property real bottomRightRadius: 0

    // captured around the item by the blur radius, so that the edges are softened from real content too
    readonly property real margin: M3BlurBridge.radius

    function capture() {
        if (!blur.source)
            return
        const p = blur.mapToItem(blur.source, -blur.margin, -blur.margin)
        const r = Qt.rect(p.x, p.y, blur.width + 2 * blur.margin, blur.height + 2 * blur.margin)
        const old = capturedArea.sourceRect
        if (r.x !== old.x || r.y !== old.y || r.width !== old.width || r.height !== old.height)
            capturedArea.sourceRect = r
    }

    ShaderEffectSource {
        id: capturedArea
        sourceItem: blur.source
        live: true
        visible: false
    }

    // the position may change in every frame (opening, moving): capture again while visible
    FrameAnimation {
        running: blur.visible && blur.source !== null
        onTriggered: blur.capture()
    }

    MultiEffect {
        x: -blur.margin
        y: -blur.margin
        width: blur.width + 2 * blur.margin
        height: blur.height + 2 * blur.margin
        source: capturedArea
        autoPaddingEnabled: false
        blurEnabled: true
        blur: 1.0
        blurMax: Math.round(M3BlurBridge.radius)
        maskEnabled: true
        maskSource: shape
        maskThresholdMin: 0.5
        maskSpreadAtMin: 1
    }

    // shape of the item inside the captured area (invisible, only a mask)
    Item {
        id: shape
        width: blur.width + 2 * blur.margin
        height: blur.height + 2 * blur.margin
        visible: false
        layer.enabled: true
        layer.smooth: true

        Rectangle {
            x: blur.margin
            y: blur.margin
            width: blur.width
            height: blur.height
            color: "black"
            antialiasing: true
            topLeftRadius: blur.topLeftRadius
            topRightRadius: blur.topRightRadius
            bottomLeftRadius: blur.bottomLeftRadius
            bottomRightRadius: blur.bottomRightRadius
        }
    }
}
