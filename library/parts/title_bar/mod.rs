//! Title bar: the app's own window bar at the top of the standard layout (replaces the system's title bar).
//! Independent, yet firmly tied to the main page: every app describes its title bar in its own file; what
//! of it appears where and how is decided here.
//!
//! Measures, the window buttons (minimize, maximize, close – which ones sit on which side in which order,
//! by system, system setting and writing direction) and the app's own buttons from `config/title_bar.toml`:
//! their order, where they sit next to the window buttons, mirroring and the overflow menu. Rules as in
//! Google's app bar (Compose `AppBar.kt`, `AppBarRow.kt`; Notion, element "title_bar").

use std::path::PathBuf;

/// Height of the title bar in pixels – flat like a browser's bar (our decision, see Notion "Größe der Leiste").
pub const HEIGHT: f64 = 40.0;
/// The buttons are icon buttons: extra small, standard, uniform width (32 × 32).
pub const BUTTON_SIZE: crate::icon_button::Size = crate::icon_button::Size::ExtraSmall;
/// Size of the icon in a button (px): 18 instead of Google's 20 for extra small – our decision, made here only.
pub const ICON_SIZE: f64 = 18.0;
/// Spacing between two buttons (px). Provisional.
pub const BUTTON_SPACING: f64 = 4.0;

/// Edge length of a button (px).
pub fn button_size() -> f64 {
    crate::icon_button::metrics(BUTTON_SIZE, crate::icon_button::Width::Uniform).height
}

/// Distance of the outer buttons to the edge in pixels: Google's `TopAppBarHorizontalPadding` (4). With the
/// edge of the app (20) it is also the optical roundness of the 32 px buttons: 20 − 4 = 16 = half of 32.
pub const EDGE_PADDING: f64 = 4.0;

pub fn edge_padding() -> f64 {
    EDGE_PADDING
}

// the app's buttons from config/title_bar.toml
#[allow(dead_code)]
mod config {
    include!(concat!(env!("OUT_DIR"), "/config/title_bar.rs"));
}


// ── Window buttons ──

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WindowButton {
    Minimize = 0,
    Maximize = 1,
    Close = 2,
}

impl WindowButton {
    fn from_index(i: u32) -> Option<Self> {
        match i {
            0 => Some(Self::Minimize),
            1 => Some(Self::Maximize),
            2 => Some(Self::Close),
            _ => None,
        }
    }

    /// Name of the icon; maximize becomes restore when the window is maximized.
    pub fn icon(self, maximized: bool) -> &'static str {
        match self {
            Self::Minimize => "minimize",
            Self::Maximize if maximized => "filter_none",
            Self::Maximize => "crop_square",
            Self::Close => "close",
        }
    }

    /// Key of the text (tooltip and accessibility) in `languages/<tag>.txt`.
    pub fn text_key(self, maximized: bool) -> &'static str {
        match self {
            Self::Minimize => "title_bar.minimize",
            Self::Maximize if maximized => "title_bar.restore",
            Self::Maximize => "title_bar.maximize",
            Self::Close => "title_bar.close",
        }
    }
}

/// Icons the title bar draws (must be registered in part.cmake).
pub const ICONS: [&str; 5] = ["minimize", "crop_square", "filter_none", "close", "more_vert"];

/// The overflow button: icon and text key (Google's overflow indicator, "more options").
pub const OVERFLOW_ICON: &str = "more_vert";
pub const OVERFLOW_TEXT_KEY: &str = "title_bar.more";

/// Window buttons on the left and on the right, each in order from left to right.
#[derive(Default, PartialEq, Eq, Debug)]
pub struct WindowButtons {
    pub left: Vec<WindowButton>,
    pub right: Vec<WindowButton>,
}

/// What the placement of the window buttons depends on.
#[derive(PartialEq, Eq, Debug)]
pub enum System {
    /// No window: no buttons.
    Android,
    /// Always on the right: minimize, maximize, close.
    Windows,
    /// Setting of the window decoration (`ButtonsOnLeft`, `ButtonsOnRight` in kwinrc).
    Kde { left: String, right: String },
    /// Other Linux desktops: like Windows (their setting is not read yet).
    OtherLinux,
}

/// Placement of the window buttons. For right-to-left languages everything is mirrored.
pub fn window_buttons(system: &System, rtl: bool) -> WindowButtons {
    let standard = || WindowButtons { left: vec![], right: vec![WindowButton::Minimize, WindowButton::Maximize, WindowButton::Close] };
    let buttons = match system {
        System::Android => WindowButtons::default(),
        System::Windows | System::OtherLinux => standard(),
        System::Kde { left, right } => WindowButtons { left: kde_buttons(left), right: kde_buttons(right) },
    };
    if rtl { mirrored(buttons) } else { buttons }
}

fn mirrored(b: WindowButtons) -> WindowButtons {
    WindowButtons { left: b.right.into_iter().rev().collect(), right: b.left.into_iter().rev().collect() }
}

/// KDE codes → buttons (I minimize, A maximize, X close; other codes do not belong to the title bar).
fn kde_buttons(codes: &str) -> Vec<WindowButton> {
    codes
        .chars()
        .filter_map(|c| match c {
            'I' => Some(WindowButton::Minimize),
            'A' => Some(WindowButton::Maximize),
            'X' => Some(WindowButton::Close),
            _ => None,
        })
        .collect()
}

/// KDE defaults when nothing is set in kwinrc.
const KDE_DEFAULT_LEFT: &str = "MS";
const KDE_DEFAULT_RIGHT: &str = "HIAX";

/// Reads `ButtonsOnLeft`/`ButtonsOnRight` from the section `[org.kde.kdecoration2]` of kwinrc.
pub fn parse_kwinrc(text: &str) -> System {
    let (mut left, mut right) = (KDE_DEFAULT_LEFT.to_string(), KDE_DEFAULT_RIGHT.to_string());
    let mut in_section = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_section = line == "[org.kde.kdecoration2]";
        } else if in_section && let Some((key, value)) = line.split_once('=') {
            match key.trim() {
                "ButtonsOnLeft" => left = value.trim().to_string(),
                "ButtonsOnRight" => right = value.trim().to_string(),
                _ => {}
            }
        }
    }
    System::Kde { left, right }
}

/// The system the app is running on.
pub fn current_system() -> System {
    if cfg!(target_os = "android") {
        return System::Android;
    }
    if cfg!(windows) {
        return System::Windows;
    }
    let kde = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.split(':').any(|p| p == "KDE"));
    if !kde {
        return System::OtherLinux;
    }
    let text = kwinrc_path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    parse_kwinrc(&text)
}

fn kwinrc_path() -> Option<PathBuf> {
    let non_empty = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    non_empty("XDG_CONFIG_HOME").or_else(|| non_empty("HOME").map(|h| h.join(".config"))).map(|c| c.join("kwinrc"))
}

// ── The app's buttons ──

/// Side of an app button in reading order (as in `title_bar.toml`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Start,
    Center,
    End,
}

impl Side {
    fn from_name(name: &str) -> Side {
        match name {
            "start" => Side::Start,
            "center" => Side::Center,
            _ => Side::End,
        }
    }
}

/// Most places on the side end, the overflow button included (Google's `maxItemCount`; our decision: 3).
pub const END_MAX: usize = 3;

/// What sits at a place of the bar.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlotKind {
    /// An app button (index into the buttons of `title_bar.toml`).
    App = 0,
    /// A window button (`WindowButton`).
    Window = 1,
    /// The overflow button ⋮.
    Overflow = 2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Slot {
    pub kind: SlotKind,
    pub index: u32,
}

const fn app(i: usize) -> Slot {
    Slot { kind: SlotKind::App, index: i as u32 }
}
const fn window(b: WindowButton) -> Slot {
    Slot { kind: SlotKind::Window, index: b as u32 }
}
const OVERFLOW: Slot = Slot { kind: SlotKind::Overflow, index: 0 };

/// The bar from left to right: left group, center group, right group; and the app buttons in the overflow
/// menu (in reading order).
#[derive(Default, PartialEq, Eq, Debug)]
pub struct Layout {
    pub left: Vec<Slot>,
    pub center: Vec<Slot>,
    pub right: Vec<Slot>,
    pub overflow: Vec<u32>,
}

/// Order of the buttons of one side: those with a position by position, then the others in file order.
fn ordered(buttons: &[(Side, Option<i64>)], side: Side) -> Vec<usize> {
    let mut with: Vec<(i64, usize)> = Vec::new();
    let mut without = Vec::new();
    for (i, (s, position)) in buttons.iter().enumerate() {
        if *s == side {
            match position {
                Some(p) => with.push((*p, i)),
                None => without.push(i),
            }
        }
    }
    with.sort();
    with.into_iter().map(|(_, i)| i).chain(without).collect()
}

/// Arranges the app's buttons (side and position of each) and the window buttons in a bar `width` px wide.
/// Window buttons stay outermost on their side, app buttons follow inwards. Reading order runs from the
/// start of a side (left to right; right to left for right-to-left languages). On the side end at most
/// `END_MAX` places, ⋮ included; if the bar is too narrow, more buttons go into the overflow menu – always
/// the last ones (`AppBarRow`).
pub fn layout(buttons: &[(Side, Option<i64>)], windows: &WindowButtons, rtl: bool, width: f64) -> Layout {
    let start = ordered(buttons, Side::Start);
    let center = ordered(buttons, Side::Center);
    let end = ordered(buttons, Side::End);
    let size = button_size();
    let room = |places: usize| -> f64 {
        if places == 0 { 0.0 } else { places as f64 * size + (places - 1) as f64 * BUTTON_SPACING }
    };
    // places on the two sides that do not depend on the overflow
    let fixed = windows.left.len() + windows.right.len() + start.len();
    // everything in one row: both edges, the buttons, the spacing between them
    let fits = |end_places: usize| -> bool { end_places == 0 || 2.0 * EDGE_PADDING + room(fixed + end_places) <= width };
    // how many end buttons stay visible
    let mut visible = end.len();
    if visible > END_MAX {
        visible = END_MAX - 1;
    }
    while visible > 0 && !fits(visible + usize::from(visible < end.len())) {
        visible -= 1;
    }
    let overflow: Vec<u32> = end[visible..].iter().map(|&i| i as u32).collect();
    let mut end_slots: Vec<Slot> = end[..visible].iter().map(|&i| app(i)).collect();
    if !overflow.is_empty() {
        end_slots.push(OVERFLOW);
    }
    let start_slots: Vec<Slot> = start.iter().map(|&i| app(i)).collect();
    let mut center_slots: Vec<Slot> = center.iter().map(|&i| app(i)).collect();
    let windows_left: Vec<Slot> = windows.left.iter().map(|&b| window(b)).collect();
    let windows_right: Vec<Slot> = windows.right.iter().map(|&b| window(b)).collect();
    // reading order → left to right: mirrored for right-to-left languages
    let (mut reading_start, mut reading_end) = (start_slots, end_slots);
    if rtl {
        reading_start.reverse();
        reading_end.reverse();
        center_slots.reverse();
        std::mem::swap(&mut reading_start, &mut reading_end);
    }
    // now: reading_start = app buttons of the left side, reading_end = of the right side (left to right)
    let mut left = windows_left;
    left.extend(reading_start);
    let mut right = reading_end;
    right.extend(windows_right);
    Layout { left, center: center_slots, right, overflow }
}

/// The app's buttons from the configuration: side and position of each.
fn configured() -> Vec<(Side, Option<i64>)> {
    config::BUTTON.iter().map(|b| (Side::from_name(b.side), b.position)).collect()
}

/// Icon, text key and id (what QML gets on a click) of an app button.
pub fn app_button(index: usize) -> Option<(&'static str, &'static str, &'static str)> {
    config::BUTTON.get(index).map(|b| (b.icon, b.text, b.id.unwrap_or(b.text)))
}

// ── C interface ──

/// A place of the bar for the bridge.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SlotC {
    pub kind: u32,
    pub index: u32,
}

/// The bar for the bridge: up to 16 places per group, the overflow menu's buttons.
#[repr(C)]
pub struct LayoutC {
    pub left: [SlotC; 16],
    pub left_len: u32,
    pub center: [SlotC; 16],
    pub center_len: u32,
    pub right: [SlotC; 16],
    pub right_len: u32,
    pub overflow: [u32; 32],
    pub overflow_len: u32,
}

/// Arranges the bar (`rtl`: right-to-left language; `width`: width of the bar in px).
///
/// # Safety
/// `out` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_title_bar_layout(rtl: bool, width: f64, out: *mut LayoutC) {
    let l = layout(&configured(), &window_buttons(&current_system(), rtl), rtl, width);
    let fill = |slots: &[Slot], dst: &mut [SlotC; 16]| -> u32 {
        for (d, s) in dst.iter_mut().zip(slots) {
            *d = SlotC { kind: s.kind as u32, index: s.index };
        }
        slots.len().min(16) as u32
    };
    let mut c = LayoutC {
        left: [SlotC::default(); 16],
        left_len: 0,
        center: [SlotC::default(); 16],
        center_len: 0,
        right: [SlotC::default(); 16],
        right_len: 0,
        overflow: [0; 32],
        overflow_len: 0,
    };
    c.left_len = fill(&l.left, &mut c.left);
    c.center_len = fill(&l.center, &mut c.center);
    c.right_len = fill(&l.right, &mut c.right);
    for (d, s) in c.overflow.iter_mut().zip(&l.overflow) {
        *d = *s;
    }
    c.overflow_len = l.overflow.len().min(32) as u32;
    unsafe { *out = c };
}

/// Icon, text key or id of an app button (`what`: 0 icon, 1 text key, 2 id; UTF-8, static memory, length in
/// `len`; unknown: empty). The overflow button: index `u32::MAX`.
///
/// # Safety
/// `len` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_title_bar_app_icon(index: u32, len: *mut usize) -> *const u8 {
    let text = if index == u32::MAX { OVERFLOW_ICON } else { app_button(index as usize).map_or("", |b| b.0) };
    unsafe { static_str(text, len) }
}

/// # Safety
/// `len` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_title_bar_app_text_key(index: u32, len: *mut usize) -> *const u8 {
    let text = if index == u32::MAX { OVERFLOW_TEXT_KEY } else { app_button(index as usize).map_or("", |b| b.1) };
    unsafe { static_str(text, len) }
}

/// # Safety
/// `len` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_title_bar_app_id(index: u32, len: *mut usize) -> *const u8 {
    let text = app_button(index as usize).map_or("", |b| b.2);
    unsafe { static_str(text, len) }
}

/// Measures of the title bar in pixels.
#[repr(C)]
pub struct Metrics {
    pub height: f64,
    pub button_size: f64,
    pub icon_size: f64,
    pub button_spacing: f64,
    pub edge_padding: f64,
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_title_bar_metrics() -> Metrics {
    Metrics { height: HEIGHT, button_size: button_size(), icon_size: ICON_SIZE, button_spacing: BUTTON_SPACING, edge_padding: edge_padding() }
}


/// Window buttons for the bridge: up to three per side (values of `WindowButton`).
#[repr(C)]
#[derive(Default)]
pub struct WindowButtonsC {
    pub left: [u32; 3],
    pub left_len: u32,
    pub right: [u32; 3],
    pub right_len: u32,
}

/// # Safety
/// `out` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_title_bar_window_buttons(rtl: bool, out: *mut WindowButtonsC) {
    let buttons = window_buttons(&current_system(), rtl);
    let mut c = WindowButtonsC::default();
    for (slot, b) in c.left.iter_mut().zip(&buttons.left) {
        *slot = *b as u32;
    }
    for (slot, b) in c.right.iter_mut().zip(&buttons.right) {
        *slot = *b as u32;
    }
    c.left_len = buttons.left.len().min(3) as u32;
    c.right_len = buttons.right.len().min(3) as u32;
    unsafe { *out = c };
}

/// Icon of a window button (UTF-8, static memory, length in `len`; unknown button: empty).
///
/// # Safety
/// `len` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_title_bar_button_icon(button: u32, maximized: bool, len: *mut usize) -> *const u8 {
    unsafe { static_str(WindowButton::from_index(button).map_or("", |b| b.icon(maximized)), len) }
}

/// Text key of a window button (like `m3e_title_bar_button_icon`).
///
/// # Safety
/// `len` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_title_bar_button_text_key(button: u32, maximized: bool, len: *mut usize) -> *const u8 {
    unsafe { static_str(WindowButton::from_index(button).map_or("", |b| b.text_key(maximized)), len) }
}

/// Static text for the bridge: pointer, length in `len`.
unsafe fn static_str(text: &'static str, len: *mut usize) -> *const u8 {
    unsafe { *len = text.len() };
    text.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::WindowButton::{Close, Maximize, Minimize};
    use super::*;

    fn win(left: Vec<WindowButton>, right: Vec<WindowButton>) -> WindowButtons {
        WindowButtons { left, right }
    }

    #[test]
    fn app_buttons_in_reading_order() {
        use super::Side::{End, Start};
        let windows = win(vec![], vec![Minimize, Maximize, Close]);
        // file: end (no position), start, end position 1 → end: index 2 first, then 0
        let buttons = [(End, None), (Start, None), (End, Some(1))];
        let l = layout(&buttons, &windows, false, 800.0);
        assert_eq!(l.left, vec![app(1)]);
        assert_eq!(l.right, vec![app(2), app(0), window(Minimize), window(Maximize), window(Close)]);
        assert!(l.overflow.is_empty());
        // right to left: start goes right (next to the window buttons, which are mirrored to the left)
        let l = layout(&buttons, &mirrored(windows), true, 800.0);
        assert_eq!(l.left, vec![window(Close), window(Maximize), window(Minimize), app(0), app(2)]);
        assert_eq!(l.right, vec![app(1)]);
    }

    #[test]
    fn overflow_by_count_and_width() {
        use super::Side::End;
        let windows = win(vec![], vec![Close]);
        let four = [(End, None), (End, None), (End, None), (End, None)];
        // more than 3 places: 2 buttons + ⋮, the last ones go into the menu
        let l = layout(&four, &windows, false, 800.0);
        assert_eq!(l.right, vec![app(0), app(1), OVERFLOW, window(Close)]);
        assert_eq!(l.overflow, vec![2, 3]);
        // exactly 3: no overflow
        let l = layout(&four[..3], &windows, false, 800.0);
        assert_eq!(l.right, vec![app(0), app(1), app(2), window(Close)]);
        // narrow: 4 + 3 · 36 + 32 = 144 → room for close, one button and ⋮ only
        let l = layout(&four[..3], &windows, false, 112.0);
        assert_eq!(l.right, vec![app(0), OVERFLOW, window(Close)]);
        assert_eq!(l.overflow, vec![1, 2]);
        // very narrow: only ⋮
        let l = layout(&four[..3], &windows, false, 60.0);
        assert_eq!(l.right, vec![OVERFLOW, window(Close)]);
    }

    #[test]
    fn configured_buttons_of_the_example() {
        // the library's tests use library/config/example: one button at the end
        assert_eq!(configured(), vec![(Side::End, Some(1))]);
        assert_eq!(app_button(0), Some(("more_vert", "title_bar.more", "example")));
        assert_eq!(app_button(1), None);
    }

    #[test]
    fn windows_right() {
        let b = window_buttons(&System::Windows, false);
        assert_eq!(b, WindowButtons { left: vec![], right: vec![Minimize, Maximize, Close] });
    }

    #[test]
    fn android_without_buttons() {
        assert_eq!(window_buttons(&System::Android, false), WindowButtons::default());
    }

    #[test]
    fn right_to_left_mirrored() {
        let b = window_buttons(&System::Windows, true);
        assert_eq!(b, WindowButtons { left: vec![Close, Maximize, Minimize], right: vec![] });
    }

    #[test]
    fn kde_setting() {
        // no entry: KDE default (right)
        assert_eq!(window_buttons(&parse_kwinrc(""), false).right, vec![Minimize, Maximize, Close]);
        // like macOS: close, minimize, maximize on the left
        let rc = "[Other]\nButtonsOnLeft=I\n[org.kde.kdecoration2]\nButtonsOnLeft=XIA\nButtonsOnRight=\n";
        assert_eq!(window_buttons(&parse_kwinrc(rc), false), WindowButtons { left: vec![Close, Minimize, Maximize], right: vec![] });
        // split: close on the left, the rest on the right
        let rc = "[org.kde.kdecoration2]\nButtonsOnLeft=MX\nButtonsOnRight=HIA\n";
        assert_eq!(window_buttons(&parse_kwinrc(rc), false), WindowButtons { left: vec![Close], right: vec![Minimize, Maximize] });
    }

    #[test]
    fn icons_registered_in_part_cmake() {
        let part = include_str!("part.cmake");
        let line = part.lines().map(str::trim).find(|l| l.starts_with("ICONS")).expect("ICONS missing in part.cmake");
        let mut announced: Vec<&str> = line.split_whitespace().skip(1).collect();
        let mut expected = ICONS.to_vec();
        announced.sort_unstable();
        expected.sort_unstable();
        assert_eq!(announced, expected);
    }

    #[test]
    fn texts_in_language_file() {
        let english = include_str!("languages/en.txt");
        for b in [Minimize, Maximize, Close] {
            for m in [false, true] {
                let key = b.text_key(m);
                assert!(english.lines().any(|l| l.split('=').next().map(str::trim) == Some(key)), "{key} missing in en.txt");
            }
        }
    }

    #[test]
    fn text_keys() {
        assert_eq!(Maximize.text_key(true), "title_bar.restore");
        assert_eq!(Maximize.text_key(false), "title_bar.maximize");
    }

    #[test]
    fn icons() {
        assert_eq!(Maximize.icon(false), "crop_square");
        assert_eq!(Maximize.icon(true), "filter_none");
        for b in [Minimize, Maximize, Close] {
            for m in [false, true] {
                assert!(ICONS.contains(&b.icon(m)));
            }
        }
    }
}
