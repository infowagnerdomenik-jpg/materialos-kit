//! Icons: Material Symbols Rounded (outlined and filled) as SVG paths.
//!
//! Only the icons registered by the app and its parts (ICONS in m3e_use or part.cmake) go into the program;
//! the table is generated at build time from the original SVGs in `svg/` (build_icons.rs). Drawing happens
//! in QML (M3Icon); here a name is only looked up.

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

/// Edge length of the drawing area of the original SVGs (viewBox `0 -960 960 960`).
pub const VIEW_BOX: f64 = 960.0;
/// Default icon size in pixels (M3: 24 dp).
pub const DEFAULT_SIZE: f64 = 24.0;

/// SVG path of the icon `name` (e.g. `close_fullscreen`); `None` if it is not registered.
pub fn path(name: &str, filled: bool) -> Option<&'static str> {
    ICONS.binary_search_by(|&(n, f, _)| (n, f).cmp(&(name, filled))).ok().map(|i| ICONS[i].2)
}

/// Path as UTF-8 (pointer to static memory, length in `len`); empty if the icon is missing – then with a
/// note on the console, because that is a bug in the program (icon not registered).
///
/// # Safety
/// `name` points to `name_len` bytes of UTF-8; `len` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_icon_path(name: *const u8, name_len: usize, filled: bool, len: *mut usize) -> *const u8 {
    let name = unsafe { std::str::from_utf8(std::slice::from_raw_parts(name, name_len)) }.unwrap_or("");
    let found = path(name, filled);
    if found.is_none() && !name.is_empty() {
        eprintln!("M3E: icon \"{name}\" is not registered (ICONS in m3e_use or part.cmake)");
    }
    let data = found.unwrap_or("");
    unsafe { *len = data.len() };
    data.as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_icon_view_box() -> f64 {
    VIEW_BOX
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_icon_default_size() -> f64 {
    DEFAULT_SIZE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sorted() {
        assert!(ICONS.windows(2).all(|w| (w[0].0, w[0].1) < (w[1].0, w[1].1)));
    }

    #[test]
    fn unknown_icon() {
        assert_eq!(path("does_not_exist", false), None);
    }
}
