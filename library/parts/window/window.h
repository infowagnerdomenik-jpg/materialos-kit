// Bridge of the window: makes the surface transparent at startup (for round corners, only if Rust wants
// that) and passes the corner radius to QML. Decides nothing.

#pragma once

#include <QCoreApplication>
#include <QObject>
#include <QQuickWindow>
#include <QtQml/qqmlregistration.h>

#ifdef Q_OS_ANDROID
#include <QJniEnvironment>
#include <QJniObject>
#endif

#include <cstdint>

extern "C" {
bool m3e_window_framed();
double m3e_window_corner_radius(bool fillsScreen);
}

/// Runs when the app is created (before the first window), exactly once.
inline void m3eStartWindow()
{
    static bool started = false;
    if (started)
        return;
    started = true;
    if (m3e_window_framed())
        QQuickWindow::setDefaultAlphaBuffer(true);
}
Q_COREAPP_STARTUP_FUNCTION(m3eStartWindow)

class WindowBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3WindowBridge)
    QML_SINGLETON
    /// Own framed window (desktop) – otherwise the app fills the screen and draws under the system bars (Android).
    Q_PROPERTY(bool framed READ framed CONSTANT)

public:
    using QObject::QObject;

    bool framed() const { return m3e_window_framed(); }

    /// Icons of the system bars light (on a dark app) or dark (on a light app). Android only.
    Q_INVOKABLE void setSystemBarsDark(bool dark) const
    {
#ifdef Q_OS_ANDROID
        QNativeInterface::QAndroidApplication::runOnAndroidMainThread([dark] {
            QJniEnvironment env;
            QJniObject activity(QNativeInterface::QAndroidApplication::context());
            QJniObject window = activity.callObjectMethod("getWindow", "()Landroid/view/Window;");
            QJniObject controller = window.isValid()
                ? window.callObjectMethod("getInsetsController", "()Landroid/view/WindowInsetsController;")
                : QJniObject();
            // WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS (8) | APPEARANCE_LIGHT_NAVIGATION_BARS (16)
            if (controller.isValid())
                controller.callMethod<void>("setSystemBarsAppearance", "(II)V", jint(dark ? 0 : 8 | 16), jint(8 | 16));
            env.checkAndClearExceptions();
        });
#else
        Q_UNUSED(dark)
#endif
    }

    /// Corner radius; `fillsScreen`: maximized or full screen.
    Q_INVOKABLE double cornerRadius(bool fillsScreen) const { return m3e_window_corner_radius(fillsScreen); }
};
