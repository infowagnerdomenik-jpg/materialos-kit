//! Tooltip: a short text that appears after hovering over an element for a while (M3 "plain tooltip").
//! Here: when it appears, its measures and where it sits in the window (colors: part "color").

/// How long (ms) the pointer has to rest before the tooltip appears.
pub const DELAY_MS: u32 = 600;
/// Gap to the element (px).
pub const GAP: f64 = 4.0;
/// Minimum distance to the window edge (px).
pub const EDGE_MARGIN: f64 = 8.0;
pub const MIN_HEIGHT: f64 = 24.0;
pub const PADDING: f64 = 8.0;
/// Shape of the container (Google's plain tooltip: `CornerExtraSmall`) and its role (`inverse_surface`; the
/// text gets the matching `inverse_on_surface` from the surface).
pub const SHAPE: crate::theme::Corner = crate::theme::Corner::ExtraSmall;
pub const CONTAINER_ROLE: material_color::dynamic_color::Role = material_color::dynamic_color::Role::InverseSurface;

/// Index of the container's role in the color roles.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_tooltip_container_role() -> i32 {
    crate::color::ROLES.iter().position(|r| *r == CONTAINER_ROLE).map_or(-1, |i| i as i32)
}
/// Type role of the text (Google: plain tooltip supporting text = body small).
pub const TEXT_ROLE: crate::typography::Role = crate::typography::Role::BodySmall;

/// Position of the tooltip in the window: centered below the element, above it if it does not fit there;
/// horizontally inside the window. `anchor` = (x, y, width, height) of the element in the window.
pub fn position(anchor: [f64; 4], size: [f64; 2], window: [f64; 2]) -> [f64; 2] {
    let [ax, ay, aw, ah] = anchor;
    let [w, h] = size;
    let [ww, wh] = window;
    let max_x = (ww - EDGE_MARGIN - w).max(EDGE_MARGIN);
    let x = (ax + (aw - w) / 2.0).clamp(EDGE_MARGIN, max_x);
    let below = ay + ah + GAP;
    let y = if below + h + EDGE_MARGIN <= wh { below } else { (ay - GAP - h).max(EDGE_MARGIN) };
    [x, y]
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_tooltip_delay_ms() -> u32 {
    DELAY_MS
}

/// Measures of the tooltip in pixels.
#[repr(C)]
pub struct Metrics {
    pub min_height: f64,
    pub padding: f64,
    /// Corner style of the container (index of `theme::Corner`).
    pub shape: u32,
    /// Type role of the text (index of `typography::Role`).
    pub text_role: u32,
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_tooltip_metrics() -> Metrics {
    Metrics { min_height: MIN_HEIGHT, padding: PADDING, shape: SHAPE as u32, text_role: TEXT_ROLE as u32 }
}

/// Rectangle and point for the bridge.
#[repr(C)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[repr(C)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Position in the window (see `position`); `size` and `window` only use width and height.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_tooltip_position(anchor: Rect, size: Rect, window: Rect) -> Point {
    let [x, y] = position([anchor.x, anchor.y, anchor.width, anchor.height], [size.width, size.height], [window.width, window.height]);
    Point { x, y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centered_below_element() {
        assert_eq!(position([100.0, 10.0, 40.0, 40.0], [60.0, 24.0], [500.0, 500.0]), [90.0, 54.0]);
    }

    #[test]
    fn stays_inside_window() {
        // far right: pushed to the right edge
        assert_eq!(position([460.0, 10.0, 32.0, 32.0], [80.0, 24.0], [500.0, 500.0])[0], 412.0);
        // far left
        assert_eq!(position([0.0, 10.0, 32.0, 32.0], [80.0, 24.0], [500.0, 500.0])[0], EDGE_MARGIN);
        // no room below: above
        assert_eq!(position([100.0, 470.0, 32.0, 24.0], [80.0, 24.0], [500.0, 500.0])[1], 442.0);
    }
}
