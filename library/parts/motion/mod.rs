//! Motion: every movement of the library is a spring (Material 3 Expressive, "motion physics").
//! Source: https://m3.material.io/styles/motion/overview/how-it-works
//!
//! A motion scheme gives six springs – fast, default and slow, each for **spatial** motion (position, size,
//! shape; may overshoot) and for **effects** (color, opacity; never overshoot). The developer picks the
//! scheme once for the app (`config/theme/motion.toml`); a part only asks for "fast, spatial" and so on.
//! Values: Jetpack Compose, `ExpressiveMotionTokens` / `StandardMotionTokens` (token version 41.1.19),
//! used there as `spring(dampingRatio, stiffness)` with mass 1 (`MotionScheme.kt`).
//!
//! The springs are solved exactly (closed form of the damped harmonic oscillator), not stepped: the value
//! at any moment is known, and a new target takes over the current value *and* velocity, as in Compose.
//! The system's animation speed is followed (Android's animator duration scale, KDE's animation speed,
//! "reduce motion"): time runs that much slower or faster; a scale of 0 makes every motion jump to its end.

use std::sync::atomic::{AtomicU64, Ordering};

#[allow(dead_code)]
mod config {
    include!(concat!(env!("OUT_DIR"), "/config/theme/motion.rs"));
}

// ── Springs ──

/// A spring of mass 1: damping ratio ζ (1 = no overshoot, below 1 = overshoots) and stiffness k.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spring {
    pub damping_ratio: f64,
    pub stiffness: f64,
}

/// How fast a motion is (`fast`, `default`, `slow` in Google's tokens).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Speed {
    Fast = 0,
    Default = 1,
    Slow = 2,
}

/// What moves: `Spatial` – position, size, shape (may overshoot); `Effects` – color, opacity (never does).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Spatial = 0,
    Effects = 1,
}

/// The two motion schemes of Material 3.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scheme {
    Expressive,
    Standard,
}

const fn spring(damping_ratio: f64, stiffness: f64) -> Spring {
    Spring { damping_ratio, stiffness }
}

/// Expressive scheme, `[speed][kind]` (Compose `ExpressiveMotionTokens`, Spring…Damping / Spring…Stiffness).
pub const EXPRESSIVE: [[Spring; 2]; 3] = [
    [spring(0.6, 800.0), spring(1.0, 3800.0)],  // fast: spatial, effects
    [spring(0.8, 380.0), spring(1.0, 1600.0)],  // default
    [spring(0.8, 200.0), spring(1.0, 800.0)],   // slow
];

/// Standard scheme, `[speed][kind]` (Compose `StandardMotionTokens`).
pub const STANDARD: [[Spring; 2]; 3] = [
    [spring(0.9, 1400.0), spring(1.0, 3800.0)], // fast: spatial, effects
    [spring(0.9, 700.0), spring(1.0, 1600.0)],  // default
    [spring(0.9, 300.0), spring(1.0, 800.0)],   // slow
];

impl Speed {
    pub fn from_index(i: u32) -> Option<Speed> {
        [Speed::Fast, Speed::Default, Speed::Slow].get(i as usize).copied()
    }
}

impl Kind {
    pub fn from_index(i: u32) -> Option<Kind> {
        [Kind::Spatial, Kind::Effects].get(i as usize).copied()
    }
}

impl Scheme {
    /// The scheme of the app (`scheme` in config/theme/motion.toml).
    pub fn configured() -> Scheme {
        if config::SCHEME == "standard" { Scheme::Standard } else { Scheme::Expressive }
    }

    pub fn spring(self, speed: Speed, kind: Kind) -> Spring {
        let table = match self {
            Scheme::Expressive => &EXPRESSIVE,
            Scheme::Standard => &STANDARD,
        };
        table[speed as usize][kind as usize]
    }
}

/// The spring of the app's scheme for a speed and kind of motion.
pub fn spring_for(speed: Speed, kind: Kind) -> Spring {
    Scheme::configured().spring(speed, kind)
}

/// Distance from the target below which a value counts as arrived, in the value's own unit
/// (Compose: `Spring.DefaultDisplacementThreshold` = 0.01 for floats).
pub const VISIBILITY_THRESHOLD: f64 = 0.01;

/// For a progress from 0 to 1 (an easing curve for Qt's own animations): arrived at 0.1 % of the way.
pub const CURVE_THRESHOLD: f64 = 0.001;

impl Spring {
    fn omega(self) -> f64 {
        self.stiffness.max(0.0).sqrt()
    }

    fn critical(self) -> bool {
        (self.damping_ratio - 1.0).abs() < 1e-9
    }

    /// Displacement from the target and velocity after `t` seconds, starting with displacement `x0` and
    /// velocity `v0` (per second). Exact solution of x'' + 2ζω x' + ω² x = 0, ω = √k.
    pub fn state(self, x0: f64, v0: f64, t: f64) -> (f64, f64) {
        let w = self.omega();
        let z = self.damping_ratio;
        if w == 0.0 {
            return (x0 + v0 * t, v0);
        }
        if self.critical() {
            let b = v0 + w * x0;
            let e = (-w * t).exp();
            ((x0 + b * t) * e, (v0 - w * b * t) * e)
        } else if z < 1.0 {
            let wd = w * (1.0 - z * z).sqrt();
            let e = (-z * w * t).exp();
            let (s, c) = (wd * t).sin_cos();
            let x = e * (x0 * c + (v0 + z * w * x0) / wd * s);
            let v = e * (v0 * c - (w * w * x0 + z * w * v0) / wd * s);
            (x, v)
        } else {
            let root = (z * z - 1.0).sqrt();
            let (r1, r2) = (-w * (z - root), -w * (z + root));
            let a = (v0 - r2 * x0) / (r1 - r2);
            let b = x0 - a;
            let (e1, e2) = ((r1 * t).exp(), (r2 * t).exp());
            (a * e1 + b * e2, r1 * a * e1 + r2 * b * e2)
        }
    }

    /// Seconds until the motion stays closer to the target than `threshold` for good (from an upper bound
    /// of its swing, like Compose's duration estimate); 0 if it already is and does not move.
    pub fn settle_time(self, x0: f64, v0: f64, threshold: f64) -> f64 {
        let threshold = threshold.abs().max(1e-9);
        let w = self.omega();
        let z = self.damping_ratio;
        if w == 0.0 || (x0 == 0.0 && v0 == 0.0) {
            return 0.0;
        }
        if !self.critical() && z < 1.0 {
            // the swing stays inside amplitude · e^(−ζωt)
            let wd = w * (1.0 - z * z).sqrt();
            let amplitude = (x0 * x0 + ((v0 + z * w * x0) / wd).powi(2)).sqrt();
            return ((amplitude / threshold).ln() / (z * w)).max(0.0);
        }
        // critically or over damped: the bound falls once past its peak – walk to where it drops below
        let bound = |t: f64| -> f64 {
            if self.critical() {
                (x0.abs() + (v0 + w * x0).abs() * t) * (-w * t).exp()
            } else {
                let root = (z * z - 1.0).sqrt();
                let (r1, r2) = (-w * (z - root), -w * (z + root));
                let a = (v0 - r2 * x0) / (r1 - r2);
                a.abs() * (r1 * t).exp() + (x0 - a).abs() * (r2 * t).exp()
            }
        };
        let mut t = 0.0;
        if self.critical() {
            let (a, b) = (x0.abs(), (v0 + w * x0).abs());
            if b > 0.0 {
                t = ((b - w * a) / (w * b)).max(0.0); // peak of (a + bt)·e^(−ωt)
            }
        }
        // grow, then narrow down (the bound falls from t on)
        let mut step = 0.001;
        while bound(t + step) >= threshold && t < 600.0 {
            t += step;
            step *= 2.0;
        }
        let (mut lo, mut hi) = (t, t + step);
        if bound(lo) < threshold {
            return lo;
        }
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if bound(mid) < threshold { hi = mid } else { lo = mid }
        }
        hi
    }

    /// Progress from 0 to 1 at `p` (0 … 1) of the motion's duration – the spring as an easing curve for
    /// Qt's own animations (they start at rest; overshoot shows as values above 1).
    pub fn curve(self, p: f64) -> f64 {
        if p >= 1.0 {
            return 1.0;
        }
        if p <= 0.0 {
            return 0.0;
        }
        let t = p * self.settle_time(-1.0, 0.0, CURVE_THRESHOLD);
        1.0 + self.state(-1.0, 0.0, t).0
    }

    /// Duration in seconds of the easing curve (`curve`), at normal speed.
    pub fn curve_duration(self) -> f64 {
        self.settle_time(-1.0, 0.0, CURVE_THRESHOLD)
    }
}

// ── Animation speed of the system ──

/// What the system says about animations; the bridge reads it, Rust decides what it means.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct System {
    /// Duration scale (Android: animator duration scale; 1 = normal, 0 = off); below 0 = the system has none
    /// (on Linux Rust reads KDE's own setting then).
    pub duration_scale: f64,
    /// "Reduce motion" or "animations off" is set (desktop portal, GNOME, Windows).
    pub reduced_motion: bool,
}

/// The scale in effect (as bits of an f64): slower above 1, faster below 1, 0 = no motion.
static SCALE: AtomicU64 = AtomicU64::new(1.0f64.to_bits());

/// The scale of motion in effect: 1 = normal speed, 2 = half as fast, 0 = every motion jumps to its end.
pub fn scale() -> f64 {
    f64::from_bits(SCALE.load(Ordering::Relaxed))
}

/// The scale that follows from what the system says (or 1 if the app does not follow the system).
pub fn scale_for(system: System, kde_factor: Option<f64>) -> f64 {
    if !config::FOLLOW_SYSTEM {
        return 1.0;
    }
    if system.reduced_motion {
        return 0.0;
    }
    let scale = if system.duration_scale >= 0.0 { Some(system.duration_scale) } else { kde_factor };
    match scale {
        Some(s) if s.is_finite() => s.clamp(0.0, 20.0),
        _ => 1.0,
    }
}

/// The system reports its animation settings. True if the scale changes.
pub fn set_system(system: System) -> bool {
    let kde = if system.duration_scale < 0.0 { kde_animation_factor() } else { None };
    let value = scale_for(system, kde);
    SCALE.swap(value.to_bits(), Ordering::Relaxed) != value.to_bits()
}

/// KDE: `AnimationDurationFactor` in the section `[KDE]` of kdeglobals (System Settings → General Behavior →
/// Animation speed; 0 = instant, 1 = normal). None if it is not set (KDE's default: 1).
pub fn parse_kdeglobals(text: &str) -> Option<f64> {
    let mut in_kde = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_kde = line == "[KDE]";
        } else if in_kde && let Some((key, value)) = line.split_once('=') {
            if key.trim() == "AnimationDurationFactor" {
                return value.trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0);
            }
        }
    }
    None
}

#[cfg(all(target_os = "linux", not(target_os = "android")))]
fn kde_animation_factor() -> Option<f64> {
    let non_empty = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    let dir = non_empty("XDG_CONFIG_HOME").or_else(|| non_empty("HOME").map(|h| h.join(".config")))?;
    parse_kdeglobals(&std::fs::read_to_string(dir.join("kdeglobals")).ok()?)
}

#[cfg(not(all(target_os = "linux", not(target_os = "android"))))]
fn kde_animation_factor() -> Option<f64> {
    None
}

// ── An animated value ──

/// A value that follows its target on a spring. The bridge keeps one per animated property and feeds it the
/// time; everything else happens here.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Animation {
    /// Current value and velocity (per second).
    pub value: f64,
    pub velocity: f64,
    pub target: f64,
    /// `Speed` and `Kind` as numbers.
    pub speed: u32,
    pub kind: u32,
    /// Arrived when closer than this (in the value's unit).
    pub threshold: f64,
    pub running: bool,
    // the current stretch: start displacement and velocity, time since its start, its length (all at
    // normal speed, in seconds)
    start_displacement: f64,
    start_velocity: f64,
    elapsed: f64,
    duration: f64,
}

impl Animation {
    pub fn new(value: f64) -> Animation {
        Animation {
            value,
            velocity: 0.0,
            target: value,
            speed: Speed::Default as u32,
            kind: Kind::Spatial as u32,
            threshold: VISIBILITY_THRESHOLD,
            running: false,
            start_displacement: 0.0,
            start_velocity: 0.0,
            elapsed: 0.0,
            duration: 0.0,
        }
    }

    fn spring(&self) -> Spring {
        spring_for(Speed::from_index(self.speed).unwrap_or(Speed::Default), Kind::from_index(self.kind).unwrap_or(Kind::Spatial))
    }

    /// Starts a new stretch from where the value is now, with its velocity (after a new target, spring or
    /// threshold).
    fn restart(&mut self) {
        self.start_displacement = self.value - self.target;
        self.start_velocity = self.velocity;
        self.elapsed = 0.0;
        self.duration = self.spring().settle_time(self.start_displacement, self.start_velocity, self.threshold);
        self.running = self.duration > 0.0;
        if !self.running {
            self.finish();
        }
    }

    fn finish(&mut self) {
        self.value = self.target;
        self.velocity = 0.0;
        self.running = false;
    }

    /// A new target: the value moves there from where it is, keeping its velocity.
    pub fn set_target(&mut self, target: f64) {
        if target == self.target && (self.running || self.value == target) {
            return;
        }
        self.target = target;
        self.restart();
    }

    /// Another speed or kind of motion: carries on from where it is with the new spring.
    pub fn set_spring(&mut self, speed: u32, kind: u32) {
        if (speed, kind) == (self.speed, self.kind) {
            return;
        }
        self.speed = speed;
        self.kind = kind;
        if self.running {
            self.restart();
        }
    }

    pub fn set_threshold(&mut self, threshold: f64) {
        self.threshold = if threshold.is_finite() && threshold > 0.0 { threshold } else { VISIBILITY_THRESHOLD };
        if self.running {
            self.restart();
        }
    }

    /// Jumps to a value without motion.
    pub fn snap(&mut self, value: f64) {
        self.target = value;
        self.finish();
    }

    /// `seconds` of real time have passed; time runs by the system's scale. True while it still moves.
    pub fn advance(&mut self, seconds: f64) -> bool {
        if !self.running {
            return false;
        }
        let scale = scale();
        if scale <= 0.0 {
            self.finish();
            return false;
        }
        self.elapsed += seconds.max(0.0) / scale;
        if self.elapsed >= self.duration {
            self.finish();
            return false;
        }
        let (x, v) = self.spring().state(self.start_displacement, self.start_velocity, self.elapsed);
        self.value = self.target + x;
        self.velocity = v / scale; // per second of real time
        true
    }
}

// ── C interface ──

#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_new(value: f64) -> Animation {
    Animation::new(value)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_set_target(animation: &mut Animation, target: f64) {
    animation.set_target(target)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_set_spring(animation: &mut Animation, speed: u32, kind: u32) {
    animation.set_spring(speed, kind)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_set_threshold(animation: &mut Animation, threshold: f64) {
    animation.set_threshold(threshold)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_snap(animation: &mut Animation, value: f64) {
    animation.snap(value)
}

/// True while the value still moves.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_advance(animation: &mut Animation, seconds: f64) -> bool {
    animation.advance(seconds)
}

/// The scheme of the app: 0 = expressive, 1 = standard.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_scheme() -> u32 {
    match Scheme::configured() {
        Scheme::Expressive => 0,
        Scheme::Standard => 1,
    }
}

/// Progress (0 … 1, above 1 while overshooting) of a spring as an easing curve at `p` (0 … 1).
#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_curve(speed: u32, kind: u32, p: f64) -> f64 {
    spring_for(Speed::from_index(speed).unwrap_or(Speed::Default), Kind::from_index(kind).unwrap_or(Kind::Spatial)).curve(p)
}

/// Duration in ms of the easing curve, at the system's speed (0 = no motion).
#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_curve_duration(speed: u32, kind: u32) -> u32 {
    let spring = spring_for(Speed::from_index(speed).unwrap_or(Speed::Default), Kind::from_index(kind).unwrap_or(Kind::Spatial));
    (spring.curve_duration() * scale() * 1000.0).round() as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_scale() -> f64 {
    scale()
}

/// The system's animation settings. True if the scale changes.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_motion_set_system(system: System) -> bool {
    set_system(system)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [(Speed, Kind); 6] = [
        (Speed::Fast, Kind::Spatial),
        (Speed::Default, Kind::Spatial),
        (Speed::Slow, Kind::Spatial),
        (Speed::Fast, Kind::Effects),
        (Speed::Default, Kind::Effects),
        (Speed::Slow, Kind::Effects),
    ];

    /// The same spring, stepped in tiny steps (semi-implicit Euler) – to check the closed form against.
    fn stepped(spring: Spring, x0: f64, v0: f64, t: f64) -> (f64, f64) {
        let (k, c) = (spring.stiffness, 2.0 * spring.damping_ratio * spring.stiffness.sqrt());
        let steps = (t / 1e-6).round() as usize;
        let (mut x, mut v) = (x0, v0);
        for _ in 0..steps {
            v += (-k * x - c * v) * 1e-6;
            x += v * 1e-6;
        }
        (x, v)
    }

    #[test]
    fn google_tokens() {
        // the library's tests use library/config/example: expressive
        assert_eq!(Scheme::configured(), Scheme::Expressive);
        assert_eq!(spring_for(Speed::Fast, Kind::Spatial), Spring { damping_ratio: 0.6, stiffness: 800.0 });
        assert_eq!(spring_for(Speed::Default, Kind::Spatial), Spring { damping_ratio: 0.8, stiffness: 380.0 });
        assert_eq!(spring_for(Speed::Slow, Kind::Effects), Spring { damping_ratio: 1.0, stiffness: 800.0 });
        assert_eq!(Scheme::Standard.spring(Speed::Default, Kind::Spatial), Spring { damping_ratio: 0.9, stiffness: 700.0 });
        // effects are the same in both schemes and never overshoot
        for speed in [Speed::Fast, Speed::Default, Speed::Slow] {
            assert_eq!(Scheme::Expressive.spring(speed, Kind::Effects), Scheme::Standard.spring(speed, Kind::Effects));
            assert_eq!(Scheme::Standard.spring(speed, Kind::Effects).damping_ratio, 1.0);
        }
    }

    #[test]
    fn closed_form_matches_stepping() {
        let springs = [spring(0.6, 800.0), spring(1.0, 1600.0), spring(1.5, 400.0)];
        for s in springs {
            for t in [0.0, 0.016, 0.05, 0.1, 0.25] {
                let (x, v) = s.state(-100.0, 300.0, t);
                let (xs, vs) = stepped(s, -100.0, 300.0, t);
                assert!((x - xs).abs() < 0.01, "{s:?} t={t}: {x} vs {xs}");
                assert!((v - vs).abs() < 1.0, "{s:?} t={t}: {v} vs {vs}");
            }
        }
    }

    #[test]
    fn fixed_points_in_time() {
        // expressive fast spatial from 0 to 100 (displacement −100): overshoots, then comes back
        let s = spring_for(Speed::Fast, Kind::Spatial);
        let at = |t: f64| 100.0 + s.state(-100.0, 0.0, t).0;
        assert!((at(0.0) - 0.0).abs() < 1e-9);
        // peak at t = π / ωd, overshoot = e^(−ζπ/√(1−ζ²)) = 9.48 % for ζ = 0.6
        let peak = std::f64::consts::PI / (800f64.sqrt() * 0.8);
        assert!((at(peak) - 109.478).abs() < 0.01, "{}", at(peak));
        // effects never pass the target
        let e = spring_for(Speed::Default, Kind::Effects);
        for i in 0..200 {
            assert!(100.0 + e.state(-100.0, 0.0, i as f64 * 0.005).0 <= 100.0);
        }
    }

    #[test]
    fn settles_and_stays() {
        for (speed, kind) in ALL {
            for scheme in [Scheme::Expressive, Scheme::Standard] {
                let s = scheme.spring(speed, kind);
                let end = s.settle_time(-100.0, 50.0, 0.01);
                assert!(end > 0.0 && end < 3.0, "{scheme:?} {speed:?} {kind:?}: {end}");
                for i in 0..400 {
                    let t = end + i as f64 * 0.005;
                    assert!(s.state(-100.0, 50.0, t).0.abs() < 0.01, "{scheme:?} {speed:?} {kind:?} at {t}");
                }
            }
        }
        // durations of the easing curve (ms), at normal speed – regression values
        let ms: Vec<u32> = ALL.iter().map(|&(sp, k)| (spring_for(sp, k).curve_duration() * 1000.0).round() as u32).collect();
        assert_eq!(ms, [420, 476, 656, 150, 231, 326]);
        assert_eq!(spring(1.0, 1600.0).settle_time(0.0, 0.0, 0.01), 0.0);
    }

    #[test]
    fn easing_curve() {
        for (speed, kind) in ALL {
            let s = spring_for(speed, kind);
            assert_eq!(s.curve(0.0), 0.0);
            assert_eq!(s.curve(1.0), 1.0);
            assert!((s.curve(0.999) - 1.0).abs() < 2.0 * CURVE_THRESHOLD);
        }
        // spatial overshoots in the expressive scheme
        let s = spring_for(Speed::Fast, Kind::Spatial);
        assert!((1..100).any(|i| s.curve(i as f64 / 100.0) > 1.05));
    }

    #[test]
    fn new_target_keeps_velocity() {
        let mut a = Animation::new(0.0);
        a.set_target(100.0);
        assert!(a.running);
        for _ in 0..6 {
            a.advance(1.0 / 60.0);
        }
        let (value, velocity) = (a.value, a.velocity);
        assert!(value > 0.0 && velocity > 0.0);
        a.set_target(0.0); // back while moving: no jump, still going forward for a moment
        assert_eq!((a.value, a.velocity), (value, velocity));
        a.advance(0.001);
        assert!(a.value > value);
        let mut frames = 0;
        while a.advance(1.0 / 60.0) {
            frames += 1;
            assert!(frames < 600);
        }
        assert_eq!((a.value, a.velocity, a.running), (0.0, 0.0, false));
    }

    #[test]
    fn snap_and_same_target() {
        let mut a = Animation::new(5.0);
        a.set_target(5.0);
        assert!(!a.running);
        a.set_target(10.0);
        a.snap(3.0);
        assert_eq!((a.value, a.target, a.running), (3.0, 3.0, false));
        assert!(!a.advance(0.1));
    }

    #[test]
    fn system_scale() {
        let normal = System { duration_scale: -1.0, reduced_motion: false };
        assert_eq!(scale_for(normal, None), 1.0);
        assert_eq!(scale_for(normal, Some(0.5)), 0.5);
        assert_eq!(scale_for(System { duration_scale: 2.0, ..normal }, Some(0.5)), 2.0); // Android over KDE
        assert_eq!(scale_for(System { reduced_motion: true, ..normal }, Some(1.0)), 0.0);
        assert_eq!(parse_kdeglobals("[General]\nAnimationDurationFactor=3\n[KDE]\nAnimationDurationFactor=0.25\n"), Some(0.25));
        assert_eq!(parse_kdeglobals("[KDE]\nSingleClick=false\n"), None);
    }

    #[test]
    fn no_motion_when_scale_is_zero() {
        // the only test that changes the global scale; it puts it back
        let before = scale();
        SCALE.store(0.0f64.to_bits(), Ordering::Relaxed);
        let mut a = Animation::new(0.0);
        a.set_target(100.0);
        assert!(!a.advance(0.016));
        assert_eq!(a.value, 100.0);
        assert_eq!(m3e_motion_curve_duration(1, 0), 0);
        SCALE.store(before.to_bits(), Ordering::Relaxed);
    }
}
