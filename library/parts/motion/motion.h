// Bridge of motion: passes the springs from Rust (mod.rs) to QML, feeds animated values the time and reports
// the system's animation settings to Rust. Decides nothing.
//
// QML:
//   M3Spring { id: size; target: pressed ? 48 : 40; speed: M3Motion.Fast }   // width: size.value
//   NumberAnimation { duration: M3Motion.duration(M3Motion.Default, M3Motion.Spatial)
//                     easing: M3Motion.easing(M3Motion.Default, M3Motion.Spatial) }   // Qt's own animations

#pragma once

#include <QAbstractAnimation>
#include <QEasingCurve>
#include <QGuiApplication>
#include <QObject>
#include <QtQml/qqmlparserstatus.h>
#include <QtQml/qqmlregistration.h>

#if defined(Q_OS_LINUX) && !defined(Q_OS_ANDROID)
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusVariant>
#define M3E_MOTION_PORTAL 1
#endif

#ifdef Q_OS_ANDROID
#include <QJniEnvironment>
#include <QJniObject>
#endif

#ifdef Q_OS_WIN
#include <qt_windows.h>
#endif

#include <cstdint>

extern "C" {
struct M3eMotionSystem {
    double durationScale;
    bool reducedMotion;
};
struct M3eAnimation {
    double value, velocity, target;
    uint32_t speed, kind;
    double threshold;
    bool running;
    double startDisplacement, startVelocity, elapsed, duration;
};
M3eAnimation m3e_motion_new(double value);
void m3e_motion_set_target(M3eAnimation *animation, double target);
void m3e_motion_set_spring(M3eAnimation *animation, uint32_t speed, uint32_t kind);
void m3e_motion_set_threshold(M3eAnimation *animation, double threshold);
void m3e_motion_snap(M3eAnimation *animation, double value);
bool m3e_motion_advance(M3eAnimation *animation, double seconds);
uint32_t m3e_motion_scheme();
double m3e_motion_curve(uint32_t speed, uint32_t kind, double p);
uint32_t m3e_motion_curve_duration(uint32_t speed, uint32_t kind);
double m3e_motion_scale();
bool m3e_motion_set_system(M3eMotionSystem system);
}

/// Reads the system's animation settings and reports them to Rust – once for the whole app, again when the
/// app becomes active (Android, Windows, KDE's file) or the desktop portal reports a change.
class MotionSystem : public QObject
{
    Q_OBJECT

public:
    static MotionSystem *instance()
    {
        static MotionSystem *system = new MotionSystem(qApp);
        return system;
    }

signals:
    void scaleChanged();

private:
    explicit MotionSystem(QObject *parent)
        : QObject(parent)
    {
        read();
        connect(qApp, &QGuiApplication::applicationStateChanged, this, [this](Qt::ApplicationState state) {
            if (state == Qt::ApplicationActive)
                read();
        });
#ifdef M3E_MOTION_PORTAL
        readPortal(QStringLiteral("org.freedesktop.appearance"), QStringLiteral("reduced-motion"));
        readPortal(QStringLiteral("org.gnome.desktop.interface"), QStringLiteral("enable-animations"));
        QDBusConnection::sessionBus().connect(kPortal, kPortalPath, kSettings, QStringLiteral("SettingChanged"), this,
                                              SLOT(portalSettingChanged(QString, QString, QDBusVariant)));
#endif
    }

    /// Reports the settings to Rust (Linux: Rust reads KDE's animation speed itself).
    void read()
    {
        M3eMotionSystem system{-1.0, false};
#ifdef Q_OS_ANDROID
        // Settings.Global.ANIMATOR_DURATION_SCALE ("Remove animations" sets it to 0)
        QJniEnvironment env;
        QJniObject context(QNativeInterface::QAndroidApplication::context());
        QJniObject resolver = context.callObjectMethod("getContentResolver", "()Landroid/content/ContentResolver;");
        if (resolver.isValid())
            system.durationScale = QJniObject::callStaticMethod<jfloat>(
                "android/provider/Settings$Global", "getFloat", "(Landroid/content/ContentResolver;Ljava/lang/String;F)F",
                resolver.object(), QJniObject::fromString(QStringLiteral("animator_duration_scale")).object<jstring>(), jfloat(1.0f));
        env.checkAndClearExceptions();
#elif defined(Q_OS_WIN)
        // Settings → Accessibility → Visual effects → Animation effects
        BOOL animations = TRUE;
        if (SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &animations, 0))
            system.reducedMotion = !animations;
#elif defined(M3E_MOTION_PORTAL)
        system.reducedMotion = m_portalReduced || !m_portalAnimations;
#endif
        if (m3e_motion_set_system(system))
            emit scaleChanged();
    }

#ifdef M3E_MOTION_PORTAL
    static inline const QString kPortal = QStringLiteral("org.freedesktop.portal.Desktop");
    static inline const QString kPortalPath = QStringLiteral("/org/freedesktop/portal/desktop");
    static inline const QString kSettings = QStringLiteral("org.freedesktop.portal.Settings");

    bool m_portalReduced = false;   // org.freedesktop.appearance reduced-motion = 1
    bool m_portalAnimations = true; // org.gnome.desktop.interface enable-animations

    void readPortal(const QString &group, const QString &key)
    {
        QDBusMessage call = QDBusMessage::createMethodCall(kPortal, kPortalPath, kSettings, QStringLiteral("ReadOne"));
        call << group << key;
        auto *watcher = new QDBusPendingCallWatcher(QDBusConnection::sessionBus().asyncCall(call, 2000), this);
        connect(watcher, &QDBusPendingCallWatcher::finished, this, [this, group, key](QDBusPendingCallWatcher *w) {
            const QDBusMessage reply = w->reply();
            if (reply.type() == QDBusMessage::ReplyMessage && !reply.arguments().isEmpty())
                portalValue(group, key, reply.arguments().constFirst());
            w->deleteLater();
        });
    }

    void portalValue(const QString &group, const QString &key, QVariant value)
    {
        while (value.canConvert<QDBusVariant>() && value.metaType() == QMetaType::fromType<QDBusVariant>())
            value = value.value<QDBusVariant>().variant();
        if (group == QLatin1String("org.freedesktop.appearance") && key == QLatin1String("reduced-motion"))
            m_portalReduced = value.toUInt() == 1;
        else if (group == QLatin1String("org.gnome.desktop.interface") && key == QLatin1String("enable-animations"))
            m_portalAnimations = value.toBool();
        else
            return;
        read();
    }

private slots:
    void portalSettingChanged(const QString &group, const QString &key, const QDBusVariant &value)
    {
        portalValue(group, key, value.variant());
    }
#endif
};

/// M3Motion: the motion tokens of the app's scheme for QML.
class MotionBridge : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(M3Motion)
    QML_SINGLETON
    /// The app's motion scheme (config/theme/motion.toml).
    Q_PROPERTY(Scheme scheme READ scheme CONSTANT)
    /// The system's animation speed: 1 = normal, 2 = half as fast, 0 = no motion.
    Q_PROPERTY(double scale READ scale NOTIFY scaleChanged)

public:
    /// Same values as `Speed`, `Kind` in mod.rs.
    enum Speed { Fast, Default, Slow };
    Q_ENUM(Speed)
    enum Kind { Spatial, Effects };
    Q_ENUM(Kind)
    enum Scheme { Expressive, Standard };
    Q_ENUM(Scheme)

    explicit MotionBridge(QObject *parent = nullptr)
        : QObject(parent)
    {
        connect(MotionSystem::instance(), &MotionSystem::scaleChanged, this, &MotionBridge::scaleChanged);
    }

    Scheme scheme() const { return Scheme(m3e_motion_scheme()); }
    double scale() const { return m3e_motion_scale(); }

    /// The spring as an easing curve for Qt's own animations (transitions); use it with `duration`.
    Q_INVOKABLE QEasingCurve easing(int speed, int kind) const
    {
        static constexpr QEasingCurve::EasingFunction curves[3][2] = {
            {&curve<Fast, Spatial>, &curve<Fast, Effects>},
            {&curve<Default, Spatial>, &curve<Default, Effects>},
            {&curve<Slow, Spatial>, &curve<Slow, Effects>},
        };
        QEasingCurve easing;
        if (speed >= 0 && speed < 3 && kind >= 0 && kind < 2)
            easing.setCustomType(curves[speed][kind]);
        return easing;
    }

    /// Duration in ms of the easing curve, at the system's speed.
    Q_INVOKABLE int duration(int speed, int kind) const { return int(m3e_motion_curve_duration(uint32_t(speed), uint32_t(kind))); }

signals:
    void scaleChanged();

private:
    template<int speed, int kind>
    static qreal curve(qreal p)
    {
        return m3e_motion_curve(uint32_t(speed), uint32_t(kind), p);
    }
};

/// M3Spring: a value that follows `target` on a spring of the app's scheme; a new target takes over the
/// current value and velocity. Until the component is complete, the value takes the target without motion.
class SpringBridge : public QObject, public QQmlParserStatus
{
    Q_OBJECT
    Q_INTERFACES(QQmlParserStatus)
    QML_NAMED_ELEMENT(M3Spring)
    Q_PROPERTY(double target READ target WRITE setTarget NOTIFY targetChanged)
    Q_PROPERTY(double value READ value NOTIFY valueChanged)
    Q_PROPERTY(double velocity READ velocity NOTIFY valueChanged)
    Q_PROPERTY(bool running READ running NOTIFY runningChanged)
    /// M3Motion.Fast, M3Motion.Default (default), M3Motion.Slow.
    Q_PROPERTY(int speed READ speed WRITE setSpeed NOTIFY springChanged)
    /// M3Motion.Spatial (default: position, size, shape) or M3Motion.Effects (color, opacity).
    Q_PROPERTY(int kind READ kind WRITE setKind NOTIFY springChanged)
    /// Arrived when closer than this to the target, in the value's unit (default 0.01).
    Q_PROPERTY(double threshold READ threshold WRITE setThreshold NOTIFY springChanged)

public:
    explicit SpringBridge(QObject *parent = nullptr)
        : QObject(parent)
        , m_animation(m3e_motion_new(0.0))
        , m_ticker(this)
    {
        MotionSystem::instance();
    }

    double target() const { return m_animation.target; }
    double value() const { return m_animation.value; }
    double velocity() const { return m_animation.velocity; }
    bool running() const { return m_animation.running; }
    int speed() const { return int(m_animation.speed); }
    int kind() const { return int(m_animation.kind); }
    double threshold() const { return m_animation.threshold; }

    void setTarget(double target)
    {
        if (target == m_animation.target)
            return;
        if (m_complete)
            m3e_motion_set_target(&m_animation, target);
        else
            m3e_motion_snap(&m_animation, target);
        emit targetChanged();
        changed();
    }

    void setSpeed(int speed) { spring([speed](M3eAnimation *a) { m3e_motion_set_spring(a, uint32_t(speed), a->kind); }); }
    void setKind(int kind) { spring([kind](M3eAnimation *a) { m3e_motion_set_spring(a, a->speed, uint32_t(kind)); }); }
    void setThreshold(double threshold) { spring([threshold](M3eAnimation *a) { m3e_motion_set_threshold(a, threshold); }); }

    /// Jumps to a value without motion (the target becomes this value).
    Q_INVOKABLE void snap(double value)
    {
        const bool targetChange = value != m_animation.target;
        m3e_motion_snap(&m_animation, value);
        if (targetChange)
            emit targetChanged();
        changed();
    }

    void classBegin() override {}
    void componentComplete() override { m_complete = true; }

signals:
    void targetChanged();
    void valueChanged();
    void runningChanged();
    void springChanged();

private:
    /// Runs with Qt's animation timer (in step with the screen) while the value moves.
    class Ticker : public QAbstractAnimation
    {
    public:
        explicit Ticker(SpringBridge *spring)
            : QAbstractAnimation(spring)
            , m_spring(spring)
        {
        }
        int duration() const override { return -1; }

    protected:
        void updateCurrentTime(int ms) override
        {
            const int last = m_last;
            m_last = ms;
            m3e_motion_advance(&m_spring->m_animation, (ms - last) / 1000.0);
            m_spring->changed();
        }
        void updateState(State newState, State) override
        {
            if (newState == Running)
                m_last = 0;
        }

    private:
        SpringBridge *m_spring;
        int m_last = 0;
    };

    template<typename F>
    void spring(F apply)
    {
        const M3eAnimation before = m_animation;
        apply(&m_animation);
        if (before.speed != m_animation.speed || before.kind != m_animation.kind || before.threshold != m_animation.threshold)
            emit springChanged();
        changed();
    }

    /// Tells QML what changed and starts or stops the timer.
    void changed()
    {
        if (m_animation.value != m_lastValue || m_animation.velocity != m_lastVelocity) {
            m_lastValue = m_animation.value;
            m_lastVelocity = m_animation.velocity;
            emit valueChanged();
        }
        if (m_animation.running != (m_ticker.state() == QAbstractAnimation::Running)) {
            if (m_animation.running)
                m_ticker.start();
            else
                m_ticker.stop();
            emit runningChanged();
        }
    }

    M3eAnimation m_animation;
    Ticker m_ticker;
    bool m_complete = false;
    double m_lastValue = 0.0;
    double m_lastVelocity = 0.0;
};
