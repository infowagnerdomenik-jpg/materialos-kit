//! Bauschritt der Symbole (aufgerufen von modul/native/build.rs, nur mit dem Feature „symbole“):
//! Nimmt nur die Symbole, die App und Teile angemeldet haben (`M3E_SYMBOLS`, Komma-getrennt), aus den
//! Original-SVGs in `svg/` und schreibt ihre Pfade als Tabelle nach `OUT_DIR/symbols.rs`.
//! Ein unbekannter Name lässt den Build scheitern.

use std::path::Path;
use std::{env, fs};

pub fn run(part_dir: &Path) {
    println!("cargo:rerun-if-env-changed=M3E_SYMBOLS");
    let wanted = env::var("M3E_SYMBOLS").unwrap_or_default();
    let mut names: Vec<&str> = wanted.split(',').map(str::trim).filter(|n| !n.is_empty()).collect();
    names.sort_unstable();
    names.dedup();

    let mut rows = String::new();
    for name in names {
        for filled in [false, true] {
            let file = part_dir.join("svg").join(file_name(name, filled));
            println!("cargo:rerun-if-changed={}", file.display());
            let svg = fs::read_to_string(&file)
                .unwrap_or_else(|_| panic!("M3E: Symbol „{name}“ gibt es nicht ({} fehlt)", file.display()));
            let path = path_data(&svg).unwrap_or_else(|| panic!("M3E: {} enthält keinen Pfad", file.display()));
            rows += &format!("    ({:?}, {filled}, {path:?}),\n", name);
        }
    }
    let code = format!("/// (Name, gefüllt, SVG-Pfad) – sortiert nach Name.\nstatic SYMBOLS: &[(&str, bool, &str)] = &[\n{rows}];\n");
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR fehlt")).join("symbols.rs");
    fs::write(out, code).expect("symbols.rs nicht schreibbar");
}

/// `close_fullscreen` → `ms-close-fullscreen-symbolic.svg` (gefüllt: `…-fill-symbolic.svg`).
fn file_name(name: &str, filled: bool) -> String {
    let base = name.replace('_', "-");
    if filled { format!("ms-{base}-fill-symbolic.svg") } else { format!("ms-{base}-symbolic.svg") }
}

/// Inhalt von `d="…"` (jede Datei hat genau einen Pfad).
fn path_data(svg: &str) -> Option<&str> {
    let start = svg.find(" d=\"")? + 4;
    let len = svg[start..].find('"')?;
    Some(&svg[start..start + len])
}
