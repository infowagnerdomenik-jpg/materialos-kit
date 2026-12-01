//! Surface: what an element stands on – its color role (chosen by contrast to what it lies on), the roles for
//! its content, its outline, shadows, state layer, ripples and focus. Every element draws its area through
//! this building block instead of on its own.
//!
//! Rules (Notion, "Regeln" → "Farben und Untergrund", decisions of 2026-12-01; element "surface"):
//! * The only color source is ours (part "color"). Every surface knows what it lies on.
//! * A role that is written down (by the app or at one place) always applies; if it stands out too little,
//!   a warning – unless `accept_low_contrast` says it is meant so.
//! * Otherwise the role is chosen: the element's default if it stands out enough, else the next stronger
//!   role of the same family (surfaces: low → … → highest; accents: container → fixed dim → the accent).
//! * "Enough" is measured: at least the contrast of `surface_container_highest` on `surface` in the scheme
//!   in use (Google has no bound for surfaces; the menu on the window is our yardstick). A shadow never
//!   counts – the color must stand out by itself.
//! * A surface may have no color of its own (`none`, e.g. a standard icon button): it shows what it lies on,
//!   its content takes the colors for that.
//! * Disabled (Google, e.g. `FilledIconButtonTokens`): content `on_surface` at 38 %, an own color becomes
//!   `on_surface` at 10 %.
//! * The focus shows as the state layer (part "interaction"); a ring only on blurred surfaces (Google's
//!   "inset ring": outside 2 dp `secondary`, inside 3 dp `on_secondary`, Compose `Ripple.kt`).
//!
//! Contrast as in material-color-utilities (`Contrast.ratioOfYs`): (lighter Y + 5) / (darker Y + 5).

use crate::color::{self, ROLES};
use material_color::color::linearized;
use material_color::dynamic_color::Role;

// ── Contrast ──

/// Relative luminance Y (0 … 100) of an 0xAARRGGBB color.
fn luminance(argb: u32) -> f64 {
    let c = |shift: u32| linearized(((argb >> shift) & 0xFF) as u8);
    0.2126 * c(16) + 0.7152 * c(8) + 0.0722 * c(0)
}

/// Contrast ratio of two colors (1 … 21).
pub fn contrast(a: u32, b: u32) -> f64 {
    let (ya, yb) = (luminance(a), luminance(b));
    (ya.max(yb) + 5.0) / (ya.min(yb) + 5.0)
}

fn index(role: Role) -> usize {
    ROLES.iter().position(|r| *r == role).expect("role in ROLES")
}

/// The least contrast a surface needs to what it lies on, in the scheme `roles` (order of `ROLES`): as much
/// as `surface_container_highest` on `surface`.
pub fn min_contrast(roles: &[u32; ROLES.len()]) -> f64 {
    contrast(roles[index(Role::SurfaceContainerHighest)], roles[index(Role::Surface)])
}

// ── Families and content ──

const SURFACES: [Role; 5] = [
    Role::SurfaceContainerLowest,
    Role::SurfaceContainerLow,
    Role::SurfaceContainer,
    Role::SurfaceContainerHigh,
    Role::SurfaceContainerHighest,
];

/// The roles a default may give way to, from the default to the strongest (the default first).
pub fn family(default: Role) -> Vec<Role> {
    use Role::*;
    if let Some(i) = SURFACES.iter().position(|r| *r == default) {
        return SURFACES[i..].to_vec();
    }
    match default {
        Surface | SurfaceDim | SurfaceBright | Background => {
            let mut v = vec![default];
            v.extend(SURFACES);
            v
        }
        PrimaryContainer => vec![PrimaryContainer, PrimaryFixedDim, Primary],
        SecondaryContainer => vec![SecondaryContainer, SecondaryFixedDim, Secondary],
        TertiaryContainer => vec![TertiaryContainer, TertiaryFixedDim, Tertiary],
        ErrorContainer => vec![ErrorContainer, Error],
        other => vec![other],
    }
}

/// The roles for content on a surface role: text and icons, and the quieter variant (supporting text).
pub fn content(container: Role) -> (Role, Role) {
    use Role::*;
    match container {
        Primary => (OnPrimary, OnPrimary),
        PrimaryContainer => (OnPrimaryContainer, OnPrimaryContainer),
        PrimaryFixed | PrimaryFixedDim => (OnPrimaryFixed, OnPrimaryFixedVariant),
        Secondary => (OnSecondary, OnSecondary),
        SecondaryContainer => (OnSecondaryContainer, OnSecondaryContainer),
        SecondaryFixed | SecondaryFixedDim => (OnSecondaryFixed, OnSecondaryFixedVariant),
        Tertiary => (OnTertiary, OnTertiary),
        TertiaryContainer => (OnTertiaryContainer, OnTertiaryContainer),
        TertiaryFixed | TertiaryFixedDim => (OnTertiaryFixed, OnTertiaryFixedVariant),
        Error => (OnError, OnError),
        ErrorContainer => (OnErrorContainer, OnErrorContainer),
        InverseSurface => (InverseOnSurface, InverseOnSurface),
        Background => (OnBackground, OnSurfaceVariant),
        _ => (OnSurface, OnSurfaceVariant),
    }
}

// ── Choosing the role ──

/// The role a surface gets.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Choice {
    /// Has a color of its own (else it shows what it lies on; `role` is then that).
    pub filled: bool,
    pub role: Role,
    /// Opacity of its own color and of its content (disabled: 10 % and 38 %).
    pub container_opacity: f64,
    pub content_opacity: f64,
    pub content: Role,
    pub content_variant: Role,
    /// Contrast to what it lies on (1 when it lies on nothing).
    pub contrast: f64,
    /// It stands out less than the bound.
    pub low: bool,
    /// A written role stands out too little and it was not accepted: warn.
    pub warn: bool,
}

/// Own color of a surface: a role, or none (it shows what it lies on).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fill {
    None,
    Role(Role),
}

/// What a surface is asked to be.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Request {
    /// The element's default.
    pub default: Fill,
    /// Written by the app or at one place: always applies.
    pub written: Option<Fill>,
    pub accept_low_contrast: bool,
    /// A content role written down (e.g. a selected standard icon button: `primary`).
    pub content: Option<Role>,
    pub enabled: bool,
}

/// Chooses the role of a surface for `request`, lying on `underlay` (None: nothing, e.g. the window
/// itself), in the scheme `roles`.
pub fn choose(request: Request, underlay: Option<Role>, roles: &[u32; ROLES.len()]) -> Choice {
    let min = min_contrast(roles);
    let of = |role: Role| underlay.map_or(1.0, |u| contrast(roles[index(role)], roles[index(u)]));
    let make = |fill: Fill, warn_if_low: bool| {
        let (filled, role) = match fill {
            Fill::Role(role) => (true, role),
            Fill::None => (false, underlay.unwrap_or(Role::Surface)),
        };
        let c = if filled { of(role) } else { 1.0 };
        let low = filled && underlay.is_some() && c + 1e-9 < min;
        let (mut content, mut content_variant) = content(role);
        if let Some(written) = request.content {
            (content, content_variant) = (written, written);
        }
        let (mut role, mut container_opacity, mut content_opacity) = (role, 1.0, 1.0);
        if !request.enabled {
            (content, content_variant, content_opacity) = (Role::OnSurface, Role::OnSurface, DISABLED_CONTENT_OPACITY);
            if filled {
                (role, container_opacity) = (Role::OnSurface, DISABLED_CONTAINER_OPACITY);
            }
        }
        Choice { filled, role, container_opacity, content_opacity, content, content_variant, contrast: c, low, warn: low && warn_if_low }
    };
    if let Some(fill) = request.written {
        return make(fill, !request.accept_low_contrast);
    }
    let default = match request.default {
        Fill::None => return make(Fill::None, false),
        Fill::Role(role) => role,
    };
    if underlay.is_none() {
        return make(Fill::Role(default), false);
    }
    let candidates = family(default);
    let pick = candidates
        .iter()
        .copied()
        .find(|r| of(*r) + 1e-9 >= min)
        .unwrap_or_else(|| candidates.iter().copied().max_by(|a, b| of(*a).total_cmp(&of(*b))).unwrap_or(default));
    make(Fill::Role(pick), false)
}

/// Disabled content and own color (Google: `DisabledOpacity` 0.38, `DisabledContainerOpacity` 0.1).
pub const DISABLED_CONTENT_OPACITY: f64 = 0.38;
pub const DISABLED_CONTAINER_OPACITY: f64 = 0.10;

// ── Focus ring and blur ──

/// How the keyboard focus shows on a surface.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Focus {
    /// The focus state layer (part "interaction"; Google's default).
    Layer = 0,
    /// Google's inset ring – only on blurred surfaces (decision of the user).
    Ring = 1,
}

pub fn focus(blurred: bool) -> Focus {
    if blurred { Focus::Ring } else { Focus::Layer }
}

/// Google's inset focus ring (`RippleDefaults.InsetFocusRingThemeConfiguration`): outer stroke 2 dp at inset 0
/// in `secondary`, inner stroke 3 dp at inset 1 in `on_secondary`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ring {
    pub outer_width: f64,
    pub outer_inset: f64,
    pub outer_role: u32,
    pub inner_width: f64,
    pub inner_inset: f64,
    pub inner_role: u32,
}

pub fn ring() -> Ring {
    Ring {
        outer_width: 2.0,
        outer_inset: 0.0,
        outer_role: index(Role::Secondary) as u32,
        inner_width: 3.0,
        inner_inset: 1.0,
        inner_role: index(Role::OnSecondary) as u32,
    }
}

/// Opacity of a surface's own color when it is blurred – it has to be see-through (transparency → blur);
/// our value, as blur is not Google's.
pub const BLUR_OPACITY: f64 = 0.7;

// ── C interface ──

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ChoiceC {
    pub filled: bool,
    pub role: i32,
    pub container_opacity: f64,
    pub content_opacity: f64,
    pub content: i32,
    pub content_variant: i32,
    pub contrast: f64,
    pub low: bool,
    pub warn: bool,
}

fn role_at(i: i32) -> Option<Role> {
    usize::try_from(i).ok().and_then(|i| ROLES.get(i)).copied()
}

/// Index for "no color of its own" (`none`) in the C interface; −1 = not given.
pub const NONE: i32 = -2;

fn fill_at(i: i32) -> Option<Fill> {
    if i == NONE { Some(Fill::None) } else { role_at(i).map(Fill::Role) }
}

/// Chooses the role of a surface in the colors in use (roles as index of `ROLES`; −1 = not given, −2 = none).
#[unsafe(no_mangle)]
pub extern "C" fn m3e_surface_choose(default: i32, written: i32, accept_low_contrast: bool, content: i32, enabled: bool, underlay: i32) -> ChoiceC {
    let request = Request {
        default: fill_at(default).unwrap_or(Fill::None),
        written: fill_at(written),
        accept_low_contrast,
        content: role_at(content),
        enabled,
    };
    let c = choose(request, role_at(underlay), &color::current_roles());
    ChoiceC {
        filled: c.filled,
        role: index(c.role) as i32,
        container_opacity: c.container_opacity,
        content_opacity: c.content_opacity,
        content: index(c.content) as i32,
        content_variant: index(c.content_variant) as i32,
        contrast: c.contrast,
        low: c.low,
        warn: c.warn,
    }
}

/// Index of a role by name (UTF-8); −2 for `none` (no color of its own), −1 if there is no such role.
///
/// # Safety
/// `name` points to `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_surface_role_index(name: *const u8, len: usize) -> i32 {
    let name = if name.is_null() { "" } else { std::str::from_utf8(unsafe { std::slice::from_raw_parts(name, len) }).unwrap_or("") };
    if name == "none" {
        return NONE;
    }
    color::role_index(name).map_or(-1, |i| i as i32)
}

/// Name of a role by index (UTF-8 into `buf`, returns the length; −2 = `none`; unknown: 0).
///
/// # Safety
/// `buf` has room for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_surface_role_name(index: i32, buf: *mut u8, cap: usize) -> usize {
    let name = if index == NONE { "none" } else { role_at(index).map_or("", |r| r.name()) };
    let n = name.len().min(cap);
    unsafe { std::ptr::copy_nonoverlapping(name.as_ptr(), buf, n) };
    n
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_surface_focus(blurred: bool) -> u32 {
    focus(blurred) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_surface_ring() -> Ring {
    ring()
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_surface_blur_opacity() -> f64 {
    BLUR_OPACITY
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(default: Role) -> Request {
        Request { default: Fill::Role(default), written: None, accept_low_contrast: false, content: None, enabled: true }
    }

    fn roles(dark: bool) -> [u32; ROLES.len()] {
        let scheme = color::scheme(0x0B57D0, dark, 0.0);
        ROLES.map(|r| {
            let rgb = r.color().get_rgb(&scheme);
            0xFF00_0000 | (u32::from(rgb.red) << 16) | (u32::from(rgb.green) << 8) | u32::from(rgb.blue)
        })
    }

    #[test]
    fn bound_comes_from_the_scheme() {
        // measured 2026-12-01 (Notion, element "surface"): dark 1.275, light 1.222
        assert!((min_contrast(&roles(true)) - 1.275).abs() < 0.001);
        assert!((min_contrast(&roles(false)) - 1.222).abs() < 0.001);
        assert_eq!(contrast(0xFF000000, 0xFFFFFFFF), 21.0);
    }

    #[test]
    fn surfaces_climb_to_stand_out() {
        for dark in [true, false] {
            let r = roles(dark);
            // the menu's old role: too little on the window → the strongest surface
            let c = choose(req(Role::SurfaceContainerLow), Some(Role::Surface), &r);
            assert_eq!((c.role, c.low, c.warn), (Role::SurfaceContainerHighest, false, false), "dark={dark}");
            assert_eq!((c.content, c.content_variant), (Role::OnSurface, Role::OnSurfaceVariant));
            // on nothing (the window itself): the default
            assert_eq!(choose(req(Role::SurfaceContainerLow), None, &r).role, Role::SurfaceContainerLow);
        }
    }

    #[test]
    fn selection_gives_way_in_light_schemes() {
        // dark: Google's secondary container stands out on the menu
        let c = choose(req(Role::SecondaryContainer), Some(Role::SurfaceContainerHighest), &roles(true));
        assert_eq!(c.role, Role::SecondaryContainer);
        // light: it does not (1.001) → the next stronger role of its family
        let c = choose(req(Role::SecondaryContainer), Some(Role::SurfaceContainerHighest), &roles(false));
        assert_ne!(c.role, Role::SecondaryContainer);
        assert!(!c.low, "{c:?}");
        assert_eq!(content(c.role).0, if c.role == Role::Secondary { Role::OnSecondary } else { Role::OnSecondaryFixed });
    }

    #[test]
    fn written_roles_apply_and_warn() {
        let r = roles(true);
        let written = |role: Role, accept: bool| Request { written: Some(Fill::Role(role)), accept_low_contrast: accept, ..req(Role::SurfaceContainerHighest) };
        let c = choose(written(Role::SurfaceContainerLow, false), Some(Role::Surface), &r);
        assert_eq!((c.role, c.low, c.warn), (Role::SurfaceContainerLow, true, true));
        let c = choose(written(Role::SurfaceContainerLow, true), Some(Role::Surface), &r);
        assert_eq!((c.role, c.low, c.warn), (Role::SurfaceContainerLow, true, false));
        let c = choose(written(Role::SecondaryContainer, false), Some(Role::Surface), &r);
        assert_eq!((c.role, c.content, c.warn), (Role::SecondaryContainer, Role::OnSecondaryContainer, false));
    }

    #[test]
    fn none_content_and_disabled() {
        let r = roles(true);
        // no color of its own: shows the underlay, content in the underlay's colors
        let none = Request { default: Fill::None, ..req(Role::Surface) };
        let c = choose(none, Some(Role::SecondaryContainer), &r);
        assert_eq!((c.filled, c.role, c.content), (false, Role::SecondaryContainer, Role::OnSecondaryContainer));
        assert!(!c.low);
        // a written content role
        let c = choose(Request { content: Some(Role::Primary), ..none }, Some(Role::Surface), &r);
        assert_eq!(c.content, Role::Primary);
        // disabled
        let c = choose(Request { enabled: false, ..req(Role::Primary) }, Some(Role::Surface), &r);
        assert_eq!((c.role, c.container_opacity, c.content, c.content_opacity), (Role::OnSurface, 0.10, Role::OnSurface, 0.38));
        let c = choose(Request { enabled: false, ..none }, Some(Role::Surface), &r);
        assert_eq!((c.filled, c.container_opacity, c.content_opacity), (false, 1.0, 0.38));
        assert_eq!(unsafe { m3e_surface_role_index("none".as_ptr(), 4) }, NONE);
    }

    #[test]
    fn focus_ring_only_when_blurred() {
        assert_eq!(focus(false), Focus::Layer);
        assert_eq!(focus(true), Focus::Ring);
        let ring = ring();
        assert_eq!((ring.outer_width, ring.inner_width, ring.inner_inset), (2.0, 3.0, 1.0));
        assert_eq!(ROLES[ring.outer_role as usize], Role::Secondary);
    }
}
