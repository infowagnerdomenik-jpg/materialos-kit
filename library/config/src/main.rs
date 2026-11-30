//! m3e-config (program): checks the configuration of an app while CMake configures it and writes
//! `config.cmake`. Every mistake is reported with file and line or key; then the build stops.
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
    let result = m3e_config::load(config_dir, library_dir)
        .and_then(|config| m3e_config::write_if_changed(&out_dir.join("config.cmake"), &config.cmake()).map_err(|e| vec![e]));
    if let Err(errors) = result {
        for e in errors {
            eprintln!("{e}");
        }
        process::exit(1);
    }
}
