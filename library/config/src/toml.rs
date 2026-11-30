//! A small reader for a strict subset of TOML (https://toml.io/en/v1.0.0), enough for the configuration of
//! apps and parts – without any third-party library.
//!
//! Supported: comments, bare and quoted keys, dotted keys, `[table]`, `[[array.of.tables]]`, basic strings
//! (`"…"` with `\" \\ \n \t \r \uXXXX \UXXXXXXXX`), literal strings (`'…'`), integers (with `_`, sign),
//! floats, booleans and arrays (also across several lines, with a trailing comma).
//! Not supported (rejected with a message): inline tables, multi-line strings, dates and times, hex/octal/
//! binary numbers, `inf`/`nan`.

use std::collections::BTreeMap;
use std::fmt;

/// A TOML value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Array(Vec<Value>),
    Table(Table),
}

pub type Table = BTreeMap<String, Value>;

impl Value {
    /// Name of the type, for messages.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::String(_) => "string",
            Value::Integer(_) => "integer",
            Value::Float(_) => "float",
            Value::Boolean(_) => "boolean",
            Value::Array(_) => "array",
            Value::Table(_) => "table",
        }
    }
}

/// A reading error with its line (1-based).
#[derive(Debug, PartialEq)]
pub struct Error {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

/// Reads a whole document into its root table.
pub fn parse(text: &str) -> Result<Table, Error> {
    Parser { chars: text.chars().collect(), pos: 0, line: 1 }.document()
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
}

impl Parser {
    fn error<T>(&self, message: impl Into<String>) -> Result<T, Error> {
        Err(Error { line: self.line, message: message.into() })
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
        }
        Some(c)
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.bump();
            true
        } else {
            false
        }
    }

    /// Spaces and tabs.
    fn skip_blank(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.bump();
        }
    }

    /// Blanks, comments and line breaks (inside arrays).
    fn skip_blank_lines(&mut self) {
        loop {
            self.skip_blank();
            match self.peek() {
                Some('#') => self.skip_comment(),
                Some('\n') => {
                    self.bump();
                }
                Some('\r') if self.chars.get(self.pos + 1) == Some(&'\n') => {
                    self.bump();
                }
                _ => break,
            }
        }
    }

    fn skip_comment(&mut self) {
        while !matches!(self.peek(), None | Some('\n')) {
            self.bump();
        }
    }

    /// After a statement only blanks and a comment may follow on the same line.
    fn end_of_line(&mut self) -> Result<(), Error> {
        self.skip_blank();
        if self.peek() == Some('#') {
            self.skip_comment();
        }
        match self.peek() {
            None => Ok(()),
            Some('\n') => {
                self.bump();
                Ok(())
            }
            Some('\r') if self.chars.get(self.pos + 1) == Some(&'\n') => {
                self.bump();
                self.bump();
                Ok(())
            }
            Some(c) => self.error(format!("unexpected '{c}' at the end of the line")),
        }
    }

    fn document(mut self) -> Result<Table, Error> {
        let mut root = Table::new();
        // path of the current table; `true` at the end = array of tables (append to its last element)
        let mut current: Vec<String> = Vec::new();
        let mut defined: Vec<Vec<String>> = Vec::new();
        loop {
            self.skip_blank_lines();
            // line of the statement (errors found after its line break still point to it)
            let line = self.line;
            let fail = |message: String| Err(Error { line, message });
            match self.peek() {
                None => return Ok(root),
                Some('[') => {
                    self.bump();
                    let array = self.eat('[');
                    self.skip_blank();
                    let path = self.key()?;
                    self.skip_blank();
                    if !self.eat(']') || (array && !self.eat(']')) {
                        return self.error("expected ']' after the table name");
                    }
                    self.end_of_line()?;
                    if array {
                        let table = walk(&mut root, &path[..path.len() - 1], line)?;
                        let entry = table.entry(path[path.len() - 1].clone()).or_insert_with(|| Value::Array(Vec::new()));
                        match entry {
                            Value::Array(items) if items.iter().all(|v| matches!(v, Value::Table(_))) => {
                                items.push(Value::Table(Table::new()));
                            }
                            _ => return fail(format!("'{}' is already defined as something else", path.join("."))),
                        }
                    } else {
                        if defined.contains(&path) {
                            return fail(format!("table '{}' is defined twice", path.join(".")));
                        }
                        defined.push(path.clone());
                        walk(&mut root, &path, line)?;
                    }
                    current = path;
                }
                Some(_) => {
                    let key = self.key()?;
                    self.skip_blank();
                    if !self.eat('=') {
                        return self.error("expected '=' after the key");
                    }
                    self.skip_blank();
                    let value = self.value()?;
                    self.end_of_line()?;
                    let mut full = current.clone();
                    full.extend(key[..key.len() - 1].iter().cloned());
                    let table = walk(&mut root, &full, line)?;
                    let name = key[key.len() - 1].clone();
                    if table.contains_key(&name) {
                        return fail(format!("key '{}' is defined twice", key.join(".")));
                    }
                    table.insert(name, value);
                }
            }
        }
    }

    /// A key: bare (`a-z A-Z 0-9 _ -`) or quoted parts, separated by dots.
    fn key(&mut self) -> Result<Vec<String>, Error> {
        let mut parts = Vec::new();
        loop {
            self.skip_blank();
            let part = match self.peek() {
                Some('"') => self.basic_string()?,
                Some('\'') => self.literal_string()?,
                _ => {
                    let start = self.pos;
                    while matches!(self.peek(), Some(c) if c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                        self.bump();
                    }
                    if start == self.pos {
                        return self.error("expected a key");
                    }
                    self.chars[start..self.pos].iter().collect()
                }
            };
            parts.push(part);
            self.skip_blank();
            if !self.eat('.') {
                return Ok(parts);
            }
        }
    }

    fn value(&mut self) -> Result<Value, Error> {
        match self.peek() {
            Some('"') => {
                if self.chars.get(self.pos..self.pos + 3) == Some(&['"', '"', '"']) {
                    return self.error("multi-line strings are not supported");
                }
                Ok(Value::String(self.basic_string()?))
            }
            Some('\'') => {
                if self.chars.get(self.pos..self.pos + 3) == Some(&['\'', '\'', '\'']) {
                    return self.error("multi-line strings are not supported");
                }
                Ok(Value::String(self.literal_string()?))
            }
            Some('[') => self.array(),
            Some('{') => self.error("inline tables are not supported – use a [table]"),
            Some('t' | 'f') => self.boolean(),
            Some(c) if c.is_ascii_digit() || c == '+' || c == '-' => self.number(),
            Some(c) => self.error(format!("unexpected '{c}' – expected a value")),
            None => self.error("expected a value"),
        }
    }

    fn basic_string(&mut self) -> Result<String, Error> {
        self.bump(); // "
        let mut out = String::new();
        loop {
            match self.bump() {
                None | Some('\n') => return self.error("unterminated string"),
                Some('"') => return Ok(out),
                Some('\\') => {
                    let c = match self.bump() {
                        Some('"') => '"',
                        Some('\\') => '\\',
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some('r') => '\r',
                        Some('b') => '\u{8}',
                        Some('f') => '\u{c}',
                        Some('u') => self.unicode(4)?,
                        Some('U') => self.unicode(8)?,
                        _ => return self.error("unknown escape sequence"),
                    };
                    out.push(c);
                }
                Some(c) => out.push(c),
            }
        }
    }

    fn unicode(&mut self, digits: usize) -> Result<char, Error> {
        let mut code = 0u32;
        for _ in 0..digits {
            match self.bump().and_then(|c| c.to_digit(16)) {
                Some(d) => code = code * 16 + d,
                None => return self.error("invalid unicode escape"),
            }
        }
        match char::from_u32(code) {
            Some(c) => Ok(c),
            None => self.error("invalid unicode escape"),
        }
    }

    fn literal_string(&mut self) -> Result<String, Error> {
        self.bump(); // '
        let mut out = String::new();
        loop {
            match self.bump() {
                None | Some('\n') => return self.error("unterminated string"),
                Some('\'') => return Ok(out),
                Some(c) => out.push(c),
            }
        }
    }

    fn boolean(&mut self) -> Result<Value, Error> {
        for (word, value) in [("true", true), ("false", false)] {
            let end = self.pos + word.len();
            if self.chars.get(self.pos..end).is_some_and(|s| s.iter().copied().eq(word.chars())) {
                for _ in 0..word.len() {
                    self.bump();
                }
                return Ok(Value::Boolean(value));
            }
        }
        self.error("expected true or false")
    }

    fn number(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        while matches!(self.peek(), Some(c) if c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '_' | '.')) {
            self.bump();
        }
        let raw: String = self.chars[start..self.pos].iter().collect();
        if raw.contains(['x', 'o', 'b']) || raw.ends_with("inf") || raw.ends_with("nan") || raw.contains(':') {
            return self.error(format!("'{raw}' is not supported (only decimal integers and floats)"));
        }
        let underscores_ok = !raw.starts_with('_') && !raw.ends_with('_') && !raw.contains("__");
        let clean = raw.replace('_', "");
        if underscores_ok && let Ok(i) = clean.parse::<i64>() {
            return Ok(Value::Integer(i));
        }
        let float_ok = clean.contains(['.', 'e', 'E']) && !clean.starts_with('.') && !clean.contains(".e") && !clean.ends_with('.');
        if underscores_ok && float_ok && let Ok(f) = clean.parse::<f64>() {
            return Ok(Value::Float(f));
        }
        self.error(format!("'{raw}' is not a valid number"))
    }

    fn array(&mut self) -> Result<Value, Error> {
        self.bump(); // [
        let mut items = Vec::new();
        loop {
            self.skip_blank_lines();
            if self.eat(']') {
                return Ok(Value::Array(items));
            }
            items.push(self.value()?);
            self.skip_blank_lines();
            if self.eat(']') {
                return Ok(Value::Array(items));
            }
            if !self.eat(',') {
                return self.error("expected ',' or ']' in the array");
            }
        }
    }
}

/// Table at `path` below `root` (created if needed); in an array of tables, its last table.
fn walk<'a>(root: &'a mut Table, path: &[String], line: usize) -> Result<&'a mut Table, Error> {
    let mut table = root;
    for (i, name) in path.iter().enumerate() {
        let entry = table.entry(name.clone()).or_insert_with(|| Value::Table(Table::new()));
        table = match entry {
            Value::Table(t) => t,
            Value::Array(items) => match items.last_mut() {
                Some(Value::Table(t)) => t,
                _ => return Err(Error { line, message: format!("'{}' is not a table", path[..=i].join(".")) }),
            },
            _ => return Err(Error { line, message: format!("'{}' is not a table", path[..=i].join(".")) }),
        };
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get<'a>(t: &'a Table, path: &str) -> &'a Value {
        let mut parts = path.split('.');
        let first = parts.next().unwrap();
        parts.fold(&t[first], |v, p| match v {
            Value::Table(t) => &t[p],
            _ => panic!("not a table at {p}"),
        })
    }

    #[test]
    fn values() {
        let t = parse(
            "# comment\nname = \"Cat\\u00e4log\" # trailing\nliteral = 'C:\\path'\ncount = 1_000\nneg = -3\nratio = 0.5\nexp = 1e3\non = true\nlist = [\n  \"a\",\n  'b', # comment\n]\nempty = []\n",
        )
        .unwrap();
        assert_eq!(get(&t, "name"), &Value::String("Catälog".into()));
        assert_eq!(get(&t, "literal"), &Value::String("C:\\path".into()));
        assert_eq!(get(&t, "count"), &Value::Integer(1000));
        assert_eq!(get(&t, "neg"), &Value::Integer(-3));
        assert_eq!(get(&t, "ratio"), &Value::Float(0.5));
        assert_eq!(get(&t, "exp"), &Value::Float(1000.0));
        assert_eq!(get(&t, "on"), &Value::Boolean(true));
        assert_eq!(get(&t, "list"), &Value::Array(vec![Value::String("a".into()), Value::String("b".into())]));
        assert_eq!(get(&t, "empty"), &Value::Array(vec![]));
    }

    #[test]
    fn tables_and_dotted_keys() {
        let t = parse("[a]\nx = 1\ndoc.en = \"Hi\"\n[a.b]\ny = 2\n[\"quoted key\"]\nz = 3\n").unwrap();
        assert_eq!(get(&t, "a.x"), &Value::Integer(1));
        assert_eq!(get(&t, "a.doc.en"), &Value::String("Hi".into()));
        assert_eq!(get(&t, "a.b.y"), &Value::Integer(2));
        assert_eq!(get(&t, "quoted key.z"), &Value::Integer(3));
    }

    #[test]
    fn array_of_tables() {
        let t = parse("[[button]]\nid = \"a\"\n[[button]]\nid = \"b\"\n").unwrap();
        let Value::Array(items) = get(&t, "button") else { panic!() };
        assert_eq!(items.len(), 2);
        assert_eq!(items[1], Value::Table(Table::from([("id".into(), Value::String("b".into()))])));
    }

    #[test]
    fn errors_with_line() {
        let err = |text: &str| parse(text).unwrap_err();
        assert_eq!(err("a = 1\na = 2\n").line, 2);
        assert!(err("a = 1\na = 2\n").message.contains("twice"));
        assert!(err("[t]\n[t]\n").message.contains("twice"));
        assert!(err("a = { b = 1 }\n").message.contains("inline tables"));
        assert!(err("a = \"\"\"x\"\"\"\n").message.contains("multi-line"));
        assert!(err("a = 0x1F\n").message.contains("not supported"));
        assert!(err("a = \"open\n").message.contains("unterminated"));
        assert!(err("a = 1 b\n").message.contains("end of the line"));
        assert!(err("a = [1 2]\n").message.contains("','"));
        assert!(err("= 1\n").message.contains("key"));
        assert!(err("a = 1__0\n").message.contains("not a valid number"));
        assert!(err("a = 1\n[a]\n").message.contains("not a table"));
    }

    #[test]
    fn windows_line_endings() {
        let t = parse("a = 1\r\nb = [\r\n 2,\r\n]\r\n").unwrap();
        assert_eq!(get(&t, "b"), &Value::Array(vec![Value::Integer(2)]));
    }
}
