// ISO 10303-21 (STEP physical file) text reader: entities, complex entities in brackets,
// strings with escapes, line breaks anywhere. Written from the text of the standard's
// grammar; it knows nothing of any schema. Every input gives a result or an error text,
// never a panic.

use std::collections::HashMap;

/// one parameter value of an entity
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Val {
    Int(i64),
    Real(f64),
    Str(String),
    /// an enumeration or a boolean / logical, without the dots: T, F, U, MILLI, ...
    Enum(String),
    Ref(u64),
    /// `$`: no value
    Unset,
    /// `*`: value derived elsewhere
    Derived,
    List(Vec<Val>),
    /// a typed value such as LENGTH_MEASURE(1.E-6)
    Typed(String, Box<Val>),
    /// a binary value ("...")
    Bin(String),
}

/// one entity instance: a simple one has one part, a complex one (written in brackets) several
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ent {
    pub parts: Vec<(String, Vec<Val>)>,
}

impl Ent {
    pub fn is_complex(&self) -> bool {
        self.parts.len() > 1
    }
    /// the name of a simple entity (of a complex one: the first part)
    pub fn name(&self) -> &str {
        self.parts.first().map(|p| p.0.as_str()).unwrap_or("")
    }
    pub fn part(&self, name: &str) -> Option<&Vec<Val>> {
        self.parts.iter().find(|p| p.0 == name).map(|p| &p.1)
    }
    pub fn has(&self, name: &str) -> bool {
        self.parts.iter().any(|p| p.0 == name)
    }
}

/// the whole file: header entities and every data entity by its number
#[derive(Clone, Debug, Default)]
pub(crate) struct P21 {
    pub header: Vec<(String, Vec<Val>)>,
    pub ents: HashMap<u64, Ent>,
    /// the instance numbers in the order of the file
    pub order: Vec<u64>,
}

pub(crate) struct ParseError {
    pub at: usize,
    pub text: String,
}

struct Lexer<'a> {
    s: &'a [u8],
    i: usize,
}

fn is_name_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'-'
}

impl<'a> Lexer<'a> {
    fn err<T>(&self, t: &str) -> Result<T, ParseError> {
        Err(ParseError { at: self.i, text: t.to_string() })
    }

    // skip spaces, line breaks and other control characters, and comments
    fn skip(&mut self) -> Result<(), ParseError> {
        loop {
            match self.s.get(self.i) {
                Some(&c) if c <= b' ' || c == 0x7f => self.i += 1,
                Some(b'/') if self.s.get(self.i + 1) == Some(&b'*') => {
                    let start = self.i;
                    self.i += 2;
                    loop {
                        match self.s.get(self.i) {
                            None => {
                                self.i = start;
                                return self.err("a comment that does not end");
                            }
                            Some(b'*') if self.s.get(self.i + 1) == Some(&b'/') => {
                                self.i += 2;
                                break;
                            }
                            _ => self.i += 1,
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn peek(&mut self) -> Result<Option<u8>, ParseError> {
        self.skip()?;
        Ok(self.s.get(self.i).copied())
    }

    fn expect(&mut self, c: u8) -> Result<(), ParseError> {
        if self.peek()? == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            self.err(&format!("expected '{}'", c as char))
        }
    }

    // a keyword or other name, line breaks inside it are skipped
    fn name(&mut self) -> Result<String, ParseError> {
        self.skip()?;
        let mut out = String::new();
        if self.s.get(self.i) == Some(&b'!') {
            out.push('!');
            self.i += 1;
        }
        loop {
            match self.s.get(self.i) {
                Some(&c) if is_name_char(c) => {
                    out.push(c as char);
                    self.i += 1;
                }
                Some(&c) if c < b' ' => self.i += 1,
                _ => break,
            }
        }
        if out.is_empty() || out == "!" {
            return self.err("expected a name");
        }
        Ok(out)
    }

    // an unsigned integer after '#'
    fn number_id(&mut self) -> Result<u64, ParseError> {
        let mut v: u64 = 0;
        let mut any = false;
        loop {
            match self.s.get(self.i) {
                Some(&c) if c.is_ascii_digit() => {
                    v = match v.checked_mul(10).and_then(|v| v.checked_add((c - b'0') as u64)) {
                        Some(v) => v,
                        None => return self.err("an instance number too large"),
                    };
                    any = true;
                    self.i += 1;
                }
                Some(&c) if c < b' ' => self.i += 1,
                _ => break,
            }
        }
        if !any {
            return self.err("expected an instance number after '#'");
        }
        Ok(v)
    }

    fn number(&mut self) -> Result<Val, ParseError> {
        let mut t = String::new();
        let mut real = false;
        loop {
            match self.s.get(self.i) {
                Some(&c) if c.is_ascii_digit() || c == b'+' || c == b'-' => t.push(c as char),
                Some(&c) if c == b'.' || c == b'E' || c == b'e' => {
                    real = true;
                    t.push(c as char);
                }
                Some(&c) if c < b' ' => {}
                _ => break,
            }
            self.i += 1;
        }
        if real {
            // "1." and "1.E-07" are STEP reals; Rust reads them once a digit follows the dot
            let fixed = t.replace(".E", ".0E").replace(".e", ".0e");
            let fixed = if fixed.ends_with('.') { format!("{}0", fixed) } else { fixed };
            match fixed.parse::<f64>() {
                Ok(v) if v.is_finite() => Ok(Val::Real(v)),
                _ => self.err(&format!("not a number: {}", t)),
            }
        } else {
            match t.parse::<i64>() {
                Ok(v) => Ok(Val::Int(v)),
                Err(_) => match t.parse::<f64>() {
                    Ok(v) if v.is_finite() => Ok(Val::Real(v)),
                    _ => self.err(&format!("not a number: {}", t)),
                },
            }
        }
    }

    // a string: '' is a quote; \\ a backslash; \X\hh, \X2\..\X0\, \X4\..\X0\, \S\c, \P.\
    fn string(&mut self) -> Result<String, ParseError> {
        let start = self.i;
        self.i += 1;
        let mut raw: Vec<u8> = Vec::new();
        loop {
            match self.s.get(self.i) {
                None => {
                    self.i = start;
                    return self.err("a string that does not end");
                }
                Some(b'\'') => {
                    if self.s.get(self.i + 1) == Some(&b'\'') {
                        raw.push(b'\'');
                        self.i += 2;
                    } else {
                        self.i += 1;
                        break;
                    }
                }
                Some(&c) if c < b' ' => self.i += 1,
                Some(&c) => {
                    raw.push(c);
                    self.i += 1;
                }
            }
        }
        Ok(decode_string(&raw))
    }

    fn binary(&mut self) -> Result<String, ParseError> {
        let start = self.i;
        self.i += 1;
        let mut out = String::new();
        loop {
            match self.s.get(self.i) {
                None => {
                    self.i = start;
                    return self.err("a binary value that does not end");
                }
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(&c) if c.is_ascii_hexdigit() => {
                    out.push(c as char);
                    self.i += 1;
                }
                Some(&c) if c < b' ' => self.i += 1,
                Some(_) => return self.err("a binary value with a character that is not hexadecimal"),
            }
        }
    }

    fn value(&mut self, depth: usize) -> Result<Val, ParseError> {
        if depth > 64 {
            return self.err("lists nested too deep");
        }
        match self.peek()? {
            None => self.err("the file ends inside an entity"),
            Some(b'$') => {
                self.i += 1;
                Ok(Val::Unset)
            }
            Some(b'*') => {
                self.i += 1;
                Ok(Val::Derived)
            }
            Some(b'#') => {
                self.i += 1;
                Ok(Val::Ref(self.number_id()?))
            }
            Some(b'\'') => Ok(Val::Str(self.string()?)),
            Some(b'"') => Ok(Val::Bin(self.binary()?)),
            Some(b'.') => {
                self.i += 1;
                let mut t = String::new();
                loop {
                    match self.s.get(self.i) {
                        Some(b'.') => {
                            self.i += 1;
                            break;
                        }
                        Some(&c) if is_name_char(c) => {
                            t.push(c as char);
                            self.i += 1;
                        }
                        Some(&c) if c < b' ' => self.i += 1,
                        _ => return self.err("an enumeration value that does not end with '.'"),
                    }
                }
                Ok(Val::Enum(t))
            }
            Some(b'(') => Ok(Val::List(self.list(depth + 1)?)),
            Some(c) if c.is_ascii_digit() || c == b'+' || c == b'-' => self.number(),
            Some(c) if c.is_ascii_alphabetic() || c == b'!' => {
                let n = self.name()?;
                if self.peek()? != Some(b'(') {
                    return self.err("a typed value needs '('");
                }
                let mut inner = self.list(depth + 1)?;
                if inner.len() != 1 {
                    return self.err("a typed value holds exactly one value");
                }
                Ok(Val::Typed(n, Box::new(inner.remove(0))))
            }
            Some(_) => self.err("unexpected character in a parameter list"),
        }
    }

    // "(" [value {"," value}] ")"
    fn list(&mut self, depth: usize) -> Result<Vec<Val>, ParseError> {
        self.expect(b'(')?;
        let mut out = Vec::new();
        if self.peek()? == Some(b')') {
            self.i += 1;
            return Ok(out);
        }
        loop {
            out.push(self.value(depth)?);
            match self.peek()? {
                Some(b',') => self.i += 1,
                Some(b')') => {
                    self.i += 1;
                    return Ok(out);
                }
                _ => return self.err("expected ',' or ')' in a parameter list"),
            }
        }
    }

    // NAME(params)
    fn record(&mut self) -> Result<(String, Vec<Val>), ParseError> {
        let n = self.name()?;
        let p = self.list(0)?;
        Ok((n, p))
    }

    // a keyword followed by ';'
    fn keyword(&mut self, k: &str) -> Result<(), ParseError> {
        let at = self.i;
        let n = self.name()?;
        if n != k {
            self.i = at;
            return self.err(&format!("expected {}", k));
        }
        self.expect(b';')
    }
}

/// the text of a string with the escapes of Part 21 resolved; bytes outside ASCII (not
/// allowed, but met) are read as Latin-1
fn decode_string(raw: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    let hex = |b: &[u8]| -> Option<u32> { u32::from_str_radix(std::str::from_utf8(b).ok()?, 16).ok() };
    while i < raw.len() {
        let c = raw[i];
        if c != b'\\' {
            out.push(c as char);
            i += 1;
            continue;
        }
        let rest = &raw[i..];
        if rest.starts_with(b"\\\\") {
            out.push('\\');
            i += 2;
        } else if rest.starts_with(b"\\X\\") && rest.len() >= 5 {
            match hex(&rest[3..5]) {
                Some(v) => out.push(char::from_u32(v).unwrap_or('?')),
                None => out.push('?'),
            }
            i += 5;
        } else if rest.starts_with(b"\\X2\\") || rest.starts_with(b"\\X4\\") {
            let w = if rest[2] == b'2' { 4 } else { 8 };
            let mut j = 4;
            while j + w <= rest.len() && !rest[j..].starts_with(b"\\X0\\") {
                match hex(&rest[j..j + w]).and_then(char::from_u32) {
                    Some(ch) => out.push(ch),
                    None => out.push('?'),
                }
                j += w;
            }
            if rest[j..].starts_with(b"\\X0\\") {
                j += 4;
            } else {
                j = rest.len();
            }
            i += j;
        } else if rest.starts_with(b"\\S\\") && rest.len() >= 4 {
            out.push(char::from_u32(rest[3] as u32 + 128).unwrap_or('?'));
            i += 4;
        } else if rest.starts_with(b"\\P") && rest.len() >= 4 && rest[3] == b'\\' {
            // a code page switch: ignored, the following \S\ characters are read as Latin-1
            i += 4;
        } else {
            out.push('\\');
            i += 1;
        }
    }
    out
}

fn line_of(s: &[u8], at: usize) -> usize {
    s[..at.min(s.len())].iter().filter(|&&c| c == b'\n').count() + 1
}

/// read a whole Part 21 file. The error text names the line.
pub(crate) fn parse(s: &[u8]) -> Result<P21, String> {
    let mut lx = Lexer { s, i: 0 };
    let r = parse_inner(&mut lx);
    r.map_err(|e| format!("STEP text, line {}: {}", line_of(s, e.at), e.text))
}

fn parse_inner(lx: &mut Lexer) -> Result<P21, ParseError> {
    let mut out = P21::default();
    lx.keyword("ISO-10303-21")?;
    lx.keyword("HEADER")?;
    loop {
        let at = lx.i;
        let n = lx.name()?;
        if n == "ENDSEC" {
            lx.expect(b';')?;
            break;
        }
        lx.i = at;
        let r = lx.record()?;
        lx.expect(b';')?;
        out.header.push(r);
    }
    let mut data_sections = 0;
    loop {
        let at = lx.i;
        let n = lx.name()?;
        if n == "END-ISO-10303-21" {
            lx.expect(b';')?;
            break;
        }
        if n != "DATA" {
            lx.i = at;
            return lx.err("expected DATA or END-ISO-10303-21");
        }
        // DATA may carry a parameter list (name and schema) in the second edition
        if lx.peek()? == Some(b'(') {
            lx.list(0)?;
        }
        lx.expect(b';')?;
        data_sections += 1;
        loop {
            match lx.peek()? {
                Some(b'#') => {
                    let at = lx.i;
                    lx.i += 1;
                    let id = lx.number_id()?;
                    lx.expect(b'=')?;
                    let ent = if lx.peek()? == Some(b'(') {
                        lx.i += 1;
                        let mut parts = Vec::new();
                        loop {
                            if lx.peek()? == Some(b')') {
                                lx.i += 1;
                                break;
                            }
                            parts.push(lx.record()?);
                        }
                        if parts.is_empty() {
                            return lx.err("an empty complex entity");
                        }
                        Ent { parts }
                    } else {
                        Ent { parts: vec![lx.record()?] }
                    };
                    lx.expect(b';')?;
                    if out.ents.insert(id, ent).is_some() {
                        lx.i = at;
                        return lx.err(&format!("#{} is defined twice", id));
                    }
                    out.order.push(id);
                }
                _ => {
                    lx.keyword("ENDSEC")?;
                    break;
                }
            }
        }
    }
    if data_sections == 0 {
        return lx.err("no DATA section");
    }
    Ok(out)
}

/// every reference in the file points to an entity of the file (the first that does not)
pub(crate) fn dangling(p: &P21) -> Option<(u64, u64)> {
    fn walk(v: &Val, p: &P21) -> Option<u64> {
        match v {
            Val::Ref(r) if !p.ents.contains_key(r) => Some(*r),
            Val::List(l) => l.iter().find_map(|x| walk(x, p)),
            Val::Typed(_, b) => walk(b, p),
            _ => None,
        }
    }
    for &id in &p.order {
        let e = &p.ents[&id];
        for (_, params) in &e.parts {
            if let Some(r) = params.iter().find_map(|x| walk(x, p)) {
                return Some((id, r));
            }
        }
    }
    None
}
