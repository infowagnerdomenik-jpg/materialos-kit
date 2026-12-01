// Bridge of the menu: passes measures, corners, colors and the place in the window from Rust (mod.rs) to
// QML. Decides nothing.

#pragma once

#include <QObject>
#include <QRectF>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

#include <cstdint>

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
struct M3eMenuGroupColors {
    int32_t containerRole;
    double containerOpacity;
    int32_t dividerRole, labelRole;
};
struct M3eMenuItemColors {
    int32_t containerRole;
    double containerOpacity;
    int32_t textRole, iconRole, supportingRole;
    double contentOpacity;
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
M3eMenuGroupColors m3e_menu_group_colors(uint32_t style, bool blur);
M3eMenuItemColors m3e_menu_item_colors(uint32_t style, bool selected, bool enabled);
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

    /// Corner styles (M3Theme.Corner) of a group: keys top, bottom.
    Q_INVOKABLE QVariantMap groupCorners(bool first, bool last, bool inactive) const
    {
        return corners(m3e_menu_group_corners(first, last, inactive));
    }

    /// Corner styles of an item's surface: keys top, bottom.
    Q_INVOKABLE QVariantMap itemCorners(bool first, bool last, bool selected) const
    {
        return corners(m3e_menu_item_corners(first, last, selected));
    }

    /// Colors of a group (role index into M3Color.roles): containerRole, containerOpacity, dividerRole, labelRole.
    Q_INVOKABLE QVariantMap groupColors(int style, bool blur) const
    {
        const M3eMenuGroupColors c = m3e_menu_group_colors(uint32_t(style), blur);
        return {{QStringLiteral("containerRole"), c.containerRole},
                {QStringLiteral("containerOpacity"), c.containerOpacity},
                {QStringLiteral("dividerRole"), c.dividerRole},
                {QStringLiteral("labelRole"), c.labelRole}};
    }

    /// Colors of an item: containerRole (−1 none), containerOpacity, textRole, iconRole, supportingRole,
    /// contentOpacity.
    Q_INVOKABLE QVariantMap itemColors(int style, bool selected, bool enabled) const
    {
        const M3eMenuItemColors c = m3e_menu_item_colors(uint32_t(style), selected, enabled);
        return {{QStringLiteral("containerRole"), c.containerRole},
                {QStringLiteral("containerOpacity"), c.containerOpacity},
                {QStringLiteral("textRole"), c.textRole},
                {QStringLiteral("iconRole"), c.iconRole},
                {QStringLiteral("supportingRole"), c.supportingRole},
                {QStringLiteral("contentOpacity"), c.contentOpacity}};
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
    static QVariantMap corners(M3eMenuCorners c)
    {
        return {{QStringLiteral("top"), int(c.top)}, {QStringLiteral("bottom"), int(c.bottom)}};
    }
};
