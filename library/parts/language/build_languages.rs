//! Build step of the languages (called by library/native/build.rs, only with the feature "language"):
//! reads the languages (`language/languages/<tag>.txt`: name, writing direction) and the texts of the
//! selected parts and of the app (`M3E_LANGUAGES` = `prefix=dir|prefix=dir…`) and writes everything as a
//! table to `OUT_DIR/languages.rs`.
//!
//! Strict, so that no language goes into the program incomplete: every text directory has exactly one file
//! per language, every file exactly the keys of the English one, every key starts with `<prefix>.`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{env, fs};

type Texts = BTreeMap<String, String>;

pub fn run(part_dir: &Path) {
    println!("cargo:rerun-if-env-changed=M3E_LANGUAGES");
    let languages = read_dir(&part_dir.join("languages"));
    for (tag, entries) in &languages {
        if !entries.contains_key("@name") {
            panic!("M3E: language/languages/{tag}.txt has no @name");
        }
    }
    if !languages.contains_key("en") {
        panic!("M3E: language/languages/en.txt is missing (English is the fallback language)");
    }

    let mut texts: BTreeMap<String, Texts> = languages.keys().map(|t| (t.clone(), Texts::new())).collect();
    let wanted = env::var("M3E_LANGUAGES").unwrap_or_default();
    for item in wanted.split('|').filter(|s| !s.is_empty()) {
        let (prefix, dir) = item.split_once('=').unwrap_or_else(|| panic!("M3E: M3E_LANGUAGES entry \"{item}\" has no \"=\""));
        let files = read_dir(Path::new(dir));
        check_folder(prefix, dir, &files, &languages);
        for (tag, entries) in files {
            let target = texts.get_mut(&tag).expect("checked above");
            for (key, value) in entries {
                if target.insert(key.clone(), value).is_some() {
                    panic!("M3E: key \"{key}\" exists twice");
                }
            }
        }
    }

    let mut code = String::from("/// All languages, sorted by tag.\nstatic LANGUAGES: &[Language] = &[\n");
    for (tag, entries) in &languages {
        let rtl = entries.get("@rtl").is_some_and(|v| v == "true");
        code += &format!("    Language {{ tag: {tag:?}, name: {:?}, rtl: {rtl}, texts: &[\n", entries["@name"]);
        for (key, value) in &texts[tag] {
            code += &format!("        ({key:?}, {value:?}),\n");
        }
        code += "    ] },\n";
    }
    code += "];\n";
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR missing")).join("languages.rs");
    fs::write(out, code).expect("cannot write languages.rs");
}

/// A text directory: one file per language, the same keys everywhere, all starting with `<prefix>.`.
fn check_folder(prefix: &str, dir: &str, files: &BTreeMap<String, Texts>, languages: &BTreeMap<String, Texts>) {
    for tag in languages.keys() {
        if !files.contains_key(tag) {
            panic!("M3E: {dir}/{tag}.txt is missing");
        }
    }
    for tag in files.keys() {
        if !languages.contains_key(tag) {
            panic!("M3E: {dir}/{tag}.txt – there is no language \"{tag}\" (language/languages)");
        }
    }
    let english: Vec<&String> = files["en"].keys().collect();
    for key in &english {
        if !key.starts_with(&format!("{prefix}.")) {
            panic!("M3E: {dir}/en.txt: key \"{key}\" must start with \"{prefix}.\"");
        }
    }
    for (tag, entries) in files {
        let keys: Vec<&String> = entries.keys().collect();
        if keys != english {
            panic!("M3E: {dir}/{tag}.txt does not have the same keys as en.txt");
        }
        if let Some((key, _)) = entries.iter().find(|(_, v)| v.is_empty()) {
            panic!("M3E: {dir}/{tag}.txt: \"{key}\" is empty");
        }
    }
}

/// All `<tag>.txt` of a directory: lines `key = value` (empty lines and `#` are skipped).
fn read_dir(dir: &Path) -> BTreeMap<String, Texts> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let entries = fs::read_dir(dir).unwrap_or_else(|_| panic!("M3E: language directory {} is missing", dir.display()));
    let mut out = BTreeMap::new();
    for path in entries.filter_map(Result::ok).map(|e| e.path()) {
        if path.extension().is_some_and(|e| e == "txt") {
            let tag = path.file_stem().and_then(|s| s.to_str()).expect("file name").to_string();
            out.insert(tag, read_file(&path));
        }
    }
    out
}

fn read_file(path: &PathBuf) -> Texts {
    println!("cargo:rerun-if-changed={}", path.display());
    let text = fs::read_to_string(path).unwrap_or_else(|_| panic!("M3E: cannot read {} (UTF-8?)", path.display()));
    let mut out = Texts::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').unwrap_or_else(|| panic!("M3E: {}:{}: \"=\" is missing", path.display(), n + 1));
        if out.insert(key.trim().to_string(), value.trim().to_string()).is_some() {
            panic!("M3E: {}:{}: \"{}\" exists twice", path.display(), n + 1, key.trim());
        }
    }
    out
}
