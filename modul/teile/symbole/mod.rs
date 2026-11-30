//! Symbole: Material Symbols Rounded (umrandet und gefüllt) als SVG-Pfade.
//!
//! Ins Programm kommen nur die Symbole, die App und Teile anmelden (SYMBOLS in m3e_use bzw. teil.cmake);
//! die Tabelle entsteht beim Bauen aus den Original-SVGs in `svg/` (build_symbols.rs). Gezeichnet wird in
//! QML (M3Icon); hier wird nur der Pfad zu einem Namen herausgesucht.

include!(concat!(env!("OUT_DIR"), "/symbols.rs"));

/// Kantenlänge des Zeichenbereichs der Original-SVGs (viewBox `0 -960 960 960`).
pub const VIEW_BOX: f64 = 960.0;
/// Übliche Symbolgröße in Pixeln (M3: 24 dp).
pub const DEFAULT_SIZE: f64 = 24.0;

/// SVG-Pfad des Symbols `name` (z. B. `close_fullscreen`); `None`, wenn es nicht angemeldet ist.
pub fn path(name: &str, filled: bool) -> Option<&'static str> {
    SYMBOLS
        .binary_search_by(|&(n, f, _)| (n, f).cmp(&(name, filled)))
        .ok()
        .map(|i| SYMBOLS[i].2)
}

/// Pfad als UTF-8 (Zeiger auf festen Speicher, Länge nach `len`); leer, wenn das Symbol fehlt – dann mit
/// Hinweis auf der Konsole, denn das ist ein Fehler im Programm (Symbol nicht angemeldet).
///
/// # Safety
/// `name` zeigt auf `name_len` Bytes UTF-8; `len` ist gültig.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_symbol_path(name: *const u8, name_len: usize, filled: bool, len: *mut usize) -> *const u8 {
    let name = unsafe { std::str::from_utf8(std::slice::from_raw_parts(name, name_len)) }.unwrap_or("");
    let found = path(name, filled);
    if found.is_none() && !name.is_empty() {
        eprintln!("M3E: Symbol „{name}“ ist nicht angemeldet (SYMBOLS in m3e_use oder teil.cmake)");
    }
    let data = found.unwrap_or("");
    unsafe { *len = data.len() };
    data.as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_symbol_view_box() -> f64 {
    VIEW_BOX
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_symbol_default_size() -> f64 {
    DEFAULT_SIZE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabelle_ist_sortiert() {
        assert!(SYMBOLS.windows(2).all(|w| (w[0].0, w[0].1) < (w[1].0, w[1].1)));
    }

    #[test]
    fn unbekanntes_symbol() {
        assert_eq!(path("gibt_es_nicht", false), None);
    }
}
