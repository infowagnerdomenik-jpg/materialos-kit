//! Blur: a surface shows what lies behind it, softened. Never a default of Google's – an element offers it
//! as an option (e.g. `M3Menu { blur: true }`) and takes care of everything else itself.
//!
//! Our rule (Notion, "Regeln" → "Transparenz, Blur, Glas"): transparency → blur → glass are three different
//! things building on each other. Blur needs transparency (the element makes its surface see-through);
//! glass (light edges, refraction) is never used.

/// How strongly the background is softened: largest blur radius in px. Our value (Google has none).
pub const RADIUS: f64 = 40.0;

#[unsafe(no_mangle)]
pub extern "C" fn m3e_blur_radius() -> f64 {
    RADIUS
}

#[cfg(test)]
mod tests {
    #[test]
    fn radius_is_positive() {
        assert!(super::RADIUS > 0.0);
    }
}
