// Overlay: connects a window's layers (content and overlay, registered by M3Window) with the pop-ups that
// need them (M3Menu). Only bookkeeping, no decisions.

#pragma once

#include <QHash>
#include <QObject>
#include <QPointer>
#include <QQuickItem>
#include <QQuickWindow>
#include <QtQml/qqmlregistration.h>

class OverlayBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3Overlay)
    QML_SINGLETON

public:
    using QObject::QObject;

    /// The window registers its layers.
    Q_INVOKABLE void attach(QQuickWindow *window, QQuickItem *content, QQuickItem *overlay)
    {
        if (window)
            m_layers.insert(window, {content, overlay});
    }

    /// Layer above the content of `window` (null if the window has none).
    Q_INVOKABLE QQuickItem *overlay(QQuickWindow *window) const { return m_layers.value(window).overlay; }
    /// What the window shows below its pop-ups.
    Q_INVOKABLE QQuickItem *content(QQuickWindow *window) const { return m_layers.value(window).content; }

private:
    struct Layers {
        QPointer<QQuickItem> content;
        QPointer<QQuickItem> overlay;
    };
    QHash<QQuickWindow *, Layers> m_layers;
};
