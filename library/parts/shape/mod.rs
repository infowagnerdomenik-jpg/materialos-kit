//! Shape: the corners of an element – each corner on its own, either a style of the theme's corner scale
//! (follows `config/theme/shape.toml`) or a value of its own in px ("an element can leave the global
//! roundness"); resolved for a size (fully round = half the shorter side), nested with optical roundness,
//! chosen by state. The change between states is animated in QML with the spring the element names.
//!
//! A shape is written as text, the same in QML and in descriptions: one value for all corners or four in the
//! order top-left, top-right, bottom-right, bottom-left (as in CSS). A value is a style name (`none`,
//! `extra_small` … `full`) or a number of px:
//!
//! ```text
//! "large"                     all corners large (16)
//! "12"                        all corners 12 px
//! "large large small small"   round on top, less round below
//! ```
//!
//! Sources: https://m3.material.io/styles/shape/corner-radius-scale (scale, optical roundness); Notion,
//! "Grundbausteine – die Verträge", element "shape". Stage 2 (morph between Google's 35 shapes) follows later.

use crate::theme::{self, Corner};

/// One corner: a style of the scale or own px.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CornerValue {
    Style(Corner),
    Px(f64),
}

/// Four corners, clockwise from top-left.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Corners {
    pub top_left: CornerValue,
    pub top_right: CornerValue,
    pub bottom_right: CornerValue,
    pub bottom_left: CornerValue,
}

impl Corners {
    pub const fn all(value: CornerValue) -> Corners {
        Corners { top_left: value, top_right: value, bottom_right: value, bottom_left: value }
    }
}

fn value(word: &str) -> Result<CornerValue, String> {
    if let Some(style) = Corner::from_name(word) {
        return Ok(CornerValue::Style(style));
    }
    let number = word.strip_suffix("px").unwrap_or(word);
    match number.parse::<f64>() {
        Ok(px) if px.is_finite() && px >= 0.0 => Ok(CornerValue::Px(px)),
        Ok(_) => Err(format!("'{word}': a radius cannot be negative")),
        Err(_) => {
            let names: Vec<&str> = Corner::ALL.iter().map(|c| c.name()).collect();
            Err(format!("'{word}' is neither a corner style ({}) nor a number of px", names.join(", ")))
        }
    }
}

/// Reads a shape: one value or four (top-left, top-right, bottom-right, bottom-left).
pub fn parse(text: &str) -> Result<Corners, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    match words.as_slice() {
        [one] => Ok(Corners::all(value(one)?)),
        [a, b, c, d] => Ok(Corners { top_left: value(a)?, top_right: value(b)?, bottom_right: value(c)?, bottom_left: value(d)? }),
        _ => Err(format!("'{text}': one value for all corners or four (top-left, top-right, bottom-right, bottom-left)")),
    }
}

/// Radius of one corner for an element of the given size; never more than half the shorter side.
pub fn radius(value: CornerValue, width: f64, height: f64) -> f64 {
    match value {
        CornerValue::Style(style) => style.radius(width, height),
        CornerValue::Px(px) => px.min(width.min(height).max(0.0) / 2.0),
    }
}

/// The four radii (top-left, top-right, bottom-right, bottom-left) for a size.
pub fn radii(corners: Corners, width: f64, height: f64) -> [f64; 4] {
    [corners.top_left, corners.top_right, corners.bottom_right, corners.bottom_left].map(|c| radius(c, width, height))
}

/// Radii of a shape nested inside `outer` radii with the given padding: optical roundness, inner = outer −
/// padding, per corner (theme).
pub fn nested(outer: [f64; 4], padding: f64) -> [f64; 4] {
    outer.map(|r| theme::nested_radius(r, padding))
}

// ── C interface ──

/// Radii of a shape (UTF-8 text) for a size into `out` (top-left, top-right, bottom-right, bottom-left).
/// False if the text is not a shape (then all radii are 0).
///
/// # Safety
/// `text` points to `len` bytes; `out` has room for 4.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_shape_radii(text: *const u8, len: usize, width: f64, height: f64, out: *mut f64) -> bool {
    let text = if text.is_null() { "" } else { std::str::from_utf8(unsafe { std::slice::from_raw_parts(text, len) }).unwrap_or("") };
    let (ok, r) = match parse(text) {
        Ok(c) => (true, radii(c, width, height)),
        Err(_) => (false, [0.0; 4]),
    };
    for (i, v) in r.iter().enumerate() {
        unsafe { *out.add(i) = *v };
    }
    ok
}

/// Name of a corner style by index (`Corner`; static UTF-8, length in `len`; unknown: empty) – a shape text.
///
/// # Safety
/// `len` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_shape_corner_name(index: u32, len: *mut usize) -> *const u8 {
    let name = Corner::from_index(index).map_or("", |c| c.name());
    unsafe { *len = name.len() };
    name.as_ptr()
}

/// What is wrong with a shape text (UTF-8 into `buf`, returns the length; 0 = nothing).
///
/// # Safety
/// `text` points to `len` bytes; `buf` has room for `cap` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_shape_error(text: *const u8, len: usize, buf: *mut u8, cap: usize) -> usize {
    let text = if text.is_null() { "" } else { std::str::from_utf8(unsafe { std::slice::from_raw_parts(text, len) }).unwrap_or("") };
    let Err(message) = parse(text) else { return 0 };
    let n = message.len().min(cap);
    unsafe { std::ptr::copy_nonoverlapping(message.as_ptr(), buf, n) };
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use CornerValue::{Px, Style};

    #[test]
    fn reads_one_or_four_values() {
        assert_eq!(parse("large"), Ok(Corners::all(Style(Corner::Large))));
        assert_eq!(parse(" 12 "), Ok(Corners::all(Px(12.0))));
        assert_eq!(parse("12px"), Ok(Corners::all(Px(12.0))));
        let c = parse("large full 4 none").unwrap();
        assert_eq!((c.top_left, c.top_right, c.bottom_right, c.bottom_left), (Style(Corner::Large), Style(Corner::Full), Px(4.0), Style(Corner::None)));
        assert!(parse("").unwrap_err().contains("one value"));
        assert!(parse("large small").unwrap_err().contains("four"));
        assert!(parse("huge").unwrap_err().contains("neither a corner style"));
        assert!(parse("-3").unwrap_err().contains("negative"));
    }

    #[test]
    fn resolves_for_a_size() {
        // styles follow the theme (example configuration = Google's scale); full = half the shorter side
        assert_eq!(radii(parse("large").unwrap(), 200.0, 80.0), [16.0; 4]);
        assert_eq!(radii(parse("full").unwrap(), 200.0, 80.0), [40.0; 4]);
        assert_eq!(radii(parse("large 100 small none").unwrap(), 200.0, 80.0), [16.0, 40.0, 8.0, 0.0]);
        assert_eq!(nested([28.0, 28.0, 8.0, 0.0], 12.0), [16.0, 16.0, 0.0, 0.0]);
    }

    #[test]
    fn c_interface() {
        let mut out = [9.0; 4];
        let text = "medium";
        assert!(unsafe { m3e_shape_radii(text.as_ptr(), text.len(), 50.0, 50.0, out.as_mut_ptr()) });
        assert_eq!(out, [12.0; 4]);
        let bad = "round";
        assert!(!unsafe { m3e_shape_radii(bad.as_ptr(), bad.len(), 50.0, 50.0, out.as_mut_ptr()) });
        assert_eq!(out, [0.0; 4]);
        let mut buf = [0u8; 200];
        let n = unsafe { m3e_shape_error(bad.as_ptr(), bad.len(), buf.as_mut_ptr(), buf.len()) };
        assert!(std::str::from_utf8(&buf[..n]).unwrap().starts_with("'round' is neither"));
    }
}
