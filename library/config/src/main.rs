//! m3e-config: reads and checks the configuration of an app (`app/config/*.toml`) against the schemas of the
//! library (`library/config/schemas/`) and writes what the build needs:
//!
//! * `config.cmake` – parts, icons and app details for CMake
//! * `app.rs`       – app details as Rust constants (included by the part "app")
//!
//! Runs while CMake configures the app. Every mistake is reported with file and key; then the build stops.
//!
//! Usage: m3e-config <app config dir> <library dir> <output dir>

mod schema;
mod toml;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{env, fs, process};

use schema::{Checks, Schema};
use toml::{Table, Value};

fn main() {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [config_dir, library_dir, out_dir] = args.as_slice() else {
        eprintln!("usage: m3e-config <app config dir> <library dir> <output dir>");
        process::exit(2);
    };
    match run(config_dir, library_dir, out_dir) {
        Ok(()) => {}
        Err(errors) => {
            for e in errors {
                eprintln!("{e}");
            }
            process::exit(1);
        }
    }
}

/// What the library offers: its parts and its icons.
struct Library {
    parts: Vec<String>,
    icons_dir: PathBuf,
}

impl Checks for Library {
    fn is_part(&self, name: &str) -> bool {
        self.parts.iter().any(|p| p == name)
    }

    fn is_icon(&self, name: &str) -> bool {
        self.icons_dir.join(format!("ms-{}-symbolic.svg", name.replace('_', "-"))).is_file()
    }

    fn parts(&self) -> Vec<String> {
        self.parts.clone()
    }

    fn icons(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(&self.icons_dir) else { return Vec::new() };
        entries
            .filter_map(Result::ok)
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|f| f.strip_prefix("ms-")?.strip_suffix("-symbolic.svg").map(str::to_string))
            .filter(|n| !n.ends_with("-fill"))
            .map(|n| n.replace('-', "_"))
            .collect()
    }
}

fn run(config_dir: &Path, library_dir: &Path, out_dir: &Path) -> Result<(), Vec<String>> {
    // in messages: config/<file>.toml, as seen from the app
    let shown = Path::new(config_dir.file_name().unwrap_or_default());
    let library = Library { parts: library_parts(library_dir)?, icons_dir: library_dir.join("parts/icons/svg") };
    let schemas = read_schemas(&library_dir.join("config/schemas"))?;
    let configs = read_configs(config_dir, shown, &schemas)?;

    let mut errors = Vec::new();
    let mut resolved: BTreeMap<String, Table> = BTreeMap::new();
    for (name, schema) in &schemas {
        let empty = Table::new();
        let config = configs.get(name).unwrap_or(&empty);
        match schema.validate(config, &library) {
            Ok(values) => {
                resolved.insert(name.clone(), values);
            }
            Err(list) => errors.extend(list.into_iter().map(|e| format!("{}/{name}.toml: {e}", shown.display()))),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    fs::create_dir_all(out_dir).map_err(|e| vec![format!("{}: {e}", out_dir.display())])?;
    write_if_changed(&out_dir.join("config.cmake"), &cmake(&resolved))?;
    write_if_changed(&out_dir.join("app.rs"), &rust(&resolved))?;
    Ok(())
}

/// The parts of the library: the features of library/native/Cargo.toml.
fn library_parts(library_dir: &Path) -> Result<Vec<String>, Vec<String>> {
    let path = library_dir.join("native/Cargo.toml");
    let table = read_toml(&path)?;
    match table.get("features") {
        Some(Value::Table(features)) => Ok(features.keys().cloned().collect()),
        _ => Err(vec![format!("{}: [features] is missing", path.display())]),
    }
}

fn read_schemas(dir: &Path) -> Result<BTreeMap<String, Schema>, Vec<String>> {
    let mut out = BTreeMap::new();
    let mut errors = Vec::new();
    for path in toml_files(dir)? {
        let name = stem(&path);
        match read_toml(&path).and_then(|t| Schema::from_table(&t).map_err(|e| vec![format!("{}: {e}", path.display())])) {
            Ok(schema) => {
                out.insert(name, schema);
            }
            Err(e) => errors.extend(e),
        }
    }
    if errors.is_empty() { Ok(out) } else { Err(errors) }
}

/// Every file in the app's config directory must belong to a schema (a typo would otherwise go unnoticed).
fn read_configs(dir: &Path, shown: &Path, schemas: &BTreeMap<String, Schema>) -> Result<BTreeMap<String, Table>, Vec<String>> {
    let mut out = BTreeMap::new();
    let mut errors = Vec::new();
    for path in toml_files(dir)? {
        let name = stem(&path);
        if !schemas.contains_key(&name) {
            let known: Vec<String> = schemas.keys().map(|k| format!("{k}.toml")).collect();
            errors.push(format!("{}/{name}.toml: unknown configuration file (known: {})", shown.display(), known.join(", ")));
            continue;
        }
        match read_toml(&path) {
            Ok(table) => {
                out.insert(name, table);
            }
            Err(e) => errors.extend(e.into_iter().map(|e| e.replace(&path.display().to_string(), &format!("{}/{name}.toml", shown.display())))),
        }
    }
    if errors.is_empty() { Ok(out) } else { Err(errors) }
}

fn toml_files(dir: &Path) -> Result<Vec<PathBuf>, Vec<String>> {
    let entries = fs::read_dir(dir).map_err(|e| vec![format!("{}: {e}", dir.display())])?;
    let mut files: Vec<PathBuf> =
        entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect();
    files.sort();
    Ok(files)
}

fn read_toml(path: &Path) -> Result<Table, Vec<String>> {
    let text = fs::read_to_string(path).map_err(|e| vec![format!("{}: {e}", path.display())])?;
    toml::parse(&text).map_err(|e| vec![format!("{}: {e}", path.display())])
}

fn stem(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn text<'a>(resolved: &'a BTreeMap<String, Table>, file: &str, key: &str) -> &'a str {
    match resolved.get(file).and_then(|t| t.get(key)) {
        Some(Value::String(s)) => s,
        _ => "",
    }
}

fn list<'a>(resolved: &'a BTreeMap<String, Table>, file: &str, key: &str) -> Vec<&'a str> {
    match resolved.get(file).and_then(|t| t.get(key)) {
        Some(Value::Array(items)) => items.iter().filter_map(|v| if let Value::String(s) = v { Some(s.as_str()) } else { None }).collect(),
        _ => Vec::new(),
    }
}

/// CMake: one `set()` per value; lists as CMake lists.
fn cmake(resolved: &BTreeMap<String, Table>) -> String {
    let quote = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$").replace(';', "\\;"));
    let set = |name: &str, value: String| format!("set({name} {value})\n");
    let mut out = String::from("# Generated by m3e-config from app/config – do not edit.\n");
    out += &set("M3E_CONFIG_APP_ID", quote(text(resolved, "app", "id")));
    out += &set("M3E_CONFIG_APP_NAME", quote(text(resolved, "app", "name")));
    out += &set("M3E_CONFIG_APP_VERSION", quote(text(resolved, "app", "version")));
    out += &set("M3E_CONFIG_PARTS", quote(&list(resolved, "parts", "parts").join(";")).replace("\\;", ";"));
    out += &set("M3E_CONFIG_ICONS", quote(&list(resolved, "icons", "icons").join(";")).replace("\\;", ";"));
    out
}

/// Rust: the app details as constants.
fn rust(resolved: &BTreeMap<String, Table>) -> String {
    format!(
        "// Generated by m3e-config from app/config – do not edit.\n\
         /// Unique id of the app (reverse domain notation).\npub const ID: &str = {:?};\n\
         /// Name of the app.\npub const NAME: &str = {:?};\n\
         /// Version of the app (major.minor.patch).\npub const VERSION: &str = {:?};\n",
        text(resolved, "app", "id"),
        text(resolved, "app", "name"),
        text(resolved, "app", "version"),
    )
}

/// Writes only when the contents change, so that an unchanged configuration rebuilds nothing.
fn write_if_changed(path: &Path, contents: &str) -> Result<(), Vec<String>> {
    if fs::read_to_string(path).is_ok_and(|old| old == contents) {
        return Ok(());
    }
    fs::write(path, contents).map_err(|e| vec![format!("{}: {e}", path.display())])
}
