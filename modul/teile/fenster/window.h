// Brücke des Fensters: macht beim Start den Untergrund durchsichtig (für runde Ecken, nur wenn Rust das
// will) und reicht Eckenradius und Hintergrund an QML weiter. Entscheidet nichts.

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

/// Läuft beim Anlegen der App (vor dem ersten Fenster), genau einmal.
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

    /// Eckenradius; `fillsScreen`: maximiert oder Vollbild.
    Q_INVOKABLE double cornerRadius(bool fillsScreen) const { return m3e_window_corner_radius(fillsScreen); }
};
