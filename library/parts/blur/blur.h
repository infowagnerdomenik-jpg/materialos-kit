// Bridge of blur: passes its strength from Rust (mod.rs) to QML. Decides nothing.

#pragma once

#include <QObject>
#include <QtQml/qqmlregistration.h>

extern "C" {
double m3e_blur_radius();
}

class BlurBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3BlurBridge)
    QML_SINGLETON
    /// Largest blur radius in px.
    Q_PROPERTY(double radius READ radius CONSTANT)

public:
    using QObject::QObject;
    double radius() const { return m3e_blur_radius(); }
};
