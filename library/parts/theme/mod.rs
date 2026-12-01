//! Theme: the system tokens of the library – the decisions every part takes its values from instead of
//! keeping its own (Material 3: "sys" tokens, https://m3.material.io/foundations/design-tokens/overview).
//! So far: shape (corner radius scale, edge of the app) and states (state layer opacities).
//! The developer sets the shape in `config/theme/shape.toml`; nothing here can be changed by the user.

use std::sync::atomic::{AtomicU64, Ordering};

// every key of the configuration file; a part uses the ones it needs
#[allow(dead_code)]
mod config {
    include!(concat!(env!("OUT_DIR"), "/config/theme/shape.rs"));
}

// ── Shape ──

/// The ten corner styles of Material 3 (`sys.shape.corner.*`), from square to fully round.
/// Source: https://m3.material.io/styles/shape/corner-radius-scale
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Corner {
    None = 0,
    ExtraSmall = 1,
    Small = 2,
    Medium = 3,
    Large = 4,
    LargeIncreased = 5,
    ExtraLarge = 6,
    ExtraLargeIncreased = 7,
    ExtraExtraLarge = 8,
    Full = 9,
}

impl Corner {
    pub const ALL: [Corner; 10] = [
        Corner::None,
        Corner::ExtraSmall,
        Corner::Small,
        Corner::Medium,
        Corner::Large,
        Corner::LargeIncreased,
        Corner::ExtraLarge,
        Corner::ExtraLargeIncreased,
        Corner::ExtraExtraLarge,
        Corner::Full,
    ];

    pub fn from_index(i: u32) -> Option<Corner> {
        Corner::ALL.get(i as usize).copied()
    }

    /// Name as in the configuration (`large_increased`).
    pub fn name(self) -> &'static str {
        match self {
            Corner::None => "none",
            Corner::ExtraSmall => "extra_small",
            Corner::Small => "small",
            Corner::Medium => "medium",
            Corner::Large => "large",
            Corner::LargeIncreased => "large_increased",
            Corner::ExtraLarge => "extra_large",
            Corner::ExtraLargeIncreased => "extra_large_increased",
            Corner::ExtraExtraLarge => "extra_extra_large",
            Corner::Full => "full",
        }
    }

    pub fn from_name(name: &str) -> Option<Corner> {
        Corner::ALL.into_iter().find(|c| c.name() == name)
    }

    /// Radius in px; `None` for `Full` (half the shorter side, see `radius`).
    pub fn value(self) -> Option<f64> {
        Some(match self {
            Corner::None => 0.0,
            Corner::ExtraSmall => config::EXTRA_SMALL,
            Corner::Small => config::SMALL,
            Corner::Medium => config::MEDIUM,
            Corner::Large => config::LARGE,
            Corner::LargeIncreased => config::LARGE_INCREASED,
            Corner::ExtraLarge => config::EXTRA_LARGE,
            Corner::ExtraLargeIncreased => config::EXTRA_LARGE_INCREASED,
            Corner::ExtraExtraLarge => config::EXTRA_EXTRA_LARGE,
            Corner::Full => return None,
        })
    }

    /// Radius for an element of the given size: `Full` is half the shorter side; no radius is ever larger
    /// than that (a larger one could not be drawn).
    pub fn radius(self, width: f64, height: f64) -> f64 {
        let half = width.min(height).max(0.0) / 2.0;
        self.value().map_or(half, |r| r.min(half))
    }
}

/// Corner radius of the device's screen in px (as bits of an f64; NaN = the system provides none).
/// Android 12+: `WindowInsets.getRoundedCorner` (the bridge reports it); desktops provide none.
static DEVICE_CORNER: AtomicU64 = AtomicU64::new(f64::NAN.to_bits());

fn device_corner() -> Option<f64> {
    let r = f64::from_bits(DEVICE_CORNER.load(Ordering::Relaxed));
    (r.is_finite() && r > 0.0).then_some(r)
}

/// The device reports its screen corner radius (px; 0 or less = none). True if the edge of the app changes.
pub fn set_device_corner(radius: f64) -> bool {
    let before = edge_radius();
    let value = if radius.is_finite() && radius > 0.0 { radius } else { f64::NAN };
    DEVICE_CORNER.store(value.to_bits(), Ordering::Relaxed);
    edge_radius() != before
}

/// The edge of the app: the outermost corner radius, from which every element derives its corners
/// (inner = outer − padding, Google's "optical roundness"). From the device if `automatic` is set and the
/// device provides one, otherwise the style `edge` of the configuration.
pub fn edge_radius() -> f64 {
    let configured = Corner::from_name(config::EDGE).and_then(Corner::value).unwrap_or(0.0);
    if config::AUTOMATIC { device_corner().unwrap_or(configured) } else { configured }
}

/// Corner radius of an element nested inside a container with corner radius `outer` and the given padding:
/// Google's optical roundness, never below 0.
/// Source: https://m3.material.io/styles/shape/corner-radius-scale ("Adjust for optical roundness")
pub fn nested_radius(outer: f64, padding: f64) -> f64 {
    (outer - padding).max(0.0)
}

// ── States ──

/// Opacity of the state layer (`sys.state.*.state-layer-opacity`); the layer uses the content's color.
/// Source: https://m3.material.io/foundations/interaction/states/state-layers
pub const HOVER_OPACITY: f64 = 0.08;
pub const FOCUS_OPACITY: f64 = 0.10;
pub const PRESSED_OPACITY: f64 = 0.10;
pub const DRAGGED_OPACITY: f64 = 0.16;
/// Opacity of disabled content (same source).
pub const DISABLED_OPACITY: f64 = 0.38;

/// The state of an element; only one state layer is shown at a time (Google: the strongest applies).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct State {
    pub hovered: bool,
    pub focused: bool,
    pub pressed: bool,
    pub dragged: bool,
}

/// Opacity of the state layer for a state.
pub fn state_layer_opacity(state: State) -> f64 {
    if state.dragged {
        DRAGGED_OPACITY
    } else if state.pressed {
        PRESSED_OPACITY
    } else if state.focused {
        FOCUS_OPACITY
    } else if state.hovered {
        HOVER_OPACITY
    } else {
        0.0
    }
}

// ── Elevation ──

/// Google's six elevation levels in dp (`ElevationTokens`, token version 41.1.19).
/// Source: https://m3.material.io/styles/elevation/tokens
pub const ELEVATION: [f64; 6] = [0.0, 1.0, 3.0, 6.0, 8.0, 12.0];

/// One shadow, drawn in the color role `shadow`: offset down, blur, spread (px) and opacity.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shadow {
    pub offset_y: f64,
    pub blur: f64,
    pub spread: f64,
    pub opacity: f64,
}

/// Google draws two shadows per elevation level: the key shadow (30 %) and the ambient shadow (15 %).
/// Source: Material Web `elevation/internal/_elevation.scss` (box-shadows per level 0 … 5).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shadows {
    pub key: Shadow,
    pub ambient: Shadow,
}

const fn s(offset_y: f64, blur: f64, spread: f64, opacity: f64) -> Shadow {
    Shadow { offset_y, blur, spread, opacity }
}

const KEY: f64 = 0.3;
const AMBIENT: f64 = 0.15;

/// Levels 0 … 5: (key, ambient).
const SHADOWS: [Shadows; 6] = [
    Shadows { key: s(0.0, 0.0, 0.0, 0.0), ambient: s(0.0, 0.0, 0.0, 0.0) },
    Shadows { key: s(1.0, 2.0, 0.0, KEY), ambient: s(1.0, 3.0, 1.0, AMBIENT) },
    Shadows { key: s(1.0, 2.0, 0.0, KEY), ambient: s(2.0, 6.0, 2.0, AMBIENT) },
    Shadows { key: s(1.0, 3.0, 0.0, KEY), ambient: s(4.0, 8.0, 3.0, AMBIENT) },
    Shadows { key: s(2.0, 3.0, 0.0, KEY), ambient: s(6.0, 10.0, 4.0, AMBIENT) },
    Shadows { key: s(4.0, 4.0, 0.0, KEY), ambient: s(8.0, 12.0, 6.0, AMBIENT) },
];

/// The two shadows of an elevation level (0 … 5; higher = 5).
pub fn shadows(level: u32) -> Shadows {
    SHADOWS[(level as usize).min(SHADOWS.len() - 1)]
}

/// Scale of a shadow's shape for its spread: Qt's shadow has no spread, only one scale for both sides – the
/// shape grows by `spread` px on each side of the mean side length (exact for squares, within a pixel for
/// usual elements).
pub fn spread_scale(spread: f64, width: f64, height: f64) -> f64 {
    let mean = (width + height) / 2.0;
    if mean > 0.0 { (mean + 2.0 * spread) / mean } else { 1.0 }
}

// ── C interface ──

#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_shadows(level: u32) -> Shadows {
    shadows(level)
}

/// Scale for a shadow's spread (see `spread_scale`).
#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_spread_scale(spread: f64, width: f64, height: f64) -> f64 {
    spread_scale(spread, width, height)
}


#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_corner_radius(corner: u32, width: f64, height: f64) -> f64 {
    Corner::from_index(corner).map_or(0.0, |c| c.radius(width, height))
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_edge_radius() -> f64 {
    edge_radius()
}

/// The device's screen corner radius in px (≤ 0: none). True if the edge of the app changes.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_set_device_corner(radius: f64) -> bool {
    set_device_corner(radius)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_nested_radius(outer: f64, padding: f64) -> f64 {
    nested_radius(outer, padding)
}

/// State layer opacity; the flags are a `State` (hovered, focused, pressed, dragged).
#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_state_layer_opacity(state: State) -> f64 {
    state_layer_opacity(state)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_disabled_opacity() -> f64 {
    DISABLED_OPACITY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_from_configuration() {
        // the library's tests use library/config/example: Google's defaults
        let values: Vec<Option<f64>> = Corner::ALL.iter().map(|c| c.value()).collect();
        let google = [0.0, 4.0, 8.0, 12.0, 16.0, 20.0, 28.0, 32.0, 48.0];
        assert_eq!(&values[..9], google.map(Some));
        assert_eq!(values[9], None);
        assert_eq!(Corner::from_name("large_increased"), Some(Corner::LargeIncreased));
        assert_eq!(Corner::from_index(9), Some(Corner::Full));
    }

    #[test]
    fn radius_never_larger_than_half() {
        assert_eq!(Corner::Full.radius(32.0, 40.0), 16.0);
        assert_eq!(Corner::ExtraExtraLarge.radius(32.0, 32.0), 16.0);
        assert_eq!(Corner::Small.radius(32.0, 32.0), 8.0);
    }

    #[test]
    fn edge_and_nesting() {
        // desktop: no device corner → the configured style (example: large_increased = 20)
        assert_eq!(edge_radius(), 20.0);
        // a device corner takes over (example: automatic = true), none again → the style
        assert!(set_device_corner(36.0));
        assert_eq!(edge_radius(), 36.0);
        assert!(set_device_corner(0.0));
        assert_eq!(edge_radius(), 20.0);
        assert_eq!(nested_radius(48.0, 14.0), 34.0); // Google's example
        assert_eq!(nested_radius(8.0, 14.0), 0.0);
    }

    #[test]
    fn googles_shadows() {
        assert_eq!(ELEVATION[2], 3.0);
        assert_eq!(shadows(0).key.opacity, 0.0);
        // level 2 (menus): key 0 1px 2px 0 at 30 %, ambient 0 2px 6px 2px at 15 %
        assert_eq!(shadows(2), Shadows { key: s(1.0, 2.0, 0.0, 0.3), ambient: s(2.0, 6.0, 2.0, 0.15) });
        assert_eq!(shadows(99), shadows(5));
        assert_eq!(spread_scale(2.0, 100.0, 100.0), 1.04);
        assert_eq!(spread_scale(2.0, 0.0, 0.0), 1.0);
    }

    #[test]
    fn strongest_state_wins() {
        assert_eq!(state_layer_opacity(State::default()), 0.0);
        assert_eq!(state_layer_opacity(State { hovered: true, ..State::default() }), 0.08);
        assert_eq!(state_layer_opacity(State { hovered: true, pressed: true, ..State::default() }), 0.10);
        assert_eq!(state_layer_opacity(State { pressed: true, dragged: true, ..State::default() }), 0.16);
    }
}
