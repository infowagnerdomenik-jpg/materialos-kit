// Bridge of the app details: at startup, tells Qt the app's id, name and version (from Rust, i.e. from
// app/config/app.toml) and passes them to QML. Decides nothing.

#pragma once

#include <QCoreApplication>
#include <QFile>
#include <QGuiApplication>
#include <QIcon>
#include <QObject>
#include <QString>
#include <QtQml/qqmlregistration.h>

#include <cstddef>

extern "C" {
const char *m3e_app_id(std::size_t *len);
const char *m3e_app_name(std::size_t *len);
const char *m3e_app_version(std::size_t *len);
}

/// Text from Rust (static memory).
inline QString m3eAppText(const char *(*read)(std::size_t *))
{
    std::size_t len = 0;
    const char *text = read(&len);
    return QString::fromUtf8(text, qsizetype(len));
}

/// Runs when the app is created (before the first window), exactly once.
inline void m3eStartApp()
{
    static bool started = false;
    if (started)
        return;
    started = true;
    // technical name = id (folders such as the data folder are named after it), shown name = name
    QCoreApplication::setApplicationName(m3eAppText(m3e_app_id));
    QGuiApplication::setApplicationDisplayName(m3eAppText(m3e_app_name));
    QCoreApplication::setApplicationVersion(m3eAppText(m3e_app_version));
    QGuiApplication::setDesktopFileName(m3eAppText(m3e_app_id));
}

/// The app's round icon for its windows (from config/app.toml, made by m3e-config), in fixed sizes: under
/// Wayland Qt hands the icon to the compositor as images – an SVG without sizes arrives empty (seen in the Qt
/// calculator). Called once the app exists (the startup function runs too early for image plugins).
inline void m3eSetWindowIcon()
{
    const QString file = QStringLiteral(":/qt/qml/M3E/m3e-app-icon.svg");
    if (!QFile::exists(file))
        return;
    QIcon icon;
    for (const int size : {16, 22, 24, 32, 48, 64, 96, 128, 256, 512})
        icon.addFile(file, QSize(size, size));
    QGuiApplication::setWindowIcon(icon);
}
Q_COREAPP_STARTUP_FUNCTION(m3eStartApp)

class AppBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3App)
    QML_SINGLETON
    Q_PROPERTY(QString id READ id CONSTANT)
    Q_PROPERTY(QString name READ name CONSTANT)
    Q_PROPERTY(QString version READ version CONSTANT)

public:
    explicit AppBridge(QObject *parent = nullptr)
        : QObject(parent)
    {
        m3eSetWindowIcon();
    }

    QString id() const { return m3eAppText(m3e_app_id); }
    QString name() const { return m3eAppText(m3e_app_name); }
    QString version() const { return m3eAppText(m3e_app_version); }
};
