//! Hinweis: kurzer Text, der nach längerem Zeigen auf ein Element erscheint (M3 „Plain tooltip“).
//! Hier: wann er erscheint, Maße, vorläufige Farben und wo er im Fenster steht.

/// So lange (ms) muss der Zeiger ruhen, bis der Hinweis erscheint.
pub const DELAY_MS: u32 = 600;
/// Abstand zum Element (px).
pub const GAP: f64 = 4.0;
/// Mindestabstand zum Fensterrand (px).
pub const EDGE_MARGIN: f64 = 8.0;
pub const MIN_HEIGHT: f64 = 24.0;
pub const PADDING: f64 = 8.0;
pub const RADIUS: f64 = 4.0;
/// Schrift (M3 Body small).
pub const FONT_SIZE: f64 = 12.0;
/// Vorläufige Farben (M3-Grundschema hell: inverse-surface / inverse-on-surface), bis das Farbsystem kommt.
pub const CONTAINER_COLOR: u32 = 0xFF32_2F35;
pub const TEXT_COLOR: u32 = 0xFFF5_EFF7;

/// Lage des Hinweises im Fenster: mittig unter dem Element, passt er dort nicht hin, darüber; waagerecht
/// innerhalb des Fensters. `anchor` = (x, y, Breite, Höhe) des Elements im Fenster.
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

/// Maße des Hinweises in Pixeln.
#[repr(C)]
pub struct Metrics {
    pub min_height: f64,
    pub padding: f64,
    pub radius: f64,
    pub font_size: f64,
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_tooltip_metrics() -> Metrics {
    Metrics { min_height: MIN_HEIGHT, padding: PADDING, radius: RADIUS, font_size: FONT_SIZE }
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_tooltip_container_color() -> u32 {
    CONTAINER_COLOR
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_tooltip_text_color() -> u32 {
    TEXT_COLOR
}

/// Rechteck bzw. Punkt für die Brücke.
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

/// Lage im Fenster (siehe `position`); `size` und `window` nutzen nur Breite und Höhe.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_tooltip_position(anchor: Rect, size: Rect, window: Rect) -> Point {
    let [x, y] = position([anchor.x, anchor.y, anchor.width, anchor.height], [size.width, size.height], [window.width, window.height]);
    Point { x, y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unter_dem_element_mittig() {
        assert_eq!(position([100.0, 10.0, 40.0, 40.0], [60.0, 24.0], [500.0, 500.0]), [90.0, 54.0]);
    }

    #[test]
    fn bleibt_im_fenster() {
        // ganz rechts: an den rechten Rand geschoben
        assert_eq!(position([460.0, 10.0, 32.0, 32.0], [80.0, 24.0], [500.0, 500.0])[0], 412.0);
        // ganz links
        assert_eq!(position([0.0, 10.0, 32.0, 32.0], [80.0, 24.0], [500.0, 500.0])[0], EDGE_MARGIN);
        // unten kein Platz: darüber
        assert_eq!(position([100.0, 470.0, 32.0, 24.0], [80.0, 24.0], [500.0, 500.0])[1], 442.0);
    }
}
