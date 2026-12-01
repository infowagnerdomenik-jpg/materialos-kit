//! Menu (Material 3 Expressive): a pop-up with groups of items, opened at an anchor (e.g. a button).
//! Everything about it is decided here: measures, corners of groups and items by their place, colors by
//! style and state, where it sits in the window and from where it grows. QML only draws it.
//!
//! Source: https://m3.material.io/components/menus and Jetpack Compose: `Menu.kt`, `MenuDefaults.kt`,
//! `internal/MenuPosition.kt`; tokens `SegmentedMenuTokens`, `StandardMenuTokens`, `VibrantMenuTokens`
//! (24.1.2), `MenuTokens`, `ElevationTokens`, `MeasurementTokens` (41.1.19).
//! Our deviations (Notion, element "Menu"): only the expressive menu (groups); an item closes the menu by
//! itself; measures for the mouse on desktops, for touch on Android; text role from the tokens (body large);
//! blur as an option; roles of group and selection (see `roles`). Colors, states and focus come from the
//! building blocks (parts "surface", "interaction").

use crate::color::ROLES;
use crate::theme::Corner;
use crate::typography::Role as Type;
use material_color::dynamic_color::Role;

/// Mouse ("precision pointer", Compose `shouldUsePrecisionPointerComponentSizing`) or touch.
const MOUSE: bool = !cfg!(target_os = "android");

/// All measures of a menu in px; type roles as index of `typography::Role`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Metrics {
    /// Gap between two groups (`SegmentedGap`).
    pub group_gap: f64,
    /// Inside a group above and below the items (`DropdownMenuGroupVerticalPadding`).
    pub group_padding: f64,
    /// Elevation level of a group (`MenuTokens.ContainerElevation` = level 2).
    pub group_elevation: u32,
    /// Item: least height (`SegmentedMenuTokens.Item`), least and largest width.
    pub item_min_height: f64,
    pub item_min_width: f64,
    pub item_max_width: f64,
    /// Space around the item's surface inside the group (left/right, top/bottom).
    pub item_margin_x: f64,
    pub item_margin_y: f64,
    /// Inside an item: start, end, top/bottom.
    pub item_padding_start: f64,
    pub item_padding_end: f64,
    pub item_padding_y: f64,
    /// Icons and the space between icon and text.
    pub leading_icon_size: f64,
    pub trailing_icon_size: f64,
    pub icon_spacing: f64,
    /// Label of a group: start, end, least height.
    pub label_padding_start: f64,
    pub label_padding_end: f64,
    pub label_min_height: f64,
    /// Divider: thickness, space left/right and above/below.
    pub divider_thickness: f64,
    pub divider_padding_x: f64,
    pub divider_padding_y: f64,
    /// Least distance to the window's edges (above/below, left/right).
    pub window_margin_y: f64,
    pub window_margin_x: f64,
    /// Size when closed (scale 0.8 → 1 when opening).
    pub closed_scale: f64,
    pub text_role: u32,
    pub supporting_role: u32,
    pub trailing_text_role: u32,
    pub label_role: u32,
}

pub fn metrics() -> Metrics {
    Metrics {
        group_gap: 2.0,
        group_padding: 2.0,
        group_elevation: 2,
        item_min_height: 44.0,
        item_min_width: 112.0,
        item_max_width: 280.0,
        item_margin_x: 4.0,
        item_margin_y: 0.0,
        // DropdownMenuSelectableItemContentPadding: mouse start 16, end 10; touch 12 both sides; 12 top/bottom
        item_padding_start: if MOUSE { 16.0 } else { 12.0 },
        item_padding_end: if MOUSE { 10.0 } else { 12.0 },
        item_padding_y: 12.0,
        leading_icon_size: 20.0,
        trailing_icon_size: if MOUSE { 24.0 } else { 20.0 },
        icon_spacing: if MOUSE { 12.0 } else { 8.0 },
        label_padding_start: 12.0,
        label_padding_end: 4.0,
        label_min_height: 32.0,
        divider_thickness: 1.0,
        divider_padding_x: 12.0,
        divider_padding_y: 2.0,
        window_margin_y: 48.0,
        window_margin_x: 8.0,
        closed_scale: 0.8,
        text_role: Type::BodyLarge as u32,
        supporting_role: Type::BodyMedium as u32,
        trailing_text_role: Type::LabelSmall as u32,
        label_role: Type::LabelLarge as u32,
    }
}

// ── Corners by place ──

/// Corner styles of the top and the bottom corners.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Corners {
    pub top: u32,
    pub bottom: u32,
}

fn corners(top: Corner, bottom: Corner) -> Corners {
    Corners { top: top as u32, bottom: bottom as u32 }
}

/// Corners of a group by its place among the groups (`MenuDefaults.groupShape`): alone large; first large
/// on top, small below; middle small; last small on top, large below. A group the pointer has left (after it
/// was on it) becomes small all round (`inactiveShape`).
pub fn group_corners(first: bool, last: bool, inactive: bool) -> Corners {
    let (outer, inner) = (Corner::Large, Corner::Small);
    if inactive {
        return corners(inner, inner);
    }
    match (first, last) {
        (true, true) => corners(outer, outer),
        (true, false) => corners(outer, inner),
        (false, true) => corners(inner, outer),
        (false, false) => corners(inner, inner),
    }
}

/// Corners of an item's surface by its place among the items of its group (`MenuDefaults.itemShape`):
/// first medium on top, extra small below; middle and alone extra small; last extra small on top, medium
/// below; selected medium all round.
pub fn item_corners(first: bool, last: bool, selected: bool) -> Corners {
    let (outer, inner) = (Corner::Medium, Corner::ExtraSmall);
    if selected {
        return corners(outer, outer);
    }
    match (first, last) {
        (true, true) => corners(inner, inner),
        (true, false) => corners(outer, inner),
        (false, true) => corners(inner, outer),
        (false, false) => corners(inner, inner),
    }
}

// ── Colors ──

/// Color style: standard (`StandardMenuTokens`) or vibrant (`VibrantMenuTokens`).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Standard = 0,
    Vibrant = 1,
}

/// The roles of a menu; the surface (part "surface") turns them into colors – by contrast to what the menu
/// lies on, with the matching roles for text, icons and labels, and Google's disabled look.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Roles {
    /// A group's surface.
    pub group: u32,
    /// A selected item's surface.
    pub selected: u32,
    pub divider: u32,
}

fn index(role: Role) -> u32 {
    ROLES.iter().position(|r| *r == role).map_or(0, |i| i as u32)
}

pub fn roles(style: Style) -> Roles {
    match style {
        // our decisions (user, 2026-12-01): the group is the highest surface container (Google's
        // surface_container_low hardly stands out); a selected item the secondary container (Google's
        // tertiary container is a bright accent in our dark schemes)
        Style::Standard => Roles { group: index(Role::SurfaceContainerHighest), selected: index(Role::SecondaryContainer), divider: index(Role::OutlineVariant) },
        Style::Vibrant => Roles { group: index(Role::TertiaryContainer), selected: index(Role::Tertiary), divider: index(Role::OutlineVariant) },
    }
}

// ── Place in the window ──

/// Where the menu goes relative to its anchor (`MenuAnchorPosition`).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anchor {
    Below = 0,
    Above = 1,
    Start = 2,
    End = 3,
}

impl Anchor {
    pub fn from_index(i: u32) -> Anchor {
        [Anchor::Below, Anchor::Above, Anchor::Start, Anchor::End].get(i as usize).copied().unwrap_or(Anchor::Below)
    }
}

/// A rectangle in the window (px).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Where the menu sits and the point it grows from (0 … 1 of its size; `transformOrigin`).
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placement {
    pub x: f64,
    pub y: f64,
    pub origin_x: f64,
    pub origin_y: f64,
}

/// The place of a menu of `size` at `anchor` inside `window` (`DropdownMenuPositionProvider`): tries the
/// candidates of the anchor position in order and takes the first that fits inside the window margins;
/// otherwise centers (larger than the window) or keeps it inside. `offset` moves it; x is mirrored for
/// right-to-left languages, as are start and end.
pub fn place(anchor: Rect, size: (f64, f64), window: (f64, f64), position: Anchor, offset: (f64, f64), rtl: bool) -> Placement {
    let m = metrics();
    let (w, h) = size;
    let (ww, wh) = window;
    let (left, right) = (anchor.x, anchor.x + anchor.width);
    let (top, bottom) = (anchor.y, anchor.y + anchor.height);
    // start/end in the writing direction
    let start_to_start = if rtl { right - w } else { left };
    let end_to_end = if rtl { left } else { right - w };
    let end_to_start = if rtl { right } else { left - w };
    let start_to_end = if rtl { left - w } else { right };
    // window edge on the anchor's side of the window
    let window_x = if anchor.x + anchor.width / 2.0 < ww / 2.0 { 0.0 } else { ww - w };
    let window_y = if anchor.y + anchor.height / 2.0 < wh / 2.0 { 0.0 } else { wh - h };
    let (xs, ys): (Vec<f64>, Vec<f64>) = match position {
        Anchor::Below => (vec![start_to_start, end_to_end, window_x], vec![bottom, top - h, top - h / 2.0, window_y]),
        Anchor::Above => (vec![start_to_start, end_to_end, window_x], vec![top - h, bottom, top - h / 2.0, window_y]),
        Anchor::Start => (vec![end_to_start, start_to_end, window_x], vec![top, bottom - h, window_y]),
        Anchor::End => (vec![start_to_end, end_to_start, window_x], vec![top, bottom - h, window_y]),
    };
    let dx = if rtl { -offset.0 } else { offset.0 };
    let x = fit(&xs, dx, w, ww, m.window_margin_x);
    let y = fit(&ys, offset.1, h, wh, m.window_margin_y);
    let (origin_x, origin_y) = origin(anchor, Rect { x, y, width: w, height: h });
    Placement { x, y, origin_x, origin_y }
}

/// First candidate (moved by `offset`) inside [margin, window − margin]; otherwise centered when the menu is
/// too large, else the last candidate kept inside.
fn fit(candidates: &[f64], offset: f64, size: f64, window: f64, margin: f64) -> f64 {
    let mut last = 0.0;
    for c in candidates {
        last = c + offset;
        if last >= margin && last + size <= window - margin {
            return last;
        }
    }
    if size >= window - 2.0 * margin {
        (window - size) / 2.0
    } else {
        last.clamp(margin, window - margin - size)
    }
}

/// The point the menu grows from (`calculateTransformOrigin`): the side towards the anchor, or the middle of
/// the overlap.
pub fn origin(anchor: Rect, menu: Rect) -> (f64, f64) {
    let axis = |a0: f64, a1: f64, m0: f64, m1: f64| -> f64 {
        if m1 - m0 <= 0.0 {
            0.0
        } else if m0 >= a1 {
            0.0
        } else if m1 <= a0 {
            1.0
        } else {
            let lo = a0.max(m0);
            let hi = a1.min(m1);
            ((lo + hi) / 2.0 - m0) / (m1 - m0)
        }
    };
    (
        axis(anchor.x, anchor.x + anchor.width, menu.x, menu.x + menu.width),
        axis(anchor.y, anchor.y + anchor.height, menu.y, menu.y + menu.height),
    )
}

// ── C interface ──

#[unsafe(no_mangle)]
pub extern "C" fn m3e_menu_metrics() -> Metrics {
    metrics()
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_menu_group_corners(first: bool, last: bool, inactive: bool) -> Corners {
    group_corners(first, last, inactive)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_menu_item_corners(first: bool, last: bool, selected: bool) -> Corners {
    item_corners(first, last, selected)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_menu_roles(style: u32) -> Roles {
    roles(if style == 1 { Style::Vibrant } else { Style::Standard })
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PlaceInput {
    pub anchor: Rect,
    pub width: f64,
    pub height: f64,
    pub window_width: f64,
    pub window_height: f64,
    pub position: u32,
    pub offset_x: f64,
    pub offset_y: f64,
    pub rtl: bool,
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_menu_place(input: PlaceInput) -> Placement {
    place(
        input.anchor,
        (input.width, input.height),
        (input.window_width, input.window_height),
        Anchor::from_index(input.position),
        (input.offset_x, input.offset_y),
        input.rtl,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: (f64, f64) = (800.0, 600.0);

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect { x, y, width, height }
    }

    #[test]
    fn group_shapes_by_place() {
        let (l, s) = (Corner::Large as u32, Corner::Small as u32);
        assert_eq!(group_corners(true, true, false), Corners { top: l, bottom: l });
        assert_eq!(group_corners(true, false, false), Corners { top: l, bottom: s });
        assert_eq!(group_corners(false, false, false), Corners { top: s, bottom: s });
        assert_eq!(group_corners(false, true, false), Corners { top: s, bottom: l });
        assert_eq!(group_corners(true, true, true), Corners { top: s, bottom: s });
    }

    #[test]
    fn item_shapes_by_place() {
        let (m, xs) = (Corner::Medium as u32, Corner::ExtraSmall as u32);
        assert_eq!(item_corners(true, true, false), Corners { top: xs, bottom: xs });
        assert_eq!(item_corners(true, false, false), Corners { top: m, bottom: xs });
        assert_eq!(item_corners(false, false, false), Corners { top: xs, bottom: xs });
        assert_eq!(item_corners(false, true, false), Corners { top: xs, bottom: m });
        assert_eq!(item_corners(false, false, true), Corners { top: m, bottom: m });
    }

    #[test]
    fn roles_by_style() {
        let r = roles(Style::Standard);
        assert_eq!((ROLES[r.group as usize], ROLES[r.selected as usize], ROLES[r.divider as usize]), (Role::SurfaceContainerHighest, Role::SecondaryContainer, Role::OutlineVariant));
        let v = roles(Style::Vibrant);
        assert_eq!((ROLES[v.group as usize], ROLES[v.selected as usize]), (Role::TertiaryContainer, Role::Tertiary));
    }

    #[test]
    fn below_the_anchor_start_aligned() {
        let a = rect(100.0, 50.0, 40.0, 40.0);
        let p = place(a, (200.0, 300.0), WINDOW, Anchor::Below, (0.0, 0.0), false);
        assert_eq!((p.x, p.y), (100.0, 90.0));
        // grows from the anchor: left edge, top edge
        assert_eq!((p.origin_x, p.origin_y), (0.1, 0.0));
        // right-to-left: end aligned to the anchor's end
        let p = place(a, (200.0, 300.0), WINDOW, Anchor::Below, (0.0, 0.0), true);
        assert_eq!(p.x, 100.0); // start (140 − 200) does not fit → end to end: the menu's end at the anchor's left
    }

    #[test]
    fn flips_when_there_is_no_room() {
        // anchor at the bottom right: menu goes above and ends at the anchor's end
        let a = rect(740.0, 520.0, 40.0, 40.0);
        let p = place(a, (200.0, 300.0), WINDOW, Anchor::Below, (0.0, 0.0), false);
        assert_eq!((p.x, p.y), (580.0, 220.0));
        assert_eq!((p.origin_x, p.origin_y), (0.9, 1.0));
    }

    #[test]
    fn stays_inside_or_centers() {
        // taller than the window minus the margins: centered
        let p = place(rect(10.0, 10.0, 40.0, 40.0), (200.0, 580.0), WINDOW, Anchor::Below, (0.0, 0.0), false);
        assert_eq!(p.y, 10.0);
        // offset moves the menu, mirrored for right-to-left
        let a = rect(300.0, 100.0, 40.0, 40.0);
        assert_eq!(place(a, (100.0, 100.0), WINDOW, Anchor::Below, (10.0, 4.0), false).x, 310.0);
        assert_eq!(place(a, (100.0, 100.0), WINDOW, Anchor::Below, (10.0, 4.0), true).x, 230.0);
        assert_eq!(place(a, (100.0, 100.0), WINDOW, Anchor::Below, (10.0, 4.0), false).y, 144.0);
    }

    #[test]
    fn google_measures() {
        let m = metrics();
        assert_eq!((m.group_gap, m.item_min_height, m.item_min_width, m.item_max_width), (2.0, 44.0, 112.0, 280.0));
        assert_eq!((m.window_margin_y, m.window_margin_x, m.closed_scale), (48.0, 8.0, 0.8));
        // tests run on the desktop: mouse measures
        assert_eq!((m.item_padding_start, m.item_padding_end, m.icon_spacing), (16.0, 10.0, 12.0));
    }
}
