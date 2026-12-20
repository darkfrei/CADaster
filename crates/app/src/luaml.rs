// a reader for LuaML (https://github.com/darkfrei/LuaML): Lua syntax used as data. Nothing is
// run: a file is either lines "name = value" (no commas between them) or "return { ... }".
// Values: strings ("..", '..', [[..]]), numbers (also hex and with exponent), true, false,
// nil and tables; a table holds values in order ({1, 2, 3}), named values ({a = 1}) or both.
// Names may be plain, kebab-case, quoted ("a b" = 1) or in brackets (["a b"] = 1, [a-b] = 1).
// Comments: -- to the end of the line, --[[ ... ]] over lines. A function as a value is
// skipped (it reads as nil). Written from the description of the format, not from its parser.

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
    Table(Table),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Table {
    /// the values without a name, in order
    pub list: Vec<Value>,
    /// the named values, in the order of the file
    pub named: Vec<(String, Value)>,
}

impl Table {
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.named.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v)
    }

    pub fn num(&self, name: &str) -> Option<f64> {
        match self.get(name) {
            Some(Value::Num(v)) => Some(*v),
            _ => None,
        }
    }

    pub fn text(&self, name: &str) -> Option<&str> {
        match self.get(name) {
            Some(Value::Str(s)) => Some(s),
            _ => None,
        }
    }

    pub fn table(&self, name: &str) -> Option<&Table> {
        match self.get(name) {
            Some(Value::Table(t)) => Some(t),
            _ => None,
        }
    }
}

struct Reader {
    c: Vec<char>,
    at: usize,
}

fn name_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn name_part(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

impl Reader {
    fn line(&self) -> usize {
        self.c[..self.at.min(self.c.len())].iter().filter(|c| **c == '\n').count() + 1
    }

    fn fail<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("line {}: {what}", self.line()))
    }

    fn peek(&self, ahead: usize) -> Option<char> {
        self.c.get(self.at + ahead).copied()
    }

    fn starts(&self, s: &str) -> bool {
        s.chars().enumerate().all(|(i, c)| self.peek(i) == Some(c))
    }

    // moves over spaces and comments
    fn skip(&mut self) -> Result<(), String> {
        loop {
            while self.peek(0).is_some_and(char::is_whitespace) {
                self.at += 1;
            }
            if self.starts("--[[") {
                self.at += 4;
                while !self.starts("]]") {
                    if self.peek(0).is_none() {
                        return self.fail("a comment --[[ is not closed with ]]");
                    }
                    self.at += 1;
                }
                self.at += 2;
            } else if self.starts("--") {
                while self.peek(0).is_some_and(|c| c != '\n') {
                    self.at += 1;
                }
            } else {
                return Ok(());
            }
        }
    }

    // a word of letters, digits, _ and single dashes between them (kebab-case)
    fn name(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek(0) {
            let dash = c == '-' && self.peek(1).is_some_and(name_part) && !s.is_empty();
            if !(name_part(c) || dash) {
                break;
            }
            s.push(c);
            self.at += 1;
        }
        s
    }

    fn quoted(&mut self) -> Result<String, String> {
        let q = self.peek(0).unwrap_or('"');
        self.at += 1;
        let mut s = String::new();
        loop {
            match self.peek(0) {
                None | Some('\n') => return self.fail("a string is not closed"),
                Some(c) if c == q => {
                    self.at += 1;
                    return Ok(s);
                }
                Some('\\') => {
                    let e = self.peek(1).unwrap_or('\\');
                    s.push(match e {
                        'n' => '\n',
                        't' => '\t',
                        'r' => '\r',
                        '0' => '\0',
                        other => other,
                    });
                    self.at += 2;
                }
                Some(c) => {
                    s.push(c);
                    self.at += 1;
                }
            }
        }
    }

    // [[ text over lines ]]; a line break right after [[ is not part of the text
    fn long(&mut self) -> Result<String, String> {
        self.at += 2;
        if self.peek(0) == Some('\r') {
            self.at += 1;
        }
        if self.peek(0) == Some('\n') {
            self.at += 1;
        }
        let from = self.at;
        while !self.starts("]]") {
            if self.peek(0).is_none() {
                return self.fail("a text [[ is not closed with ]]");
            }
            self.at += 1;
        }
        let s = self.c[from..self.at].iter().collect();
        self.at += 2;
        Ok(s)
    }

    fn number(&mut self) -> Result<f64, String> {
        let from = self.at;
        if self.peek(0) == Some('-') || self.peek(0) == Some('+') {
            self.at += 1;
        }
        if self.starts("0x") || self.starts("0X") {
            self.at += 2;
            let digits = self.at;
            while self.peek(0).is_some_and(|c| c.is_ascii_hexdigit()) {
                self.at += 1;
            }
            let text: String = self.c[digits..self.at].iter().collect();
            let v = i64::from_str_radix(&text, 16).map_err(|_| format!("line {}: not a hex number", self.line()))? as f64;
            return Ok(if self.c[from] == '-' { -v } else { v });
        }
        while let Some(c) = self.peek(0) {
            let sign_of_exponent = (c == '-' || c == '+') && matches!(self.c[self.at - 1], 'e' | 'E');
            if !(c.is_ascii_digit() || c == '.' || c == 'e' || c == 'E' || sign_of_exponent) {
                break;
            }
            self.at += 1;
        }
        let text: String = self.c[from..self.at].iter().collect();
        text.parse::<f64>().map_err(|_| format!("line {}: not a number: {text}", self.line()))
    }

    // skips "function ... end" with what is nested in it
    fn function(&mut self) -> Result<(), String> {
        let mut depth = 0;
        loop {
            self.skip()?;
            match self.peek(0) {
                None => return self.fail("a function is not closed with end"),
                Some('"') | Some('\'') => {
                    self.quoted()?;
                }
                Some(c) if name_start(c) => match self.name().as_str() {
                    "function" | "if" | "do" => depth += 1,
                    "end" => {
                        depth -= 1;
                        if depth == 0 {
                            return Ok(());
                        }
                    }
                    _ => {}
                },
                Some(_) => self.at += 1,
            }
        }
    }

    fn value(&mut self) -> Result<Value, String> {
        self.skip()?;
        match self.peek(0) {
            None => self.fail("a value is missing"),
            Some('{') => Ok(Value::Table(self.table(true)?)),
            Some('"') | Some('\'') => Ok(Value::Str(self.quoted()?)),
            Some('[') if self.peek(1) == Some('[') => Ok(Value::Str(self.long()?)),
            Some(c) if c.is_ascii_digit() || ((c == '-' || c == '+' || c == '.') && self.peek(1).is_some_and(|d| d.is_ascii_digit() || d == '.')) => Ok(Value::Num(self.number()?)),
            Some(c) if name_start(c) => {
                let from = self.at;
                match self.name().as_str() {
                    "true" => Ok(Value::Bool(true)),
                    "false" => Ok(Value::Bool(false)),
                    "nil" => Ok(Value::Nil),
                    "function" => {
                        self.at = from;
                        self.function()?;
                        Ok(Value::Nil)
                    }
                    other => self.fail(&format!("the name {other} stands where a value must be (text goes in quotes)")),
                }
            }
            Some(c) => self.fail(&format!("a value cannot start with {c}")),
        }
    }

    // the fields of a table; inside { } when braces, else the whole file (flat form)
    fn table(&mut self, braces: bool) -> Result<Table, String> {
        let mut t = Table::default();
        if braces {
            self.at += 1;
        }
        loop {
            self.skip()?;
            match self.peek(0) {
                None if braces => return self.fail("a table { is not closed with }"),
                None => return Ok(t),
                Some('}') if braces => {
                    self.at += 1;
                    return Ok(t);
                }
                Some(',') | Some(';') => {
                    self.at += 1;
                    continue;
                }
                _ => {}
            }
            // a name before "=" makes a named value; anything else is a value in order
            let from = self.at;
            let key = match self.peek(0) {
                Some('[') if self.peek(1) != Some('[') => {
                    self.at += 1;
                    self.skip()?;
                    let k = match self.peek(0) {
                        Some('"') | Some('\'') => self.quoted()?,
                        Some(c) if c.is_ascii_digit() => format!("{}", self.number()?),
                        _ => self.name(),
                    };
                    self.skip()?;
                    if self.peek(0) != Some(']') {
                        return self.fail("a name in [ ] is not closed with ]");
                    }
                    self.at += 1;
                    Some(k)
                }
                Some('"') | Some('\'') => Some(self.quoted()?),
                Some(c) if name_start(c) => Some(self.name()),
                _ => None,
            };
            self.skip()?;
            match key {
                Some(k) if self.peek(0) == Some('=') && self.peek(1) != Some('=') => {
                    self.at += 1;
                    let v = self.value()?;
                    t.named.push((k, v));
                }
                _ => {
                    self.at = from;
                    let v = self.value()?;
                    t.list.push(v);
                }
            }
        }
    }
}

/// reads a LuaML text: the names and values of its top level
pub fn read(text: &str) -> Result<Table, String> {
    let mut r = Reader { c: text.chars().collect(), at: 0 };
    r.skip()?;
    let from = r.at;
    if r.peek(0).is_some_and(name_start) && r.name() == "return" {
        r.skip()?;
        if r.peek(0) != Some('{') {
            return r.fail("after return a table { ... } must follow");
        }
        let t = r.table(true)?;
        r.skip()?;
        return match r.peek(0) {
            None => Ok(t),
            Some(_) => r.fail("there is text after the table of return"),
        };
    }
    r.at = from;
    r.table(false)
}

/// a text as a LuaML string in double quotes
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_form_without_commas() {
        let t = read("app = {name = \"MyApp\"} -- no comma!\nserver = {port = 8080}\n").unwrap();
        assert_eq!(t.table("app").unwrap().text("name"), Some("MyApp"));
        assert_eq!(t.table("server").unwrap().num("port"), Some(8080.0));
    }

    #[test]
    fn table_form_and_kinds() {
        let t = read(
            "-- mode: table\nreturn {\n 1, \"abc\", true,\n hex = 0x2A, neg = -17, e = 1.5e10, f = 3.14159, off = false, none = nil,\n path = 'C:\\\\Users\\\\x', multi = [[\nline one\nline two]],\n nested = { deep = { key1 = {1, 2, 3,}, }, },\n}\n",
        )
        .unwrap();
        assert_eq!(t.list, vec![Value::Num(1.0), Value::Str("abc".into()), Value::Bool(true)]);
        assert_eq!(t.num("hex"), Some(42.0));
        assert_eq!(t.num("neg"), Some(-17.0));
        assert_eq!(t.num("e"), Some(1.5e10));
        assert_eq!(t.get("off"), Some(&Value::Bool(false)));
        assert_eq!(t.get("none"), Some(&Value::Nil));
        assert_eq!(t.text("path"), Some("C:\\Users\\x"));
        assert_eq!(t.text("multi"), Some("line one\nline two"));
        assert_eq!(t.table("nested").unwrap().table("deep").unwrap().table("key1").unwrap().list.len(), 3);
    }

    #[test]
    fn all_kinds_of_names() {
        let t = read(
            "return { plain_snake = 1, plain-kebab-name = 2, [\"bracketed-string\"] = 3, \"quoted key\" = 4, [bracket-ident] = 5,\n  ключ-с-дефисом = \"норм\", id2value = 7, }",
        )
        .unwrap();
        assert_eq!(t.num("plain-kebab-name"), Some(2.0));
        assert_eq!(t.num("bracketed-string"), Some(3.0));
        assert_eq!(t.num("quoted key"), Some(4.0));
        assert_eq!(t.num("bracket-ident"), Some(5.0));
        assert_eq!(t.text("ключ-с-дефисом"), Some("норм"));
        assert_eq!(t.named.len(), 7);
    }

    #[test]
    fn comments_and_mixed_tables() {
        let t = read(
            "--[[\n  a file\n  format: LuaML v1.0\n]]\nconfig = {\n  \"first\",      -- [1]\n  \"second\",     -- [2]\n  key = \"value\",\n  nested = { \"item\", param = 100 }\n}\n--[[\nlast\n--]]\nusers = { {id = 1, roles = {\"admin\", \"user\"}}, {id = 2, roles = {}} }\n",
        )
        .unwrap();
        let c = t.table("config").unwrap();
        assert_eq!(c.list.len(), 2);
        assert_eq!(c.table("nested").unwrap().num("param"), Some(100.0));
        assert_eq!(t.table("users").unwrap().list.len(), 2);
    }

    #[test]
    fn a_function_is_skipped_and_errors_name_the_line() {
        let t = read("return { calculate = function(x, y) if x then return x end return x + y end, after = 1 }").unwrap();
        assert_eq!(t.get("calculate"), Some(&Value::Nil));
        assert_eq!(t.num("after"), Some(1.0));
        let e = read("a = 1\nb = {\n  c = oops\n}").unwrap_err();
        assert!(e.starts_with("line 3"), "{e}");
        assert!(read("a = { 1, 2").is_err());
        assert!(read("s = \"open").is_err());
    }

    // LUAML_SAMPLES=<folder>: every .luaml file in it must read (the files of the LuaML project)
    #[test]
    fn sample_files_when_given() {
        let Ok(dir) = std::env::var("LUAML_SAMPLES") else { return };
        let mut seen = 0;
        for f in std::fs::read_dir(dir).unwrap().flatten().filter(|f| f.path().extension().is_some_and(|e| e == "luaml")) {
            let text = std::fs::read_to_string(f.path()).unwrap();
            let t = read(&text).unwrap_or_else(|e| panic!("{}: {e}", f.path().display()));
            println!("{}: {} values in order, {} named", f.path().display(), t.list.len(), t.named.len());
            seen += 1;
        }
        assert!(seen > 0);
    }

    #[test]
    fn quoting_goes_round() {
        let s = "He said: \"It's\" \\ fine\n\tok";
        let t = read(&format!("x = {}", quote(s))).unwrap();
        assert_eq!(t.text("x"), Some(s));
    }
}
