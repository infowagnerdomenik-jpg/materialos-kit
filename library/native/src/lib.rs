//! Rust side of the MaterialOS library M3E. Every part lives with its Qt files in `library/parts/<name>/`
//! and is compiled only when the app selects it (feature of the same name). build.rs includes the parts.

include!(concat!(env!("OUT_DIR"), "/parts.rs"));
