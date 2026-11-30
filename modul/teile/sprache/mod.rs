//! Sprache: 80 Sprachen. Jeder Teil und die App bringen ihre Texte selbst mit (`sprachen/<tag>.txt`,
//! Schlüssel `<teil>.…` bzw. `app.…`); ins Programm kommen nur die Texte der gewählten Teile
//! (build_languages.rs). Hier wird die Sprache gewählt (nach den Sprachen des Systems) und zu einem
//! Schlüssel der Text gesucht; Qt holt ihn über `qsTr("schlüssel")`.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Eine Sprache: Kennung (z. B. `de`, `pt-BR`), eigener Name, rechts → links, Texte (sortiert nach Schlüssel).
pub struct Language {
    pub tag: &'static str,
    pub name: &'static str,
    pub rtl: bool,
    pub texts: &'static [(&'static str, &'static str)],
}

include!(concat!(env!("OUT_DIR"), "/languages.rs"));

/// Rückfallsprache.
const FALLBACK: &str = "en";

/// Gewählte Sprache (Index in `LANGUAGES`); `usize::MAX` = noch keine, dann gilt die Rückfallsprache.
static CURRENT: AtomicUsize = AtomicUsize::new(usize::MAX);

pub fn languages() -> &'static [Language] {
    LANGUAGES
}

fn index_of(tag: &str) -> Option<usize> {
    LANGUAGES.binary_search_by(|l| l.tag.cmp(tag)).ok()
}

pub fn current() -> &'static Language {
    let i = CURRENT.load(Ordering::Relaxed);
    LANGUAGES.get(i).unwrap_or_else(|| &LANGUAGES[index_of(FALLBACK).expect("Englisch fehlt")])
}

/// Sprache setzen; false, wenn es sie nicht gibt.
pub fn select(tag: &str) -> bool {
    index_of(tag).map(|i| CURRENT.store(i, Ordering::Relaxed)).is_some()
}

/// Text zu einem Schlüssel in der gewählten Sprache, sonst auf Englisch.
pub fn text(key: &str) -> Option<&'static str> {
    let find = |l: &'static Language| l.texts.binary_search_by(|(k, _)| k.cmp(&key)).ok().map(|i| l.texts[i].1);
    find(current()).or_else(|| index_of(FALLBACK).and_then(|i| find(&LANGUAGES[i])))
}

/// Erste passende Sprache zu den Sprachen des Systems (in ihrer Reihenfolge, z. B. `de-DE`, `zh-Hant-TW`);
/// keine passt: Englisch.
pub fn choose(system: &[&str]) -> &'static str {
    system.iter().find_map(|s| matching(s)).unwrap_or(FALLBACK)
}

/// Unsere Sprache zu einer Systemsprache (BCP 47 oder `de_DE`).
fn matching(system: &str) -> Option<&'static str> {
    let parts: Vec<String> = system.replace('_', "-").split('-').map(str::to_string).collect();
    let language = parts.first()?.to_lowercase();
    let script = parts.iter().skip(1).find(|p| p.len() == 4).map(|p| p.to_lowercase());
    let region = parts.iter().skip(1).find(|p| p.len() == 2 || (p.len() == 3 && p.chars().all(|c| c.is_ascii_digit())));
    let region = region.map(|r| r.to_uppercase());
    let region = region.as_deref();
    let tag = match language.as_str() {
        "zh" => match (script.as_deref(), region) {
            (_, Some("HK" | "MO")) => "zh-HK",
            (Some("hant"), _) | (_, Some("TW")) => "zh-TW",
            _ => "zh-CN",
        },
        "sr" if script.as_deref() == Some("latn") => "sr-Latn",
        "pt" if region == Some("PT") => "pt-PT",
        "pt" => "pt-BR",
        "es" if region.is_some_and(|r| r != "ES") => "es-419",
        "fr" if region == Some("CA") => "fr-CA",
        // alte bzw. andere Kennungen derselben Sprache
        "iw" => "he",
        "in" => "id",
        "no" | "nn" => "nb",
        "fil" => "tl",
        other => other,
    };
    index_of(tag).map(|i| LANGUAGES[i].tag)
}

// ── C-Schnittstelle ──

/// Sprache nach den Sprachen des Systems wählen (UTF-8, eine je Zeile, wichtigste zuerst).
///
/// # Safety
/// `list` zeigt auf `len` Bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_language_choose(list: *const u8, len: usize) {
    let list = unsafe { std::str::from_utf8(std::slice::from_raw_parts(list, len)) }.unwrap_or("");
    let system: Vec<&str> = list.lines().collect();
    select(choose(&system));
}

/// Text zu einem Schlüssel (UTF-8, fester Speicher, Länge nach `out_len`); null, wenn es ihn nicht gibt.
///
/// # Safety
/// `key` zeigt auf `len` Bytes; `out_len` ist gültig.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_language_text(key: *const u8, len: usize, out_len: *mut usize) -> *const u8 {
    let key = unsafe { std::str::from_utf8(std::slice::from_raw_parts(key, len)) }.unwrap_or("");
    match text(key) {
        Some(t) => {
            unsafe { *out_len = t.len() };
            t.as_ptr()
        }
        None => {
            unsafe { *out_len = 0 };
            std::ptr::null()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_language_rtl() -> bool {
    current().rtl
}

/// Kennung der gewählten Sprache (UTF-8, fester Speicher, Länge nach `out_len`).
///
/// # Safety
/// `out_len` ist gültig.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_language_tag(out_len: *mut usize) -> *const u8 {
    let tag = current().tag;
    unsafe { *out_len = tag.len() };
    tag.as_ptr()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn achtzig_sprachen() {
        assert_eq!(LANGUAGES.len(), 80);
        assert!(LANGUAGES.windows(2).all(|w| w[0].tag < w[1].tag));
        let rtl: Vec<&str> = LANGUAGES.iter().filter(|l| l.rtl).map(|l| l.tag).collect();
        assert_eq!(rtl, ["ar", "fa", "he", "ur"]);
    }

    #[test]
    fn systemsprache_waehlen() {
        assert_eq!(choose(&["de-DE", "en-US"]), "de");
        assert_eq!(choose(&["de_AT.UTF-8"]), "de");
        assert_eq!(choose(&["xx-XX", "fr-CA"]), "fr-CA");
        assert_eq!(choose(&["fr-BE"]), "fr");
        assert_eq!(choose(&["zh-Hans-CN"]), "zh-CN");
        assert_eq!(choose(&["zh-Hant-TW"]), "zh-TW");
        assert_eq!(choose(&["zh-Hant-HK"]), "zh-HK");
        assert_eq!(choose(&["sr-Latn-RS"]), "sr-Latn");
        assert_eq!(choose(&["sr-Cyrl-RS"]), "sr");
        assert_eq!(choose(&["pt"]), "pt-BR");
        assert_eq!(choose(&["pt-PT"]), "pt-PT");
        assert_eq!(choose(&["es-MX"]), "es-419");
        assert_eq!(choose(&["es-ES"]), "es");
        assert_eq!(choose(&["nn-NO"]), "nb");
        assert_eq!(choose(&["fil-PH"]), "tl");
        assert_eq!(choose(&["xx"]), "en");
        assert_eq!(choose(&[]), "en");
    }

    #[test]
    fn rueckfall_englisch() {
        assert!(select("de"));
        assert!(!select("xx"));
        assert_eq!(current().tag, "de");
        assert_eq!(text("gibt.es.nicht"), None);
    }
}
