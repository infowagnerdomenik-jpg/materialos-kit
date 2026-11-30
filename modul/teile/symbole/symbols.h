// Brücke der Symbole: reicht den SVG-Pfad eines Symbols aus Rust (mod.rs) an QML weiter. Entscheidet nichts.

#pragma once

#include <QObject>
#include <QString>
#include <QtQml/qqmlregistration.h>

#include <cstddef>

extern "C" {
const char *m3e_symbol_path(const char *name, std::size_t nameLen, bool filled, std::size_t *len);
double m3e_symbol_view_box();
double m3e_symbol_default_size();
}

class SymbolsBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3SymbolsBridge)
    QML_SINGLETON
    Q_PROPERTY(double viewBox READ viewBox CONSTANT)
    Q_PROPERTY(double defaultSize READ defaultSize CONSTANT)

public:
    using QObject::QObject;

    double viewBox() const { return m3e_symbol_view_box(); }
    double defaultSize() const { return m3e_symbol_default_size(); }

    Q_INVOKABLE QString path(const QString &name, bool filled) const
    {
        const QByteArray utf8 = name.toUtf8();
        std::size_t len = 0;
        const char *data = m3e_symbol_path(utf8.constData(), std::size_t(utf8.size()), filled, &len);
        return QString::fromUtf8(data, qsizetype(len));
    }
};
