// Bridge of the theme: passes the system tokens (shape, states) from Rust (mod.rs) to QML. Decides nothing.

#pragma once

#include <QObject>
#include <QtQml/qqmlregistration.h>

#include <cstdint>

extern "C" {
struct M3eState {
    bool hovered, focused, pressed, dragged;
};
double m3e_theme_corner_radius(uint32_t corner, double width, double height);
double m3e_theme_edge_radius();
double m3e_theme_nested_radius(double outer, double padding);
double m3e_theme_state_layer_opacity(M3eState state);
double m3e_theme_disabled_opacity();
}

class ThemeBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3Theme)
    QML_SINGLETON
    /// The edge of the app: the outermost corner radius (from the device or `edge` in config/theme/shape.toml).
    Q_PROPERTY(double edgeRadius READ edgeRadius CONSTANT)
    Q_PROPERTY(double disabledOpacity READ disabledOpacity CONSTANT)

public:
    /// The corner styles of Material 3 (same order as `Corner` in mod.rs).
    enum Corner { None, ExtraSmall, Small, Medium, Large, LargeIncreased, ExtraLarge, ExtraLargeIncreased, ExtraExtraLarge, Full };
    Q_ENUM(Corner)

    using QObject::QObject;

    double edgeRadius() const { return m3e_theme_edge_radius(); }
    double disabledOpacity() const { return m3e_theme_disabled_opacity(); }

    /// Radius of a corner style for an element of the given size.
    Q_INVOKABLE double cornerRadius(int corner, double width, double height) const
    {
        return m3e_theme_corner_radius(uint32_t(corner), width, height);
    }

    /// Radius of an element inside a container with radius `outer` and the given padding (optical roundness).
    Q_INVOKABLE double nestedRadius(double outer, double padding) const { return m3e_theme_nested_radius(outer, padding); }

    /// Opacity of the state layer (the strongest state applies).
    Q_INVOKABLE double stateLayerOpacity(bool hovered, bool focused, bool pressed, bool dragged) const
    {
        return m3e_theme_state_layer_opacity({hovered, focused, pressed, dragged});
    }
};
