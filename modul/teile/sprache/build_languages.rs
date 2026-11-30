//! Bauschritt der Sprachen (aufgerufen von modul/native/build.rs, nur mit dem Feature „sprache“):
//! liest die Sprachen (`sprache/sprachen/<tag>.txt`: Name, Schreibrichtung) und die Texte der gewählten
//! Teile und der App (`M3E_LANGUAGES` = `präfix=ordner|präfix=ordner…`) und schreibt alles als Tabelle nach
//! `OUT_DIR/languages.rs`.
//!
//! Streng, damit keine Sprache unvollständig ins Programm kommt: Jeder Textordner hat genau eine Datei je
//! Sprache, jede Datei genau die Schlüssel der englischen, jeder Schlüssel beginnt mit `<präfix>.`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{env, fs};

type Texts = BTreeMap<String, String>;

pub fn run(part_dir: &Path) {
    println!("cargo:rerun-if-env-changed=M3E_LANGUAGES");
    let languages = read_dir(&part_dir.join("sprachen"));
    for (tag, entries) in &languages {
        if !entries.contains_key("@name") {
            panic!("M3E: sprache/sprachen/{tag}.txt hat keinen @name");
        }
    }
    if !languages.contains_key("en") {
        panic!("M3E: sprache/sprachen/en.txt fehlt (Englisch ist die Rückfallsprache)");
    }

    let mut texts: BTreeMap<String, Texts> = languages.keys().map(|t| (t.clone(), Texts::new())).collect();
    let wanted = env::var("M3E_LANGUAGES").unwrap_or_default();
    for item in wanted.split('|').filter(|s| !s.is_empty()) {
        let (prefix, dir) = item.split_once('=').unwrap_or_else(|| panic!("M3E: M3E_LANGUAGES-Eintrag „{item}“ ohne „=“"));
        let files = read_dir(Path::new(dir));
        check_folder(prefix, dir, &files, &languages);
        for (tag, entries) in files {
            let target = texts.get_mut(&tag).expect("geprüft");
            for (key, value) in entries {
                if target.insert(key.clone(), value).is_some() {
                    panic!("M3E: Schlüssel „{key}“ gibt es doppelt");
                }
            }
        }
    }

    let mut code = String::from("/// Alle Sprachen, sortiert nach Kennung.\nstatic LANGUAGES: &[Language] = &[\n");
    for (tag, entries) in &languages {
        let rtl = entries.get("@rtl").is_some_and(|v| v == "true");
        code += &format!("    Language {{ tag: {tag:?}, name: {:?}, rtl: {rtl}, texts: &[\n", entries["@name"]);
        for (key, value) in &texts[tag] {
            code += &format!("        ({key:?}, {value:?}),\n");
        }
        code += "    ] },\n";
    }
    code += "];\n";
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR fehlt")).join("languages.rs");
    fs::write(out, code).expect("languages.rs nicht schreibbar");
}

/// Ein Textordner: eine Datei je Sprache, überall dieselben Schlüssel, alle mit `<präfix>.` vorn.
fn check_folder(prefix: &str, dir: &str, files: &BTreeMap<String, Texts>, languages: &BTreeMap<String, Texts>) {
    for tag in languages.keys() {
        if !files.contains_key(tag) {
            panic!("M3E: {dir}/{tag}.txt fehlt");
        }
    }
    for tag in files.keys() {
        if !languages.contains_key(tag) {
            panic!("M3E: {dir}/{tag}.txt – Sprache „{tag}“ gibt es nicht (sprache/sprachen)");
        }
    }
    let english: Vec<&String> = files["en"].keys().collect();
    for key in &english {
        if !key.starts_with(&format!("{prefix}.")) {
            panic!("M3E: {dir}/en.txt: Schlüssel „{key}“ muss mit „{prefix}.“ beginnen");
        }
    }
    for (tag, entries) in files {
        let keys: Vec<&String> = entries.keys().collect();
        if keys != english {
            panic!("M3E: {dir}/{tag}.txt hat nicht dieselben Schlüssel wie en.txt");
        }
        if let Some((key, _)) = entries.iter().find(|(_, v)| v.is_empty()) {
            panic!("M3E: {dir}/{tag}.txt: „{key}“ ist leer");
        }
    }
}

/// Alle `<tag>.txt` eines Ordners: Zeilen `schlüssel = wert` (leere Zeilen und `#` werden übergangen).
fn read_dir(dir: &Path) -> BTreeMap<String, Texts> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let entries = fs::read_dir(dir).unwrap_or_else(|_| panic!("M3E: Sprachordner {} fehlt", dir.display()));
    let mut out = BTreeMap::new();
    for path in entries.filter_map(Result::ok).map(|e| e.path()) {
        if path.extension().is_some_and(|e| e == "txt") {
            let tag = path.file_stem().and_then(|s| s.to_str()).expect("Dateiname").to_string();
            out.insert(tag, read_file(&path));
        }
    }
    out
}

fn read_file(path: &PathBuf) -> Texts {
    println!("cargo:rerun-if-changed={}", path.display());
    let text = fs::read_to_string(path).unwrap_or_else(|_| panic!("M3E: {} nicht lesbar (UTF-8?)", path.display()));
    let mut out = Texts::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').unwrap_or_else(|| panic!("M3E: {}:{}: „=“ fehlt", path.display(), n + 1));
        if out.insert(key.trim().to_string(), value.trim().to_string()).is_some() {
            panic!("M3E: {}:{}: „{}“ doppelt", path.display(), n + 1, key.trim());
        }
    }
    out
}
