//! Build steps of the library:
//! * includes the Rust side of every part: `library/parts/<name>/mod.rs` becomes the module `m3e::<name>`,
//!   compiled only with the feature of the same name – so no part has to be listed in lib.rs by hand;
//! * runs the build steps of the parts that have one (only when the part is selected).

use std::path::Path;
use std::{env, fs};

#[path = "../parts/app/build_app.rs"]
mod build_app;
#[path = "../parts/icons/build_icons.rs"]
mod build_icons;
#[path = "../parts/language/build_languages.rs"]
mod build_languages;

fn main() {
    let parts_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../parts");
    println!("cargo:rerun-if-changed={}", parts_dir.display());
    include_parts(&parts_dir);

    if env::var_os("CARGO_FEATURE_APP").is_some() {
        build_app::run();
    }
    if env::var_os("CARGO_FEATURE_LANGUAGE").is_some() {
        build_languages::run(&parts_dir.join("language"));
    }
    if env::var_os("CARGO_FEATURE_ICONS").is_some() {
        build_icons::run(&parts_dir.join("icons"));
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
