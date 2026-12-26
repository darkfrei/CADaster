//! A new bare tolerance literal in the kernel or the sketch solver fails here.
//!
//! A threshold belongs in the table (`src/numbers.rs`, read with `num!` or
//! `int!`), where it has a name and a comment and can be set. A literal that is
//! no tolerance (a probe direction, a place along a curve, a unit factor) goes
//! into `bare_numbers.allow` with the reason.
//!
//! What is looked for, outside `numbers.rs`, comments, strings and test code:
//! a floating literal that has an exponent, or lies below 0.5, or lies near 1,
//! or (being other than 0.5, 1, 2) is compared with something or names a const.
//! Whole numbers (iteration and sample counts) are NOT caught.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Blanks comments, strings and char literals, keeping every newline.
fn mask(src: &str) -> Vec<u8> {
    let s = src.as_bytes();
    let mut out = s.to_vec();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut i = 0;
    while i < s.len() {
        let rest = &s[i..];
        let (from, to, next) = if rest.starts_with(b"//") {
            let j = i + rest.iter().position(|&c| c == b'\n').unwrap_or(rest.len());
            (i, j, j)
        } else if rest.starts_with(b"/*") {
            let (mut depth, mut j) = (1, i + 2);
            while j < s.len() && depth > 0 {
                if s[j..].starts_with(b"/*") {
                    depth += 1;
                    j += 2;
                } else if s[j..].starts_with(b"*/") {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
            }
            (i, j, j)
        } else if rest.starts_with(b"r\"") && (i == 0 || !word(s[i - 1]) || s[i - 1] == b'b') || rest.starts_with(b"r#\"") {
            let hashes = rest[1..].iter().take_while(|&&c| c == b'#').count();
            let end = format!("\"{}", "#".repeat(hashes));
            let start = i + 2 + hashes;
            let j = src[start..].find(&end).map_or(s.len(), |k| start + k + end.len());
            (i, j, j)
        } else if s[i] == b'"' {
            let mut j = i + 1;
            while j < s.len() && s[j] != b'"' {
                j += if s[j] == b'\\' { 2 } else { 1 };
            }
            (i + 1, j.min(s.len()), j + 1)
        } else if s[i] == b'\'' {
            // a char literal; a lifetime has no closing quote right after
            let end = if rest.get(1) == Some(&b'\\') {
                rest.iter().skip(3).position(|&c| c == b'\'').map(|k| i + 3 + k)
            } else {
                src[i + 1..].chars().next().map(|c| i + 1 + c.len_utf8()).filter(|&k| s.get(k) == Some(&b'\''))
            };
            match end {
                Some(j) => (i + 1, j, j + 1),
                None => (i, i, i + 1),
            }
        } else {
            (i, i, i + 1)
        };
        for k in from..to.min(s.len()) {
            if out[k] != b'\n' {
                out[k] = b' ';
            }
        }
        i = next;
    }
    out
}

/// Blanks every item under `#[cfg(test)]` or `#[test]` in masked code.
fn drop_tests(code: &mut [u8]) {
    let mut i = 0;
    while i < code.len() {
        if !(code[i..].starts_with(b"#[cfg(test)]") || code[i..].starts_with(b"#[test]")) {
            i += 1;
            continue;
        }
        let (mut depth, mut round, mut j) = (0i32, 0i32, i);
        // past the attribute itself, then to `;` or the closing brace
        j += code[i..].iter().position(|&c| c == b']').unwrap_or(0) + 1;
        while j < code.len() {
            match code[j] {
                b'(' | b'[' => round += 1,
                b')' | b']' => round -= 1,
                b';' | b',' if depth == 0 && round == 0 => break,
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth <= 0 {
                        break;
                    }
                }
                _ => {}
            }
            j += 1;
        }
        let end = (j + 1).min(code.len());
        for c in &mut code[i..end] {
            if *c != b'\n' {
                *c = b' ';
            }
        }
        i = end;
    }
}

/// The numeric literals of one masked line: place and text.
fn literals(line: &str) -> Vec<(usize, &str)> {
    let s = line.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let digit = |k: usize| s.get(k).is_some_and(u8::is_ascii_digit);
    let digits = |mut k: usize| {
        while digit(k) || s.get(k) == Some(&b'_') {
            k += 1;
        }
        k
    };
    let (mut out, mut i) = (Vec::new(), 0);
    while i < s.len() {
        if !digit(i) {
            i += 1;
            continue;
        }
        // part of a name, or a tuple field (`.0`), but not the end of a range
        let named = i > 0 && (word(s[i - 1]) || s[i - 1] == b'.' && !(i > 1 && s[i - 2] == b'.'));
        let mut j = digits(i);
        if s.get(j) == Some(&b'.') && s.get(j + 1) != Some(&b'.') && !s.get(j + 1).is_some_and(|&c| c.is_ascii_alphabetic() || c == b'_') {
            j = digits(j + 1);
        }
        if matches!(s.get(j), Some(b'e' | b'E')) {
            let k = j + 1 + usize::from(matches!(s.get(j + 1), Some(b'+' | b'-')));
            if digit(k) {
                j = digits(k);
            }
        }
        while j < s.len() && word(s[j]) {
            j += 1;
        }
        if !named {
            out.push((i, &line[i..j]));
        }
        i = j;
    }
    out
}

/// Whether the literal at `at` looks like a tolerance.
fn suspect(line: &str, at: usize, lit: &str) -> bool {
    if lit.starts_with("0x") || lit.starts_with("0b") {
        return false;
    }
    let text = lit.replace('_', "");
    let bare = text.trim_end_matches("f64").trim_end_matches("f32");
    let exponent = bare.contains(['e', 'E']);
    if !(exponent || bare.contains('.') || bare.len() < text.len()) {
        return false;
    }
    let Ok(v) = bare.parse::<f64>() else { return false };
    if v == 0.0 {
        return false;
    }
    if exponent || v < 0.5 || (v > 0.9 && v < 1.1 && v != 1.0) {
        return true;
    }
    if v == 0.5 || v == 1.0 || v == 2.0 {
        return false;
    }
    let before = line[..at].trim_end().trim_end_matches('-').trim_end();
    let after = line[at + lit.len()..].trim_start();
    let compared = ["<=", ">=", "==", "!="].iter().any(|op| before.ends_with(op) || after.starts_with(op))
        || (before.ends_with('<') && !before.ends_with("<<"))
        || (before.ends_with('>') && !["->", "=>", ">>"].iter().any(|op| before.ends_with(op)))
        || (after.starts_with('<') && !after.starts_with("<<"))
        || (after.starts_with('>') && !after.starts_with(">>"));
    let constant = line.split_whitespace().take(3).any(|w| w == "const" || w == "static");
    compared || constant
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Suspects of one file: line number and literal.
fn suspects(src: &str) -> Vec<(usize, String)> {
    let mut code = mask(src);
    drop_tests(&mut code);
    let code = String::from_utf8_lossy(&code);
    let mut out = Vec::new();
    for (n, line) in code.lines().enumerate() {
        for (at, lit) in literals(line) {
            if suspect(line, at, lit) {
                out.push((n + 1, lit.to_string()));
            }
        }
    }
    out
}

/// `file  literal literal*3  # why`, one file a line.
fn allowed() -> BTreeMap<(String, String), usize> {
    let mut out = BTreeMap::new();
    for line in include_str!("bare_numbers.allow").lines() {
        let line = line.split('#').next().unwrap_or("");
        let mut words = line.split_whitespace();
        let Some(file) = words.next() else { continue };
        for w in words {
            let (lit, n) = w.split_once('*').map_or((w, 1), |(l, n)| (l, n.parse().expect("a count after *")));
            *out.entry((file.to_string(), lit.to_string())).or_insert(0) += n;
        }
    }
    out
}

#[test]
fn no_new_bare_tolerance() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
    for name in ["kernel", "sketch"] {
        let root = crates.join(name).join("src");
        let mut files = Vec::new();
        sources(&root, &mut files);
        files.sort();
        // files that are a test module as a whole
        let mut test_files = BTreeSet::new();
        for p in &files {
            let src = fs::read_to_string(p).unwrap();
            let lines: Vec<&str> = src.lines().map(str::trim).collect();
            for w in lines.windows(2) {
                if w[0] == "#[cfg(test)]" {
                    if let Some(m) = w[1].strip_prefix("mod ").and_then(|m| m.strip_suffix(';')) {
                        test_files.insert(format!("{m}.rs"));
                    }
                }
            }
        }
        for p in &files {
            let rel = p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
            if rel == "numbers.rs" || test_files.contains(&rel) {
                continue;
            }
            for (line, lit) in suspects(&fs::read_to_string(p).unwrap()) {
                found.entry((format!("{name}/{rel}"), lit)).or_default().push(line);
            }
        }
    }
    let allowed = allowed();
    let mut wrong = Vec::new();
    for ((file, lit), lines) in &found {
        let may = allowed.get(&(file.clone(), lit.clone())).copied().unwrap_or(0);
        if lines.len() > may {
            wrong.push(format!("{file}: {lit} on line(s) {lines:?}, {may} allowed"));
        }
    }
    for ((file, lit), &may) in &allowed {
        let has = found.get(&(file.clone(), lit.clone())).map_or(0, Vec::len);
        if has < may {
            wrong.push(format!("{file}: {lit} allowed {may} times but found {has}; shorten bare_numbers.allow"));
        }
    }
    assert!(
        wrong.is_empty(),
        "bare numbers (give a tolerance an entry in src/numbers.rs; allow only what is none):\n{}",
        wrong.join("\n")
    );
}

#[test]
fn the_search_sees_what_it_should() {
    let seen = |s: &str| suspects(s).into_iter().map(|(_, l)| l).collect::<Vec<_>>();
    assert_eq!(seen("if d < 1e-7 { }"), ["1e-7"]);
    assert_eq!(seen("if c > 0.999_999 { }"), ["0.999_999"]);
    assert_eq!(seen("let eps = 0.001;"), ["0.001"]);
    assert_eq!(seen("if a >= 90.0 { }"), ["90.0"]);
    assert_eq!(seen("const FAR: f64 = 25.0;"), ["25.0"]);
    assert!(seen("let x = 0.5 * a + 2.0 * b.0; for i in 0..8 {} // 1e-9\n").is_empty());
    assert!(seen("let s = \"1e-9\"; let c = '\"'; fn f<'a>(x: &'a str) {}").is_empty());
    assert!(seen("#[cfg(test)]\nmod tests {\n    const E: f64 = 1e-9;\n}\n").is_empty());
}
