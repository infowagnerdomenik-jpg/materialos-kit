//! m3e-config: reads the configuration of an app (`app/config/**/*.toml`) and checks it against the schemas
//! of the library (`library/config/schemas/**/*.toml`). Used in two places, so both see exactly the same:
//!
//! * the program `m3e-config`, while CMake configures the app → `config.cmake` (parts, icons, app details)
//! * the build script of the library (`library/native/build.rs`) → Rust constants for every configuration
//!   file (`OUT_DIR/config/<name>.rs`), which the parts include
//!
//! Every mistake is reported with file and line or key, all at once.

pub mod schema;
pub mod toml;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use schema::{Checks, Kind, Schema};
use toml::{Table, Value};

/// What the library offers: its parts and its icons.
pub struct Library {
    parts: Vec<String>,
    icons_dir: PathBuf,
}

impl Library {
    /// The parts are the features of library/native/Cargo.toml, the icons the SVGs of the part "icons".
    pub fn read(library_dir: &Path) -> Result<Library, Vec<String>> {
        let path = library_dir.join("native/Cargo.toml");
        let table = read_toml(&path, &path)?;
        match table.get("features") {
            Some(Value::Table(features)) => {
                Ok(Library { parts: features.keys().cloned().collect(), icons_dir: library_dir.join("parts/icons/svg") })
            }
            _ => Err(vec![format!("{}: [features] is missing", path.display())]),
        }
    }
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

/// One checked configuration file: its schema and its values (defaults filled in).
pub struct File {
    pub schema: Schema,
    pub values: Table,
}

/// The whole checked configuration, by file name without `.toml` (e.g. `app`, `theme/shape`).
pub struct Config {
    pub files: BTreeMap<String, File>,
    /// Every file that was read (for rebuilding when one changes).
    pub inputs: Vec<PathBuf>,
}

/// Reads and checks the configuration in `config_dir` against the schemas of the library.
pub fn load(config_dir: &Path, library_dir: &Path) -> Result<Config, Vec<String>> {
    let library = Library::read(library_dir)?;
    let schema_dir = library_dir.join("config/schemas");
    // in messages: config/<file>.toml, as seen from the app
    let shown = PathBuf::from(config_dir.file_name().unwrap_or_default());
    let mut inputs = Vec::new();
    let mut errors = Vec::new();

    let mut schemas = BTreeMap::new();
    for (name, path) in toml_files(&schema_dir)? {
        inputs.push(path.clone());
        match read_toml(&path, &path).and_then(|t| Schema::from_table(&t).map_err(|e| vec![format!("{}: {e}", path.display())])) {
            Ok(schema) => {
                schemas.insert(name, schema);
            }
            Err(e) => errors.extend(e),
        }
    }

    let mut configs = BTreeMap::new();
    for (name, path) in toml_files(config_dir)? {
        inputs.push(path.clone());
        let display = shown.join(format!("{name}.toml"));
        if !schemas.contains_key(&name) {
            let known: Vec<String> = schemas.keys().map(|k| format!("{k}.toml")).collect();
            errors.push(format!("{}: unknown configuration file (known: {})", display.display(), known.join(", ")));
            continue;
        }
        match read_toml(&path, &display) {
            Ok(table) => {
                configs.insert(name, table);
            }
            Err(e) => errors.extend(e),
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    let mut files = BTreeMap::new();
    for (name, schema) in schemas {
        let empty = Table::new();
        match schema.validate(configs.get(&name).unwrap_or(&empty), &library) {
            Ok(values) => {
                files.insert(name, File { schema, values });
            }
            Err(list) => errors.extend(list.into_iter().map(|e| format!("{}: {e}", shown.join(format!("{name}.toml")).display()))),
        }
    }
    if errors.is_empty() { Ok(Config { files, inputs }) } else { Err(errors) }
}

impl Config {
    fn text(&self, file: &str, key: &str) -> &str {
        match self.files.get(file).and_then(|f| f.values.get(key)) {
            Some(Value::String(s)) => s,
            _ => "",
        }
    }

    fn list(&self, file: &str, key: &str) -> Vec<&str> {
        match self.files.get(file).and_then(|f| f.values.get(key)) {
            Some(Value::Array(items)) => items.iter().filter_map(|v| if let Value::String(s) = v { Some(s.as_str()) } else { None }).collect(),
            _ => Vec::new(),
        }
    }

    /// CMake: what the build of the app needs (one `set()` per value; lists as CMake lists).
    pub fn cmake(&self) -> String {
        let quote = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$"));
        let mut out = String::from("# Generated by m3e-config from config/ – do not edit.\n");
        out += &format!("set(M3E_CONFIG_APP_ID {})\n", quote(self.text("app", "id")));
        out += &format!("set(M3E_CONFIG_APP_NAME {})\n", quote(self.text("app", "name")));
        out += &format!("set(M3E_CONFIG_APP_VERSION {})\n", quote(self.text("app", "version")));
        out += &format!("set(M3E_CONFIG_APP_VERSION_CODE {})\n", version_code(self.text("app", "version")));
        out += &format!("set(M3E_CONFIG_PARTS {})\n", quote(&self.list("parts", "parts").join(";")));
        out += &format!("set(M3E_CONFIG_ICONS {})\n", quote(&self.list("icons", "icons").join(";")));
        out
    }

    /// Rust: one constant per key of the file `name` (`extra_small` → `EXTRA_SMALL`), documented with the
    /// schema's English text. Keys without value and without default become `Option`.
    pub fn rust(&self, name: &str) -> String {
        let Some(file) = self.files.get(name) else { return String::new() };
        let mut out = format!("// Generated by m3e-config from config/{name}.toml – do not edit.\n");
        for key in &file.schema.keys {
            let value = file.values.get(&key.name);
            let (ty, literal) = rust_value(&key.kind, value);
            let (ty, literal) = if key.required || key.default.is_some() {
                (ty, literal)
            } else {
                (format!("Option<{ty}>"), value.map_or("None".to_string(), |_| format!("Some({literal})")))
            };
            out += &format!("/// {}\npub const {}: {ty} = {literal};\n", key.doc_en, key.name.to_uppercase());
        }
        out
    }
}

/// Android's version code (a growing number) from major.minor.patch: major·10000 + minor·100 + patch
/// (minor and patch below 100).
pub fn version_code(version: &str) -> u64 {
    let parts: Vec<u64> = version.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    let part = |i: usize| parts.get(i).copied().unwrap_or(0).min(99);
    parts.first().copied().unwrap_or(0) * 10_000 + part(1) * 100 + part(2)
}

fn rust_value(kind: &Kind, value: Option<&Value>) -> (String, String) {
    match kind {
        Kind::String | Kind::Enum(_) => ("&str".into(), format!("{:?}", if let Some(Value::String(s)) = value { s.as_str() } else { "" })),
        Kind::Integer => ("i64".into(), if let Some(Value::Integer(i)) = value { i.to_string() } else { "0".into() }),
        Kind::Float => (
            "f64".into(),
            match value {
                Some(Value::Float(f)) => format!("{f:?}"),
                Some(Value::Integer(i)) => format!("{i}.0"),
                _ => "0.0".into(),
            },
        ),
        Kind::Boolean => ("bool".into(), if let Some(Value::Boolean(b)) = value { b.to_string() } else { "false".into() }),
        Kind::List(item) => {
            let items: Vec<String> = match value {
                Some(Value::Array(items)) => items.iter().map(|v| rust_value(item, Some(v)).1).collect(),
                _ => Vec::new(),
            };
            (format!("&[{}]", rust_value(item, None).0), format!("&[{}]", items.join(", ")))
        }
    }
}

/// All `*.toml` below `dir`, with their names relative to `dir` and without `.toml` (`theme/shape`).
fn toml_files(dir: &Path) -> Result<Vec<(String, PathBuf)>, Vec<String>> {
    fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) -> Result<(), Vec<String>> {
        let entries = fs::read_dir(dir).map_err(|e| vec![format!("{}: {e}", dir.display())])?;
        for path in entries.filter_map(Result::ok).map(|e| e.path()) {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if path.is_dir() {
                walk(&path, &format!("{prefix}{name}/"), out)?;
            } else if let Some(stem) = name.strip_suffix(".toml") {
                out.push((format!("{prefix}{stem}"), path));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, "", &mut out)?;
    out.sort();
    Ok(out)
}

/// Reads a TOML file; mistakes are reported under the name `shown`.
fn read_toml(path: &Path, shown: &Path) -> Result<Table, Vec<String>> {
    let text = fs::read_to_string(path).map_err(|e| vec![format!("{}: {e}", shown.display())])?;
    toml::parse(&text).map_err(|e| vec![format!("{}: {e}", shown.display())])
}

/// Writes only when the contents change, so that an unchanged configuration rebuilds nothing.
pub fn write_if_changed(path: &Path, contents: &str) -> Result<(), String> {
    if fs::read_to_string(path).is_ok_and(|old| old == contents) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(path, contents).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    #[test]
    fn example_matches_schemas() {
        let config = load(&library_dir().join("config/example"), &library_dir()).unwrap_or_else(|e| panic!("{}", e.join("\n")));
        assert!(config.files.contains_key("theme/shape"));
        assert!(config.cmake().contains("set(M3E_CONFIG_APP_ID \"org.example.Example\")"));
    }

    #[test]
    fn android_version_code() {
        assert_eq!(version_code("1.0.0"), 10_000);
        assert_eq!(version_code("2.13.7"), 21_307);
    }

    #[test]
    fn rust_constants() {
        let config = load(&library_dir().join("config/example"), &library_dir()).unwrap();
        let code = config.rust("theme/shape");
        assert!(code.contains("pub const AUTOMATIC: bool = true;"));
        assert!(code.contains("pub const EDGE: &str = \"large_increased\";"));
        assert!(code.contains("pub const MEDIUM: f64 = 12.0;"));
        assert!(config.rust("parts").contains("pub const PARTS: &[&str] = &[\"window\"];"));
    }
}
