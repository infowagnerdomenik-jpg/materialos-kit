// Bridge of the theme: passes the system tokens (shape, states) from Rust (mod.rs) to QML. Decides nothing.

#pragma once

#include <QGuiApplication>
#include <QObject>
#include <QtQml/qqmlregistration.h>

#ifdef Q_OS_ANDROID
#include <QCoreApplication>
#include <QJniEnvironment>
#include <QJniObject>
#include <QScreen>
#endif

#include <QVariantList>
#include <QVariantMap>

#include <cstdint>

extern "C" {
struct M3eState {
    bool hovered, focused, pressed, dragged;
};
double m3e_theme_corner_radius(uint32_t corner, double width, double height);
double m3e_theme_edge_radius();
bool m3e_theme_set_device_corner(double radius);
double m3e_theme_nested_radius(double outer, double padding);
double m3e_theme_state_layer_opacity(M3eState state);
double m3e_theme_disabled_opacity();
struct M3eShadow {
    double offsetY, blur, spread, opacity;
};
struct M3eShadows {
    M3eShadow key, ambient;
};
M3eShadows m3e_theme_shadows(uint32_t level);
double m3e_theme_spread_scale(double spread, double width, double height);
}

class ThemeBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3Theme)
    QML_SINGLETON
    /// The edge of the app: the outermost corner radius (from the device or `edge` in config/theme/shape.toml).
    Q_PROPERTY(double edgeRadius READ edgeRadius NOTIFY edgeChanged)
    Q_PROPERTY(double disabledOpacity READ disabledOpacity CONSTANT)

public:
    /// The corner styles of Material 3 (same order as `Corner` in mod.rs).
    enum Corner { None, ExtraSmall, Small, Medium, Large, LargeIncreased, ExtraLarge, ExtraLargeIncreased, ExtraExtraLarge, Full };
    Q_ENUM(Corner)

    explicit ThemeBridge(QObject *parent = nullptr)
        : QObject(parent)
    {
#ifdef Q_OS_ANDROID
        // the screen corners are known once the window is shown – read them whenever the app becomes active
        readDeviceCorner();
        connect(qApp, &QGuiApplication::applicationStateChanged, this, [this](Qt::ApplicationState state) {
            if (state == Qt::ApplicationActive)
                readDeviceCorner();
        });
#endif
    }

    double edgeRadius() const { return m3e_theme_edge_radius(); }
    double disabledOpacity() const { return m3e_theme_disabled_opacity(); }

    /// Radius of a corner style for an element of the given size.
    Q_INVOKABLE double cornerRadius(int corner, double width, double height) const
    {
        return m3e_theme_corner_radius(uint32_t(corner), width, height);
    }

    /// Radius of an element inside a container with radius `outer` and the given padding (optical roundness).
    Q_INVOKABLE double nestedRadius(double outer, double padding) const { return m3e_theme_nested_radius(outer, padding); }

    /// Opacity of the state layer (the strongest state applies).
    Q_INVOKABLE double stateLayerOpacity(bool hovered, bool focused, bool pressed, bool dragged) const
    {
        return m3e_theme_state_layer_opacity({hovered, focused, pressed, dragged});
    }

    /// The two shadows (Google: key and ambient) of an elevation level 0 … 5 for an element of this size:
    /// a list of two maps with offsetY, blur, opacity, scale (the spread as a scale); color:
    /// M3Color.shadow.
    Q_INVOKABLE QVariantList shadows(int level, double width, double height) const
    {
        const M3eShadows s = m3e_theme_shadows(uint32_t(qMax(0, level)));
        QVariantList out;
        for (const M3eShadow &one : {s.key, s.ambient}) {
            out.append(QVariantMap{{QStringLiteral("offsetY"), one.offsetY}, {QStringLiteral("blur"), one.blur},
                                   {QStringLiteral("opacity"), one.opacity},
                                   {QStringLiteral("scale"), m3e_theme_spread_scale(one.spread, width, height)}});
        }
        return out;
    }

signals:
    void edgeChanged();

private:
#ifdef Q_OS_ANDROID
    /// Android 12+: radius of the screen's top-left corner (WindowInsets.getRoundedCorner, physical px) in
    /// logical px; Rust decides what it means.
    void readDeviceCorner()
    {
        double radius = 0;
        QNativeInterface::QAndroidApplication::runOnAndroidMainThread([&radius] {
            QJniEnvironment env;
            QJniObject activity(QNativeInterface::QAndroidApplication::context());
            QJniObject window = activity.callObjectMethod("getWindow", "()Landroid/view/Window;");
            QJniObject view = window.isValid() ? window.callObjectMethod("getDecorView", "()Landroid/view/View;") : QJniObject();
            QJniObject insets = view.isValid() ? view.callObjectMethod("getRootWindowInsets", "()Landroid/view/WindowInsets;") : QJniObject();
            QJniObject corner = insets.isValid()
                ? insets.callObjectMethod("getRoundedCorner", "(I)Landroid/view/RoundedCorner;", jint(0)) // POSITION_TOP_LEFT
                : QJniObject();
            if (corner.isValid())
                radius = corner.callMethod<jint>("getRadius");
            env.checkAndClearExceptions();
        }).waitForFinished();
        const QScreen *screen = QGuiApplication::primaryScreen();
        const double ratio = screen ? screen->devicePixelRatio() : 1.0;
        if (m3e_theme_set_device_corner(radius / ratio))
            emit edgeChanged();
    }
#endif
};
