//! Schemas: what may be set in a configuration file, with which values, and what the default is.
//!
//! A schema is itself a TOML file. Every table in it describes one key of the configuration file:
//!
//! ```toml
//! [version]
//! type = "string"            # string | integer | float | boolean | list | enum | tables
//! item = "string"            # for lists: type of the items
//! values = ["a", "b"]        # for enums: the allowed values
//! check = "version"          # extra check: app_id | version | part | icon | color | svg | text
//! min = 0                    # for numbers: smallest and largest allowed value
//! max = 100
//! required = true            # must be set (otherwise `default` applies, or the key stays unset)
//! default = "1.0.0"
//! doc.en = "Version of the app (major.minor.patch)."
//! doc.de = "Version der App (Haupt.Neben.Fehler)."
//! ```
//!
//! Every key needs documentation in English and German – it is the source of the documentation.
//!
//! `tables` is a list of tables (`[[button]]` in the configuration); its keys are described in `fields`
//! like the keys of a file. Rules across the tables: `unique` – no two tables may have the same values in
//! these fields (tables that leave one of them unset are not compared); `limit_by` + `limits` – at most
//! so many tables per value of a field:
//!
//! ```toml
//! [button]
//! type = "tables"
//! unique = ["side", "position"]
//! limit_by = "side"
//! limits.start = 1
//! fields.text.type = "string"
//! …
//! ```

use crate::toml::{Table, Value};

/// Checks that need knowledge from outside the file (which parts and icons exist).
pub trait Checks {
    fn is_part(&self, name: &str) -> bool;
    fn is_icon(&self, name: &str) -> bool;
    /// Is `path` (relative to the app's folder) an SVG file?
    fn is_svg(&self, path: &str) -> bool;
    /// Is `key` a text key in the languages of the app or of a part (e.g. `app.history`)?
    fn is_text(&self, key: &str) -> bool;
    /// All names, for suggestions when a name is misspelled.
    fn parts(&self) -> Vec<String>;
    fn icons(&self) -> Vec<String>;
    fn texts(&self) -> Vec<String>;
}

/// One key of a schema.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub name: String,
    pub kind: Kind,
    pub check: Option<Check>,
    pub required: bool,
    pub default: Option<Value>,
    /// For numbers: allowed range.
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub doc_en: String,
    pub doc_de: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    String,
    Integer,
    Float,
    Boolean,
    List(Box<Kind>),
    Enum(Vec<String>),
    /// A list of tables with their own keys and rules across them.
    Tables(Box<Tables>),
}

/// The keys of the tables of a `tables` key and the rules across them.
#[derive(Debug, Clone, PartialEq)]
pub struct Tables {
    pub fields: Schema,
    pub unique: Vec<String>,
    pub limit_by: Option<String>,
    pub limits: Vec<(String, i64)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Check {
    /// Reverse domain notation, e.g. `de.materialos.Calculator`.
    AppId,
    /// `major.minor.patch`.
    Version,
    /// Name of a part of the library.
    Part,
    /// Name of a Material Symbol.
    Icon,
    /// Opaque color `#RRGGBB`.
    Color,
    /// An SVG file in the app's folder (path relative to it).
    Svg,
    /// A text key of the app's or a part's languages (`app.history`).
    Text,
}

/// A schema: the keys of one configuration file.
#[derive(Debug, Clone, PartialEq)]
pub struct Schema {
    pub keys: Vec<Key>,
}

impl Schema {
    /// Reads a schema from its parsed TOML. Mistakes in the schema itself are errors as well.
    pub fn from_table(table: &Table) -> Result<Schema, String> {
        let mut keys = Vec::new();
        for (name, value) in table {
            let Value::Table(def) = value else {
                return Err(format!("{name}: every key must be a [table]"));
            };
            keys.push(key(name, def)?);
        }
        Ok(Schema { keys })
    }

    /// Checks a configuration file and fills in defaults. All mistakes are reported at once.
    pub fn validate(&self, config: &Table, checks: &dyn Checks) -> Result<Table, Vec<String>> {
        let mut errors = Vec::new();
        let mut out = Table::new();
        for name in config.keys() {
            if !self.keys.iter().any(|k| &k.name == name) {
                let known: Vec<&str> = self.keys.iter().map(|k| k.name.as_str()).collect();
                errors.push(format!("{name}: unknown key (allowed: {})", known.join(", ")));
            }
        }
        for key in &self.keys {
            match config.get(&key.name) {
                Some(value) => match check_value(&key.kind, key.check, value, checks).and_then(|()| check_range(key, value)) {
                    Ok(()) => {
                        let value = match (&key.kind, value) {
                            // tables: with their defaults filled in
                            (Kind::Tables(t), Value::Array(items)) => Value::Array(check_tables(t, items, checks).unwrap_or_default()),
                            _ => value.clone(),
                        };
                        out.insert(key.name.clone(), value);
                    }
                    Err(e) => errors.push(format!("{}: {e}", key.name)),
                },
                None if key.required => errors.push(format!("{}: is required", key.name)),
                None => {
                    if let Some(d) = &key.default {
                        out.insert(key.name.clone(), d.clone());
                    }
                }
            }
        }
        if errors.is_empty() { Ok(out) } else { Err(errors) }
    }
}

fn key(name: &str, def: &Table) -> Result<Key, String> {
    const FIELDS: [&str; 13] =
        ["type", "item", "values", "check", "required", "default", "doc", "min", "max", "fields", "unique", "limit_by", "limits"];
    if let Some(unknown) = def.keys().find(|k| !FIELDS.contains(&k.as_str())) {
        return Err(format!("{name}: unknown schema field '{unknown}'"));
    }
    let text = |field: &str| match def.get(field) {
        Some(Value::String(s)) => Ok(Some(s.clone())),
        None => Ok(None),
        Some(v) => Err(format!("{name}.{field}: must be a string, not {}", v.type_name())),
    };
    let kind_name = text("type")?.ok_or_else(|| format!("{name}: 'type' is missing"))?;
    let kind = match kind_name.as_str() {
        "list" => {
            let item = text("item")?.ok_or_else(|| format!("{name}: lists need 'item'"))?;
            Kind::List(Box::new(simple_kind(&item).ok_or_else(|| format!("{name}.item: unknown type '{item}'"))?))
        }
        "enum" => match def.get("values") {
            Some(Value::Array(values)) if !values.is_empty() => Kind::Enum(
                values
                    .iter()
                    .map(|v| match v {
                        Value::String(s) => Ok(s.clone()),
                        _ => Err(format!("{name}.values: only strings")),
                    })
                    .collect::<Result<_, _>>()?,
            ),
            _ => return Err(format!("{name}: enums need a non-empty 'values' list")),
        },
        "tables" => Kind::Tables(Box::new(tables(name, def)?)),
        other => simple_kind(other).ok_or_else(|| format!("{name}.type: unknown type '{other}'"))?,
    };
    if !matches!(kind, Kind::Tables(_)) {
        if let Some(field) = ["fields", "unique", "limit_by", "limits"].into_iter().find(|f| def.contains_key(*f)) {
            return Err(format!("{name}.{field}: only for tables"));
        }
    }
    let check = match text("check")?.as_deref() {
        None => None,
        Some("app_id") => Some(Check::AppId),
        Some("version") => Some(Check::Version),
        Some("part") => Some(Check::Part),
        Some("icon") => Some(Check::Icon),
        Some("color") => Some(Check::Color),
        Some("svg") => Some(Check::Svg),
        Some("text") => Some(Check::Text),
        Some(other) => return Err(format!("{name}.check: unknown check '{other}'")),
    };
    let required = match def.get("required") {
        None => false,
        Some(Value::Boolean(b)) => *b,
        Some(_) => return Err(format!("{name}.required: must be true or false")),
    };
    let (doc_en, doc_de) = match def.get("doc") {
        Some(Value::Table(doc)) => match (doc.get("en"), doc.get("de")) {
            (Some(Value::String(en)), Some(Value::String(de))) if !en.is_empty() && !de.is_empty() => (en.clone(), de.clone()),
            _ => return Err(format!("{name}: needs doc.en and doc.de")),
        },
        _ => return Err(format!("{name}: needs doc.en and doc.de")),
    };
    let number = |field: &str| match def.get(field) {
        None => Ok(None),
        Some(Value::Integer(i)) => Ok(Some(*i as f64)),
        Some(Value::Float(f)) => Ok(Some(*f)),
        Some(_) => Err(format!("{name}.{field}: must be a number")),
    };
    let (min, max) = (number("min")?, number("max")?);
    if (min.is_some() || max.is_some()) && !matches!(kind, Kind::Integer | Kind::Float) {
        return Err(format!("{name}: min/max only apply to numbers"));
    }
    let default = def.get("default").cloned();
    if required && default.is_some() {
        return Err(format!("{name}: a required key cannot have a default"));
    }
    if let Some(d) = &default {
        struct NoChecks;
        impl Checks for NoChecks {
            fn is_part(&self, _: &str) -> bool {
                true
            }
            fn is_icon(&self, _: &str) -> bool {
                true
            }
            fn is_svg(&self, _: &str) -> bool {
                true
            }
            fn is_text(&self, _: &str) -> bool {
                true
            }
            fn parts(&self) -> Vec<String> {
                Vec::new()
            }
            fn icons(&self) -> Vec<String> {
                Vec::new()
            }
            fn texts(&self) -> Vec<String> {
                Vec::new()
            }
        }
        check_value(&kind, None, d, &NoChecks).map_err(|e| format!("{name}.default: {e}"))?;
    }
    let key = Key { name: name.to_string(), kind, check, required, default, min, max, doc_en, doc_de };
    if let Some(d) = &key.default {
        check_range(&key, d).map_err(|e| format!("{name}.default: {e}"))?;
    }
    Ok(key)
}

/// The description of a `tables` key: its fields and the rules across the tables.
fn tables(name: &str, def: &Table) -> Result<Tables, String> {
    let fields = match def.get("fields") {
        Some(Value::Table(f)) if !f.is_empty() => Schema::from_table(f).map_err(|e| format!("{name}.fields.{e}"))?,
        _ => return Err(format!("{name}: tables need 'fields'")),
    };
    let field_name = |v: &Value, what: &str| -> Result<String, String> {
        match v {
            Value::String(f) if fields.keys.iter().any(|k| &k.name == f) => Ok(f.clone()),
            Value::String(f) => Err(format!("{name}.{what}: there is no field '{f}'")),
            _ => Err(format!("{name}.{what}: must name fields")),
        }
    };
    let unique = match def.get("unique") {
        None => Vec::new(),
        Some(Value::Array(items)) => items.iter().map(|v| field_name(v, "unique")).collect::<Result<_, _>>()?,
        Some(_) => return Err(format!("{name}.unique: must be a list of fields")),
    };
    let limit_by = def.get("limit_by").map(|v| field_name(v, "limit_by")).transpose()?;
    let limits = match def.get("limits") {
        None => Vec::new(),
        Some(Value::Table(t)) if limit_by.is_some() => t
            .iter()
            .map(|(k, v)| match v {
                Value::Integer(n) if *n >= 0 => Ok((k.clone(), *n)),
                _ => Err(format!("{name}.limits.{k}: must be a number of tables")),
            })
            .collect::<Result<_, _>>()?,
        Some(_) => return Err(format!("{name}.limits: needs 'limit_by' and a table of numbers")),
    };
    Ok(Tables { fields, unique, limit_by, limits })
}

/// Checks a list of tables: every table against the fields (defaults filled in), then the rules across them.
/// Returns the checked tables.
fn check_tables(tables: &Tables, items: &[Value], checks: &dyn Checks) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    let mut errors = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let Value::Table(t) = item else {
            errors.push(format!("item {}: must be a table ([[…]])", i + 1));
            continue;
        };
        match tables.fields.validate(t, checks) {
            Ok(v) => out.push(v),
            Err(e) => errors.extend(e.into_iter().map(|e| format!("item {}: {e}", i + 1))),
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("; "));
    }
    if !tables.unique.is_empty() {
        let mut seen: Vec<(usize, Vec<&Value>)> = Vec::new();
        for (i, t) in out.iter().enumerate() {
            let values: Option<Vec<&Value>> = tables.unique.iter().map(|f| t.get(f)).collect();
            let Some(values) = values else { continue };
            if let Some((j, _)) = seen.iter().find(|(_, v)| *v == values) {
                return Err(format!("items {} and {} have the same {}", j + 1, i + 1, tables.unique.join(" and ")));
            }
            seen.push((i, values));
        }
    }
    if let Some(field) = &tables.limit_by {
        for (value, max) in &tables.limits {
            let count = out.iter().filter(|t| matches!(t.get(field), Some(Value::String(s)) if s == value)).count();
            if count as i64 > *max {
                return Err(format!("{count} items with {field} = \"{value}\" (at most {max})"));
            }
        }
    }
    Ok(out.into_iter().map(Value::Table).collect())
}

fn simple_kind(name: &str) -> Option<Kind> {
    match name {
        "string" => Some(Kind::String),
        "integer" => Some(Kind::Integer),
        "float" => Some(Kind::Float),
        "boolean" => Some(Kind::Boolean),
        _ => None,
    }
}

fn check_value(kind: &Kind, check: Option<Check>, value: &Value, checks: &dyn Checks) -> Result<(), String> {
    match (kind, value) {
        (Kind::String, Value::String(s)) => check.map_or(Ok(()), |c| check_text(c, s, checks)),
        // an integer is fine where a float is expected (`radius = 4` instead of `4.0`)
        (Kind::Integer, Value::Integer(_)) | (Kind::Float, Value::Float(_) | Value::Integer(_)) | (Kind::Boolean, Value::Boolean(_)) => Ok(()),
        (Kind::Enum(values), Value::String(s)) if values.contains(s) => Ok(()),
        (Kind::Enum(values), Value::String(s)) => Err(format!("'{s}' is not allowed{} (allowed: {})", suggestion(s, values), values.join(", "))),
        (Kind::Tables(tables), Value::Array(items)) => check_tables(tables, items, checks).map(|_| ()),
        (Kind::List(item), Value::Array(items)) => {
            for (i, v) in items.iter().enumerate() {
                check_value(item, check, v, checks).map_err(|e| format!("item {}: {e}", i + 1))?;
            }
            let mut seen: Vec<&Value> = Vec::new();
            for v in items {
                if seen.contains(&v) {
                    return Err("contains an item twice".into());
                }
                seen.push(v);
            }
            Ok(())
        }
        _ => Err(format!("must be {}, not {}", describe(kind), value.type_name())),
    }
}

fn check_range(key: &Key, value: &Value) -> Result<(), String> {
    let n = match value {
        Value::Integer(i) => *i as f64,
        Value::Float(f) => *f,
        _ => return Ok(()),
    };
    match (key.min, key.max) {
        (Some(min), _) if n < min => Err(format!("{n} is too small (at least {min})")),
        (_, Some(max)) if n > max => Err(format!("{n} is too large (at most {max})")),
        _ => Ok(()),
    }
}

fn describe(kind: &Kind) -> String {
    match kind {
        Kind::String => "a string".into(),
        Kind::Integer => "an integer".into(),
        Kind::Float => "a float".into(),
        Kind::Boolean => "true or false".into(),
        Kind::List(item) => format!("a list of {}", describe(item)),
        Kind::Enum(values) => format!("one of {}", values.join(", ")),
        Kind::Tables(_) => "a list of tables ([[…]])".into(),
    }
}

fn check_text(check: Check, s: &str, checks: &dyn Checks) -> Result<(), String> {
    match check {
        Check::AppId => {
            let parts: Vec<&str> = s.split('.').collect();
            let valid = parts.len() >= 2
                && parts.iter().all(|p| {
                    p.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                });
            if valid { Ok(()) } else { Err(format!("'{s}' is not an id in reverse domain notation (e.g. de.materialos.Calculator)")) }
        }
        Check::Version => {
            let parts: Vec<&str> = s.split('.').collect();
            let valid = parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
            if valid { Ok(()) } else { Err(format!("'{s}' is not a version major.minor.patch (e.g. 1.0.0)")) }
        }
        Check::Color => {
            let valid = s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit());
            if valid { Ok(()) } else { Err(format!("'{s}' is not a color #RRGGBB (e.g. #0B57D0)")) }
        }
        Check::Svg => {
            if checks.is_svg(s) { Ok(()) } else { Err(format!("'{s}' is not an SVG file in the app's folder")) }
        }
        Check::Part => {
            if checks.is_part(s) { Ok(()) } else { Err(format!("there is no part '{s}'{}", suggestion(s, &checks.parts()))) }
        }
        Check::Icon => {
            if checks.is_icon(s) { Ok(()) } else { Err(format!("there is no icon '{s}'{}", suggestion(s, &checks.icons()))) }
        }
        Check::Text => {
            if checks.is_text(s) {
                Ok(())
            } else {
                Err(format!("there is no text '{s}' in the languages{}", suggestion(s, &checks.texts())))
            }
        }
    }
}

/// " – did you mean 'x'?" for the closest name, if it is close enough.
fn suggestion(wrong: &str, names: &[String]) -> String {
    names
        .iter()
        .map(|n| (distance(wrong, n), n))
        .filter(|(d, _)| *d <= 2.max(wrong.len() / 4))
        .min()
        .map(|(_, n)| format!(" – did you mean '{n}'?"))
        .unwrap_or_default()
}

/// Edit distance (Levenshtein) of two names.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let current = row[j + 1];
            row[j + 1] = (previous + usize::from(ca != *cb)).min(row[j] + 1).min(current + 1);
            previous = current;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toml::parse;

    struct Known;
    impl Checks for Known {
        fn is_part(&self, name: &str) -> bool {
            ["window", "icons"].contains(&name)
        }
        fn is_icon(&self, name: &str) -> bool {
            name == "close"
        }
        fn is_svg(&self, path: &str) -> bool {
            path == "icon/icon.svg"
        }
        fn is_text(&self, key: &str) -> bool {
            key == "app.history"
        }
        fn parts(&self) -> Vec<String> {
            vec!["window".into(), "icons".into()]
        }
        fn icons(&self) -> Vec<String> {
            vec!["close".into()]
        }
        fn texts(&self) -> Vec<String> {
            vec!["app.history".into()]
        }
    }

    fn schema() -> Schema {
        let text = r#"
[id]
type = "string"
check = "app_id"
required = true
doc.en = "Id."
doc.de = "Kennung."

[version]
type = "string"
check = "version"
default = "0.1.0"
doc.en = "Version."
doc.de = "Version."

[parts]
type = "list"
item = "string"
check = "part"
default = []
doc.en = "Parts."
doc.de = "Teile."

[radius]
type = "float"
min = 0
default = 4
doc.en = "Radius."
doc.de = "Radius."

[style]
type = "enum"
values = ["tonal_spot", "neutral"]
default = "tonal_spot"
doc.en = "Style."
doc.de = "Stil."
"#;
        Schema::from_table(&parse(text).unwrap()).unwrap()
    }

    fn check(config: &str) -> Result<Table, Vec<String>> {
        schema().validate(&parse(config).unwrap(), &Known)
    }

    #[test]
    fn valid_with_defaults() {
        let out = check("id = \"de.materialos.Catalog\"\nparts = [\"window\"]\n").unwrap();
        assert_eq!(out["version"], Value::String("0.1.0".into()));
        assert_eq!(out["style"], Value::String("tonal_spot".into()));
    }

    #[test]
    fn all_mistakes_at_once() {
        let errors = check("id = \"catalog\"\nversion = \"1.0\"\nparts = [\"window\", \"knopf\", \"window\"]\nstyle = \"expressive\"\ncolour = 1\n").unwrap_err();
        let all = errors.join("\n");
        assert!(all.contains("id: 'catalog' is not an id"));
        assert!(all.contains("version: '1.0' is not a version"));
        assert!(all.contains("parts: item 2: there is no part 'knopf'"));
        assert!(!all.contains("did you mean 'window'?\n"));
        assert!(all.contains("style: 'expressive' is not allowed"));
        assert!(check("id = \"a.b\"\nstyle = \"tonal_spt\"\n").unwrap_err()[0].contains("did you mean 'tonal_spot'?"));
        assert!(all.contains("colour: unknown key"));
        assert!(check("").unwrap_err()[0].contains("id: is required"));
        assert!(check("id = \"a.b\"\nradius = -1\n").unwrap_err()[0].contains("too small"));
        assert!(check("id = \"a.b\"\nradius = 2.5\n").is_ok());
        assert!(check("id = 1\n").unwrap_err()[0].contains("must be a string, not integer"));
        assert!(check("id = \"a.b\"\nparts = [\"window\", \"window\"]\n").unwrap_err()[0].contains("twice"));
    }

    #[test]
    fn colors() {
        let key = Key {
            name: "seed".into(),
            kind: Kind::String,
            check: Some(Check::Color),
            required: false,
            default: None,
            min: None,
            max: None,
            doc_en: "x".into(),
            doc_de: "x".into(),
        };
        let schema = Schema { keys: vec![key] };
        assert!(schema.validate(&parse("seed = \"#0B57D0\"\n").unwrap(), &Known).is_ok());
        assert!(schema.validate(&parse("seed = \"0B57D0\"\n").unwrap(), &Known).unwrap_err()[0].contains("#RRGGBB"));
        assert!(schema.validate(&parse("seed = \"#0B57DZ\"\n").unwrap(), &Known).is_err());
    }

    #[test]
    fn suggestions() {
        let errors = check("id = \"a.b\"\nparts = [\"windw\"]\n").unwrap_err();
        assert!(errors[0].contains("did you mean 'window'?"));
        assert_eq!(distance("histroy", "history"), 2);
    }

    #[test]
    fn schema_mistakes() {
        let bad = |t: &str| Schema::from_table(&parse(t).unwrap()).unwrap_err();
        assert!(bad("[a]\ntype = \"string\"\n").contains("doc.en and doc.de"));
        assert!(bad("[a]\ntype = \"strng\"\ndoc.en = \"x\"\ndoc.de = \"x\"\n").contains("unknown type"));
        assert!(bad("[a]\ntype = \"list\"\ndoc.en = \"x\"\ndoc.de = \"x\"\n").contains("need 'item'"));
        assert!(bad("[a]\ntype = \"string\"\nrequred = true\ndoc.en = \"x\"\ndoc.de = \"x\"\n").contains("unknown schema field"));
        assert!(bad("[a]\ntype = \"string\"\nrequired = true\ndefault = \"x\"\ndoc.en = \"x\"\ndoc.de = \"x\"\n").contains("cannot have a default"));
    }

    #[test]
    fn tables_with_rules() {
        let schema = r#"
[button]
type = "tables"
unique = ["side", "position"]
limit_by = "side"
limits.start = 1
default = []
doc.en = "Buttons."
doc.de = "Knöpfe."
fields.text.type = "string"
fields.text.check = "text"
fields.text.required = true
fields.text.doc.en = "Text."
fields.text.doc.de = "Text."
fields.side.type = "enum"
fields.side.values = ["start", "end"]
fields.side.default = "end"
fields.side.doc.en = "Side."
fields.side.doc.de = "Seite."
fields.position.type = "integer"
fields.position.min = 1
fields.position.doc.en = "Position."
fields.position.doc.de = "Position."
"#;
        let schema = Schema::from_table(&parse(schema).unwrap()).unwrap();
        let run = |config: &str| schema.validate(&parse(config).unwrap(), &Known);
        // defaults are filled in per table
        let out = run("[[button]]\ntext = \"app.history\"\n").unwrap();
        let Value::Array(items) = &out["button"] else { panic!() };
        let Value::Table(first) = &items[0] else { panic!() };
        assert_eq!(first["side"], Value::String("end".into()));
        // mistakes inside a table, same position twice, too many on one side
        let e = run("[[button]]\ntext = \"app.histroy\"\n").unwrap_err().join("\n");
        assert!(e.contains("button: item 1: text: there is no text 'app.histroy' in the languages – did you mean 'app.history'?"), "{e}");
        let e = run("[[button]]\ntext = \"app.history\"\nposition = 2\n[[button]]\ntext = \"app.history\"\nposition = 2\n").unwrap_err().join("\n");
        assert!(e.contains("items 1 and 2 have the same side and position"), "{e}");
        let e = run("[[button]]\ntext = \"app.history\"\nside = \"start\"\n[[button]]\ntext = \"app.history\"\nside = \"start\"\n").unwrap_err().join("\n");
        assert!(e.contains("2 items with side = \"start\" (at most 1)"), "{e}");
        // without a position nothing is compared
        assert!(run("[[button]]\ntext = \"app.history\"\n[[button]]\ntext = \"app.history\"\n").is_ok());
    }
}
