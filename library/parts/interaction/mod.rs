//! Interaction: how an element is used – its states (hovered, focused, pressed, dragged, selected,
//! disabled), whether the keyboard focus is shown, the ripple when it is pressed and the haptic feedback.
//! Every element takes these from here instead of handling pointer, keyboard and feedback itself.
//!
//! Sources (read 2026-12-01; Notion, element "interaction"): Jetpack Compose `tokens/StateLayerTokens.kt`
//! (41.1.19), `Ripple.kt`, `material-ripple/RippleAnimation.kt`, `ui/hapticfeedback/HapticFeedbackType.kt`;
//! Android `HapticFeedbackConstants`. Our decisions: the focus shows as a state layer (a ring only on blurred
//! surfaces, part "surface"); the assignment of haptic feedback to elements.

use crate::theme;

// ── States ──

/// The state of an element.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct State {
    pub hovered: bool,
    /// Has the keyboard focus …
    pub focused: bool,
    /// … and it is shown (it came from the keyboard, see `focus_visible`).
    pub focus_visible: bool,
    pub pressed: bool,
    pub dragged: bool,
    pub selected: bool,
    pub enabled: bool,
}

/// The strongest state, in Google's order (Compose `shapeByInteraction`, list items): pressed before dragged
/// before selected before focused before hovered.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Strongest {
    Rest = 0,
    Hovered = 1,
    Focused = 2,
    Selected = 3,
    Dragged = 4,
    Pressed = 5,
}

pub fn strongest(s: State) -> Strongest {
    if !s.enabled {
        return if s.selected { Strongest::Selected } else { Strongest::Rest };
    }
    if s.pressed {
        Strongest::Pressed
    } else if s.dragged {
        Strongest::Dragged
    } else if s.selected {
        Strongest::Selected
    } else if s.focus_visible {
        Strongest::Focused
    } else if s.hovered {
        Strongest::Hovered
    } else {
        Strongest::Rest
    }
}

/// Opacity of the state layer (in the content's color): the strongest of hover, visible focus, pressed,
/// dragged (theme, `StateLayerTokens`); none when disabled. A focus that is not shown adds nothing.
pub fn state_layer(s: State) -> f64 {
    if !s.enabled {
        return 0.0;
    }
    theme::state_layer_opacity(theme::State { hovered: s.hovered, focused: s.focus_visible, pressed: s.pressed, dragged: s.dragged })
}

/// Qt's focus reasons (`Qt::FocusReason`).
pub mod focus_reason {
    pub const MOUSE: u32 = 0;
    pub const TAB: u32 = 1;
    pub const BACKTAB: u32 = 2;
    pub const ACTIVE_WINDOW: u32 = 3;
    pub const POPUP: u32 = 4;
    pub const SHORTCUT: u32 = 5;
    pub const MENU_BAR: u32 = 6;
    pub const OTHER: u32 = 7;
}

/// Is the focus shown? Only when it came from the keyboard (Tab, Shift+Tab, a shortcut, the menu bar) –
/// a click or a window becoming active shows nothing (as in Compose, where touch never gives focus).
pub fn focus_visible(reason: u32) -> bool {
    use focus_reason::*;
    matches!(reason, TAB | BACKTAB | SHORTCUT | MENU_BAR)
}

// ── Ripple ──

/// Ripple when pressed (Compose `material-ripple`, `RippleAnimation.kt`): fades in linearly in 75 ms; its
/// radius grows in 225 ms (FastOutSlowIn) from 30 % of the larger side to half the diagonal (+10 dp when
/// bounded) while its center moves from the press to the middle; after release it fades out linearly in
/// 150 ms, not before it has faded in. Its opacity is the pressed state layer's (`StateLayerTokens`).
pub const FADE_IN_MS: f64 = 75.0;
pub const RADIUS_MS: f64 = 225.0;
pub const FADE_OUT_MS: f64 = 150.0;
pub const START_RADIUS: f64 = 0.3;
pub const BOUNDED_EXTRA_RADIUS: f64 = 10.0;

/// FastOutSlowIn: cubic Bézier (0.4, 0, 0.2, 1).
pub fn fast_out_slow_in(t: f64) -> f64 {
    cubic_bezier(0.4, 0.0, 0.2, 1.0, t)
}

/// y of a cubic Bézier easing (0,0)–(x1,y1)–(x2,y2)–(1,1) at x = t (Newton, then bisection).
fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    let curve = |a: f64, b: f64, s: f64| 3.0 * (1.0 - s) * (1.0 - s) * s * a + 3.0 * (1.0 - s) * s * s * b + s * s * s;
    let slope = |a: f64, b: f64, s: f64| 3.0 * (1.0 - s) * (1.0 - s) * a + 6.0 * (1.0 - s) * s * (b - a) + 3.0 * s * s * (1.0 - b);
    let mut s = t;
    for _ in 0..8 {
        let dx = curve(x1, x2, s) - t;
        let d = slope(x1, x2, s);
        if dx.abs() < 1e-7 || d.abs() < 1e-6 {
            break;
        }
        s = (s - dx / d).clamp(0.0, 1.0);
    }
    if (curve(x1, x2, s) - t).abs() > 1e-5 {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..40 {
            s = (lo + hi) / 2.0;
            if curve(x1, x2, s) < t { lo = s } else { hi = s }
        }
    }
    curve(y1, y2, s)
}

/// One ripple, advanced by time.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Ripple {
    press_x: f64,
    press_y: f64,
    center_x: f64,
    center_y: f64,
    start_radius: f64,
    end_radius: f64,
    /// ms since the press; when released (ms since the press; < 0: still held)
    time: f64,
    released: f64,
    pub alive: bool,
}

/// What QML draws of a ripple: a circle in the content's color.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct RippleFrame {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub opacity: f64,
}

impl Ripple {
    /// A press at (x, y) in an element `width` × `height`; bounded = cut to the element's shape.
    pub fn new(x: f64, y: f64, width: f64, height: f64, bounded: bool) -> Ripple {
        let end = (width * width + height * height).sqrt() / 2.0 + if bounded { BOUNDED_EXTRA_RADIUS } else { 0.0 };
        Ripple {
            press_x: x,
            press_y: y,
            center_x: width / 2.0,
            center_y: height / 2.0,
            start_radius: width.max(height) * START_RADIUS,
            end_radius: end,
            time: 0.0,
            released: -1.0,
            alive: true,
        }
    }

    pub fn release(&mut self) {
        if self.released < 0.0 {
            self.released = self.time;
        }
    }

    /// `ms` have passed. False once it has faded out.
    pub fn advance(&mut self, ms: f64) -> bool {
        if self.alive {
            self.time += ms.max(0.0);
            if self.released >= 0.0 && self.time >= self.fade_out_start() + FADE_OUT_MS {
                self.alive = false;
            }
        }
        self.alive
    }

    fn fade_out_start(&self) -> f64 {
        self.released.max(FADE_IN_MS)
    }

    pub fn frame(&self) -> RippleFrame {
        if !self.alive {
            return RippleFrame::default();
        }
        let grow = (self.time / RADIUS_MS).min(1.0);
        let eased = fast_out_slow_in(grow);
        let fade_in = (self.time / FADE_IN_MS).min(1.0);
        let fade_out = if self.released >= 0.0 { 1.0 - ((self.time - self.fade_out_start()) / FADE_OUT_MS).clamp(0.0, 1.0) } else { 1.0 };
        RippleFrame {
            x: self.press_x + (self.center_x - self.press_x) * grow,
            y: self.press_y + (self.center_y - self.press_y) * grow,
            radius: self.start_radius + (self.end_radius - self.start_radius) * eased,
            opacity: fade_in.min(fade_out) * theme::PRESSED_OPACITY,
        }
    }
}

/// The ripples of one element (a new press starts a new one while the last fades out).
pub const MAX_RIPPLES: usize = 4;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Ripples {
    pub list: [Ripple; MAX_RIPPLES],
}

impl Ripples {
    pub fn press(&mut self, x: f64, y: f64, width: f64, height: f64, bounded: bool) {
        // the oldest gives way when all are in use
        let slot = self.list.iter().position(|r| !r.alive).unwrap_or_else(|| {
            let oldest = self.list.iter().enumerate().max_by(|a, b| a.1.time.total_cmp(&b.1.time)).map_or(0, |(i, _)| i);
            oldest
        });
        self.list[slot] = Ripple::new(x, y, width, height, bounded);
    }

    pub fn release(&mut self) {
        for r in self.list.iter_mut().filter(|r| r.alive) {
            r.release();
        }
    }

    /// True while any ripple is still visible.
    pub fn advance(&mut self, ms: f64) -> bool {
        self.list.iter_mut().fold(false, |any, r| r.advance(ms) || any)
    }
}

// ── Haptic feedback ──

/// Haptic feedback (Android only; desktops have none). Our assignment, as Google gives hardly any (Compose
/// material3 performs none in Switch, Slider, DatePicker): toggles ToggleOn/ToggleOff, long press LongPress,
/// choosing in lists and menus SegmentTick, confirming Confirm, an error Reject.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Haptic {
    None = 0,
    ToggleOn = 1,
    ToggleOff = 2,
    LongPress = 3,
    SegmentTick = 4,
    Confirm = 5,
    Reject = 6,
}

impl Haptic {
    pub fn from_index(i: u32) -> Haptic {
        [Haptic::None, Haptic::ToggleOn, Haptic::ToggleOff, Haptic::LongPress, Haptic::SegmentTick, Haptic::Confirm, Haptic::Reject]
            .get(i as usize)
            .copied()
            .unwrap_or(Haptic::None)
    }

    /// Android's `HapticFeedbackConstants` (API 34+); −1 = none.
    pub fn android_constant(self) -> i32 {
        match self {
            Haptic::None => -1,
            Haptic::LongPress => 0,
            Haptic::Confirm => 16,
            Haptic::Reject => 17,
            Haptic::ToggleOn => 21,
            Haptic::ToggleOff => 22,
            Haptic::SegmentTick => 26,
        }
    }
}

/// Feedback when an element is activated: a toggle reports on/off by its new state, anything else what
/// the element asks for.
pub fn activation_haptic(toggle: bool, checked_after: bool, configured: Haptic) -> Haptic {
    if toggle {
        if checked_after { Haptic::ToggleOn } else { Haptic::ToggleOff }
    } else {
        configured
    }
}

// ── C interface ──

#[unsafe(no_mangle)]
pub extern "C" fn m3e_interaction_state_layer(state: State) -> f64 {
    state_layer(state)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_interaction_strongest(state: State) -> u32 {
    strongest(state) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_interaction_focus_visible(reason: u32) -> bool {
    focus_visible(reason)
}

/// Android's constant for the feedback when activated (−1 = none).
#[unsafe(no_mangle)]
pub extern "C" fn m3e_interaction_activation_haptic(toggle: bool, checked_after: bool, configured: u32) -> i32 {
    activation_haptic(toggle, checked_after, Haptic::from_index(configured)).android_constant()
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_interaction_haptic(kind: u32) -> i32 {
    Haptic::from_index(kind).android_constant()
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_ripples_new() -> Ripples {
    Ripples::default()
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_ripples_press(ripples: &mut Ripples, x: f64, y: f64, width: f64, height: f64, bounded: bool) {
    ripples.press(x, y, width, height, bounded)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_ripples_release(ripples: &mut Ripples) {
    ripples.release()
}

/// True while any ripple is visible.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_ripples_advance(ripples: &mut Ripples, ms: f64) -> bool {
    ripples.advance(ms)
}

/// The visible ripples into `out` (room for `MAX_RIPPLES`); returns how many.
///
/// # Safety
/// `out` has room for `MAX_RIPPLES` frames.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_ripples_frames(ripples: &Ripples, out: *mut RippleFrame) -> u32 {
    let mut n = 0;
    for r in ripples.list.iter().filter(|r| r.alive) {
        unsafe { *out.add(n) = r.frame() };
        n += 1;
    }
    n as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(f: impl Fn(&mut State)) -> State {
        let mut s = State { enabled: true, ..State::default() };
        f(&mut s);
        s
    }

    #[test]
    fn strongest_state_in_googles_order() {
        assert_eq!(strongest(on(|_| {})), Strongest::Rest);
        assert_eq!(strongest(on(|s| s.hovered = true)), Strongest::Hovered);
        assert_eq!(strongest(on(|s| { s.hovered = true; s.focus_visible = true })), Strongest::Focused);
        assert_eq!(strongest(on(|s| { s.focus_visible = true; s.selected = true })), Strongest::Selected);
        assert_eq!(strongest(on(|s| { s.selected = true; s.dragged = true })), Strongest::Dragged);
        assert_eq!(strongest(on(|s| { s.dragged = true; s.pressed = true })), Strongest::Pressed);
        // disabled: nothing but the selection
        let mut d = on(|s| { s.pressed = true; s.selected = true });
        d.enabled = false;
        assert_eq!(strongest(d), Strongest::Selected);
    }

    #[test]
    fn state_layer_only_for_visible_focus() {
        assert_eq!(state_layer(on(|s| s.hovered = true)), 0.08);
        // focus by a click: no layer; by the keyboard: 10 %
        assert_eq!(state_layer(on(|s| s.focused = true)), 0.0);
        assert_eq!(state_layer(on(|s| { s.focused = true; s.focus_visible = true })), 0.10);
        assert_eq!(state_layer(on(|s| s.dragged = true)), 0.16);
        let mut d = on(|s| s.pressed = true);
        d.enabled = false;
        assert_eq!(state_layer(d), 0.0);
        assert!(focus_visible(focus_reason::TAB) && focus_visible(focus_reason::BACKTAB));
        assert!(!focus_visible(focus_reason::MOUSE) && !focus_visible(focus_reason::ACTIVE_WINDOW) && !focus_visible(focus_reason::OTHER));
    }

    #[test]
    fn easing() {
        assert_eq!(fast_out_slow_in(0.0), 0.0);
        assert!((fast_out_slow_in(1.0) - 1.0).abs() < 1e-9);
        // FastOutSlowIn is well past half at half the time
        assert!((fast_out_slow_in(0.5) - 0.7756).abs() < 0.001, "{}", fast_out_slow_in(0.5));
    }

    #[test]
    fn ripple_grows_fades_and_ends() {
        let mut r = Ripple::new(10.0, 10.0, 100.0, 40.0, true);
        let f = r.frame();
        assert_eq!((f.x, f.y, f.radius, f.opacity), (10.0, 10.0, 30.0, 0.0));
        r.advance(75.0);
        assert!((r.frame().opacity - 0.10).abs() < 1e-12); // faded in: the pressed state layer's opacity
        r.advance(150.0);
        let f = r.frame();
        let end = (100f64 * 100.0 + 40.0 * 40.0).sqrt() / 2.0 + 10.0;
        assert_eq!((f.x, f.y), (50.0, 20.0));
        assert!((f.radius - end).abs() < 1e-9);
        // held: stays; released: fades out in 150 ms
        assert!(r.advance(1000.0));
        r.release();
        r.advance(75.0);
        assert!((r.frame().opacity - 0.05).abs() < 1e-9);
        assert!(!r.advance(75.0));
        assert_eq!(r.frame(), RippleFrame::default());
    }

    #[test]
    fn quick_tap_fades_in_first() {
        let mut r = Ripple::new(0.0, 0.0, 40.0, 40.0, true);
        r.advance(20.0);
        r.release(); // released before it has faded in
        r.advance(55.0); // 75 ms: fully in, fade-out starts now
        assert!((r.frame().opacity - 0.10).abs() < 1e-12);
        assert!(r.advance(149.0));
        assert!(!r.advance(1.0));
    }

    #[test]
    fn several_ripples() {
        let mut set = Ripples::default();
        set.press(0.0, 0.0, 40.0, 40.0, true);
        set.release();
        set.press(5.0, 5.0, 40.0, 40.0, true);
        assert_eq!(set.list.iter().filter(|r| r.alive).count(), 2);
        let mut out = [RippleFrame::default(); MAX_RIPPLES];
        assert_eq!(unsafe { m3e_ripples_frames(&set, out.as_mut_ptr()) }, 2);
        set.release();
        let mut frames = 0;
        while set.advance(16.0) {
            frames += 1;
            assert!(frames < 100);
        }
    }

    #[test]
    fn haptics() {
        assert_eq!(activation_haptic(true, true, Haptic::None), Haptic::ToggleOn);
        assert_eq!(activation_haptic(true, false, Haptic::Confirm), Haptic::ToggleOff);
        assert_eq!(activation_haptic(false, false, Haptic::SegmentTick), Haptic::SegmentTick);
        assert_eq!(Haptic::ToggleOn.android_constant(), 21);
        assert_eq!(Haptic::None.android_constant(), -1);
        assert_eq!(Haptic::from_index(99), Haptic::None);
    }
}
