//! m3e-config (program): checks the configuration of an app while CMake configures it and writes
//! `config.cmake` and the files made from it for the platforms (desktop icon, Android package files).
//! Every mistake is reported with file and line or key; then the build stops.
//!
//! Usage: m3e-config <app config dir> <library dir> <output dir>

use std::path::PathBuf;
use std::{env, process};

fn main() {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [config_dir, library_dir, out_dir] = args.as_slice() else {
        eprintln!("usage: m3e-config <app config dir> <library dir> <output dir>");
        process::exit(2);
    };
    let app_dir = config_dir.parent().unwrap_or(config_dir);
    let result = m3e_config::load(config_dir, library_dir).and_then(|config| {
        let mut files = config.platform_files(app_dir, library_dir)?;
        // generated platform files are made new each time (an icon taken out must not stay behind)
        for dir in ["android", "icon"] {
            let _ = std::fs::remove_dir_all(out_dir.join(dir));
        }
        files.push(m3e_config::Generated { path: "config.cmake".into(), contents: config.cmake() });
        files.iter().try_for_each(|f| m3e_config::write_if_changed(&out_dir.join(&f.path), &f.contents)).map_err(|e| vec![e])
    });
    if let Err(errors) = result {
        for e in errors {
            eprintln!("{e}");
        }
        process::exit(1);
    }
}
