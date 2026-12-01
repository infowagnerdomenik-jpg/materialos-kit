// Bridge of the icon button: passes what the button is (measures, shapes per state, roles) from Rust
// (mod.rs) to QML. Decides nothing; roles and shapes as names for M3Surface.

#pragma once

#include <QObject>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

#include <cstdint>

#include "shape.h"
#include "surface.h"

extern "C" {
struct M3eIconButtonInput {
    uint32_t size, width, shape, style;
    bool toggle, selected;
    int32_t corner, pressedCorner, selectedCorner;
};
struct M3eIconButtonMetrics {
    double width, height, iconSize, outlineWidth, targetWidth, targetHeight;
};
struct M3eIconButtonLook {
    M3eIconButtonMetrics metrics;
    uint32_t restCorner, pressedCorner, selectedCorner;
    int32_t containerRole, contentRole, outlineRole;
};
M3eIconButtonLook m3e_icon_button_look(M3eIconButtonInput input);
}

class IconButtonBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3IconButtonBridge)
    QML_SINGLETON

public:
    using QObject::QObject;

    /// What the button is (numbers as in mod.rs; corners −1 = Google's style). Keys: width, height, iconSize,
    /// outlineWidth, targetWidth, targetHeight, shape, pressedShape, selectedShape (shape texts), container
    /// ("none" or a role), content ("" = matching), outline ("" = none).
    Q_INVOKABLE QVariantMap look(int size, int width, int shape, int style, bool toggle, bool selected, int corner,
                                 int pressedCorner, int selectedCorner) const
    {
        const M3eIconButtonLook l = m3e_icon_button_look({uint32_t(size), uint32_t(width), uint32_t(shape), uint32_t(style),
                                                          toggle, selected, corner, pressedCorner, selectedCorner});
        return {
            {QStringLiteral("width"), l.metrics.width},
            {QStringLiteral("height"), l.metrics.height},
            {QStringLiteral("iconSize"), l.metrics.iconSize},
            {QStringLiteral("outlineWidth"), l.metrics.outlineWidth},
            {QStringLiteral("targetWidth"), l.metrics.targetWidth},
            {QStringLiteral("targetHeight"), l.metrics.targetHeight},
            {QStringLiteral("shape"), ShapeBridge::cornerName(int(l.restCorner))},
            {QStringLiteral("pressedShape"), ShapeBridge::cornerName(int(l.pressedCorner))},
            {QStringLiteral("selectedShape"), ShapeBridge::cornerName(int(l.selectedCorner))},
            {QStringLiteral("container"), SurfaceBridge::roleName(l.containerRole)},
            {QStringLiteral("content"), SurfaceBridge::roleName(l.contentRole)},
            {QStringLiteral("outline"), SurfaceBridge::roleName(l.outlineRole)},
        };
    }
};
