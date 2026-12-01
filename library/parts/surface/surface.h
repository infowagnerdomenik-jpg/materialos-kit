// Bridge of surface: finds what a surface lies on, passes the role Rust chooses (mod.rs) to QML and reports
// warnings. Decides nothing.

#pragma once

#include <QObject>
#include <QPointer>
#include <QQuickItem>
#include <QSet>
#include <QString>
#include <QVariantList>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

#include <cstddef>
#include <cstdint>

#include "interaction.h"

extern "C" {
struct M3eSurfaceChoice {
    bool filled;
    int32_t role;
    double containerOpacity, contentOpacity;
    int32_t content, contentVariant;
    double contrast;
    bool low, warn;
};
struct M3eSurfaceRing {
    double outerWidth, outerInset;
    uint32_t outerRole;
    double innerWidth, innerInset;
    uint32_t innerRole;
};
M3eSurfaceChoice m3e_surface_choose(int32_t defaultRole, int32_t written, bool acceptLowContrast, int32_t content, bool enabled,
                                    int32_t underlay);
int32_t m3e_surface_role_index(const char *name, std::size_t len);
uint32_t m3e_surface_focus(bool blurred);
M3eSurfaceRing m3e_surface_ring();
double m3e_surface_blur_opacity();
std::size_t m3e_surface_role_name(int32_t index, char *buf, std::size_t cap);
}

/// M3SurfaceArea: an item with a surface role that the surfaces inside it find as what they lie on. Without
/// a surface above, the window's own surface (`surface`) is underneath.
class SurfaceArea : public QQuickItem
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3SurfaceArea)
    /// The role this surface has (index into M3Color.roles; set by M3Surface).
    Q_PROPERTY(int role READ role WRITE setRole NOTIFY roleChanged)
    /// What it lies on: found by itself, or given (`underlayRole` ≥ 0, e.g. a pop-up at its anchor).
    Q_PROPERTY(int underlay READ underlay NOTIFY underlayChanged)
    Q_PROPERTY(int underlayRole READ underlayRole WRITE setUnderlayRole NOTIFY underlayChanged)

public:
    explicit SurfaceArea(QQuickItem *parent = nullptr)
        : QQuickItem(parent)
    {
        connect(this, &QQuickItem::parentChanged, this, &SurfaceArea::find);
    }

    int role() const { return m_role; }
    void setRole(int role)
    {
        if (role != m_role) {
            m_role = role;
            emit roleChanged();
        }
    }

    int underlay() const { return m_underlayRole >= 0 ? m_underlayRole : (m_above ? m_above->role() : windowRole()); }
    int underlayRole() const { return m_underlayRole; }
    void setUnderlayRole(int role)
    {
        if (role != m_underlayRole) {
            m_underlayRole = role;
            emit underlayChanged();
        }
    }

    /// The surface an item lies on (its nearest surface above), or null.
    static SurfaceArea *of(QQuickItem *item)
    {
        for (QQuickItem *i = item; i; i = i->parentItem())
            if (auto *s = qobject_cast<SurfaceArea *>(i))
                return s;
        return nullptr;
    }

signals:
    void roleChanged();
    void underlayChanged();

protected:
    void componentComplete() override
    {
        QQuickItem::componentComplete();
        find();
    }

private:
    static int windowRole()
    {
        static const int surface = m3e_surface_role_index("surface", 7);
        return surface;
    }

    void find()
    {
        SurfaceArea *above = parentItem() ? of(parentItem()) : nullptr;
        if (above == m_above)
            return;
        if (m_above)
            disconnect(m_above, nullptr, this, nullptr);
        m_above = above;
        if (m_above)
            connect(m_above, &SurfaceArea::roleChanged, this, &SurfaceArea::underlayChanged);
        emit underlayChanged();
    }

    int m_role = -1;
    int m_underlayRole = -1;
    QPointer<SurfaceArea> m_above;
};

/// M3SurfaceBridge: the role Rust chooses, the focus ring, the shape for the strongest state.
class SurfaceBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3SurfaceBridge)
    QML_SINGLETON

public:
    using QObject::QObject;

    /// Index of a role by name ("surface_container_high"); −2 for "none" (no color of its own); −1 for "" or an
    /// unknown name (reported once).
    Q_INVOKABLE int roleIndex(const QString &name)
    {
        if (name.isEmpty())
            return -1;
        const QByteArray n = name.toUtf8();
        const int i = m3e_surface_role_index(n.constData(), std::size_t(n.size()));
        if (i == -1 && !m_reported.contains(name)) {
            m_reported.insert(name);
            qWarning("M3E surface: there is no color role '%s'", n.constData());
        }
        return i;
    }

    /// The role of a surface: keys filled, role, containerOpacity, contentOpacity, content, contentVariant
    /// (indices into M3Color.roles), contrast, low, warn. `colors` (M3Color.roles) only makes the binding
    /// follow color changes.
    Q_INVOKABLE QVariantMap choose(int defaultRole, int written, bool acceptLowContrast, int content, bool enabled, int underlay,
                                   const QVariantList &colors) const
    {
        Q_UNUSED(colors);
        const M3eSurfaceChoice c = m3e_surface_choose(defaultRole, written, acceptLowContrast, content, enabled, underlay);
        return {{QStringLiteral("filled"), c.filled}, {QStringLiteral("role"), c.role},
                {QStringLiteral("containerOpacity"), c.containerOpacity}, {QStringLiteral("contentOpacity"), c.contentOpacity},
                {QStringLiteral("content"), c.content},
                {QStringLiteral("contentVariant"), c.contentVariant}, {QStringLiteral("contrast"), c.contrast},
                {QStringLiteral("low"), c.low}, {QStringLiteral("warn"), c.warn}};
    }

    /// A written role stands out too little: reported once per text.
    Q_INVOKABLE void warn(const QString &where, const QString &role, double contrast)
    {
        const QString key = where + QLatin1Char('|') + role;
        if (m_reported.contains(key))
            return;
        m_reported.insert(key);
        qWarning("M3E surface: %s: color '%s' stands out too little from what it lies on (contrast %.3f); "
                 "set acceptLowContrast if it is meant so",
                 qUtf8Printable(where), qUtf8Printable(role), contrast);
    }

    /// Focus shown as a ring (only on blurred surfaces)?
    Q_INVOKABLE bool focusRing(bool blurred) const { return m3e_surface_focus(blurred) == 1; }

    /// Google's inset focus ring: outerWidth, outerInset, outerRole, innerWidth, innerInset, innerRole.
    Q_INVOKABLE QVariantMap ring() const
    {
        const M3eSurfaceRing r = m3e_surface_ring();
        return {{QStringLiteral("outerWidth"), r.outerWidth}, {QStringLiteral("outerInset"), r.outerInset},
                {QStringLiteral("outerRole"), int(r.outerRole)}, {QStringLiteral("innerWidth"), r.innerWidth},
                {QStringLiteral("innerInset"), r.innerInset}, {QStringLiteral("innerRole"), int(r.innerRole)}};
    }

    /// Name of a role by index (−2: "none"; −1: "").
    Q_INVOKABLE static QString roleName(int index)
    {
        char buf[64];
        const std::size_t n = m3e_surface_role_name(index, buf, sizeof buf);
        return QString::fromUtf8(buf, qsizetype(n));
    }

    /// The role of the surface an item lies on (its nearest surface; none: the window's `surface`) – e.g.
    /// where a pop-up opens.
    Q_INVOKABLE int roleAt(QQuickItem *item) const
    {
        if (SurfaceArea *s = SurfaceArea::of(item))
            return s->role();
        return m3e_surface_role_index("surface", 7);
    }

    /// Opacity of a blurred surface's own color.
    Q_INVOKABLE double blurOpacity() const { return m3e_surface_blur_opacity(); }

    /// The shape for the strongest state (Rust's order); an empty shape falls back to `rest`.
    Q_INVOKABLE QString shapeFor(bool hovered, bool focusVisible, bool pressed, bool dragged, bool selected, bool enabled,
                                 const QString &rest, const QString &hoveredShape, const QString &focusedShape,
                                 const QString &selectedShape, const QString &draggedShape, const QString &pressedShape) const
    {
        const uint32_t s = m3e_interaction_strongest({hovered, focusVisible, focusVisible, pressed, dragged, selected, enabled});
        const QString byState[6] = {rest, hoveredShape, focusedShape, selectedShape, draggedShape, pressedShape};
        const QString &shape = s < 6 ? byState[s] : rest;
        return shape.isEmpty() ? rest : shape;
    }

private:
    QSet<QString> m_reported;
};
