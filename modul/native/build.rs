//! Bauschritte des Moduls:
//! * bindet die Rust-Seite jedes Teils ein: `modul/teile/<name>/mod.rs` wird zum Modul `m3e::<name>`,
//!   übersetzt nur mit dem Feature gleichen Namens – so muss kein Teil von Hand in lib.rs stehen;
//! * führt die Bauschritte der Teile aus, die einen haben (nur, wenn der Teil gewählt ist).

use std::path::Path;
use std::{env, fs};

#[path = "../teile/sprache/build_languages.rs"]
mod build_languages;
#[path = "../teile/symbole/build_symbols.rs"]
mod build_symbols;

fn main() {
    let parts_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../teile");
    println!("cargo:rerun-if-changed={}", parts_dir.display());
    include_parts(&parts_dir);

    if env::var_os("CARGO_FEATURE_SPRACHE").is_some() {
        build_languages::run(&parts_dir.join("sprache"));
    }
    if env::var_os("CARGO_FEATURE_SYMBOLE").is_some() {
        build_symbols::run(&parts_dir.join("symbole"));
    }
}

fn include_parts(parts_dir: &Path) {
    let mut names: Vec<String> = fs::read_dir(parts_dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|e| e.path().join("mod.rs").is_file())
                .filter_map(|e| e.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
    names.sort();

    let mut code = String::new();
    for name in &names {
        let path = parts_dir.join(name).join("mod.rs");
        let path = path.canonicalize().unwrap_or(path);
        code += &format!("#[cfg(feature = \"{name}\")]\n#[path = {:?}]\npub mod {name};\n", path.display().to_string());
    }
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR fehlt")).join("parts.rs");
    fs::write(out, code).expect("parts.rs nicht schreibbar");
}
