//! Title bar: the app's own window bar at the top of the standard layout (replaces the system's title bar).
//! Independent, yet firmly tied to the main page: every app describes its title bar in its own file; what
//! of it appears where and how is decided here.
//!
//! So far: measures and the window buttons (minimize, maximize, close) – which ones sit on which side in
//! which order, depending on the system, the system setting and the writing direction of the language.

use std::path::PathBuf;

/// Height of the title bar in pixels – flat like a browser's bar. Provisional.
pub const HEIGHT: f64 = 40.0;
/// Edge length of a button in pixels (click area and hover circle). Provisional.
pub const BUTTON_SIZE: f64 = 32.0;
/// Size of the icon in a button (px). Provisional.
pub const ICON_SIZE: f64 = 18.0;
/// Spacing between two buttons (px). Provisional.
pub const BUTTON_SPACING: f64 = 4.0;
/// Distance of the outer buttons to the edge in pixels: as much as above and below a button. Provisional.
pub const EDGE_PADDING: f64 = (HEIGHT - BUTTON_SIZE) / 2.0;

// ── States of a button ──

/// Color of the hover circle and the icons – provisional (M3 baseline light: on-surface) until the
/// library's color system comes.
pub const CONTENT_COLOR: u32 = 0xFF1D_1B20;
/// Opacity of the circle (M3 state layer): hovered, pressed.
pub const HOVER_OPACITY: f64 = 0.08;
pub const PRESSED_OPACITY: f64 = 0.10;

/// Opacity of a button's circle.
pub fn state_opacity(hovered: bool, pressed: bool) -> f64 {
    if pressed {
        PRESSED_OPACITY
    } else if hovered {
        HOVER_OPACITY
    } else {
        0.0
    }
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
pub const ICONS: [&str; 4] = ["minimize", "crop_square", "filter_none", "close"];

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

// ── C interface ──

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
    Metrics { height: HEIGHT, button_size: BUTTON_SIZE, icon_size: ICON_SIZE, button_spacing: BUTTON_SPACING, edge_padding: EDGE_PADDING }
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_title_bar_content_color() -> u32 {
    CONTENT_COLOR
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_title_bar_state_opacity(hovered: bool, pressed: bool) -> f64 {
    state_opacity(hovered, pressed)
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
    fn state() {
        assert_eq!(state_opacity(false, false), 0.0);
        assert_eq!(state_opacity(true, false), HOVER_OPACITY);
        assert_eq!(state_opacity(true, true), PRESSED_OPACITY);
        assert_eq!(Maximize.text_key(true), "title_bar.restore");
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
