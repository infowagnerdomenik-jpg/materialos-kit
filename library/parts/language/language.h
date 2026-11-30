// Bridge of the language: when the app starts, chooses the language (Rust, from the system's languages),
// installs a Qt translator that fetches every text from Rust (`qsTr("key")`), and sets the writing
// direction. Decides nothing.

#pragma once

#include <QCoreApplication>
#include <QGuiApplication>
#include <QLocale>
#include <QObject>
#include <QString>
#include <QTranslator>
#include <QtQml/qqmlregistration.h>

#include <cstddef>
#include <cstring>

extern "C" {
void m3e_language_choose(const char *list, std::size_t len);
const char *m3e_language_text(const char *key, std::size_t len, std::size_t *outLen);
bool m3e_language_rtl();
const char *m3e_language_tag(std::size_t *outLen);
}

class LanguageTranslator : public QTranslator
{
public:
    using QTranslator::QTranslator;

    QString translate(const char *, const char *key, const char *, int) const override
    {
        if (!key)
            return {};
        std::size_t len = 0;
        const char *text = m3e_language_text(key, std::strlen(key), &len);
        return text ? QString::fromUtf8(text, qsizetype(len)) : QString();
    }

    bool isEmpty() const override { return false; }
};

/// Runs when the app is created (before the first window), exactly once.
inline void m3eStartLanguage()
{
    static bool started = false;
    if (started)
        return;
    started = true;
    const QByteArray system = QLocale::system().uiLanguages().join(QLatin1Char('\n')).toUtf8();
    m3e_language_choose(system.constData(), std::size_t(system.size()));
    QCoreApplication::installTranslator(new LanguageTranslator(QCoreApplication::instance()));
    QGuiApplication::setLayoutDirection(m3e_language_rtl() ? Qt::RightToLeft : Qt::LeftToRight);
}
Q_COREAPP_STARTUP_FUNCTION(m3eStartLanguage)

class LanguageBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3Language)
    QML_SINGLETON
    /// Tag of the chosen language (e.g. `de`, `pt-BR`).
    Q_PROPERTY(QString tag READ tag CONSTANT)
    Q_PROPERTY(bool rtl READ rtl CONSTANT)

public:
    using QObject::QObject;

    QString tag() const
    {
        std::size_t len = 0;
        const char *tag = m3e_language_tag(&len);
        return QString::fromUtf8(tag, qsizetype(len));
    }
    bool rtl() const { return m3e_language_rtl(); }
};
