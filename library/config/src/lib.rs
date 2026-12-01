//! m3e-config: reads the configuration of an app (`app/config/**/*.toml`) and checks it against the schemas
//! of the library (`library/config/schemas/**/*.toml`). Used in two places, so both see exactly the same:
//!
//! * the program `m3e-config`, while CMake configures the app → `config.cmake` (parts, icons, app details)
//! * the build script of the library (`library/native/build.rs`) → Rust constants for every configuration
//!   file (`OUT_DIR/config/<name>.rs`), which the parts include
//!
//! Every mistake is reported with file and line or key, all at once.

pub mod icon;
pub mod schema;
pub mod toml;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use schema::{Checks, Kind, Schema};
use toml::{Table, Value};

/// What the library offers (its parts and icons) and where the app is (for its own files).
pub struct Library {
    parts: Vec<String>,
    icons_dir: PathBuf,
    app_dir: PathBuf,
    /// Text keys of the app's and the parts' languages (from their English files).
    texts: Vec<String>,
}

impl Library {
    /// The parts are the features of library/native/Cargo.toml, the icons the SVGs of the part "icons".
    pub fn read(library_dir: &Path, app_dir: &Path) -> Result<Library, Vec<String>> {
        let path = library_dir.join("native/Cargo.toml");
        let table = read_toml(&path, &path)?;
        match table.get("features") {
            Some(Value::Table(features)) => {
                let mut texts = text_keys(&app_dir.join("languages/en.txt"));
                if let Ok(entries) = fs::read_dir(library_dir.join("parts")) {
                    for entry in entries.filter_map(Result::ok) {
                        texts.extend(text_keys(&entry.path().join("languages/en.txt")));
                    }
                }
                texts.sort();
                Ok(Library {
                    parts: features.keys().cloned().collect(),
                    icons_dir: library_dir.join("parts/icons/svg"),
                    app_dir: app_dir.to_path_buf(),
                    texts,
                })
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

    fn is_svg(&self, path: &str) -> bool {
        path.ends_with(".svg") && self.app_dir.join(path).is_file()
    }

    fn is_text(&self, key: &str) -> bool {
        self.texts.binary_search_by(|k| k.as_str().cmp(key)).is_ok()
    }

    fn parts(&self) -> Vec<String> {
        self.parts.clone()
    }

    fn texts(&self) -> Vec<String> {
        self.texts.clone()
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

/// The keys of a language file (`key = text` per line; `#` comments).
fn text_keys(path: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(path) else { return Vec::new() };
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim().to_string()))
        .collect()
}

/// A file the build needs, generated from the configuration (path relative to the output directory).
pub struct Generated {
    pub path: PathBuf,
    pub contents: String,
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
    // the app's folder: the configuration lives in <app>/config
    let app_dir = config_dir.parent().unwrap_or(config_dir);
    let library = Library::read(library_dir, app_dir)?;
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

    /// Every icon the configuration names: `icons.toml` and every field checked as an icon in the other files
    /// (e.g. the buttons of `title_bar.toml`) – so an icon is registered by using it.
    pub fn icons(&self) -> Vec<String> {
        fn collect(keys: &[schema::Key], values: &Table, out: &mut Vec<String>) {
            for key in keys {
                match (&key.kind, values.get(&key.name)) {
                    (_, Some(Value::String(s))) if key.check == Some(schema::Check::Icon) => out.push(s.clone()),
                    (schema::Kind::List(_), Some(Value::Array(items))) if key.check == Some(schema::Check::Icon) => {
                        out.extend(items.iter().filter_map(|v| if let Value::String(s) = v { Some(s.clone()) } else { None }))
                    }
                    (schema::Kind::Tables(t), Some(Value::Array(items))) => {
                        for item in items {
                            if let Value::Table(item) = item {
                                collect(&t.fields.keys, item, out);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        for file in self.files.values() {
            collect(&file.schema.keys, &file.values, &mut out);
        }
        let mut seen = std::collections::BTreeSet::new();
        out.retain(|i| seen.insert(i.clone()));
        out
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
        out += &format!("set(M3E_CONFIG_ICONS {})\n", quote(&self.icons().join(";")));
        let has_icon = !self.text("app", "icon").is_empty() || !self.text("app", "icon_foreground").is_empty();
        out += &format!("set(M3E_CONFIG_APP_HAS_ICON {})\n", if has_icon { "ON" } else { "OFF" });
        out
    }

    /// Files for the platforms, made from the configuration: the round desktop icon (`icon/desktop.svg`) and
    /// the Android package's manifest, styles and icon resources (`android/…`, from library/android).
    pub fn platform_files(&self, app_dir: &Path, library_dir: &Path) -> Result<Vec<Generated>, Vec<String>> {
        let mut out = Vec::new();
        let read_svg = |key: &str| -> Result<Option<icon::Icon>, String> {
            let file = self.text("app", key);
            if file.is_empty() {
                return Ok(None);
            }
            let text = fs::read_to_string(app_dir.join(file)).map_err(|e| format!("config/app.toml: {key}: {file}: {e}"))?;
            icon::parse(&text).map(Some).map_err(|e| format!("config/app.toml: {key}: {file}: {e}"))
        };
        let (full, foreground, monochrome) = match (read_svg("icon"), read_svg("icon_foreground"), read_svg("icon_monochrome")) {
            (Ok(a), Ok(b), Ok(c)) => (a, b, c),
            (a, b, c) => return Err([a.err(), b.err(), c.err()].into_iter().flatten().collect()),
        };
        let background = self.text("app", "icon_background");
        let has_background = !background.is_empty();

        // desktop: round icon (foreground on a circle in the background color), else the full icon cut to the circle
        let desktop = match (&foreground, has_background, &full) {
            (Some(fg), true, _) => Some(icon::round(fg, background)),
            (_, _, Some(full)) => Some(icon::round(full, "none")),
            _ => None,
        };
        if let Some(svg) = desktop {
            out.push(Generated { path: "icon/desktop.svg".into(), contents: svg });
        }

        // Android: adaptive icon (foreground on the background color, monochrome layer), start screen icon
        let template = |name: &str| fs::read_to_string(library_dir.join("android").join(name)).map_err(|e| vec![format!("library/android/{name}: {e}")]);
        let adaptive_foreground = foreground.as_ref().or(full.as_ref());
        let mut icon_attributes = String::new();
        let mut splash = String::new();
        if let Some(fg) = adaptive_foreground {
            out.push(Generated { path: "android/res/drawable/m3e_icon_foreground.xml".into(), contents: icon::vector_drawable(fg, 108) });
            let background_color = if has_background { background } else { "#FFFFFF" };
            out.push(Generated {
                path: "android/res/values/m3e_icon.xml".into(),
                contents: format!(
                    "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generated by m3e-config from config/app.toml – do not edit. -->\n<resources>\n    <color name=\"m3e_icon_background\">{background_color}</color>\n</resources>\n"
                ),
            });
            let mono = match &monochrome {
                Some(m) => {
                    out.push(Generated { path: "android/res/drawable/m3e_icon_monochrome.xml".into(), contents: icon::vector_drawable(m, 108) });
                    "\n    <monochrome android:drawable=\"@drawable/m3e_icon_monochrome\" />"
                }
                None => "",
            };
            let adaptive = format!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generated by m3e-config from config/app.toml – do not edit. -->\n<adaptive-icon xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <background android:drawable=\"@color/m3e_icon_background\" />\n    <foreground android:drawable=\"@drawable/m3e_icon_foreground\" />{mono}\n</adaptive-icon>\n"
            );
            out.push(Generated { path: "android/res/mipmap-anydpi-v26/ic_launcher.xml".into(), contents: adaptive.clone() });
            out.push(Generated { path: "android/res/mipmap-anydpi-v26/ic_launcher_round.xml".into(), contents: adaptive });
            icon_attributes = "android:icon=\"@mipmap/ic_launcher\"\n        android:roundIcon=\"@mipmap/ic_launcher_round\"".into();
            splash = "<item name=\"android:windowSplashScreenAnimatedIcon\">@drawable/m3e_icon_foreground</item>\n        <item name=\"android:windowSplashScreenIconBackgroundColor\">@color/m3e_icon_background</item>".into();
        }
        out.push(Generated { path: "android/AndroidManifest.xml".into(), contents: template("AndroidManifest.xml")?.replace("@M3E_ICON_ATTRIBUTES@", &icon_attributes) });
        for styles in ["res/values/styles.xml", "res/values-night/styles.xml"] {
            out.push(Generated { path: format!("android/{styles}").into(), contents: template(styles)?.replace("@M3E_SPLASH_ICON@", &splash) });
        }
        Ok(out)
    }

    /// Rust: one constant per key of the file `name` (`extra_small` → `EXTRA_SMALL`), documented with the
    /// schema's English text. Keys without value and without default become `Option`.
    pub fn rust(&self, name: &str) -> String {
        let Some(file) = self.files.get(name) else { return String::new() };
        let mut out = format!("// Generated by m3e-config from config/{name}.toml – do not edit.\n");
        for key in &file.schema.keys {
            if let Kind::Tables(t) = &key.kind {
                out += &rust_struct(&key.name, key, t);
            }
        }
        for key in &file.schema.keys {
            let value = file.values.get(&key.name);
            let (ty, literal) = rust_value(&key.name, &key.kind, value);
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

/// Name of the Rust struct of a `tables` key: `button` → `Button`.
fn struct_name(key: &str) -> String {
    key.split('_').map(|w| w[..1].to_uppercase() + &w[1..]).collect()
}

/// A field of a table is optional in Rust when it may be missing (not required, no default).
fn optional(key: &schema::Key) -> bool {
    !key.required && key.default.is_none()
}

/// The struct of a `tables` key: one field per field of the tables.
fn rust_struct(name: &str, key: &schema::Key, tables: &schema::Tables) -> String {
    let mut out = format!("/// One item of `{name}`: {}\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct {} {{\n", key.doc_en, struct_name(name));
    for f in &tables.fields.keys {
        // in a struct, references need their lifetime: the values are constants
        let ty = rust_value(&f.name, &f.kind, None).0.replace('&', "&'static ");
        let ty = if optional(f) { format!("Option<{ty}>") } else { ty };
        out += &format!("    /// {}\n    pub {}: {ty},\n", f.doc_en, f.name);
    }
    out + "}\n"
}

fn rust_value(name: &str, kind: &Kind, value: Option<&Value>) -> (String, String) {
    match kind {
        Kind::Tables(t) => {
            let items: Vec<String> = match value {
                Some(Value::Array(items)) => items
                    .iter()
                    .filter_map(|v| if let Value::Table(item) = v { Some(item) } else { None })
                    .map(|item| {
                        let fields: Vec<String> = t
                            .fields
                            .keys
                            .iter()
                            .map(|f| {
                                let v = item.get(&f.name);
                                let literal = rust_value(&f.name, &f.kind, v).1;
                                let literal = if optional(f) { v.map_or("None".into(), |_| format!("Some({literal})")) } else { literal };
                                format!("{}: {literal}", f.name)
                            })
                            .collect();
                        format!("{} {{ {} }}", struct_name(name), fields.join(", "))
                    })
                    .collect(),
                _ => Vec::new(),
            };
            (format!("&[{}]", struct_name(name)), format!("&[{}]", items.join(", ")))
        }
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
                Some(Value::Array(items)) => items.iter().map(|v| rust_value(name, item, Some(v)).1).collect(),
                _ => Vec::new(),
            };
            (format!("&[{}]", rust_value(name, item, None).0), format!("&[{}]", items.join(", ")))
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
        let config = load(&library_dir().join("config/example/config"), &library_dir()).unwrap_or_else(|e| panic!("{}", e.join("\n")));
        assert!(config.files.contains_key("theme/shape"));
        assert!(config.cmake().contains("set(M3E_CONFIG_APP_ID \"org.example.Example\")"));
    }

    #[test]
    fn platform_files_from_example() {
        let app = library_dir().join("config/example");
        let config = load(&app.join("config"), &library_dir()).unwrap();
        let files = config.platform_files(&app, &library_dir()).unwrap();
        let get = |p: &str| files.iter().find(|f| f.path == Path::new(p)).map(|f| f.contents.clone()).unwrap_or_else(|| panic!("{p} missing"));
        assert!(get("icon/desktop.svg").contains("<circle cx=\"54\" cy=\"54\" r=\"36\" fill=\"#255A5A\"/>"));
        assert!(get("android/AndroidManifest.xml").contains("android:icon=\"@mipmap/ic_launcher\""));
        assert!(!get("android/AndroidManifest.xml").contains("@M3E_ICON_ATTRIBUTES@"));
        assert!(!get("android/res/values/styles.xml").contains("@M3E_SPLASH_ICON@"));
        assert!(get("android/res/values-night/styles.xml").contains("@drawable/m3e_icon_foreground"));
        assert!(get("android/res/mipmap-anydpi-v26/ic_launcher.xml").contains("m3e_icon_monochrome"));
        assert!(get("android/res/drawable/m3e_icon_foreground.xml").contains("android:fillColor=\"#9BD0CF\""));
    }

    #[test]
    fn android_version_code() {
        assert_eq!(version_code("1.0.0"), 10_000);
        assert_eq!(version_code("2.13.7"), 21_307);
    }

    #[test]
    fn rust_constants() {
        let config = load(&library_dir().join("config/example/config"), &library_dir()).unwrap();
        let code = config.rust("theme/shape");
        assert!(code.contains("pub const AUTOMATIC: bool = true;"));
        assert!(code.contains("pub const EDGE: &str = \"large_increased\";"));
        assert!(code.contains("pub const MEDIUM: f64 = 12.0;"));
        assert!(config.rust("parts").contains("pub const PARTS: &[&str] = &[\"window\"];"));
    }
}
