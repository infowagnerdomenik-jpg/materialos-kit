//! Rust-Teil des MaterialOS-Moduls M3E. Jeder Teil liegt mit seinen Qt-Dateien in `modul/teile/<name>/`
//! und wird nur übersetzt, wenn die App ihn gewählt hat (Feature gleichen Namens).

#[cfg(feature = "fenster")]
#[path = "../../teile/fenster/mod.rs"]
pub mod fenster;
