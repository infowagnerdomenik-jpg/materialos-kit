// Surface of an element: its color role (chosen by Rust by contrast to what it lies on – or the role written
// down), the roles for its content, Google's shadows, the blurred background as an option, outline, state
// layer, ripples and the keyboard focus (a ring only when blurred). Everything comes from Rust (mod.rs);
// the element only says what it is:
//
//   M3Surface {
//       defaultColor: "surface_container_highest"   // the element's default ("none": no color of its own)
//       color: ""                                    // written role (app / this place) – always applies
//       contentColorRole: ""                         // a content role written down (else the matching one)
//       shape: "full"; pressedShape: "small"
//       elevation: 2
//       interaction: myInteraction                   // M3Interaction: state layer, ripples, focus
//       M3Icon { color: parent.contentColor … }      // content: uses contentColor / contentVariantColor
//   }
//
// It is what everything inside lies on (other surfaces find it by themselves).

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Effects

M3SurfaceArea {
    id: surface

    /// The element's default role ("surface_container_highest", "secondary_container" …; "none": no color of
    /// its own – it shows what it lies on).
    property string defaultColor: "surface_container"
    /// A role written down by the app or at this place; always applies (warns if it stands out too little).
    property string color: ""
    /// The written role is meant to stand out little: no warning.
    property bool acceptLowContrast: false
    /// A content role written down (e.g. "primary"); "": the one matching the surface.
    property string contentColorRole: ""
    /// Name for warnings (e.g. the element's name).
    property string where: "M3Surface"

    /// Google's elevation level 0 … 5 (shadows).
    property int elevation: 0

    /// Shape as text (part "shape": "large", "12", four values) – at rest and per state ("" = at rest).
    property string shape: "none"
    property string hoveredShape: ""
    property string focusedShape: ""
    property string selectedShape: ""
    property string draggedShape: ""
    property string pressedShape: ""
    property int shapeSpeed: M3Motion.Fast
    property int shapeKind: M3Motion.Spatial

    /// The element's interaction (state layer, ripples, focus); none: a plain surface.
    property M3Interaction interaction: null
    property bool selected: false

    /// Option: see-through, with the background blurred (never glass). `backdrop`: what lies behind.
    property bool blur: false
    property Item backdrop: null

    /// Outline: role name ("" = none) and width.
    property string outline: ""
    property real outlineWidth: 1

    default property alias content: contentLayer.data

    readonly property var choice: M3SurfaceBridge.choose(M3SurfaceBridge.roleIndex(surface.defaultColor),
                                                        M3SurfaceBridge.roleIndex(surface.color),
                                                        surface.acceptLowContrast,
                                                        M3SurfaceBridge.roleIndex(surface.contentColorRole),
                                                        surface.enabledState, surface.underlay, M3Color.roles)
    readonly property color containerColor: M3Color.roles[surface.choice.role]
    /// Colors for the content on this surface, and their opacity (disabled: 38 %).
    readonly property color contentColor: M3Color.roles[surface.choice.content]
    readonly property color contentVariantColor: M3Color.roles[surface.choice.contentVariant]
    readonly property real contentOpacity: surface.choice.contentOpacity

    readonly property bool ring: M3SurfaceBridge.focusRing(surface.blur)
    readonly property bool hovered: surface.interaction !== null && surface.interaction.hovered
    readonly property bool pressed: surface.interaction !== null && surface.interaction.pressed
    readonly property bool focusVisible: surface.interaction !== null && surface.interaction.focusVisible
    readonly property bool dragged: surface.interaction !== null && surface.interaction.dragged
    readonly property bool enabledState: surface.enabled && (surface.interaction === null || surface.interaction.enabled)

    readonly property real topLeftRadius: corners.topLeft
    readonly property real topRightRadius: corners.topRight
    readonly property real bottomRightRadius: corners.bottomRight
    readonly property real bottomLeftRadius: corners.bottomLeft

    role: surface.choice.role
    onChoiceChanged: if (surface.choice.warn) M3SurfaceBridge.warn(surface.where, surface.color, surface.choice.contrast)

    M3Corners {
        id: corners
        shape: M3SurfaceBridge.shapeFor(surface.hovered, surface.focusVisible, surface.pressed, surface.dragged,
                                        surface.selected, surface.enabledState, surface.shape, surface.hoveredShape,
                                        surface.focusedShape, surface.selectedShape, surface.draggedShape,
                                        surface.pressedShape)
        width: surface.width
        height: surface.height
        speed: surface.shapeSpeed
        kind: surface.shapeKind
    }

    component Shape: Rectangle {
        topLeftRadius: corners.topLeft
        topRightRadius: corners.topRight
        bottomRightRadius: corners.bottomRight
        bottomLeftRadius: corners.bottomLeft
        antialiasing: true
    }

    component Stroke: Rectangle {
        required property real inset
        required property real strokeWidth
        required property int strokeRole
        anchors.fill: parent
        anchors.margins: inset
        color: "transparent"
        border.width: strokeWidth
        border.color: M3Color.roles[strokeRole]
        topLeftRadius: M3Theme.nestedRadius(corners.topLeft, inset)
        topRightRadius: M3Theme.nestedRadius(corners.topRight, inset)
        bottomRightRadius: M3Theme.nestedRadius(corners.bottomRight, inset)
        bottomLeftRadius: M3Theme.nestedRadius(corners.bottomLeft, inset)
        antialiasing: true
    }

    // Google's two shadows (key and ambient) of the elevation
    Repeater {
        model: M3Theme.shadows(surface.elevation, surface.width, surface.height)
        delegate: Item {
            id: shadowLayer
            required property var modelData
            anchors.fill: parent
            visible: shadowLayer.modelData.opacity > 0 && surface.choice.filled
            layer.enabled: shadowLayer.visible
            layer.effect: MultiEffect {
                shadowEnabled: true
                shadowColor: M3Color.shadow
                shadowOpacity: shadowLayer.modelData.opacity
                shadowVerticalOffset: shadowLayer.modelData.offsetY
                shadowHorizontalOffset: 0
                shadowScale: shadowLayer.modelData.scale
                shadowBlur: 1.0
                blurMax: Math.max(1, Math.round(shadowLayer.modelData.blur))
            }

            Shape {
                anchors.fill: parent
                color: surface.containerColor
            }
        }
    }

    // option: the blurred background under the see-through surface
    M3Blur {
        anchors.fill: parent
        visible: surface.blur && surface.choice.filled
        source: surface.backdrop
        topLeftRadius: corners.topLeft
        topRightRadius: corners.topRight
        bottomRightRadius: corners.bottomRight
        bottomLeftRadius: corners.bottomLeft
    }

    // the surface's own color (see-through when blurred; faint when disabled)
    Shape {
        anchors.fill: parent
        visible: surface.choice.filled
        color: Qt.rgba(surface.containerColor.r, surface.containerColor.g, surface.containerColor.b,
                       surface.choice.containerOpacity * (surface.blur ? M3SurfaceBridge.blurOpacity() : 1.0))
    }

    // outline
    Shape {
        anchors.fill: parent
        visible: surface.outline !== ""
        color: "transparent"
        border.width: surface.outlineWidth
        border.color: surface.outline !== "" ? M3Color.roles[M3SurfaceBridge.roleIndex(surface.outline)] : "transparent"
    }

    // state layer in the content's color; the focus shows here unless the surface has a ring
    Shape {
        anchors.fill: parent
        color: surface.contentColor
        opacity: stateLayer.value

        M3Spring {
            id: stateLayer
            target: M3InteractionBridge.stateLayer(surface.hovered, surface.focusVisible && !surface.ring, surface.pressed,
                                                  surface.dragged, surface.enabledState)
            speed: M3Motion.Fast
            kind: M3Motion.Effects
            threshold: 0.001
        }
    }

    // ripples, cut to the shape
    Item {
        id: ripples
        anchors.fill: parent
        visible: surface.interaction !== null && surface.interaction.ripples.length > 0
        layer.enabled: ripples.visible
        layer.effect: MultiEffect {
            maskEnabled: true
            maskSource: rippleMask
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }

        Repeater {
            model: surface.interaction !== null ? surface.interaction.ripples : []
            delegate: Rectangle {
                required property var modelData
                x: modelData.x - modelData.radius
                y: modelData.y - modelData.radius
                width: 2 * modelData.radius
                height: width
                radius: width / 2
                color: surface.contentColor
                opacity: modelData.opacity
            }
        }
    }

    Item {
        id: rippleMask
        anchors.fill: parent
        visible: false
        layer.enabled: ripples.visible

        Shape {
            anchors.fill: parent
            color: "black"
        }
    }

    // Google's inset focus ring – only on blurred surfaces
    Item {
        id: focusRing
        anchors.fill: parent
        visible: surface.ring && surface.focusVisible

        readonly property var spec: M3SurfaceBridge.ring()

        Stroke {
            inset: focusRing.spec.innerInset
            strokeWidth: focusRing.spec.innerWidth
            strokeRole: focusRing.spec.innerRole
        }
        Stroke {
            inset: focusRing.spec.outerInset
            strokeWidth: focusRing.spec.outerWidth
            strokeRole: focusRing.spec.outerRole
        }
    }

    // the element's content
    Item {
        id: contentLayer
        anchors.fill: parent
    }
}
