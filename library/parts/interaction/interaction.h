// Bridge of interaction: passes states, focus, ripples and haptic feedback between Rust (mod.rs) and QML.
// Decides nothing: it reads why an item got the focus, feeds the ripples the time and asks Android to give
// the feedback Rust chose.

#pragma once

#include <QAbstractAnimation>
#include <QFocusEvent>
#include <QGuiApplication>
#include <QObject>
#include <QQuickItem>
#include <QVariantList>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

#ifdef Q_OS_ANDROID
#include <QJniEnvironment>
#include <QJniObject>
#endif

#include <cstdint>

extern "C" {
struct M3eInteractionState {
    bool hovered, focused, focusVisible, pressed, dragged, selected, enabled;
};
struct M3eRipple {
    double pressX, pressY, centerX, centerY, startRadius, endRadius, time, released;
    bool alive;
};
struct M3eRipples {
    M3eRipple list[4];
};
struct M3eRippleFrame {
    double x, y, radius, opacity;
};
double m3e_interaction_state_layer(M3eInteractionState state);
uint32_t m3e_interaction_strongest(M3eInteractionState state);
bool m3e_interaction_focus_visible(uint32_t reason);
int32_t m3e_interaction_activation_haptic(bool toggle, bool checkedAfter, uint32_t configured);
int32_t m3e_interaction_haptic(uint32_t kind);
M3eRipples m3e_ripples_new();
void m3e_ripples_press(M3eRipples *ripples, double x, double y, double width, double height, bool bounded);
void m3e_ripples_release(M3eRipples *ripples);
bool m3e_ripples_advance(M3eRipples *ripples, double ms);
uint32_t m3e_ripples_frames(const M3eRipples *ripples, M3eRippleFrame *out);
}

/// M3InteractionArea: an item that knows why it got the keyboard focus (Qt Quick's Item does not tell).
class InteractionArea : public QQuickItem
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3InteractionArea)
    /// Qt::FocusReason of the last focus (Rust decides whether it is shown).
    Q_PROPERTY(int focusReason READ focusReason NOTIFY focusReasonChanged)

public:
    using QQuickItem::QQuickItem;
    int focusReason() const { return m_reason; }

signals:
    void focusReasonChanged();

protected:
    void focusInEvent(QFocusEvent *event) override
    {
        if (m_reason != int(event->reason())) {
            m_reason = int(event->reason());
            emit focusReasonChanged();
        }
        QQuickItem::focusInEvent(event);
    }

private:
    int m_reason = Qt::OtherFocusReason;
};

/// M3InteractionBridge: states and haptic feedback from Rust.
class InteractionBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3InteractionBridge)
    QML_SINGLETON

public:
    using QObject::QObject;

    /// Opacity of the state layer (in the content's color).
    Q_INVOKABLE double stateLayer(bool hovered, bool focusVisible, bool pressed, bool dragged, bool enabled) const
    {
        return m3e_interaction_state_layer({hovered, focusVisible, focusVisible, pressed, dragged, false, enabled});
    }

    /// Is a focus for this Qt::FocusReason shown?
    Q_INVOKABLE bool focusVisible(int reason) const { return m3e_interaction_focus_visible(uint32_t(reason)); }

    /// Feedback when an element is activated (`kind`: M3Interaction.Haptic).
    Q_INVOKABLE void activationFeedback(bool toggle, bool checkedAfter, int kind) const
    {
        perform(m3e_interaction_activation_haptic(toggle, checkedAfter, uint32_t(kind)));
    }

    /// Feedback of a kind (M3Interaction.Haptic), e.g. LongPress.
    Q_INVOKABLE void feedback(int kind) const { perform(m3e_interaction_haptic(uint32_t(kind))); }

private:
    /// Android: View.performHapticFeedback on the window (no permission needed); elsewhere nothing.
    static void perform(int32_t constant)
    {
#ifdef Q_OS_ANDROID
        if (constant < 0)
            return;
        QNativeInterface::QAndroidApplication::runOnAndroidMainThread([constant] {
            QJniEnvironment env;
            QJniObject activity(QNativeInterface::QAndroidApplication::context());
            QJniObject window = activity.callObjectMethod("getWindow", "()Landroid/view/Window;");
            QJniObject view = window.isValid() ? window.callObjectMethod("getDecorView", "()Landroid/view/View;") : QJniObject();
            if (view.isValid())
                view.callMethod<jboolean>("performHapticFeedback", "(I)Z", jint(constant));
            env.checkAndClearExceptions();
        });
#else
        Q_UNUSED(constant);
#endif
    }
};

/// M3Ripples: the ripples of one element, advanced with Qt's animation timer while visible.
class RipplesBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3Ripples)
    /// The visible ripples: x, y (center), radius, opacity (of the content's color).
    Q_PROPERTY(QVariantList ripples READ ripples NOTIFY ripplesChanged)

public:
    explicit RipplesBridge(QObject *parent = nullptr)
        : QObject(parent)
        , m_ripples(m3e_ripples_new())
        , m_ticker(this)
    {
    }

    /// A press at (x, y) in an element `width` × `height`; bounded = cut to its shape.
    Q_INVOKABLE void press(double x, double y, double width, double height, bool bounded)
    {
        m3e_ripples_press(&m_ripples, x, y, width, height, bounded);
        changed(true);
    }

    Q_INVOKABLE void release()
    {
        m3e_ripples_release(&m_ripples);
        changed(true);
    }

    QVariantList ripples() const
    {
        M3eRippleFrame frames[4];
        const uint32_t n = m3e_ripples_frames(&m_ripples, frames);
        QVariantList out;
        for (uint32_t i = 0; i < n; ++i)
            out.append(QVariantMap{{QStringLiteral("x"), frames[i].x}, {QStringLiteral("y"), frames[i].y},
                                   {QStringLiteral("radius"), frames[i].radius},
                                   {QStringLiteral("opacity"), frames[i].opacity}});
        return out;
    }

signals:
    void ripplesChanged();

private:
    class Ticker : public QAbstractAnimation
    {
    public:
        explicit Ticker(RipplesBridge *owner)
            : QAbstractAnimation(owner)
            , m_owner(owner)
        {
        }
        int duration() const override { return -1; }

    protected:
        void updateCurrentTime(int ms) override
        {
            const int last = m_last;
            m_last = ms;
            m_owner->changed(m3e_ripples_advance(&m_owner->m_ripples, ms - last));
        }
        void updateState(State newState, State) override
        {
            if (newState == Running)
                m_last = 0;
        }

    private:
        RipplesBridge *m_owner;
        int m_last = 0;
    };

    void changed(bool alive)
    {
        if (alive && m_ticker.state() != QAbstractAnimation::Running)
            m_ticker.start();
        else if (!alive && m_ticker.state() == QAbstractAnimation::Running)
            m_ticker.stop();
        emit ripplesChanged();
    }

    M3eRipples m_ripples;
    Ticker m_ticker;
};
