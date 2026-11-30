// Bridge of the tooltip: passes delay, measures, colors and position from Rust (mod.rs) to QML. Decides nothing.

#pragma once

#include <QColor>
#include <QObject>
#include <QPointF>
#include <QRectF>
#include <QtQml/qqmlregistration.h>

#include <cstdint>

extern "C" {
struct M3eTooltipMetrics {
    double minHeight, padding, radius, fontSize;
};
struct M3eRect {
    double x, y, width, height;
};
struct M3ePoint {
    double x, y;
};
uint32_t m3e_tooltip_delay_ms();
M3eTooltipMetrics m3e_tooltip_metrics();
uint32_t m3e_tooltip_container_color();
uint32_t m3e_tooltip_text_color();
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
    Q_PROPERTY(double radius READ radius CONSTANT)
    Q_PROPERTY(double fontSize READ fontSize CONSTANT)
    Q_PROPERTY(QColor containerColor READ containerColor CONSTANT)
    Q_PROPERTY(QColor textColor READ textColor CONSTANT)

public:
    using QObject::QObject;

    int delay() const { return int(m3e_tooltip_delay_ms()); }
    double minHeight() const { return m3e_tooltip_metrics().minHeight; }
    double padding() const { return m3e_tooltip_metrics().padding; }
    double radius() const { return m3e_tooltip_metrics().radius; }
    double fontSize() const { return m3e_tooltip_metrics().fontSize; }
    QColor containerColor() const { return QColor::fromRgba(m3e_tooltip_container_color()); }
    QColor textColor() const { return QColor::fromRgba(m3e_tooltip_text_color()); }

    /// Position in the window for an element (rectangle in the window), own size and window size.
    Q_INVOKABLE QPointF position(const QRectF &anchor, const QSizeF &size, const QSizeF &window) const
    {
        const M3ePoint p = m3e_tooltip_position({anchor.x(), anchor.y(), anchor.width(), anchor.height()},
                                                {0, 0, size.width(), size.height()},
                                                {0, 0, window.width(), window.height()});
        return {p.x, p.y};
    }
};
