//! Leiste: die eigene Fensterleiste oben im Standardlayout (ersetzt die Leiste des Systems).
//! Eigenständig, aber fest mit der Hauptseite verbunden: Jede App beschreibt ihre Leiste in einer eigenen
//! Datei; was davon wo und wie erscheint, wird hier entschieden.

/// Höhe der Leiste in Pixeln. Vorläufig: kleine M3-App-Leiste (64 dp).
pub const HEIGHT: f64 = 64.0;

#[unsafe(no_mangle)]
pub extern "C" fn m3e_title_bar_height() -> f64 {
    HEIGHT
}
