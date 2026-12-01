//! Icon button (Material 3 Expressive): a button showing one icon – five sizes, three widths, round or
//! square, four styles, optionally a toggle. Everything about its look is decided here: size, corner style
//! per state, color roles per style and state; QML only draws it.
//!
//! Source: https://m3.material.io/components/icon-buttons and Jetpack Compose (token version 41.1.19):
//! `IconButton{XSmall,Small,Medium,Large,XLarge}Tokens`, `StandardIconButtonTokens`, `FilledIconButtonTokens`,
//! `FilledTonalIconButtonTokens`, `OutlinedIconButtonTokens`, `IconButtonDefaults.kt`, `IconButton.kt`.
//! Our deviations (see Notion, element "Icon Button"): colors always from the token roles (Compose's
//! "vibrant" colors – we have no inherited content color); touch target of 48 only on touch devices.

use crate::color::ROLES;
use crate::theme::Corner;
use material_color::dynamic_color::Role;

/// Size of the button (Google: extra small … extra large).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    ExtraSmall = 0,
    Small = 1,
    Medium = 2,
    Large = 3,
    ExtraLarge = 4,
}

/// Width of the button (`IconButtonWidthOption`): narrow, uniform (as wide as high) or wide.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Width {
    Narrow = 0,
    Uniform = 1,
    Wide = 2,
}

/// Shape at rest: fully round or square (rounded corners).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Round = 0,
    Square = 1,
}

/// Color style: standard (icon only), filled, tonal (filled with the secondary container) or outlined.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Standard = 0,
    Filled = 1,
    Tonal = 2,
    Outlined = 3,
}

macro_rules! from_index {
    ($ty:ident: $($v:ident),*) => {
        impl $ty {
            pub fn from_index(i: u32) -> Option<$ty> {
                [$($ty::$v),*].get(i as usize).copied()
            }
        }
    };
}
from_index!(Size: ExtraSmall, Small, Medium, Large, ExtraLarge);
from_index!(Width: Narrow, Uniform, Wide);
from_index!(Shape: Round, Square);
from_index!(Style: Standard, Filled, Tonal, Outlined);

/// `MeasurementTokens.SpaceN` = N/100 · 8 dp.
const fn space(n: u32) -> f64 {
    n as f64 * 8.0 / 100.0
}

/// The tokens of one size (`IconButton<Size>Tokens`).
struct SizeTokens {
    height: f64,
    icon: f64,
    /// Space left + right of the icon for narrow, uniform and wide.
    narrow: f64,
    uniform: f64,
    wide: f64,
    outline: f64,
    square: Corner,
    pressed: Corner,
    selected_round: Corner,
}

const SIZES: [SizeTokens; 5] = [
    // extra small
    SizeTokens {
        height: 32.0,
        icon: 20.0,
        narrow: 2.0 * space(50),
        uniform: 2.0 * space(75),
        wide: 2.0 * space(125),
        outline: 1.0,
        square: Corner::Medium,
        pressed: Corner::Small,
        selected_round: Corner::Medium,
    },
    // small
    SizeTokens {
        height: 40.0,
        icon: 24.0,
        narrow: 2.0 * space(50),
        uniform: 2.0 * space(100),
        wide: 2.0 * space(175),
        outline: 1.0,
        square: Corner::Medium,
        pressed: Corner::Small,
        selected_round: Corner::Medium,
    },
    // medium
    SizeTokens {
        height: 56.0,
        icon: 24.0,
        narrow: 2.0 * space(150),
        uniform: 2.0 * space(200),
        wide: 2.0 * space(300),
        outline: 1.0,
        square: Corner::Large,
        pressed: Corner::Medium,
        selected_round: Corner::Large,
    },
    // large
    SizeTokens {
        height: 96.0,
        icon: 32.0,
        narrow: 2.0 * space(200),
        uniform: 2.0 * space(400),
        wide: 2.0 * space(600),
        outline: 2.0,
        square: Corner::ExtraLarge,
        pressed: Corner::Large,
        selected_round: Corner::ExtraLarge,
    },
    // extra large
    SizeTokens {
        height: 136.0,
        icon: 40.0,
        narrow: 2.0 * space(400),
        uniform: 2.0 * space(600),
        wide: 2.0 * space(900),
        outline: 3.0,
        square: Corner::ExtraLarge,
        pressed: Corner::Large,
        selected_round: Corner::ExtraLarge,
    },
];

/// Smallest area a finger can hit (`minimumInteractiveComponentSize`, 48 × 48) – only on touch devices;
/// with a mouse the visible size counts (our decision).
pub const TOUCH_TARGET: f64 = 48.0;
const TOUCH: bool = cfg!(target_os = "android");

/// Visible size and icon of a button.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Metrics {
    pub width: f64,
    pub height: f64,
    pub icon_size: f64,
    /// Width of the outline (style outlined).
    pub outline_width: f64,
    /// Area that reacts to input (at least the visible size; 48 × 48 on touch devices).
    pub target_width: f64,
    pub target_height: f64,
}

pub fn metrics(size: Size, width: Width) -> Metrics {
    let t = &SIZES[size as usize];
    let space = match width {
        Width::Narrow => t.narrow,
        Width::Uniform => t.uniform,
        Width::Wide => t.wide,
    };
    let w = t.icon + space;
    let min = if TOUCH { TOUCH_TARGET } else { 0.0 };
    Metrics {
        width: w,
        height: t.height,
        icon_size: t.icon,
        outline_width: t.outline,
        target_width: w.max(min),
        target_height: t.height.max(min),
    }
}

/// The corner styles of a button; any of them can be replaced per button.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Corners {
    pub rest: Corner,
    pub pressed: Corner,
    pub selected: Corner,
}

/// Google's corner styles for a size and shape: at rest, pressed, selected (selected swaps round ↔ square).
pub fn corners(size: Size, shape: Shape) -> Corners {
    let t = &SIZES[size as usize];
    match shape {
        Shape::Round => Corners { rest: Corner::Full, pressed: t.pressed, selected: t.selected_round },
        Shape::Square => Corners { rest: t.square, pressed: t.pressed, selected: Corner::Full },
    }
}

/// The roles of a button (enabled; disabled is the surface's rule: content `on_surface` 38 %, an own
/// color `on_surface` 10 %): its own color (None = none, it shows what it lies on), a content role written
/// down (None = the one matching the color) and the outline.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Colors {
    pub container: Option<Role>,
    pub content: Option<Role>,
    pub outline: Option<Role>,
}

/// Colors of a style (`<Style>IconButtonTokens`). `toggle`: the button switches on and off (then `selected`
/// counts).
pub fn colors(style: Style, toggle: bool, selected: bool) -> Colors {
    use Role::*;
    let on = toggle && selected;
    let off = toggle && !selected;
    let (container, content, outline) = match style {
        Style::Standard if on => (None, Some(Primary), None),
        Style::Standard => (None, Some(OnSurfaceVariant), None),
        Style::Filled if off => (Some(SurfaceContainer), Some(OnSurfaceVariant), None),
        Style::Filled => (Some(Primary), None, None),
        Style::Tonal if on => (Some(Secondary), None, None),
        Style::Tonal => (Some(SecondaryContainer), None, None),
        Style::Outlined if on => (Some(InverseSurface), None, None),
        Style::Outlined => (None, Some(OnSurfaceVariant), Some(OutlineVariant)),
    };
    Colors { container, content, outline }
}

// ── C interface ──

/// What the button is. Corner replacements: index of a `Corner`, or −1 for Google's style.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub size: u32,
    pub width: u32,
    pub shape: u32,
    pub style: u32,
    pub toggle: bool,
    pub selected: bool,
    pub corner: i32,
    pub pressed_corner: i32,
    pub selected_corner: i32,
}

/// What the surface of the button is: measures, corner styles at rest, pressed and selected (index of
/// `Corner`), roles as index of the color roles (container −2 = none, content −1 = matching, outline −1 =
/// none).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look {
    pub metrics: Metrics,
    pub rest_corner: u32,
    pub pressed_corner: u32,
    pub selected_corner: u32,
    pub container_role: i32,
    pub content_role: i32,
    pub outline_role: i32,
}

fn role_index(role: Option<Role>, none: i32) -> i32 {
    role.and_then(|r| ROLES.iter().position(|x| *x == r)).map_or(none, |i| i as i32)
}

pub fn look(input: Input) -> Look {
    let size = Size::from_index(input.size).unwrap_or(Size::Small);
    let width = Width::from_index(input.width).unwrap_or(Width::Uniform);
    let shape = Shape::from_index(input.shape).unwrap_or(Shape::Round);
    let style = Style::from_index(input.style).unwrap_or(Style::Standard);
    let replace = |i: i32, default: Corner| u32::try_from(i).ok().and_then(Corner::from_index).unwrap_or(default);
    let google = corners(size, shape);
    let colors = colors(style, input.toggle, input.selected);
    Look {
        metrics: metrics(size, width),
        rest_corner: replace(input.corner, google.rest) as u32,
        pressed_corner: replace(input.pressed_corner, google.pressed) as u32,
        selected_corner: replace(input.selected_corner, google.selected) as u32,
        container_role: role_index(colors.container, -2),
        content_role: role_index(colors.content, -1),
        outline_role: role_index(colors.outline, -1),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_icon_button_look(input: Input) -> Look {
    look(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(size: Size, style: Style) -> Input {
        Input {
            size: size as u32,
            width: Width::Uniform as u32,
            shape: Shape::Round as u32,
            style: style as u32,
            toggle: false,
            selected: false,
            corner: -1,
            pressed_corner: -1,
            selected_corner: -1,
        }
    }

    #[test]
    fn google_sizes() {
        // (height, icon, narrow, uniform, wide) from m3.material.io / IconButton*Tokens
        let expected = [
            (32.0, 20.0, 28.0, 32.0, 40.0),
            (40.0, 24.0, 32.0, 40.0, 52.0),
            (56.0, 24.0, 48.0, 56.0, 72.0),
            (96.0, 32.0, 64.0, 96.0, 128.0),
            (136.0, 40.0, 104.0, 136.0, 184.0),
        ];
        for (i, (h, icon, n, u, w)) in expected.into_iter().enumerate() {
            let size = Size::from_index(i as u32).unwrap();
            let m = metrics(size, Width::Uniform);
            assert_eq!((m.height, m.icon_size, m.width), (h, icon, u), "{size:?}");
            assert_eq!(metrics(size, Width::Narrow).width, n, "{size:?}");
            assert_eq!(metrics(size, Width::Wide).width, w, "{size:?}");
            assert_eq!(m.width, m.height);
        }
        assert_eq!(metrics(Size::ExtraLarge, Width::Uniform).outline_width, 3.0);
        let m = metrics(Size::ExtraSmall, Width::Uniform);
        assert_eq!((m.target_width, m.target_height), (32.0, 32.0));
    }

    #[test]
    fn corners_per_state() {
        let l = look(input(Size::Small, Style::Standard));
        assert_eq!((l.rest_corner, l.pressed_corner, l.selected_corner), (Corner::Full as u32, Corner::Small as u32, Corner::Medium as u32));
        let mut sq = input(Size::Large, Style::Standard);
        sq.shape = Shape::Square as u32;
        let l = look(sq);
        assert_eq!((l.rest_corner, l.selected_corner), (Corner::ExtraLarge as u32, Corner::Full as u32));
        // no shape change when pressed: replace the pressed style with the rest style
        let mut i = input(Size::Small, Style::Standard);
        i.pressed_corner = Corner::Full as i32;
        assert_eq!(look(i).pressed_corner, Corner::Full as u32);
        assert_eq!(corners(Size::Medium, Shape::Round).pressed, Corner::Medium);
    }

    #[test]
    fn colors_of_the_styles() {
        use Role::*;
        let c = colors(Style::Standard, false, false);
        assert_eq!((c.container, c.content), (None, Some(OnSurfaceVariant)));
        assert_eq!(colors(Style::Standard, true, true).content, Some(Primary));
        assert_eq!(colors(Style::Filled, false, false).container, Some(Primary));
        assert_eq!(colors(Style::Filled, true, false).container, Some(SurfaceContainer));
        assert_eq!(colors(Style::Tonal, true, true).container, Some(Secondary));
        let o = colors(Style::Outlined, false, false);
        assert_eq!((o.container, o.outline), (None, Some(OutlineVariant)));
        assert_eq!(colors(Style::Outlined, true, true).container, Some(InverseSurface));
        let l = look(input(Size::Small, Style::Standard));
        assert_eq!((l.container_role, ROLES[l.content_role as usize], l.outline_role), (-2, OnSurfaceVariant, -1));
    }
}
