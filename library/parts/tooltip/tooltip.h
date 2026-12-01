// Bridge of the tooltip: passes delay, measures and position from Rust (mod.rs) to QML. Decides nothing.

#pragma once

#include <QObject>
#include <QPointF>
#include <QRectF>
#include <QtQml/qqmlregistration.h>

#include <cstdint>

#include "shape.h"
#include "surface.h"

extern "C" {
int32_t m3e_tooltip_container_role();
struct M3eTooltipMetrics {
    double minHeight, padding;
    uint32_t shape;
    uint32_t textRole;
};
struct M3eRect {
    double x, y, width, height;
};
struct M3ePoint {
    double x, y;
};
uint32_t m3e_tooltip_delay_ms();
M3eTooltipMetrics m3e_tooltip_metrics();
M3ePoint m3e_tooltip_position(M3eRect anchor, M3eRect size, M3eRect window);
}

class TooltipBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3TooltipBridge)
    QML_SINGLETON
    Q_PROPERTY(int delay READ delay CONSTANT)
    Q_PROPERTY(double minHeight READ minHeight CONSTANT)
    Q_PROPERTY(double padding READ padding CONSTANT)
    /// Shape of the container (text for M3Surface) and its role.
    Q_PROPERTY(QString shape READ shape CONSTANT)
    Q_PROPERTY(QString containerRole READ containerRole CONSTANT)
    /// Type role of the text (M3Font role).
    Q_PROPERTY(int textRole READ textRole CONSTANT)

public:
    using QObject::QObject;

    int delay() const { return int(m3e_tooltip_delay_ms()); }
    double minHeight() const { return m3e_tooltip_metrics().minHeight; }
    double padding() const { return m3e_tooltip_metrics().padding; }
    QString shape() const { return ShapeBridge::cornerName(int(m3e_tooltip_metrics().shape)); }
    QString containerRole() const { return SurfaceBridge::roleName(m3e_tooltip_container_role()); }
    int textRole() const { return int(m3e_tooltip_metrics().textRole); }

    /// Position in the window for an element (rectangle in the window), own size and window size.
    Q_INVOKABLE QPointF position(const QRectF &anchor, const QSizeF &size, const QSizeF &window) const
    {
        const M3ePoint p = m3e_tooltip_position({anchor.x(), anchor.y(), anchor.width(), anchor.height()},
                                                {0, 0, size.width(), size.height()},
                                                {0, 0, window.width(), window.height()});
        return {p.x, p.y};
    }
};
