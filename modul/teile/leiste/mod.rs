//! Leiste: die eigene Fensterleiste oben im Standardlayout (ersetzt die Leiste des Systems).
//! Eigenständig, aber fest mit der Hauptseite verbunden: Jede App beschreibt ihre Leiste in einer eigenen
//! Datei; was davon wo und wie erscheint, wird hier entschieden.
//!
//! Bisher: Maße und die Fensterknöpfe (verkleinern, vergrößern, schließen) – welche auf welcher Seite in
//! welcher Reihenfolge stehen, nach System, Systemeinstellung und Schreibrichtung der Sprache.

use std::path::PathBuf;

/// Höhe der Leiste in Pixeln – flach wie die Leiste eines Browsers. Vorläufig.
pub const HEIGHT: f64 = 40.0;
/// Kantenlänge eines Knopfs in Pixeln (Klickfläche und Hover-Kreis). Vorläufig.
pub const BUTTON_SIZE: f64 = 32.0;
/// Größe des Symbols in einem Knopf (px). Vorläufig.
pub const ICON_SIZE: f64 = 18.0;
/// Abstand zwischen zwei Knöpfen (px). Vorläufig.
pub const BUTTON_SPACING: f64 = 4.0;
/// Abstand der äußeren Knöpfe zum Rand in Pixeln: so viel wie über und unter einem Knopf. Vorläufig.
pub const EDGE_PADDING: f64 = (HEIGHT - BUTTON_SIZE) / 2.0;

// ── Zustände eines Knopfs ──

/// Farbe des Hover-Kreises und der Symbole – vorläufig (M3-Grundschema hell: on-surface), bis das
/// Farbsystem der Bibliothek kommt.
pub const CONTENT_COLOR: u32 = 0xFF1D_1B20;
/// Deckkraft des Kreises (M3-Zustandsebene): Zeiger darüber, gedrückt.
pub const HOVER_OPACITY: f64 = 0.08;
pub const PRESSED_OPACITY: f64 = 0.10;

/// Deckkraft des Kreises eines Knopfs.
pub fn state_opacity(hovered: bool, pressed: bool) -> f64 {
    if pressed {
        PRESSED_OPACITY
    } else if hovered {
        HOVER_OPACITY
    } else {
        0.0
    }
}

// ── Fensterknöpfe ──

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

    /// Name des Symbols; vergrößern wird bei maximiertem Fenster zu wiederherstellen.
    pub fn icon(self, maximized: bool) -> &'static str {
        match self {
            Self::Minimize => "minimize",
            Self::Maximize if maximized => "filter_none",
            Self::Maximize => "crop_square",
            Self::Close => "close",
        }
    }

    /// Schlüssel des Texts (Hinweis und Bedienungshilfen) in `sprachen/<tag>.txt`.
    pub fn text_key(self, maximized: bool) -> &'static str {
        match self {
            Self::Minimize => "leiste.minimize",
            Self::Maximize if maximized => "leiste.restore",
            Self::Maximize => "leiste.maximize",
            Self::Close => "leiste.close",
        }
    }
}

/// Symbole, die die Leiste zeichnet (müssen in teil.cmake angemeldet sein).
pub const SYMBOLS: [&str; 4] = ["minimize", "crop_square", "filter_none", "close"];

/// Fensterknöpfe links und rechts, jeweils in der Reihenfolge von links nach rechts.
#[derive(Default, PartialEq, Eq, Debug)]
pub struct WindowButtons {
    pub left: Vec<WindowButton>,
    pub right: Vec<WindowButton>,
}

/// Wovon die Lage der Fensterknöpfe abhängt.
#[derive(PartialEq, Eq, Debug)]
pub enum System {
    /// Kein Fenster: keine Knöpfe.
    Android,
    /// Immer rechts: verkleinern, vergrößern, schließen.
    Windows,
    /// Einstellung der Fensterdekoration (`ButtonsOnLeft`, `ButtonsOnRight` in kwinrc).
    Kde { left: String, right: String },
    /// Andere Linux-Oberflächen: wie Windows (deren Einstellung wird noch nicht gelesen).
    OtherLinux,
}

/// Lage der Fensterknöpfe. Bei Sprachen von rechts nach links wird alles gespiegelt.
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

/// KDE-Kürzel → Knöpfe (I verkleinern, A vergrößern, X schließen; andere Kürzel gehören nicht zur Leiste).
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

/// Vorgaben von KDE, wenn in kwinrc nichts eingestellt ist.
const KDE_DEFAULT_LEFT: &str = "MS";
const KDE_DEFAULT_RIGHT: &str = "HIAX";

/// Liest `ButtonsOnLeft`/`ButtonsOnRight` aus dem Abschnitt `[org.kde.kdecoration2]` von kwinrc.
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

/// Das System, auf dem die App gerade läuft.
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

// ── C-Schnittstelle ──

/// Maße der Leiste in Pixeln.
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

/// Fensterknöpfe für die Brücke: je Seite bis zu drei (Werte von `WindowButton`).
#[repr(C)]
#[derive(Default)]
pub struct WindowButtonsC {
    pub left: [u32; 3],
    pub left_len: u32,
    pub right: [u32; 3],
    pub right_len: u32,
}

/// # Safety
/// `out` ist gültig.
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

/// Symbol eines Fensterknopfs (UTF-8, fester Speicher, Länge nach `len`; unbekannter Knopf: leer).
///
/// # Safety
/// `len` ist gültig.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_title_bar_button_icon(button: u32, maximized: bool, len: *mut usize) -> *const u8 {
    unsafe { static_str(WindowButton::from_index(button).map_or("", |b| b.icon(maximized)), len) }
}

/// Textschlüssel eines Fensterknopfs (wie `m3e_title_bar_button_icon`).
///
/// # Safety
/// `len` ist gültig.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_title_bar_button_text_key(button: u32, maximized: bool, len: *mut usize) -> *const u8 {
    unsafe { static_str(WindowButton::from_index(button).map_or("", |b| b.text_key(maximized)), len) }
}

/// Fester Text für die Brücke: Zeiger, Länge nach `len`.
unsafe fn static_str(text: &'static str, len: *mut usize) -> *const u8 {
    unsafe { *len = text.len() };
    text.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::WindowButton::{Close, Maximize, Minimize};
    use super::*;

    #[test]
    fn windows_rechts() {
        let b = window_buttons(&System::Windows, false);
        assert_eq!(b, WindowButtons { left: vec![], right: vec![Minimize, Maximize, Close] });
    }

    #[test]
    fn android_ohne_knoepfe() {
        assert_eq!(window_buttons(&System::Android, false), WindowButtons::default());
    }

    #[test]
    fn rechts_nach_links_gespiegelt() {
        let b = window_buttons(&System::Windows, true);
        assert_eq!(b, WindowButtons { left: vec![Close, Maximize, Minimize], right: vec![] });
    }

    #[test]
    fn kde_einstellung() {
        // ohne Eintrag: KDE-Vorgabe (rechts)
        assert_eq!(window_buttons(&parse_kwinrc(""), false).right, vec![Minimize, Maximize, Close]);
        // wie macOS: links schließen, verkleinern, vergrößern
        let rc = "[Other]\nButtonsOnLeft=I\n[org.kde.kdecoration2]\nButtonsOnLeft=XIA\nButtonsOnRight=\n";
        assert_eq!(window_buttons(&parse_kwinrc(rc), false), WindowButtons { left: vec![Close, Minimize, Maximize], right: vec![] });
        // geteilt: schließen links, der Rest rechts
        let rc = "[org.kde.kdecoration2]\nButtonsOnLeft=MX\nButtonsOnRight=HIA\n";
        assert_eq!(window_buttons(&parse_kwinrc(rc), false), WindowButtons { left: vec![Close], right: vec![Minimize, Maximize] });
    }

    #[test]
    fn symbole_in_teil_cmake_angemeldet() {
        let teil = include_str!("teil.cmake");
        let line = teil.lines().map(str::trim).find(|l| l.starts_with("SYMBOLS")).expect("SYMBOLS fehlt in teil.cmake");
        let mut announced: Vec<&str> = line.split_whitespace().skip(1).collect();
        let mut expected = SYMBOLS.to_vec();
        announced.sort_unstable();
        expected.sort_unstable();
        assert_eq!(announced, expected);
    }

    #[test]
    fn texte_in_sprachdatei() {
        let english = include_str!("sprachen/en.txt");
        for b in [Minimize, Maximize, Close] {
            for m in [false, true] {
                let key = b.text_key(m);
                assert!(english.lines().any(|l| l.split('=').next().map(str::trim) == Some(key)), "{key} fehlt in en.txt");
            }
        }
    }

    #[test]
    fn zustand() {
        assert_eq!(state_opacity(false, false), 0.0);
        assert_eq!(state_opacity(true, false), HOVER_OPACITY);
        assert_eq!(state_opacity(true, true), PRESSED_OPACITY);
        assert_eq!(Maximize.text_key(true), "leiste.restore");
    }

    #[test]
    fn symbole() {
        assert_eq!(Maximize.icon(false), "crop_square");
        assert_eq!(Maximize.icon(true), "filter_none");
        for b in [Minimize, Maximize, Close] {
            for m in [false, true] {
                assert!(SYMBOLS.contains(&b.icon(m)));
            }
        }
    }
}
