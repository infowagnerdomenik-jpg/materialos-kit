// Bridge of the title bar: passes measures and window buttons from Rust (mod.rs) to QML. Decides nothing.

#pragma once

#include <QObject>
#include <QString>
#include <QVariantList>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

#include <cstddef>
#include <cstdint>

extern "C" {
struct M3eTitleBarMetrics {
    double height, buttonSize, iconSize, buttonSpacing, edgePadding;
};
struct M3eWindowButtons {
    uint32_t left[3];
    uint32_t leftLen;
    uint32_t right[3];
    uint32_t rightLen;
};
M3eTitleBarMetrics m3e_title_bar_metrics();
void m3e_title_bar_window_buttons(bool rtl, M3eWindowButtons *out);
const char *m3e_title_bar_button_icon(uint32_t button, bool maximized, std::size_t *len);
const char *m3e_title_bar_button_text_key(uint32_t button, bool maximized, std::size_t *len);
struct M3eTitleBarSlot {
    uint32_t kind, index;
};
struct M3eTitleBarLayout {
    M3eTitleBarSlot left[16];
    uint32_t leftLen;
    M3eTitleBarSlot center[16];
    uint32_t centerLen;
    M3eTitleBarSlot right[16];
    uint32_t rightLen;
    uint32_t overflow[32];
    uint32_t overflowLen;
};
void m3e_title_bar_layout(bool rtl, double width, M3eTitleBarLayout *out);
const char *m3e_title_bar_app_icon(uint32_t index, std::size_t *len);
const char *m3e_title_bar_app_text_key(uint32_t index, std::size_t *len);
const char *m3e_title_bar_app_id(uint32_t index, std::size_t *len);
}

class TitleBarBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3TitleBarBridge)
    QML_SINGLETON
    Q_PROPERTY(double height READ height CONSTANT)
    Q_PROPERTY(double buttonSize READ buttonSize CONSTANT)
    Q_PROPERTY(double iconSize READ iconSize CONSTANT)
    Q_PROPERTY(double buttonSpacing READ buttonSpacing CONSTANT)
    Q_PROPERTY(double edgePadding READ edgePadding CONSTANT)

public:
    /// Same values as `WindowButton` in mod.rs.
    enum WindowButton { Minimize, Maximize, Close };
    Q_ENUM(WindowButton)
    /// Same values as `SlotKind` in mod.rs: what sits at a place of the bar.
    enum SlotKind { App, Window, Overflow };
    Q_ENUM(SlotKind)
    /// The groups of the bar from left to right.
    enum Group { Left, Center, Right };
    Q_ENUM(Group)

    using QObject::QObject;

    double height() const { return m3e_title_bar_metrics().height; }
    double buttonSize() const { return m3e_title_bar_metrics().buttonSize; }
    double iconSize() const { return m3e_title_bar_metrics().iconSize; }
    double buttonSpacing() const { return m3e_title_bar_metrics().buttonSpacing; }
    double edgePadding() const { return m3e_title_bar_metrics().edgePadding; }

    /// Window buttons on the left or on the right, from left to right.
    Q_INVOKABLE QVariantList leftWindowButtons(bool rtl) const { return side(rtl, true); }
    Q_INVOKABLE QVariantList rightWindowButtons(bool rtl) const { return side(rtl, false); }

    Q_INVOKABLE QString buttonIcon(int button, bool maximized) const
    {
        std::size_t len = 0;
        const char *icon = m3e_title_bar_button_icon(uint32_t(button), maximized, &len);
        return QString::fromUtf8(icon, qsizetype(len));
    }

    /// Key of the text (for qsTr).
    Q_INVOKABLE QString buttonTextKey(int button, bool maximized) const
    {
        std::size_t len = 0;
        const char *key = m3e_title_bar_button_text_key(uint32_t(button), maximized, &len);
        return QString::fromUtf8(key, qsizetype(len));
    }

    /// The places of a group (left to right) for a bar `width` px wide: kind, index, icon, textKey, id.
    Q_INVOKABLE QVariantList places(int group, bool rtl, double width, bool maximized) const
    {
        M3eTitleBarLayout l{};
        m3e_title_bar_layout(rtl, width, &l);
        const M3eTitleBarSlot *groupPlaces = group == Left ? l.left : group == Center ? l.center : l.right;
        const uint32_t len = group == Left ? l.leftLen : group == Center ? l.centerLen : l.rightLen;
        QVariantList out;
        for (uint32_t i = 0; i < len; ++i) {
            const M3eTitleBarSlot s = groupPlaces[i];
            QString icon, textKey, id;
            if (s.kind == Window) {
                icon = buttonIcon(int(s.index), maximized);
                textKey = buttonTextKey(int(s.index), maximized);
            } else {
                const uint32_t index = s.kind == Overflow ? UINT32_MAX : s.index;
                icon = text(m3e_title_bar_app_icon, index);
                textKey = text(m3e_title_bar_app_text_key, index);
                id = s.kind == App ? text(m3e_title_bar_app_id, index) : QString();
            }
            out.append(QVariantMap{{QStringLiteral("kind"), int(s.kind)}, {QStringLiteral("index"), int(s.index)},
                                   {QStringLiteral("icon"), icon}, {QStringLiteral("textKey"), textKey},
                                   {QStringLiteral("id"), id}});
        }
        return out;
    }

    /// The app buttons in the overflow menu (reading order): icon, textKey, id.
    Q_INVOKABLE QVariantList overflow(bool rtl, double width) const
    {
        M3eTitleBarLayout l{};
        m3e_title_bar_layout(rtl, width, &l);
        QVariantList out;
        for (uint32_t i = 0; i < l.overflowLen; ++i)
            out.append(QVariantMap{{QStringLiteral("icon"), text(m3e_title_bar_app_icon, l.overflow[i])},
                                   {QStringLiteral("textKey"), text(m3e_title_bar_app_text_key, l.overflow[i])},
                                   {QStringLiteral("id"), text(m3e_title_bar_app_id, l.overflow[i])}});
        return out;
    }

private:
    static QString text(const char *(*read)(uint32_t, std::size_t *), uint32_t index)
    {
        std::size_t len = 0;
        const char *s = read(index, &len);
        return QString::fromUtf8(s, qsizetype(len));
    }

    QVariantList side(bool rtl, bool left) const
    {
        M3eWindowButtons buttons{};
        m3e_title_bar_window_buttons(rtl, &buttons);
        const uint32_t *list = left ? buttons.left : buttons.right;
        const uint32_t len = left ? buttons.leftLen : buttons.rightLen;
        QVariantList out;
        for (uint32_t i = 0; i < len; ++i)
            out.append(int(list[i]));
        return out;
    }
};
