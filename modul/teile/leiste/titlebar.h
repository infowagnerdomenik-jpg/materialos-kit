// Brücke der Leiste: reicht Maße, Zustände und Fensterknöpfe aus Rust (mod.rs) an QML weiter. Entscheidet nichts.

#pragma once

#include <QColor>
#include <QObject>
#include <QString>
#include <QVariantList>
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
uint32_t m3e_title_bar_content_color();
double m3e_title_bar_state_opacity(bool hovered, bool pressed);
void m3e_title_bar_window_buttons(bool rtl, M3eWindowButtons *out);
const char *m3e_title_bar_button_icon(uint32_t button, bool maximized, std::size_t *len);
const char *m3e_title_bar_button_text_key(uint32_t button, bool maximized, std::size_t *len);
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
    Q_PROPERTY(QColor contentColor READ contentColor CONSTANT)

public:
    /// Gleiche Werte wie `WindowButton` in mod.rs.
    enum WindowButton { Minimize, Maximize, Close };
    Q_ENUM(WindowButton)

    using QObject::QObject;

    double height() const { return m3e_title_bar_metrics().height; }
    double buttonSize() const { return m3e_title_bar_metrics().buttonSize; }
    double iconSize() const { return m3e_title_bar_metrics().iconSize; }
    double buttonSpacing() const { return m3e_title_bar_metrics().buttonSpacing; }
    double edgePadding() const { return m3e_title_bar_metrics().edgePadding; }
    QColor contentColor() const { return QColor::fromRgba(m3e_title_bar_content_color()); }

    /// Deckkraft des Kreises eines Knopfs.
    Q_INVOKABLE double stateOpacity(bool hovered, bool pressed) const { return m3e_title_bar_state_opacity(hovered, pressed); }

    /// Fensterknöpfe links bzw. rechts, von links nach rechts.
    Q_INVOKABLE QVariantList leftWindowButtons(bool rtl) const { return side(rtl, true); }
    Q_INVOKABLE QVariantList rightWindowButtons(bool rtl) const { return side(rtl, false); }

    Q_INVOKABLE QString buttonIcon(int button, bool maximized) const
    {
        std::size_t len = 0;
        const char *icon = m3e_title_bar_button_icon(uint32_t(button), maximized, &len);
        return QString::fromUtf8(icon, qsizetype(len));
    }

    /// Schlüssel des Texts (für qsTr).
    Q_INVOKABLE QString buttonTextKey(int button, bool maximized) const
    {
        std::size_t len = 0;
        const char *key = m3e_title_bar_button_text_key(uint32_t(button), maximized, &len);
        return QString::fromUtf8(key, qsizetype(len));
    }

private:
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
