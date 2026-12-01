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
    double offsetY, blur, opacity;
};
M3eShadow m3e_theme_shadow(uint32_t level);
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

    /// Shadow of an elevation level 0 … 5 (keys offsetY, blur, opacity; color: M3Color.shadow).
    Q_INVOKABLE QVariantMap shadow(int level) const
    {
        const M3eShadow s = m3e_theme_shadow(uint32_t(qMax(0, level)));
        return {{QStringLiteral("offsetY"), s.offsetY}, {QStringLiteral("blur"), s.blur}, {QStringLiteral("opacity"), s.opacity}};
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
