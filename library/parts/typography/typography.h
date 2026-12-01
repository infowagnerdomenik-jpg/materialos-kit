// Bridge of typography: passes the measures of Google's type roles from Rust (mod.rs) to QML. Decides nothing.

#pragma once

#include <QObject>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

#include <cstdint>

extern "C" {
struct M3eTypeStyle {
    double size, lineHeight, tracking;
    uint32_t weight;
};
M3eTypeStyle m3e_typography_style(uint32_t role, bool emphasized);
}

class TypographyBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3TypographyBridge)
    QML_SINGLETON

public:
    using QObject::QObject;

    /// Size, line height and tracking in px, weight (100 … 900) of a role (order as `Role` in mod.rs).
    Q_INVOKABLE QVariantMap style(int role, bool emphasized) const
    {
        const M3eTypeStyle s = m3e_typography_style(uint32_t(role), emphasized);
        return {
            {QStringLiteral("size"), s.size},
            {QStringLiteral("lineHeight"), s.lineHeight},
            {QStringLiteral("tracking"), s.tracking},
            {QStringLiteral("weight"), int(s.weight)},
        };
    }
};
