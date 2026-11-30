//! Rust-Teil des MaterialOS-Moduls M3E. Jeder Teil liegt mit seinen Qt-Dateien in `modul/teile/<name>/`
//! und wird nur übersetzt, wenn die App ihn gewählt hat (Feature gleichen Namens). Eingebunden werden die
//! Teile von build.rs.

include!(concat!(env!("OUT_DIR"), "/parts.rs"));
