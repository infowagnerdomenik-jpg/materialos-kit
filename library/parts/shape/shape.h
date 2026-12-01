// Bridge of shape: passes the radii of a shape text from Rust (mod.rs) to QML. Decides nothing; reports a
// wrong shape text once in the log (with Rust's message).

#pragma once

#include <QObject>
#include <QSet>
#include <QString>
#include <QVariantList>
#include <QtQml/qqmlregistration.h>

#include <cstddef>
#include <cstdint>

extern "C" {
bool m3e_shape_radii(const char *text, std::size_t len, double width, double height, double *out);
std::size_t m3e_shape_error(const char *text, std::size_t len, char *buf, std::size_t cap);
const char *m3e_shape_corner_name(uint32_t index, std::size_t *len);
}

class ShapeBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3ShapeBridge)
    QML_SINGLETON

public:
    using QObject::QObject;

    /// Radii (top-left, top-right, bottom-right, bottom-left) of a shape text for a size.
    Q_INVOKABLE QVariantList radii(const QString &shape, double width, double height)
    {
        const QByteArray text = shape.toUtf8();
        double r[4] = {0, 0, 0, 0};
        if (!m3e_shape_radii(text.constData(), std::size_t(text.size()), width, height, r) && !m_reported.contains(shape)) {
            m_reported.insert(shape);
            char buf[256];
            const std::size_t n = m3e_shape_error(text.constData(), std::size_t(text.size()), buf, sizeof buf);
            qWarning("M3E shape: %s", QByteArray(buf, qsizetype(n)).constData());
        }
        return {r[0], r[1], r[2], r[3]};
    }

    /// A corner style (M3Theme.Corner) as shape text ("large").
    Q_INVOKABLE static QString cornerName(int index)
    {
        std::size_t len = 0;
        const char *name = m3e_shape_corner_name(uint32_t(index), &len);
        return QString::fromUtf8(name, qsizetype(len));
    }

private:
    QSet<QString> m_reported;
};
