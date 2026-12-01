// Bridge of the menu: passes measures, corners, colors and the place in the window from Rust (mod.rs) to
// QML. Decides nothing.

#pragma once

#include <QObject>
#include <QRectF>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

#include <cstdint>

#include "shape.h"
#include "surface.h"

extern "C" {
struct M3eMenuMetrics {
    double groupGap, groupPadding;
    uint32_t groupElevation;
    double itemMinHeight, itemMinWidth, itemMaxWidth, itemMarginX, itemMarginY;
    double itemPaddingStart, itemPaddingEnd, itemPaddingY;
    double leadingIconSize, trailingIconSize, iconSpacing;
    double labelPaddingStart, labelPaddingEnd, labelMinHeight;
    double dividerThickness, dividerPaddingX, dividerPaddingY;
    double windowMarginY, windowMarginX, closedScale;
    uint32_t textRole, supportingRole, trailingTextRole, labelRole;
};
struct M3eMenuCorners {
    uint32_t top, bottom;
};
struct M3eMenuRoles {
    uint32_t group, selected, divider;
};
struct M3eMenuRect {
    double x, y, width, height;
};
struct M3eMenuPlaceInput {
    M3eMenuRect anchor;
    double width, height, windowWidth, windowHeight;
    uint32_t position;
    double offsetX, offsetY;
    bool rtl;
};
struct M3eMenuPlacement {
    double x, y, originX, originY;
};
M3eMenuMetrics m3e_menu_metrics();
M3eMenuCorners m3e_menu_group_corners(bool first, bool last, bool inactive);
M3eMenuCorners m3e_menu_item_corners(bool first, bool last, bool selected);
M3eMenuRoles m3e_menu_roles(uint32_t style);
M3eMenuPlacement m3e_menu_place(M3eMenuPlaceInput input);
}

class MenuBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3MenuBridge)
    QML_SINGLETON
    /// All measures (px) and type roles of a menu; keys as in mod.rs (`Metrics`), in camel case.
    Q_PROPERTY(QVariantMap metrics READ metrics CONSTANT)

public:
    using QObject::QObject;

    QVariantMap metrics() const
    {
        const M3eMenuMetrics m = m3e_menu_metrics();
        return {
            {QStringLiteral("groupGap"), m.groupGap},
            {QStringLiteral("groupPadding"), m.groupPadding},
            {QStringLiteral("groupElevation"), int(m.groupElevation)},
            {QStringLiteral("itemMinHeight"), m.itemMinHeight},
            {QStringLiteral("itemMinWidth"), m.itemMinWidth},
            {QStringLiteral("itemMaxWidth"), m.itemMaxWidth},
            {QStringLiteral("itemMarginX"), m.itemMarginX},
            {QStringLiteral("itemMarginY"), m.itemMarginY},
            {QStringLiteral("itemPaddingStart"), m.itemPaddingStart},
            {QStringLiteral("itemPaddingEnd"), m.itemPaddingEnd},
            {QStringLiteral("itemPaddingY"), m.itemPaddingY},
            {QStringLiteral("leadingIconSize"), m.leadingIconSize},
            {QStringLiteral("trailingIconSize"), m.trailingIconSize},
            {QStringLiteral("iconSpacing"), m.iconSpacing},
            {QStringLiteral("labelPaddingStart"), m.labelPaddingStart},
            {QStringLiteral("labelPaddingEnd"), m.labelPaddingEnd},
            {QStringLiteral("labelMinHeight"), m.labelMinHeight},
            {QStringLiteral("dividerThickness"), m.dividerThickness},
            {QStringLiteral("dividerPaddingX"), m.dividerPaddingX},
            {QStringLiteral("dividerPaddingY"), m.dividerPaddingY},
            {QStringLiteral("windowMarginY"), m.windowMarginY},
            {QStringLiteral("windowMarginX"), m.windowMarginX},
            {QStringLiteral("closedScale"), m.closedScale},
            {QStringLiteral("textRole"), int(m.textRole)},
            {QStringLiteral("supportingRole"), int(m.supportingRole)},
            {QStringLiteral("trailingTextRole"), int(m.trailingTextRole)},
            {QStringLiteral("labelRole"), int(m.labelRole)},
        };
    }

    /// Shape (text for M3Surface) of a group by its place; `inactive`: the pointer has left it.
    Q_INVOKABLE QString groupShape(bool first, bool last, bool inactive) const
    {
        return shape(m3e_menu_group_corners(first, last, inactive));
    }

    /// Shape of an item's surface by its place; `selected`: Google's selected shape.
    Q_INVOKABLE QString itemShape(bool first, bool last, bool selected) const
    {
        return shape(m3e_menu_item_corners(first, last, selected));
    }

    /// Roles of a style (names for M3Surface): group, selected, divider.
    Q_INVOKABLE QVariantMap roles(int style) const
    {
        const M3eMenuRoles r = m3e_menu_roles(uint32_t(style));
        return {{QStringLiteral("group"), SurfaceBridge::roleName(int(r.group))},
                {QStringLiteral("selected"), SurfaceBridge::roleName(int(r.selected))},
                {QStringLiteral("divider"), int(r.divider)}};
    }

    /// Place of a menu in the window: keys x, y, originX, originY (0 … 1 of its size).
    Q_INVOKABLE QVariantMap place(const QRectF &anchor, double width, double height, double windowWidth,
                                  double windowHeight, int position, double offsetX, double offsetY, bool rtl) const
    {
        const M3eMenuPlacement p = m3e_menu_place({{anchor.x(), anchor.y(), anchor.width(), anchor.height()},
                                                   width, height, windowWidth, windowHeight, uint32_t(position),
                                                   offsetX, offsetY, rtl});
        return {{QStringLiteral("x"), p.x}, {QStringLiteral("y"), p.y},
                {QStringLiteral("originX"), p.originX}, {QStringLiteral("originY"), p.originY}};
    }

private:
    /// "top top bottom bottom" (top-left, top-right, bottom-right, bottom-left).
    static QString shape(M3eMenuCorners c)
    {
        const QString top = ShapeBridge::cornerName(int(c.top));
        const QString bottom = ShapeBridge::cornerName(int(c.bottom));
        return top + QLatin1Char(' ') + top + QLatin1Char(' ') + bottom + QLatin1Char(' ') + bottom;
    }
};
