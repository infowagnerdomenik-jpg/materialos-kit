// Brücke der Leiste: reicht Werte aus Rust (mod.rs) an QML weiter. Entscheidet nichts.

#pragma once

#include <QObject>
#include <QtQml/qqmlregistration.h>

extern "C" double m3e_title_bar_height();

class TitleBarBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3TitleBarBridge)
    QML_SINGLETON
    Q_PROPERTY(double height READ height CONSTANT)

public:
    using QObject::QObject;

    double height() const { return m3e_title_bar_height(); }
};
