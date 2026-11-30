//! Standardfenster: die Grundlage jeder App. Hier: der Rahmen, den Leiste und Hauptseite gemeinsam haben –
//! bisher die abgerundeten Ecken (eckig, wenn das Fenster den Bildschirm füllt; auf Android gibt es kein
//! Fenster und keine Ecken).

/// Radius der Fensterecken in Pixeln. Vorläufig.
pub const CORNER_RADIUS: f64 = 20.0;
/// Hintergrund von Leiste und Hauptseite – vorläufig Weiß, bis das Farbsystem kommt.
pub const BACKGROUND_COLOR: u32 = 0xFFFF_FFFF;

/// Hat die App ein eigenes Fenster mit Rahmen (PC)? Dann braucht es einen durchsichtigen Untergrund,
/// damit die Ecken rund sein können.
pub fn framed() -> bool {
    !cfg!(target_os = "android")
}

/// Radius der Ecken: rund im normalen Fenster, eckig, wenn es den Bildschirm füllt (maximiert, Vollbild).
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
    fn ecken() {
        assert_eq!(corner_radius(false), CORNER_RADIUS);
        assert_eq!(corner_radius(true), 0.0);
    }
}
