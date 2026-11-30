//! Build step of the icons (called by library/native/build.rs, only with the feature "icons"):
//! takes only the icons registered by the app and its parts (`M3E_ICONS`, comma-separated) from the original
//! SVGs in `svg/` and writes their paths as a table to `OUT_DIR/icons.rs`. An unknown name fails the build.

use std::path::Path;
use std::{env, fs};

pub fn run(part_dir: &Path) {
    println!("cargo:rerun-if-env-changed=M3E_ICONS");
    let wanted = env::var("M3E_ICONS").unwrap_or_default();
    let mut names: Vec<&str> = wanted.split(',').map(str::trim).filter(|n| !n.is_empty()).collect();
    names.sort_unstable();
    names.dedup();

    let mut rows = String::new();
    for name in names {
        for filled in [false, true] {
            let file = part_dir.join("svg").join(file_name(name, filled));
            println!("cargo:rerun-if-changed={}", file.display());
            let svg = fs::read_to_string(&file).unwrap_or_else(|_| panic!("M3E: there is no icon \"{name}\" ({} is missing)", file.display()));
            let path = path_data(&svg).unwrap_or_else(|| panic!("M3E: {} contains no path", file.display()));
            rows += &format!("    ({:?}, {filled}, {path:?}),\n", name);
        }
    }
    let code = format!("/// (name, filled, SVG path) – sorted by name.\nstatic ICONS: &[(&str, bool, &str)] = &[\n{rows}];\n");
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR missing")).join("icons.rs");
    fs::write(out, code).expect("cannot write icons.rs");
}

/// `close_fullscreen` → `ms-close-fullscreen-symbolic.svg` (filled: `…-fill-symbolic.svg`).
fn file_name(name: &str, filled: bool) -> String {
    let base = name.replace('_', "-");
    if filled { format!("ms-{base}-fill-symbolic.svg") } else { format!("ms-{base}-symbolic.svg") }
}

/// Contents of `d="…"` (every file has exactly one path).
fn path_data(svg: &str) -> Option<&str> {
    let start = svg.find(" d=\"")? + 4;
    let len = svg[start..].find('"')?;
    Some(&svg[start..start + len])
}
