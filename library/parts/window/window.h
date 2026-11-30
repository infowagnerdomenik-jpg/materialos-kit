// Bridge of the window: makes the surface transparent at startup (for round corners, only if Rust wants
// that) and passes corner radius and background to QML. Decides nothing.

#pragma once

#include <QColor>
#include <QCoreApplication>
#include <QObject>
#include <QQuickWindow>
#include <QtQml/qqmlregistration.h>

#include <cstdint>

extern "C" {
bool m3e_window_framed();
double m3e_window_corner_radius(bool fillsScreen);
uint32_t m3e_window_background_color();
}

/// Runs when the app is created (before the first window), exactly once.
inline void m3eStartWindow()
{
    static bool started = false;
    if (started)
        return;
    started = true;
    if (m3e_window_framed())
        QQuickWindow::setDefaultAlphaBuffer(true);
}
Q_COREAPP_STARTUP_FUNCTION(m3eStartWindow)

class WindowBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3WindowBridge)
    QML_SINGLETON
    Q_PROPERTY(QColor backgroundColor READ backgroundColor CONSTANT)

public:
    using QObject::QObject;

    QColor backgroundColor() const { return QColor::fromRgba(m3e_window_background_color()); }

    /// Corner radius; `fillsScreen`: maximized or full screen.
    Q_INVOKABLE double cornerRadius(bool fillsScreen) const { return m3e_window_corner_radius(fillsScreen); }
};
