//! Standard window: the foundation of every app. Here: the frame that the title bar and the main page
//! share – so far the rounded corners (square when the window fills the screen; on Android there is no
//! window and no corners).

/// Radius of the window corners in pixels. Provisional.
pub const CORNER_RADIUS: f64 = 20.0;
/// Background of the title bar and the main page – provisionally white until the color system comes.
pub const BACKGROUND_COLOR: u32 = 0xFFFF_FFFF;

/// Does the app have its own framed window (desktop)? Then it needs a transparent surface so that the
/// corners can be round.
pub fn framed() -> bool {
    !cfg!(target_os = "android")
}

/// Corner radius: round in a normal window, square when it fills the screen (maximized, full screen).
pub fn corner_radius(fills_screen: bool) -> f64 {
    if framed() && !fills_screen { CORNER_RADIUS } else { 0.0 }
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_window_framed() -> bool {
    framed()
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_window_corner_radius(fills_screen: bool) -> f64 {
    corner_radius(fills_screen)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_window_background_color() -> u32 {
    BACKGROUND_COLOR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners() {
        assert_eq!(corner_radius(false), CORNER_RADIUS);
        assert_eq!(corner_radius(true), 0.0);
    }
}
