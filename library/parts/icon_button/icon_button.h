// Bridge of the icon button: passes its look (size, corner style, color roles per state) from Rust (mod.rs)
// to QML. Decides nothing.

#pragma once

#include <QObject>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

#include <cstdint>

extern "C" {
struct M3eIconButtonState {
    bool hovered, focused, pressed, dragged;
};
struct M3eIconButtonInput {
    uint32_t size, width, shape, style;
    bool toggle, selected, enabled;
    M3eIconButtonState state;
    int32_t corner, pressedCorner, selectedCorner;
};
struct M3eIconButtonMetrics {
    double width, height, iconSize, outlineWidth, targetWidth, targetHeight;
};
struct M3eIconButtonLook {
    M3eIconButtonMetrics metrics;
    uint32_t corner;
    int32_t containerRole;
    double containerOpacity;
    int32_t contentRole;
    double contentOpacity;
    int32_t outlineRole;
    double outlineOpacity;
    double stateLayerOpacity;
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

    /// The look for what the button is and its state (numbers as in mod.rs; corners −1 = Google's style).
    /// Keys: width, height, iconSize, outlineWidth, targetWidth, targetHeight, corner, containerRole,
    /// containerOpacity, contentRole, contentOpacity, outlineRole, outlineOpacity, stateLayerOpacity.
    Q_INVOKABLE QVariantMap look(int size, int width, int shape, int style, bool toggle, bool selected, bool enabled,
                                 bool hovered, bool focused, bool pressed, int corner, int pressedCorner,
                                 int selectedCorner) const
    {
        const M3eIconButtonLook l = m3e_icon_button_look({uint32_t(size), uint32_t(width), uint32_t(shape), uint32_t(style),
                                                          toggle, selected, enabled, {hovered, focused, pressed, false},
                                                          corner, pressedCorner, selectedCorner});
        return {
            {QStringLiteral("width"), l.metrics.width},
            {QStringLiteral("height"), l.metrics.height},
            {QStringLiteral("iconSize"), l.metrics.iconSize},
            {QStringLiteral("outlineWidth"), l.metrics.outlineWidth},
            {QStringLiteral("targetWidth"), l.metrics.targetWidth},
            {QStringLiteral("targetHeight"), l.metrics.targetHeight},
            {QStringLiteral("corner"), int(l.corner)},
            {QStringLiteral("containerRole"), l.containerRole},
            {QStringLiteral("containerOpacity"), l.containerOpacity},
            {QStringLiteral("contentRole"), l.contentRole},
            {QStringLiteral("contentOpacity"), l.contentOpacity},
            {QStringLiteral("outlineRole"), l.outlineRole},
            {QStringLiteral("outlineOpacity"), l.outlineOpacity},
            {QStringLiteral("stateLayerOpacity"), l.stateLayerOpacity},
        };
    }
};
