// Bridge of the colors: passes the color roles from Rust (mod.rs) to QML and tells Rust what the system says
// (dark or light, accent color) – at startup and whenever it changes. Decides nothing.
//
// Where the system's colors are read: Android 14+ – the system's own color roles (android.R.color.system_*),
// its key color and contrast; Linux – the desktop portal (org.freedesktop.appearance accent-color, KDE and
// GNOME); Windows – Qt's palette (the system accent color).

#pragma once

#include <QColor>
#include <QGuiApplication>
#include <QObject>
#include <QPalette>
#include <QStandardPaths>
#include <QStyleHints>
#include <QVariantList>
#include <QtQml/qqmlregistration.h>

#if defined(Q_OS_LINUX) && !defined(Q_OS_ANDROID)
#include <QDBusArgument>
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusVariant>
#define M3E_COLOR_PORTAL 1
#endif

#ifdef Q_OS_ANDROID
#include <QJniEnvironment>
#include <QJniObject>
#endif

#include <algorithm>
#include <array>
#include <tuple>
#include <cstddef>
#include <cstdint>

extern "C" {
struct M3eColorSystem {
    bool dark;
    bool hasAccent;
    uint32_t accent;
};
struct M3eColorSettings {
    uint32_t source;
    uint32_t seed;
    uint32_t brightness;
    bool amoled;
};
struct M3eColorAllowed {
    bool system, custom, amoled;
};
void m3e_color_start(const char *dir, std::size_t len, M3eColorSystem system);
bool m3e_color_set_system(M3eColorSystem system);
void m3e_color_roles(uint32_t *out, std::size_t count);
bool m3e_color_dark();
M3eColorSettings m3e_color_settings();
bool m3e_color_set_settings(M3eColorSettings settings);
M3eColorAllowed m3e_color_allowed();
std::size_t m3e_color_presets(uint32_t *out, std::size_t count);
bool m3e_color_accent_from_unit(double r, double g, double b, uint32_t *out);
bool m3e_color_set_android(const uint32_t *light, const uint32_t *dark, std::size_t count, uint32_t key, double contrast);
std::size_t m3e_color_android_resource(std::size_t index, bool dark, char *buf, std::size_t cap);
}

class ColorBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3Color)
    QML_SINGLETON

    // the color roles of Material 3 (sys.color.*), same order as ROLES in mod.rs
    Q_PROPERTY(QColor background READ background NOTIFY changed)
    Q_PROPERTY(QColor onBackground READ onBackground NOTIFY changed)
    Q_PROPERTY(QColor surface READ surface NOTIFY changed)
    Q_PROPERTY(QColor surfaceDim READ surfaceDim NOTIFY changed)
    Q_PROPERTY(QColor surfaceBright READ surfaceBright NOTIFY changed)
    Q_PROPERTY(QColor surfaceContainerLowest READ surfaceContainerLowest NOTIFY changed)
    Q_PROPERTY(QColor surfaceContainerLow READ surfaceContainerLow NOTIFY changed)
    Q_PROPERTY(QColor surfaceContainer READ surfaceContainer NOTIFY changed)
    Q_PROPERTY(QColor surfaceContainerHigh READ surfaceContainerHigh NOTIFY changed)
    Q_PROPERTY(QColor surfaceContainerHighest READ surfaceContainerHighest NOTIFY changed)
    Q_PROPERTY(QColor onSurface READ onSurface NOTIFY changed)
    Q_PROPERTY(QColor surfaceVariant READ surfaceVariant NOTIFY changed)
    Q_PROPERTY(QColor onSurfaceVariant READ onSurfaceVariant NOTIFY changed)
    Q_PROPERTY(QColor inverseSurface READ inverseSurface NOTIFY changed)
    Q_PROPERTY(QColor inverseOnSurface READ inverseOnSurface NOTIFY changed)
    Q_PROPERTY(QColor outline READ outline NOTIFY changed)
    Q_PROPERTY(QColor outlineVariant READ outlineVariant NOTIFY changed)
    Q_PROPERTY(QColor shadow READ shadow NOTIFY changed)
    Q_PROPERTY(QColor scrim READ scrim NOTIFY changed)
    Q_PROPERTY(QColor surfaceTint READ surfaceTint NOTIFY changed)
    Q_PROPERTY(QColor primary READ primary NOTIFY changed)
    Q_PROPERTY(QColor primaryDim READ primaryDim NOTIFY changed)
    Q_PROPERTY(QColor onPrimary READ onPrimary NOTIFY changed)
    Q_PROPERTY(QColor primaryContainer READ primaryContainer NOTIFY changed)
    Q_PROPERTY(QColor onPrimaryContainer READ onPrimaryContainer NOTIFY changed)
    Q_PROPERTY(QColor inversePrimary READ inversePrimary NOTIFY changed)
    Q_PROPERTY(QColor secondary READ secondary NOTIFY changed)
    Q_PROPERTY(QColor secondaryDim READ secondaryDim NOTIFY changed)
    Q_PROPERTY(QColor onSecondary READ onSecondary NOTIFY changed)
    Q_PROPERTY(QColor secondaryContainer READ secondaryContainer NOTIFY changed)
    Q_PROPERTY(QColor onSecondaryContainer READ onSecondaryContainer NOTIFY changed)
    Q_PROPERTY(QColor tertiary READ tertiary NOTIFY changed)
    Q_PROPERTY(QColor tertiaryDim READ tertiaryDim NOTIFY changed)
    Q_PROPERTY(QColor onTertiary READ onTertiary NOTIFY changed)
    Q_PROPERTY(QColor tertiaryContainer READ tertiaryContainer NOTIFY changed)
    Q_PROPERTY(QColor onTertiaryContainer READ onTertiaryContainer NOTIFY changed)
    Q_PROPERTY(QColor error READ error NOTIFY changed)
    Q_PROPERTY(QColor errorDim READ errorDim NOTIFY changed)
    Q_PROPERTY(QColor onError READ onError NOTIFY changed)
    Q_PROPERTY(QColor errorContainer READ errorContainer NOTIFY changed)
    Q_PROPERTY(QColor onErrorContainer READ onErrorContainer NOTIFY changed)
    Q_PROPERTY(QColor primaryFixed READ primaryFixed NOTIFY changed)
    Q_PROPERTY(QColor primaryFixedDim READ primaryFixedDim NOTIFY changed)
    Q_PROPERTY(QColor onPrimaryFixed READ onPrimaryFixed NOTIFY changed)
    Q_PROPERTY(QColor onPrimaryFixedVariant READ onPrimaryFixedVariant NOTIFY changed)
    Q_PROPERTY(QColor secondaryFixed READ secondaryFixed NOTIFY changed)
    Q_PROPERTY(QColor secondaryFixedDim READ secondaryFixedDim NOTIFY changed)
    Q_PROPERTY(QColor onSecondaryFixed READ onSecondaryFixed NOTIFY changed)
    Q_PROPERTY(QColor onSecondaryFixedVariant READ onSecondaryFixedVariant NOTIFY changed)
    Q_PROPERTY(QColor tertiaryFixed READ tertiaryFixed NOTIFY changed)
    Q_PROPERTY(QColor tertiaryFixedDim READ tertiaryFixedDim NOTIFY changed)
    Q_PROPERTY(QColor onTertiaryFixed READ onTertiaryFixed NOTIFY changed)
    Q_PROPERTY(QColor onTertiaryFixedVariant READ onTertiaryFixedVariant NOTIFY changed)

    /// All roles in the order of `ROLES` in mod.rs – for parts that get a role from Rust as a number.
    Q_PROPERTY(QVariantList roles READ roles NOTIFY changed)
    Q_PROPERTY(bool dark READ dark NOTIFY changed)
    /// The user's choice (only within what config/theme/color.toml allows; stored by Rust).
    Q_PROPERTY(Source source READ source WRITE setSource NOTIFY changed)
    Q_PROPERTY(QColor seed READ seed WRITE setSeed NOTIFY changed)
    Q_PROPERTY(Brightness brightness READ brightness WRITE setBrightness NOTIFY changed)
    Q_PROPERTY(bool amoled READ amoled WRITE setAmoled NOTIFY changed)
    /// What config/theme/color.toml allows the user, and the colors to pick from.
    Q_PROPERTY(bool allowSystem READ allowSystem CONSTANT)
    Q_PROPERTY(bool allowCustom READ allowCustom CONSTANT)
    Q_PROPERTY(bool allowAmoled READ allowAmoled CONSTANT)
    Q_PROPERTY(QVariantList presets READ presets CONSTANT)
    /// Does the system provide an accent color right now?
    Q_PROPERTY(bool systemAccent READ systemAccent NOTIFY changed)

public:
    /// Same values as `Source` and `Brightness` in mod.rs.
    enum Source { System, Manual };
    Q_ENUM(Source)
    enum Brightness { Automatic, Light, Dark };
    Q_ENUM(Brightness)

    explicit ColorBridge(QObject *parent = nullptr)
        : QObject(parent)
    {
        const QByteArray dir = QStandardPaths::writableLocation(QStandardPaths::AppDataLocation).toUtf8();
        m3e_color_start(dir.constData(), std::size_t(dir.size()), system());
#ifdef Q_OS_ANDROID
        // the system's colors may change while the app is in the background (new wallpaper, other colors)
        readAndroid();
        connect(qApp, &QGuiApplication::applicationStateChanged, this, [this](Qt::ApplicationState state) {
            if (state == Qt::ApplicationActive && readAndroid())
                refresh();
        });
#endif
        refresh();
        connect(QGuiApplication::styleHints(), &QStyleHints::colorSchemeChanged, this, &ColorBridge::systemChanged);
#ifdef Q_OS_WIN
        connect(qApp, &QGuiApplication::paletteChanged, this, &ColorBridge::systemChanged);
#endif
#ifdef M3E_COLOR_PORTAL
        readPortalAccent();
        QDBusConnection::sessionBus().connect(kPortal, kPortalPath, kSettings, QStringLiteral("SettingChanged"), this,
                                              SLOT(portalSettingChanged(QString, QString, QDBusVariant)));
#endif
    }

    QColor background() const { return role(0); }
    QColor onBackground() const { return role(1); }
    QColor surface() const { return role(2); }
    QColor surfaceDim() const { return role(3); }
    QColor surfaceBright() const { return role(4); }
    QColor surfaceContainerLowest() const { return role(5); }
    QColor surfaceContainerLow() const { return role(6); }
    QColor surfaceContainer() const { return role(7); }
    QColor surfaceContainerHigh() const { return role(8); }
    QColor surfaceContainerHighest() const { return role(9); }
    QColor onSurface() const { return role(10); }
    QColor surfaceVariant() const { return role(11); }
    QColor onSurfaceVariant() const { return role(12); }
    QColor inverseSurface() const { return role(13); }
    QColor inverseOnSurface() const { return role(14); }
    QColor outline() const { return role(15); }
    QColor outlineVariant() const { return role(16); }
    QColor shadow() const { return role(17); }
    QColor scrim() const { return role(18); }
    QColor surfaceTint() const { return role(19); }
    QColor primary() const { return role(20); }
    QColor primaryDim() const { return role(21); }
    QColor onPrimary() const { return role(22); }
    QColor primaryContainer() const { return role(23); }
    QColor onPrimaryContainer() const { return role(24); }
    QColor inversePrimary() const { return role(25); }
    QColor secondary() const { return role(26); }
    QColor secondaryDim() const { return role(27); }
    QColor onSecondary() const { return role(28); }
    QColor secondaryContainer() const { return role(29); }
    QColor onSecondaryContainer() const { return role(30); }
    QColor tertiary() const { return role(31); }
    QColor tertiaryDim() const { return role(32); }
    QColor onTertiary() const { return role(33); }
    QColor tertiaryContainer() const { return role(34); }
    QColor onTertiaryContainer() const { return role(35); }
    QColor error() const { return role(36); }
    QColor errorDim() const { return role(37); }
    QColor onError() const { return role(38); }
    QColor errorContainer() const { return role(39); }
    QColor onErrorContainer() const { return role(40); }
    QColor primaryFixed() const { return role(41); }
    QColor primaryFixedDim() const { return role(42); }
    QColor onPrimaryFixed() const { return role(43); }
    QColor onPrimaryFixedVariant() const { return role(44); }
    QColor secondaryFixed() const { return role(45); }
    QColor secondaryFixedDim() const { return role(46); }
    QColor onSecondaryFixed() const { return role(47); }
    QColor onSecondaryFixedVariant() const { return role(48); }
    QColor tertiaryFixed() const { return role(49); }
    QColor tertiaryFixedDim() const { return role(50); }
    QColor onTertiaryFixed() const { return role(51); }
    QColor onTertiaryFixedVariant() const { return role(52); }

    QVariantList roles() const
    {
        QVariantList out;
        out.reserve(qsizetype(m_roles.size()));
        for (std::size_t i = 0; i < m_roles.size(); ++i)
            out.append(role(i));
        return out;
    }

    bool dark() const { return m3e_color_dark(); }
    Source source() const { return Source(m3e_color_settings().source); }
    QColor seed() const { return QColor::fromRgb(0xFF000000u | m3e_color_settings().seed); }
    Brightness brightness() const { return Brightness(m3e_color_settings().brightness); }
    bool amoled() const { return m3e_color_settings().amoled; }
    bool allowSystem() const { return m3e_color_allowed().system; }
    bool allowCustom() const { return m3e_color_allowed().custom; }
    bool allowAmoled() const { return m3e_color_allowed().amoled; }
    bool systemAccent() const { return system().hasAccent; }

    QVariantList presets() const
    {
        std::array<uint32_t, 64> values{};
        const std::size_t n = std::min(m3e_color_presets(values.data(), values.size()), values.size());
        QVariantList out;
        for (std::size_t i = 0; i < n; ++i)
            out.append(QColor::fromRgb(0xFF000000u | values[i]));
        return out;
    }

    void setSource(Source source) { change([source](M3eColorSettings &s) { s.source = uint32_t(source); }); }
    void setSeed(const QColor &seed) { change([seed](M3eColorSettings &s) { s.seed = seed.rgb() & 0xFFFFFFu; }); }
    void setBrightness(Brightness brightness) { change([brightness](M3eColorSettings &s) { s.brightness = uint32_t(brightness); }); }
    void setAmoled(bool amoled) { change([amoled](M3eColorSettings &s) { s.amoled = amoled; }); }

signals:
    void changed();

private slots:
#ifdef M3E_COLOR_PORTAL
    void portalSettingChanged(const QString &group, const QString &key, const QDBusVariant &value)
    {
        if (group == QLatin1String("org.freedesktop.appearance") && key == QLatin1String("accent-color")) {
            m_accent = accentFrom(value.variant());
            systemChanged();
        }
    }
#endif

private:
    template<typename F>
    void change(F apply)
    {
        M3eColorSettings s = m3e_color_settings();
        apply(s);
        if (m3e_color_set_settings(s))
            refresh();
    }

    void systemChanged()
    {
        if (m3e_color_set_system(system()))
            refresh();
        else
            emit changed(); // e.g. systemAccent
    }

    void refresh()
    {
        m3e_color_roles(m_roles.data(), m_roles.size());
        emit changed();
    }

    QColor role(std::size_t i) const { return QColor::fromRgba(m_roles[i]); }

#ifdef Q_OS_ANDROID
    /// Android 14+: the system's color roles (the resources Rust names), its primary key color and its contrast.
    /// True if the colors change.
    bool readAndroid()
    {
        QJniEnvironment env;
        QJniObject context(QNativeInterface::QAndroidApplication::context());
        QJniObject resources = context.callObjectMethod("getResources", "()Landroid/content/res/Resources;");
        const QJniObject type = QJniObject::fromString(QStringLiteral("color"));
        const QJniObject package = QJniObject::fromString(QStringLiteral("android"));
        auto color = [&](const QByteArray &name) -> uint32_t {
            const jint id = resources.callMethod<jint>("getIdentifier", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
                                                       QJniObject::fromString(QString::fromUtf8(name)).object<jstring>(),
                                                       type.object<jstring>(), package.object<jstring>());
            const jint value = id ? context.callMethod<jint>("getColor", "(I)I", id) : 0;
            env.checkAndClearExceptions();
            return uint32_t(value);
        };
        auto resource = [](std::size_t index, bool dark) {
            char buf[96];
            const std::size_t n = m3e_color_android_resource(index, dark, buf, sizeof buf);
            return QByteArray(buf, qsizetype(std::min(n, sizeof buf)));
        };
        std::array<uint32_t, std::tuple_size_v<decltype(m_roles)>> light{}, dark{};
        for (std::size_t i = 0; i < light.size(); ++i) {
            light[i] = color(resource(i, false));
            dark[i] = color(resource(i, true));
        }
        const uint32_t key = color("system_palette_key_color_primary_light") & 0xFFFFFFu;
        // UiModeManager.getContrast(): −1 … 1 (Android 14+)
        QJniObject uiMode = context.callObjectMethod("getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;",
                                                     QJniObject::fromString(QStringLiteral("uimode")).object<jstring>());
        double contrast = 0;
        if (uiMode.isValid())
            contrast = uiMode.callMethod<jfloat>("getContrast");
        env.checkAndClearExceptions();
        return m3e_color_set_android(light.data(), dark.data(), light.size(), key, contrast);
    }
#endif

    M3eColorSystem system() const
    {
        M3eColorSystem s{QGuiApplication::styleHints()->colorScheme() == Qt::ColorScheme::Dark, false, 0};
#ifdef M3E_COLOR_PORTAL
        if (m_accent >= 0) {
            s.hasAccent = true;
            s.accent = uint32_t(m_accent);
        }
#elif defined(Q_OS_WIN)
        s.hasAccent = true;
        s.accent = QGuiApplication::palette().color(QPalette::Accent).rgb() & 0xFFFFFFu;
#endif
        return s;
    }

#ifdef M3E_COLOR_PORTAL
    static inline const QString kPortal = QStringLiteral("org.freedesktop.portal.Desktop");
    static inline const QString kPortalPath = QStringLiteral("/org/freedesktop/portal/desktop");
    static inline const QString kSettings = QStringLiteral("org.freedesktop.portal.Settings");

    /// Accent color from the portal's (r, g, b) in 0 … 1; −1 if there is none (Rust decides).
    static qint64 accentFrom(QVariant v)
    {
        if (v.canConvert<QDBusVariant>())
            v = v.value<QDBusVariant>().variant();
        if (!v.canConvert<QDBusArgument>())
            return -1;
        const QDBusArgument arg = v.value<QDBusArgument>();
        double r = -1, g = -1, b = -1;
        arg.beginStructure();
        arg >> r >> g >> b;
        arg.endStructure();
        uint32_t out = 0;
        return m3e_color_accent_from_unit(r, g, b, &out) ? qint64(out) : -1;
    }

    void readPortalAccent()
    {
        QDBusMessage call = QDBusMessage::createMethodCall(kPortal, kPortalPath, kSettings, QStringLiteral("ReadOne"));
        call << QStringLiteral("org.freedesktop.appearance") << QStringLiteral("accent-color");
        auto *watcher = new QDBusPendingCallWatcher(QDBusConnection::sessionBus().asyncCall(call, 2000), this);
        connect(watcher, &QDBusPendingCallWatcher::finished, this, [this](QDBusPendingCallWatcher *w) {
            const QDBusMessage reply = w->reply();
            if (reply.type() == QDBusMessage::ReplyMessage && !reply.arguments().isEmpty()) {
                m_accent = accentFrom(reply.arguments().constFirst());
                systemChanged();
            }
            w->deleteLater();
        });
    }

    qint64 m_accent = -1;
#endif
    std::array<uint32_t, 53> m_roles{};
};
