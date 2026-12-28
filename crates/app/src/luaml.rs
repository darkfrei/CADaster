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

// ---------------------------------------------------------------- commands: `space:verb { name = value, ... }`

/// where a thing stands in a text: line and column, both from 1
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub line: usize,
    pub column: usize,
}

/// why a text of commands is refused, and where
#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub at: Place,
    pub why: String,
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}, column {}: {}", self.at.line, self.at.column, self.why)
    }
}

/// a value of a command. A number keeps the letters it was written with: nothing is rounded on the way
#[derive(Clone, Debug, PartialEq)]
pub enum Datum {
    Num(String),
    Str(String),
    Bool(bool),
    Table(Fields),
    /// a bare word: the handle of a thing a command made
    Word(String),
    /// `params.x` or `params["x"]` as a value: the parameter of this name
    Param(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub at: Place,
    pub is: Datum,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fields {
    /// the values without a name, in order
    pub list: Vec<Node>,
    pub named: Vec<(String, Place, Node)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Command {
    pub at: Place,
    pub space: String,
    pub verb: String,
    pub fields: Fields,
    /// `a, b = space:verb { ... }`: the handles that what is made gets, and where they stand
    pub binds: Vec<(String, Place)>,
}

/// what a text of commands is made of
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    /// a comment on a line of its own, without its dashes
    Note(String),
    Command(Command),
    /// `params.x = 5`, `params["x"] = 5`: a parameter with its starting value
    Param(String, Node),
}

impl Node {
    pub fn new(is: Datum) -> Node {
        Node { at: Place::default(), is }
    }
    pub fn num(s: impl Into<String>) -> Node {
        Node::new(Datum::Num(s.into()))
    }
    pub fn text(s: impl Into<String>) -> Node {
        Node::new(Datum::Str(s.into()))
    }
    pub fn list(v: Vec<Node>) -> Node {
        Node::new(Datum::Table(Fields { list: v, named: vec![] }))
    }
}

/// words of Lua that DO something: nothing is done here
const DOING: [(&str, &str); 14] = [
    ("for", "a loop"), ("while", "a loop"), ("repeat", "a loop"), ("function", "a function"), ("if", "a condition"), ("local", "a variable"), ("return", "a statement of a program"),
    ("do", "a statement of a program"), ("goto", "a statement of a program"), ("break", "a statement of a program"), ("not", "an expression"), ("and", "an expression"), ("or", "an expression"), ("end", "the end of a block"),
];

const DATA: &str = "commands are data, nothing in them is run";

/// the one word that may stand before `=` without being a handle
pub const PARAMS: &str = "params";

/// is this a word of a program, and what is it
pub fn does(word: &str) -> Option<&'static str> {
    DOING.iter().find(|d| d.0 == word).map(|d| d.1)
}

/// the strict reader of commands: every refusal says the place
struct Strict {
    r: Reader,
    // where every line begins
    lines: Vec<usize>,
}

impl Strict {
    fn place(&self, at: usize) -> Place {
        let line = self.lines.partition_point(|l| *l <= at);
        Place { line, column: at - self.lines[line - 1] + 1 }
    }

    fn no<T>(&self, at: usize, why: impl Into<String>) -> Result<T, Fault> {
        Err(Fault { at: self.place(at), why: why.into() })
    }

    // over blanks and comments; what stood in the comments that have a line of their own goes to `notes`
    fn skip(&mut self, mut notes: Option<&mut Vec<Piece>>) -> Result<(), Fault> {
        loop {
            while self.r.peek(0).is_some_and(char::is_whitespace) {
                self.r.at += 1;
            }
            if !self.r.starts("--") {
                return Ok(());
            }
            let from = self.r.at;
            self.r.at += 2;
            let own = self.r.c[self.lines[self.place(from).line - 1]..from].iter().all(|c| c.is_whitespace());
            let text: String = match self.long_level() {
                Some(level) => self.long(level, from, "a comment --[[")?,
                None => {
                    let a = self.r.at;
                    while self.r.peek(0).is_some_and(|c| c != '\n') {
                        self.r.at += 1;
                    }
                    self.r.c[a..self.r.at].iter().collect()
                }
            };
            if let Some(n) = notes.as_deref_mut().filter(|_| own) {
                n.extend(text.trim_end_matches('\r').split('\n').map(|l| Piece::Note(l.trim_end().to_string())));
            }
        }
    }

    // [[ or [=[ stands here: how many = there are
    fn long_level(&self) -> Option<usize> {
        if self.r.peek(0) != Some('[') {
            return None;
        }
        let n = (1..).take_while(|i| self.r.peek(*i) == Some('=')).count();
        (self.r.peek(n + 1) == Some('[')).then_some(n)
    }

    fn long(&mut self, level: usize, from: usize, what: &str) -> Result<String, Fault> {
        self.r.at += level + 2;
        if self.r.peek(0) == Some('\r') {
            self.r.at += 1;
        }
        if self.r.peek(0) == Some('\n') {
            self.r.at += 1;
        }
        let end = format!("]{}]", "=".repeat(level));
        let a = self.r.at;
        while !self.r.starts(&end) {
            if self.r.peek(0).is_none() {
                return self.no(from, format!("{what} is not closed with {end}"));
            }
            self.r.at += 1;
        }
        let s = self.r.c[a..self.r.at].iter().collect();
        self.r.at += level + 2;
        Ok(s)
    }

    fn word(&mut self) -> String {
        let a = self.r.at;
        while self.r.peek(0).is_some_and(name_part) {
            self.r.at += 1;
        }
        self.r.c[a..self.r.at].iter().collect()
    }

    fn string(&mut self) -> Result<String, Fault> {
        let from = self.r.at;
        let q = self.r.c[from];
        self.r.at += 1;
        let mut s = String::new();
        loop {
            match self.r.peek(0) {
                None | Some('\n') => return self.no(from, format!("a text is not closed with {q}")),
                Some(c) if c == q => {
                    self.r.at += 1;
                    return Ok(s);
                }
                Some('\\') => {
                    s.push(match self.r.peek(1) {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some('r') => '\r',
                        Some(c @ ('\\' | '"' | '\'')) => c,
                        other => return self.no(self.r.at, format!("\\{} means nothing in a text: a backslash is written twice (\"C:\\\\parts\") or as / in a path", other.map(String::from).unwrap_or_default())),
                    });
                    self.r.at += 2;
                }
                Some(c) => {
                    s.push(c);
                    self.r.at += 1;
                }
            }
        }
    }

    fn number(&mut self) -> Result<String, Fault> {
        let from = self.r.at;
        if self.r.peek(0) == Some('-') {
            self.r.at += 1;
        }
        while let Some(c) = self.r.peek(0) {
            let sign = (c == '-' || c == '+') && matches!(self.r.c[self.r.at - 1], 'e' | 'E');
            if !(name_part(c) || c == '.' || sign) {
                break;
            }
            // (`1..2` puts texts together in Lua)
            if self.r.starts("..") {
                break;
            }
            self.r.at += 1;
        }
        let text: String = self.r.c[from..self.r.at].iter().collect();
        let digits = text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'));
        match text.parse::<f64>() {
            Ok(v) if v.is_finite() && digits => Ok(text),
            _ => self.no(from, format!("{text} is not a number: write it with digits and a dot, without a unit (12.5; lengths are mm, angles degrees)")),
        }
    }

    fn value(&mut self) -> Result<Node, Fault> {
        self.skip(None)?;
        let from = self.r.at;
        let is = match self.r.peek(0) {
            None => return self.no(from, "a value is missing"),
            Some('{') => Datum::Table(self.table()?),
            Some('"' | '\'') => Datum::Str(self.string()?),
            Some('[') if self.long_level().is_some() => {
                let level = self.long_level().unwrap_or(0);
                Datum::Str(self.long(level, from, "a text [[")?)
            }
            Some(c) if c.is_ascii_digit() || (matches!(c, '-' | '.') && self.r.peek(1).is_some_and(|d| d.is_ascii_digit() || d == '.')) => Datum::Num(self.number()?),
            Some(c) if name_start(c) => {
                let w = self.word();
                match w.as_str() {
                    "true" => Datum::Bool(true),
                    "false" => Datum::Bool(false),
                    "nil" => return self.no(from, "nil says nothing: leave the name out"),
                    w if does(w).is_some() => return self.no(from, format!("{w}: {} cannot stand here: {DATA}", does(w).unwrap_or(""))),
                    PARAMS => Datum::Param(self.param_name(from)?),
                    w => {
                        let next = self.r.peek(0);
                        self.skip(None)?;
                        match self.r.peek(0) {
                            Some('(') => return self.no(from, format!("{w}(...) is the call of a function: {DATA}. A formula is a table with the operation first: {{\"mul\", 2, 3}}")),
                            Some('.' | '[' | ':') if next.is_some_and(|c| ".[:".contains(c)) => return self.no(from, format!("{w} stands here like a variable with something in it, and there are none ({DATA}); only params.name is read, and the handle of a thing alone")),
                            _ => Datum::Word(w.to_string()),
                        }
                    }
                }
            }
            Some('(') => return self.no(from, format!("( begins an expression: {DATA}. A formula is a table with the operation first: {{\"mul\", {{\"add\", 1, 2}}, 3}}")),
            Some('-' | '#') => return self.no(from, format!("an expression cannot stand here: {DATA}")),
            Some(c @ (',' | ';' | '}' | '=')) => return self.no(from, format!("a value is missing before {c}")),
            Some(c) => return self.no(from, format!("a value cannot start with {c}")),
        };
        // what follows a value: a comma, the end of the table; anything that computes is an expression
        self.skip(None)?;
        if let Some(c) = self.r.peek(0).filter(|c| "+-*/%^.<>=~&|".contains(*c)) {
            if c != '=' || self.r.peek(1) == Some('=') {
                return self.no(self.r.at, format!("{c} makes an expression of it: {DATA}. A formula is a table with the operation first: {{\"mul\", 2, 3}}; between two values stands a comma"));
            }
        }
        Ok(Node { at: self.place(from), is })
    }

    // `.x` or `["x"]` behind `params`
    fn param_name(&mut self, from: usize) -> Result<String, Fault> {
        const HOW: &str = "a parameter is written params.x or params[\"x\"]";
        let name = match self.r.peek(0) {
            Some('.') => {
                self.r.at += 1;
                self.word()
            }
            Some('[') => {
                self.r.at += 1;
                self.skip(None)?;
                if !matches!(self.r.peek(0), Some('"' | '\'')) {
                    return self.no(self.r.at, format!("the name stands in quotes: {HOW}"));
                }
                let n = self.string()?;
                self.skip(None)?;
                if self.r.peek(0) != Some(']') {
                    return self.no(from, format!("[ is not closed with ]: {HOW}"));
                }
                self.r.at += 1;
                n
            }
            _ => return self.no(from, HOW),
        };
        if !name.starts_with(name_start) || !name.chars().all(name_part) {
            return self.no(from, format!("\"{name}\" cannot be the name of a parameter: letters, digits and _, a letter first"));
        }
        Ok(name)
    }

    // `name:name {` stands here: another command begins
    fn command_here(&self) -> bool {
        let mut k = self.r.at;
        for part in 0..2 {
            let a = k;
            while self.r.c.get(k).is_some_and(|c| name_part(*c)) {
                k += 1;
            }
            if k == a || (part == 0 && self.r.c.get(k) != Some(&':')) {
                return false;
            }
            k += usize::from(part == 0);
        }
        while self.r.c.get(k).is_some_and(|c| c.is_whitespace()) {
            k += 1;
        }
        self.r.c.get(k) == Some(&'{')
    }

    // `word = space:verb {`: another command, with a handle, begins (inside a table that is not closed)
    fn bound_here(&mut self) -> bool {
        let from = self.r.at;
        self.word();
        let _ = self.skip(None);
        let mut here = self.r.at > from && self.r.peek(0) == Some('=');
        if here {
            self.r.at += 1;
            let _ = self.skip(None);
            here = self.command_here();
        }
        self.r.at = from;
        here
    }

    // a table; the brace stands here
    fn table(&mut self) -> Result<Fields, Fault> {
        const OPEN: &str = "this { is not closed with }: the command is not whole and is not run";
        let open = self.r.at;
        self.r.at += 1;
        let mut t = Fields::default();
        loop {
            self.skip(None)?;
            match self.r.peek(0) {
                None => return self.no(open, OPEN),
                Some('}') => {
                    self.r.at += 1;
                    return Ok(t);
                }
                _ => {}
            }
            if self.command_here() || self.bound_here() {
                return self.no(open, OPEN);
            }
            let from = self.r.at;
            let mut key = None;
            match self.r.peek(0) {
                Some('[') if self.long_level().is_none() => {
                    self.r.at += 1;
                    self.skip(None)?;
                    if !matches!(self.r.peek(0), Some('"' | '\'')) {
                        return self.no(from, "in [ ] stands a name in quotes: [\"name\"] = value");
                    }
                    key = Some(self.string()?);
                    self.skip(None)?;
                    if self.r.peek(0) != Some(']') {
                        return self.no(from, "a name in [ ] is not closed with ]");
                    }
                    self.r.at += 1;
                    self.skip(None)?;
                    if self.r.peek(0) != Some('=') {
                        return self.no(from, "after a name in [ ] comes = and its value");
                    }
                }
                Some(c) if name_start(c) => {
                    let w = self.word();
                    self.skip(None)?;
                    match self.r.peek(0) == Some('=') && self.r.peek(1) != Some('=') && does(&w).is_none() {
                        true => key = Some(w),
                        false => self.r.at = from,
                    }
                }
                _ => {}
            }
            match key {
                Some(k) => {
                    self.r.at += 1;
                    let v = self.value()?;
                    if t.named.iter().any(|n| n.0.eq_ignore_ascii_case(&k)) {
                        return self.no(from, format!("{k} is given twice"));
                    }
                    t.named.push((k, self.place(from), v));
                }
                None => t.list.push(self.value()?),
            }
            self.skip(None)?;
            match self.r.peek(0) {
                Some(',' | ';') => self.r.at += 1,
                Some('}') => {}
                None => return self.no(open, OPEN),
                Some(_) if self.command_here() || self.bound_here() => return self.no(open, OPEN),
                Some(c) => return self.no(self.r.at, format!("a comma is missing before {c}")),
            }
        }
    }

    // a parameter, or a command with or without handles before it
    fn statement(&mut self) -> Result<Piece, Fault> {
        let from = self.r.at;
        if self.r.peek(0).is_some_and(name_start) {
            let first = self.word();
            if first == PARAMS && matches!(self.r.peek(0), Some('.' | '[')) {
                let name = self.param_name(from)?;
                self.skip(None)?;
                if self.r.peek(0) != Some('=') {
                    return self.no(from, format!("a parameter is declared with its value: params.{name} = 5"));
                }
                self.r.at += 1;
                let v = self.value()?;
                return Ok(Piece::Param(name, v));
            }
            // word { "," word } "=" command
            let mut binds = vec![(first, self.place(from))];
            self.skip(None)?;
            while self.r.peek(0) == Some(',') {
                self.r.at += 1;
                self.skip(None)?;
                let at = self.r.at;
                if !self.r.peek(0).is_some_and(name_start) {
                    return self.no(at, "after a comma comes another handle: a, b = space:verb { ... }");
                }
                binds.push((self.word(), self.place(at)));
                self.skip(None)?;
            }
            let several = binds.len() > 1;
            if self.r.peek(0) == Some('=') && self.r.peek(1) != Some('=') && binds.iter().all(|b| does(&b.0).is_none() && !matches!(b.0.as_str(), "true" | "false" | "nil" | PARAMS)) {
                self.r.at += 1;
                self.skip(None)?;
                if self.command_here() {
                    let mut c = self.command()?;
                    c.binds = binds;
                    return Ok(Piece::Command(c));
                }
                let n = &binds[0].0;
                return self.no(from, format!("{n} = ... is a variable, and there are none: {DATA}. Before = stands the handle of what a command makes: {n} = part:new {{ }}; a parameter is declared so: params.{n} = 5"));
            }
            if several {
                return self.no(from, "after the handles comes = and the command that makes the things: a, b = space:verb { ... }");
            }
            self.r.at = from;
        }
        self.command().map(Piece::Command)
    }

    // one command; its first word stands here
    fn command(&mut self) -> Result<Command, Fault> {
        const FORM: &str = "a command is space:verb { name = value, ... }";
        let from = self.r.at;
        if !self.r.peek(0).is_some_and(name_start) {
            let c = self.r.peek(0).unwrap_or(' ');
            return self.no(from, match c {
                '#' => String::from("a note begins with -- (# marks notes in the old form of a file; only the very first line may begin with it)"),
                '}' => String::from("this } closes nothing"),
                c => format!("{c} cannot begin a command: {FORM}"),
            });
        }
        let space = self.word();
        if self.r.peek(0) != Some(':') {
            if let Some(what) = does(&space) {
                return self.no(from, format!("{space}: {what} cannot stand here: {DATA}"));
            }
            let dot = self.r.peek(0) == Some('.');
            self.skip(None)?;
            return match self.r.peek(0) {
                Some('=') => self.no(from, format!("{space} = ... is a variable, and there are none: {DATA}; {FORM}")),
                Some('(') => self.no(from, format!("{space}(...) is the call of a function: {DATA}; {FORM}")),
                _ if dot => self.no(from, format!("between the space and the verb stands a colon, not a dot: {FORM}. A text is written in one form only; the converter for the old one: cadaster --convert old.cdf new.cdf")),
                _ => self.no(from, format!("{space} is no command: {FORM}. A text is written in one form only; the converter for the old one: cadaster --convert old.cdf new.cdf")),
            };
        }
        self.r.at += 1;
        if !self.r.peek(0).is_some_and(name_start) {
            return self.no(self.r.at, format!("after {space}: the verb is missing: {FORM}"));
        }
        let verb = self.word();
        self.skip(None)?;
        if self.r.peek(0) != Some('{') {
            return self.no(self.r.at.min(self.r.c.len()), format!("after {space}:{verb} comes a table {{ ... }}, also when it is empty: {space}:{verb} {{}}"));
        }
        let fields = self.table()?;
        Ok(Command { at: self.place(from), space, verb, fields, binds: vec![] })
    }
}

/// reads a text of commands (LuaML, data only). It is read WHOLE before anything of it is run: one fault of the writing, and nothing is
pub fn read_commands(text: &str) -> Result<Vec<Piece>, Fault> {
    let c: Vec<char> = text.trim_start_matches('\u{feff}').chars().collect();
    let lines = std::iter::once(0).chain(c.iter().enumerate().filter(|x| *x.1 == '\n').map(|x| x.0 + 1)).collect();
    let mut s = Strict { r: Reader { c, at: 0 }, lines };
    let mut out = vec![];
    // (Lua too passes over a first line that begins with #: the head of a project file)
    if s.r.peek(0) == Some('#') {
        while s.r.peek(0).is_some_and(|c| c != '\n') {
            s.r.at += 1;
        }
    }
    loop {
        s.skip(Some(&mut out))?;
        match s.r.peek(0) {
            None => return Ok(out),
            Some(';') => s.r.at += 1,
            Some(_) => {
                let p = s.statement()?;
                out.push(p);
            }
        }
    }
}

/// is the text written in commands of this form (and not in the old one of name value pairs)? Its first command tells
pub fn is_commands(text: &str) -> bool {
    let mut t = text.trim_start_matches('\u{feff}').trim_start();
    loop {
        if let Some(rest) = t.strip_prefix("--[[") {
            t = rest.split_once("]]").map_or("", |x| x.1).trim_start();
        } else if t.starts_with("--") {
            // (the old form has no such notes)
            t = t.split_once('\n').map_or("", |x| x.1).trim_start();
        } else if t.starts_with('#') {
            t = t.split_once('\n').map_or("", |x| x.1).trim_start();
        } else {
            break;
        }
    }
    let end = t.find(|c| !name_part(c)).unwrap_or(t.len());
    let (word, rest) = t.split_at(end);
    if word.is_empty() {
        return t.starts_with('{');
    }
    let next = rest.trim_start();
    does(word).is_some() || rest.strip_prefix(':').is_some_and(|r| r.starts_with(name_start)) || (next.starts_with('=') && rest.len() != next.len()) || (rest.starts_with('=')) || next.starts_with('{') || next.starts_with('(') || (next.starts_with(',') && next.contains('=') && !next.starts_with(", \"")) || (word == PARAMS && rest.starts_with(['.', '[']))
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.is {
            Datum::Num(n) => f.write_str(n),
            Datum::Str(s) => f.write_str(&quote(s)),
            Datum::Bool(b) => write!(f, "{b}"),
            Datum::Table(t) => write!(f, "{{{}}}", t.inner()),
            Datum::Word(w) => f.write_str(w),
            Datum::Param(p) => write!(f, "{{\"param\", {}}}", quote(p)),
        }
    }
}

impl Fields {
    fn inner(&self) -> String {
        self.list.iter().map(|n| n.to_string()).chain(self.named.iter().map(|(k, _, v)| format!("{k} = {v}"))).collect::<Vec<_>>().join(", ")
    }
}

/// a command on one line, as the program writes it
impl std::fmt::Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let t = self.fields.inner();
        if !self.binds.is_empty() {
            write!(f, "{} = ", self.binds.iter().map(|b| b.0.as_str()).collect::<Vec<_>>().join(", "))?;
        }
        match t.is_empty() {
            true => write!(f, "{}:{} {{}}", self.space, self.verb),
            false => write!(f, "{}:{} {{ {t} }}", self.space, self.verb),
        }
    }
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

    fn fault(text: &str) -> String {
        read_commands(text).map(|p| format!("NO FAULT {p:?}")).unwrap_or_else(|f| f.to_string())
    }

    #[test]
    fn commands_are_read_with_their_places() {
        let p = read_commands("# CADaster project, format 3\n-- a note\nsketch:rect { from = {0, 0}, to = {80, -50.0} } -- behind\n\nvase:make {\n  section = {'star', count = 8}; -- inside\n  radius = 1e-3,\n} project:list {}").unwrap();
        assert_eq!(p[0], Piece::Note(String::from(" a note")));
        let c: Vec<&Command> = p.iter().filter_map(|x| if let Piece::Command(c) = x { Some(c) } else { None }).collect();
        assert_eq!((c.len(), p.len()), (3, 4));
        assert_eq!(c[0].to_string(), "sketch:rect { from = {0, 0}, to = {80, -50.0} }");
        assert_eq!(c[1].to_string(), "vase:make { section = {\"star\", count = 8}, radius = 1e-3 }");
        assert_eq!(c[2].to_string(), "project:list {}");
        assert_eq!((c[1].at, c[1].fields.named[1].1), (Place { line: 5, column: 1 }, Place { line: 7, column: 3 }));
        // what is written is read back as it was
        let again = read_commands(&c[1].to_string()).unwrap();
        assert!(matches!(&again[0], Piece::Command(d) if d.to_string() == c[1].to_string()));
    }

    #[test]
    fn whatever_would_be_run_is_refused_with_the_place() {
        for (text, place, word) in [
            ("sketch:rect { from = {0, 0} }\nfor i = 1, 3 do sketch:circle { radius = i } end", "line 2, column 1", "a loop"),
            ("while true do end", "line 1, column 1", "a loop"),
            ("sketch:circle { radius = function() return 5 end }", "line 1, column 26", "a function"),
            ("function f() end", "line 1, column 1", "a function"),
            ("local r = 5", "line 1, column 1", "a variable"),
            ("r = 5\nsketch:circle { radius = r }", "line 1, column 1", "a variable"),
            ("a, b", "line 1, column 1", "after the handles comes ="),
            ("params.x", "line 1, column 1", "declared with its value"),
            ("params[x] = 5", "line 1, column 8", "in quotes"),
            ("sketch:circle { radius = 2 * 5 }", "line 1, column 28", "expression"),
            ("sketch:circle { radius = (5) }", "line 1, column 26", "expression"),
            ("sketch:circle { at = {1 - 2, 0} }", "line 1, column 25", "expression"),
            ("sketch:circle { radius = math.max(1, 2) }", "line 1, column 26", "like a variable"),
            ("sketch:circle { radius = max(1, 2) }", "line 1, column 26", "call of a function"),
            ("row:hide { row = \"a\" .. \"b\" }", "line 1, column 22", "expression"),
            ("print('x')", "line 1, column 1", "call of a function"),
            ("sketch:circle { radius = if }", "line 1, column 26", "a condition"),
        ] {
            let f = fault(text);
            assert!(f.starts_with(place) && f.contains(word), "{text}: {f}");
        }
    }

    #[test]
    fn what_is_not_whole_or_badly_written_is_refused() {
        for (text, place, word) in [
            ("sketch:rect { from = {0, 0}, to = {5, 5}", "line 1, column 13", "not closed"),
            ("sketch:rect { from = {0, 0}, to = {5, 5}\nbody:extrude { height = 5 }", "line 1, column 13", "not closed"),
            ("sketch:rect { from = {0, 0,\nbody:extrude { height = 5 }", "line 1, column 22", "not closed"),
            ("sketch:rect", "line 1, column 12", "comes a table"),
            ("vase.make { radius = 5 }", "line 1, column 1", "a colon"),
            ("project:list {}\nrect from 0 0 to 5 5", "line 2, column 1", "--convert"),
            ("project:list {}\n# note", "line 2, column 1", "a note begins with --"),
            ("a:b { x = 1, X = 2 }", "line 1, column 14", "given twice"),
            ("a:b { x = 5mm }", "line 1, column 11", "without a unit"),
            ("a:b { x = 0x10 }", "line 1, column 11", "not a number"),
            ("a:b { x = \"C:\\parts\" }", "line 1, column 14", "backslash"),
            ("a:b { x = \"open }", "line 1, column 11", "not closed"),
            ("a:b { x = {1 2} }", "line 1, column 14", "a comma is missing"),
            ("a:b { x = nil }", "line 1, column 11", "leave the name out"),
            ("a:b { x = }", "line 1, column 11", "a value is missing"),
            ("a:b {} }", "line 1, column 8", "closes nothing"),
        ] {
            let f = fault(text);
            assert!(f.starts_with(place) && f.contains(word), "{text}: {f}");
        }
    }

    #[test]
    fn the_first_command_tells_the_form() {
        for t in ["sketch:rect {}", "-- note\n\n sketch:rect { }", "# head\nsketch:rect{}", "for i = 1, 2 do end", "x = 5", "local x", "--[[ a\nb ]] a:b {}", "a:b"] {
            assert!(is_commands(t), "{t}");
        }
        for t in ["", "rect from 0 0 to 5 5", "extrude height=5", "# note\nup axis z", "step.open file \"C:\\a.step\"", "list", "vase.make section circle", "undo"] {
            assert!(!is_commands(t), "{t}");
        }
    }
}
