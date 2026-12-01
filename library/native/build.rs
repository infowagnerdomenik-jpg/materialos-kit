//! Build steps of the library:
//! * includes the Rust side of every part: `library/parts/<name>/mod.rs` becomes the module `m3e::<name>`,
//!   compiled only with the feature of the same name – so no part has to be listed in lib.rs by hand;
//! * turns the app's configuration (`M3E_APP_CONFIG`, checked by m3e-config) into Rust constants:
//!   `OUT_DIR/config/<name>.rs` for every configuration file (e.g. `config/theme/shape.rs`); without an app
//!   (the library's own tests) the example configuration in library/config/example/config is used;
//! * runs the build steps of the parts that have one (only when the part is selected).

use std::path::{Path, PathBuf};
use std::{env, fs};

#[path = "../parts/icons/build_icons.rs"]
mod build_icons;
#[path = "../parts/language/build_languages.rs"]
mod build_languages;

fn main() {
    let library_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let library_dir = library_dir.canonicalize().unwrap_or(library_dir);
    let parts_dir = library_dir.join("parts");
    println!("cargo:rerun-if-changed={}", parts_dir.display());
    include_parts(&parts_dir);
    write_config(&library_dir);
    if env::var_os("CARGO_FEATURE_LANGUAGE").is_some() {
        build_languages::run(&parts_dir.join("language"));
    }
    if env::var_os("CARGO_FEATURE_ICONS").is_some() {
        build_icons::run(&parts_dir.join("icons"));
    }
}

fn write_config(library_dir: &Path) {
    println!("cargo:rerun-if-env-changed=M3E_APP_CONFIG");
    let config_dir = match env::var_os("M3E_APP_CONFIG") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => library_dir.join("config/example/config"),
    };
    let config = m3e_config::load(&config_dir, library_dir).unwrap_or_else(|e| panic!("M3E: configuration has mistakes:\n{}", e.join("\n")));
    for input in &config.inputs {
        println!("cargo:rerun-if-changed={}", input.display());
    }
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR missing")).join("config");
    for name in config.files.keys() {
        m3e_config::write_if_changed(&out.join(format!("{name}.rs")), &config.rust(name)).unwrap_or_else(|e| panic!("{e}"));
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
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR missing")).join("parts.rs");
    fs::write(out, code).expect("cannot write parts.rs");
}
