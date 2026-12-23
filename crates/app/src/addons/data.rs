// a library of standard parts that is only DATA: the file library.lua (names, texts, buttons and
// the parts as templates of command lines) and its table of sizes, both in the folder of the
// add-on. Nothing is compiled for it: a new folder addons\<name>\ with these two files is a new
// library at the next start. The format is explained at the top of addons/pins/library.lua, the
// sample, which is also built into the program (as is its table).
//
// The program reads such a file ONCE, before the first use of `ADDONS`, and keeps its texts for
// the whole run (leaked on purpose: the descriptions of all add-ons are 'static). A built-in
// library.lua is written into its folder with the mark line of ribbon_builtin.rs: a file nobody
// changed gives way to the built-in one of a newer version, a changed one is kept and used.
//
// What data cannot say yet (then the library is written in Rust like fasteners): a number that
// comes from a second table (the pitch of a thread), variants of a size by a flag word (thick,
// pt), the real thread for STL, old words of the core.
use super::library::{self, Button, Item, PartKind, PartLibrary, SizeTable, SIZE_FILE};
use super::{Addon, Place};
use crate::doc::short;
use crate::library_edit::{cell, f, FieldKind, FileTable, Kind};
use crate::luaml::{self, Table, Value};
use crate::pairs::{Form, NO, REST};
use crate::ribbon::{Action, Entry};
use crate::tables::{field, num_cell, TableImpl};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// the libraries that come with the program: name, library.lua, the table of sizes
const BUILT_IN: &[(&str, &str, &str)] = &[("pins", include_str!("pins/library.lua"), include_str!("pins/pins-parallel.lua"))];

/// their files of executions: name of the library, file, text
const BUILT_IN_OFFERS: &[(&str, &str, &str)] = &[("pins", "iso-2338.lua", include_str!("pins/iso-2338.lua"))];

const FILE: &str = "library.lua";

/// the folder of the program; not set: only the built-in libraries (tests, scripts without files)
static BASE: OnceLock<PathBuf> = OnceLock::new();
/// what was wrong with the files, for the note at the start
static PROBLEMS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// the libraries of this folder take part; call it before anything asks for an add-on
pub(crate) fn read_from(base: &Path) {
    let _ = BASE.set(base.to_path_buf());
}

/// the folder of the program, when this run reads files
pub(crate) fn base() -> Option<&'static PathBuf> {
    BASE.get()
}

pub(super) fn problem(text: String) {
    if let Ok(mut p) = PROBLEMS.lock() {
        p.push(text);
    }
}

/// what was wrong with the files of the libraries (empty: nothing)
pub(crate) fn problems() -> String {
    // the folders of the profiles are read now, so that a wrong one is said at the start
    super::profiles::tree::tree();
    let list = PROBLEMS.lock().map(|p| p.join(" | ")).unwrap_or_default();
    if list.is_empty() { list } else { format!("! {list}") }
}

/// every library that is data. `taken`: the names of the add-ons written in Rust
pub(crate) fn libraries(taken: &[&str]) -> Vec<&'static Addon> {
    let mut out: Vec<&'static Addon> = vec![];
    let dir = |n: &str| BASE.get().map(|b| b.join("addons").join(n));
    let read = |n: &str, f: &str| dir(n).and_then(|d| std::fs::read_to_string(d.join(f)).ok());
    // the keys of their panels: E080 to E0EF (F1 is E0F1, the rows of a ribbon set begin at E100)
    let next = |out: &Vec<&'static Addon>| char::from_u32(0xe080 + (out.len() as u32).min(0x6f)).unwrap_or('\u{e080}');
    for (name, text, sizes) in BUILT_IN {
        // the file of the folder, when the person changed it
        let own = read(name, FILE).filter(|t| matches!(crate::ribbon_builtin::judge(t, text, ""), crate::ribbon_builtin::Verdict::Kept { .. }));
        let mine = own.and_then(|t| match build(name, &t, sizes, text, next(&out)) {
            Ok(a) => Some(a),
            Err(e) => {
                problem(format!("addons/{name}/{FILE}: {e} (the built-in one is used)"));
                None
            }
        });
        match mine.map_or_else(|| build(name, text, sizes, text, next(&out)), Ok) {
            Ok(a) => out.push(a),
            Err(e) => problem(format!("the built-in library {name}: {e}")),
        }
    }
    // the folders of the person's own libraries, by name
    let folders = BASE.get().and_then(|b| std::fs::read_dir(b.join("addons")).ok());
    let mut names: Vec<String> = folders.map_or(vec![], |d| d.flatten().filter_map(|e| e.file_name().into_string().ok()).collect());
    // (addons\profiles and addons\profiles-<name> have a format of their own: profiles/tree.rs)
    names.retain(|n| n != "profiles" && !n.starts_with(super::profiles::tree::FOLDER));
    names.sort();
    for name in names {
        let Some(text) = read(&name, FILE).filter(|_| !BUILT_IN.iter().any(|b| b.0 == name)) else { continue };
        let made = match taken.contains(&name.as_str()) {
            true => Err(String::from("an add-on of the program has this name")),
            false => size_name(&text).and_then(|f| {
                let sizes = read(&name, &f).ok_or(format!("its table of sizes {f} is not there"))?;
                build(&name, &text, &sizes, "", next(&out))
            }),
        };
        match made {
            Ok(a) => out.push(a),
            Err(e) => problem(format!("addons/{name}/{FILE}: {e} (this library is left out)")),
        }
    }
    out
}

/// at the start: the library.lua of a built-in library is written when it is missing, or when
/// the one that is there is an older built-in one that nobody changed
pub(crate) fn write_missing(base: &Path, a: &Addon) {
    if a.source.is_empty() {
        return;
    }
    let path = crate::places::addon_dir(base, a.name).join(FILE);
    let old = std::fs::read_to_string(&path);
    if old.as_ref().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) || old.is_ok_and(|t| crate::ribbon_builtin::judge(&t, a.source, "") == crate::ribbon_builtin::Verdict::Replace) {
        let _ = crate::keeping::write(&path, crate::ribbon_builtin::marked(a.source));
    }
}

// ---------------------------------------------------------------- reading the description

pub(super) fn leak(s: impl Into<String>) -> &'static str {
    Box::leak(s.into().into_boxed_str())
}

fn list<T>(v: Vec<T>) -> &'static [T] {
    Box::leak(v.into_boxed_slice())
}

fn once<T>(v: T) -> &'static T {
    Box::leak(Box::new(v))
}

/// a text of the file: there, plain ASCII (the font has no other letters)
pub(super) fn text(t: &Table, key: &str) -> Result<String, String> {
    let s = t.text(key).ok_or(format!("{key} = \"...\" is missing"))?;
    match s.chars().all(|c| (' '..='~').contains(&c)) {
        true => Ok(s.to_string()),
        false => Err(format!("{key}: only plain ASCII letters are possible")),
    }
}

pub(super) fn rows<'a>(t: &'a Table, key: &str) -> Result<Vec<&'a Table>, String> {
    let l = t.table(key).ok_or(format!("the table {key} = {{ ... }} is missing"))?;
    l.list.iter().map(|v| if let Value::Table(r) = v { Ok(r) } else { Err(format!("{key} holds something that is not a table")) }).collect()
}

pub(super) fn texts(t: &Table, key: &str) -> Result<Vec<String>, String> {
    let l = t.table(key).ok_or(format!("the table {key} = {{ ... }} is missing"))?;
    l.list.iter().map(|v| if let Value::Str(s) = v { Ok(s.clone()) } else { Err(format!("{key} holds something that is not a text")) }).collect()
}

/// a name that can stand in a command: small letters, digits and _
pub(super) fn word(s: String) -> Result<String, String> {
    match s.starts_with(|c: char| c.is_ascii_lowercase()) && s.len() <= 24 && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
        true => Ok(s),
        false => Err(format!("\"{s}\" is no name: small letters, digits and _, 24 at most")),
    }
}

// the name of the table of sizes: a file of the same folder
fn size_name(library: &str) -> Result<String, String> {
    let f = text(&luaml::read(library)?, "file")?;
    match f.ends_with(".lua") && f != FILE && !f.starts_with("ribbon-") && !f.starts_with("settings-") && !f.contains(['/', '\\', ':']) {
        true => Ok(f),
        false => Err(format!("file: \"{f}\" is not the name of a table of sizes in this folder")),
    }
}

// one part of the file, read and checked
struct Part {
    label: Template,
    checks: Vec<(Expr, Template)>,
    lines: Vec<Template>,
    numbers: &'static [&'static str],
}

impl Part {
    fn value(&self, v: &[f64]) -> impl Fn(&str) -> f64 {
        let named: Vec<(&'static str, f64)> = self.numbers.iter().copied().zip(v.iter().copied()).collect();
        move |n: &str| named.iter().find(|x| x.0 == n).map_or(0.0, |x| x.1)
    }

    fn build(&self, v: &[f64]) -> Result<Vec<String>, String> {
        let get = self.value(v);
        for (e, say) in &self.checks {
            let x = e.value(&get);
            if !(x.is_finite() && x > 0.0) {
                return Err(say.fill(&get, &short));
            }
        }
        Ok(self.lines.iter().map(|l| l.fill(&get, &|x| format!("{x}"))).collect())
    }
}

// `size`: the word that names the size and the letter before its number (size M8, diameter 6)
fn part(library: &str, size: (&'static str, &str), fields: &[&'static str], norms: &'static [library::Norma], p: &Table) -> Result<(Item, Button, String, String), String> {
    let name = word(text(p, "word")?)?;
    let ((size_word, prefix), first) = (size, fields[0]);
    let at = |e: String| format!("part {name}: {e}");
    let numbers: Vec<&'static str> = texts(p, "numbers").map_err(at)?.into_iter().map(|n| word(n).map(leak)).collect::<Result<_, _>>().map_err(at)?;
    if !numbers.contains(&first) {
        return Err(at(format!("numbers must hold the size ({first})")));
    }
    if let Some(n) = numbers.iter().find(|n| matches!(**n, "name" | "from" | "norm" | crate::pairs::EXACT) || library::EXECUTION.contains(*n) || (**n != "length" && !fields.contains(*n))) {
        return Err(at(format!("the number {n} is no field of the table of sizes")));
    }
    let template = |s: &str| Template::read(s, &numbers);
    let made = Part {
        label: template(&text(p, "label").map_err(at)?).map_err(at)?,
        checks: match p.get("checks") {
            None => vec![],
            Some(_) => rows(p, "checks").and_then(|c| c.into_iter().map(|c| Ok((Expr::read(&text(c, "above_zero")?, &numbers)?, template(&text(c, "say")?)?))).collect()).map_err(at)?,
        },
        lines: texts(p, "lines").and_then(|l| l.iter().map(|s| template(s)).collect()).map_err(at)?,
        numbers: list(numbers.clone()),
    };
    let (made, about, says) = (once(made), text(p, "about").map_err(at)?, leak(text(p, "says").map_err(at)?));
    let cmd = leak(format!("{library}.{name}"));
    let long = numbers.contains(&"length");
    let mut names: Vec<(&'static str, usize)> = numbers.iter().map(|n| (*n, 1)).collect();
    if !numbers.contains(&size_word) {
        names.insert(0, (size_word, 1));
    }
    names.extend([("norm", REST), ("strength", REST), ("material", REST), ("coating", REST), ("density", 1), ("from", 1), ("name", REST), (crate::pairs::EXACT, 0)]);
    let example = format!("{cmd} {size_word} {prefix}6{}", if long { " length 20" } else { "" });
    let keys = made.numbers;
    let item = Item {
        form: Form { cmd, example: leak(format!("{example}   (the other numbers come from the table {library}; or give all of them)")), names: list(names), repeat: NO, text: list([&["norm", "strength", "material", "coating", "from", "name"][..], if prefix.is_empty() { &[] } else { list(vec![size_word]) }].concat()) },
        numbers: keys,
        flags: &[],
        from_row: once(move |_: &crate::library::Library, r: &crate::library::SizeRow, len: f64, _: &[&str]| {
            let v: Vec<f64> = keys.iter().map(|n| if *n == "length" { len } else { r.n(n) }).collect();
            match keys.iter().zip(&v).find(|x| *x.1 <= 0.0) {
                Some((n, _)) => Err(format!("the row has no {n}")),
                None => {
                    let name = made.label.fill(&made.value(&v), &short);
                    Ok((v, name))
                }
            }
        }),
        label: once(move |v: &[f64]| made.label.fill(&made.value(v), &short)),
        lines: once(move |v: &[f64]| made.build(v)),
        upright: matches!(p.get("upright"), Some(Value::Bool(true))),
        finish: |_, _| {},
        bodies: None,
        says,
        norms,
    };
    let button = Button { what: leak(format!("part {name}")), text: leak(text(p, "button").map_err(at)?), cmd, tail: "" };
    Ok((item, button, format!("{cmd:<14} {about}:  {example}"), format!("{cmd} [{size_word} {prefix}6]{} [name <text>]   {about}; {says}", if long { " [length 20]" } else { "" })))
}

/// the description of an add-on from the text of its library.lua and its table of sizes.
/// `source`: the built-in library.lua ("": a library of the person's own)
pub(crate) fn build(folder: &str, library: &str, sizes: &str, source: &'static str, key: char) -> Result<&'static Addon, String> {
    let t = luaml::read(library)?;
    let name = leak(word(text(&t, "name")?)?);
    if name != folder {
        return Err(format!("name = \"{name}\" is not the name of its folder"));
    }
    if name.contains('_') || ["addons", "windows", "table", "step", "ui", "set"].contains(&name) {
        return Err(format!("{name} cannot be the name of an add-on"));
    }
    let title = leak(text(&t, "title")?);
    // what its parts are to the project, and a colour of their own
    let kind = match t.get("kind") {
        None => PartKind::Protected,
        Some(Value::Str(k)) if k == "protected" => PartKind::Protected,
        Some(Value::Str(k)) if k == "stock" => PartKind::Stock,
        Some(_) => return Err(String::from("kind is \"protected\" (bought parts, nothing changes them) or \"stock\" (they are sawn and cut)")),
    };
    let color = match t.get("color") {
        None => None,
        Some(Value::Str(c)) if c.len() == 7 && c.starts_with('#') && c[1..].chars().all(|x| x.is_ascii_hexdigit()) => u32::from_str_radix(&c[1..], 16).ok(),
        Some(_) => return Err(String::from("color is written \"#rrggbb\"")),
    };
    let panel = t.table("panel").ok_or("the table panel = { ... } is missing")?;
    let mut fields: Vec<(&'static str, &'static str)> = vec![];
    for r in rows(&t, "fields")? {
        fields.push((leak(word(text(r, "name")?)?), leak(text(r, "hint")?)));
    }
    let first = fields.first().ok_or("fields is empty")?.0;
    let (size, length) = (t.num("size").filter(|x| *x > 0.0).ok_or("size = <number> is missing")?, t.num("length").filter(|x| *x > 0.0).unwrap_or(20.0));
    let size_word = leak(word(text(&t, "size_word")?)?);
    let prefix = leak(text(&t, "prefix")?);
    if size_word != first && fields.iter().any(|f| f.0 == size_word) {
        return Err(format!("size_word: {size_word} is not the first field of the table"));
    }

    // the table of sizes
    let columns: Vec<&'static str> = fields.iter().map(|x| x.0).collect();
    let shown = columns.clone();
    let table = leak(name);
    let file = Kind(once(FileTable {
        label: leak(format!("{} sizes", text(panel, "title")?)),
        table,
        file: leak(size_name(library)?),
        owner: Some(name),
        builtin: leak(sizes),
        fields: list(fields.iter().map(|x| f(x.0, true, FieldKind::Num, x.1)).collect()),
        identity: once(move |r: &Table| cell(r, first)),
        line: once(move |r: &Table| shown.iter().map(|c| format!("{c} {:<8}", cell(r, c))).collect::<Vec<_>>().join(" ")),
        head: "   the size and the numbers of its parts (mm)",
        ..SIZE_FILE
    }));
    let (read, trouble) = crate::library::read_sizes(file, sizes).map_err(|e| format!("{}: {e}", file.0.file))?;
    if read.is_empty() {
        return Err(format!("{} has no rows{}", file.0.file, trouble.map(|t| format!(" ({t})")).unwrap_or_default()));
    }

    // the norm its parts follow, and the file of the executions it offers
    let norms: &'static [library::Norma] = match (t.get("norm"), t.get("offers")) {
        (None, None) => &[],
        _ => {
            let (norm, of) = (leak(text(&t, "norm")?), leak(text(&t, "offers")?));
            if !of.ends_with(".lua") || of == FILE || of == file.0.file || of.contains(['/', '\\', ':']) {
                return Err(format!("offers: \"{of}\" is not the name of a file of executions in this folder"));
            }
            let own = || BASE.get().and_then(|b| std::fs::read_to_string(b.join("addons").join(name).join(of)).ok());
            let words = BUILT_IN_OFFERS.iter().find(|b| b.0 == name && b.1 == of).map(|b| b.2.to_string()).or_else(own).ok_or(format!("its file of executions {of} is not there"))?;
            let table = leak(crate::luaml::read(&words)?.named.iter().find(|x| matches!(x.1, Value::Table(_))).map(|x| x.0.clone()).ok_or(format!("{of} holds no table"))?);
            let kind = Kind(once(FileTable { label: leak(format!("{} {norm}", text(panel, "title")?)), table, file: of, owner: Some(name), builtin: leak(words), ..library::OFFER_FILE }));
            crate::library::read_words(kind, kind.builtin()).map_err(|e| format!("{of}: {e}"))?;
            list(vec![library::Norma { name: norm, flag: "", offers: kind }])
        }
    };

    // the parts
    let (mut items, mut buttons, mut operations, mut help) = (vec![], vec![], String::new(), format!("# {name}\n"));
    for p in rows(&t, "parts")? {
        let (i, b, o, h) = part(name, (size_word, prefix), &columns, norms, p)?;
        if items.iter().any(|x: &Item| x.form.cmd == i.form.cmd) {
            return Err(format!("the part {} is there twice", i.form.cmd));
        }
        items.push(i);
        buttons.push(b);
        operations += &format!("{o}\n");
        help += &format!("{h}\n");
    }
    let sample = leak(format!("{} {size_word} {prefix}{size}{}", items.first().ok_or("parts is empty")?.form.cmd, if items[0].numbers.contains(&"length") { format!(" length {length}") } else { String::new() }));
    operations += &format!("What is left out is taken from the settings; the sizes: table {name}.");
    let operations = leak(operations);
    let library = once(PartLibrary {
        name,
        kind,
        color,
        sizes: file,
        series: &[],
        choices: &[],
        second: None,
        size_word,
        prefix,
        size_key: "size_mm",
        size_like: 8.0,
        size_text: leak(text(panel, "size_text")?),
        items: list(items),
        key,
        title: leak(text(panel, "title")?),
        hint: leak(text(panel, "hint")?),
        buttons: list(buttons),
        extra: None,
        ok: None,
        table,
    });
    let mut edit: Vec<crate::tables::Field> = fields.iter().map(|x| field(x.0, true, x.1)).collect();
    edit.push(field("preferred", false, "on or off"));
    let sizes_list: &'static SizeTable = once(SizeTable {
        name: table,
        kind: table,
        title: file.0.label,
        page: "Sizes",
        owner: name,
        file,
        columns: list(columns.clone()),
        fields: list(edit),
        key: once(move |r: &Table| format!("{prefix}{}", num_cell(r, first))),
        cells: once(move |_: &crate::app::App, r: &Table| columns.iter().enumerate().map(|(i, c)| format!("{}{}", if i == 0 { prefix } else { "" }, num_cell(r, c))).collect()),
        uses: |_, _| vec![],
        current: once(move |app: &crate::app::App| library::current(app, library)),
    });

    // the buttons: the rows of the file, read like those of a set file
    let ribbon = once(t.table("ribbon").ok_or("the table ribbon = { ... } is missing")?.clone());
    let row_list = |set: &str| ribbon.table(set).or(ribbon.table("default")).map(|r| r.list.clone()).unwrap_or_default();
    let opens = leak(format!("ui {name}.panel"));
    let at = row_list("default").iter().find_map(|v| match v {
        Value::Table(r) if r.text("run") == Some(opens) => Some((leak(r.text("tab")?), leak(r.text("group")?), leak(r.text("label")?))),
        _ => None,
    });
    let (tab, group, label) = at.ok_or(format!("ribbon.default needs a button with run = \"{opens}\""))?;
    let icon = leak(text(panel, "icon").unwrap_or_else(|_| String::from("std.library")));
    if !crate::icons::known(icon) {
        return Err(format!("panel: there is no icon {icon}"));
    }
    let action = leak(format!("{name}.panel"));
    Ok(once(Addon {
        name,
        title,
        about: leak(text(&t, "about")?),
        switch: (leak(format!("addons.{name}")), "on", leak(format!("the library {name} ({title}): on or off. Command: set addons.{name} off"))),
        settings: list(vec![
            (leak(format!("{name}.size_mm")), leak(format!("{size}")), "the size the panel starts with; also that of a command that names none"),
            (leak(format!("{name}.length_mm")), leak(format!("{length}")), "the length it starts with"),
            (leak(format!("{name}.execution")), "", "the execution of a part whose command names none: strength .. material .. coating ..; empty: nothing is said"),
            (leak(format!("windows.{name}")), "", ""),
        ]),
        settings_page: Some(library.title),
        files: list(std::iter::once(file).chain(norms.iter().map(|n| n.offers)).collect()),
        tables: list(vec![sizes_list as &dyn TableImpl]),
        operations,
        help: leak(help),
        normalize: once(move |w: &str, args: &[String], _: &crate::pairs::Ctx| library::normalize(library, w, args).unwrap_or_else(|| Err(format!("{w}: the operations of the add-on {name}:\n{operations}")))),
        library: Some(library),
        register: once(move |r: &mut crate::ribbon::Registry| {
            r.add(Action::new(action, label, icon, key, library.hint).lit(move |a: &crate::app::App| a.fast().as_ref().is_some_and(|f| f.lib.name == name)));
            r.place(tab, group, action);
        }),
        // its buttons stand in tabs of the core
        place: once(move |set: &str| Place { tab: row_list(set).iter().find_map(|v| if let Value::Table(r) = v { r.text("tab").map(leak) } else { None }).unwrap_or(tab), after: &[] }),
        rows: once(move |set: &str| -> Vec<Entry> {
            let made = row_list(set).into_iter().map(|v| if let Value::Table(r) = v { crate::ribbon::entry_of(&r, crate::ribbon::registry()) } else { Err(String::from("not a table")) });
            made.filter_map(Result::ok).collect()
        }),
        sample: list(vec![sample]),
        source,
        ..Addon::NONE
    }))
}

// ---------------------------------------------------------------- formulas and templates

/// a text with formulas in braces: "circle at 0 0 radius {diameter / 2}"
pub(super) struct Template(Vec<(String, Option<Expr>)>);

impl Template {
    pub(super) fn read(s: &str, names: &[&'static str]) -> Result<Template, String> {
        let (mut out, mut rest) = (vec![], s);
        while let Some((before, after)) = rest.split_once('{') {
            let (formula, tail) = after.split_once('}').ok_or(format!("\"{s}\": a {{ without its }}"))?;
            out.push((before.to_string(), Some(Expr::read(formula, names)?)));
            rest = tail;
        }
        out.push((rest.to_string(), None));
        Ok(Template(out))
    }

    pub(super) fn fill(&self, get: &dyn Fn(&str) -> f64, show: &dyn Fn(f64) -> String) -> String {
        self.0.iter().map(|(t, e)| format!("{t}{}", e.as_ref().map(|e| show(e.value(get))).unwrap_or_default())).collect()
    }
}

#[derive(Debug)]
pub(super) enum Expr {
    Num(f64),
    Name(&'static str),
    /// + - * /, or a function of two numbers (min: m, max: M)
    Two(char, Box<Expr>, Box<Expr>),
    /// - (n), sqrt (q), sin, cos, tan of degrees (s, c, t)
    One(char, Box<Expr>),
}

/// how deep a formula may go
const DEPTH: usize = 40;

impl Expr {
    pub(super) fn read(s: &str, names: &[&'static str]) -> Result<Expr, String> {
        let mut r = Reader { c: s.chars().filter(|c| !c.is_whitespace()).collect(), at: 0, names };
        let e = r.sum(0).map_err(|e| format!("formula \"{}\": {e}", s.trim()))?;
        match r.c.get(r.at) {
            None => Ok(e),
            Some(c) => Err(format!("formula \"{}\": {c} is not expected there", s.trim())),
        }
    }

    pub(super) fn value(&self, get: &dyn Fn(&str) -> f64) -> f64 {
        match self {
            Expr::Num(x) => *x,
            Expr::Name(n) => get(n),
            Expr::Two(o, a, b) => {
                let (a, b) = (a.value(get), b.value(get));
                match o {
                    '+' => a + b,
                    '-' => a - b,
                    '*' => a * b,
                    '/' => a / b,
                    'm' => a.min(b),
                    _ => a.max(b),
                }
            }
            Expr::One(o, a) => {
                let a = a.value(get);
                match o {
                    'n' => -a,
                    'q' => a.sqrt(),
                    's' => a.to_radians().sin(),
                    'c' => a.to_radians().cos(),
                    _ => a.to_radians().tan(),
                }
            }
        }
    }
}

struct Reader<'a> {
    c: Vec<char>,
    at: usize,
    names: &'a [&'static str],
}

impl Reader<'_> {
    fn take(&mut self, wish: &[char]) -> Option<char> {
        let c = self.c.get(self.at).copied().filter(|c| wish.contains(c))?;
        self.at += 1;
        Some(c)
    }

    fn need(&mut self, c: char) -> Result<(), String> {
        self.take(&[c]).map(|_| ()).ok_or(format!("{c} is missing"))
    }

    fn sum(&mut self, deep: usize) -> Result<Expr, String> {
        let mut a = self.product(deep)?;
        while let Some(o) = self.take(&['+', '-']) {
            a = Expr::Two(o, Box::new(a), Box::new(self.product(deep)?));
        }
        Ok(a)
    }

    fn product(&mut self, deep: usize) -> Result<Expr, String> {
        let mut a = self.one(deep)?;
        while let Some(o) = self.take(&['*', '/']) {
            a = Expr::Two(o, Box::new(a), Box::new(self.one(deep)?));
        }
        Ok(a)
    }

    fn one(&mut self, deep: usize) -> Result<Expr, String> {
        if deep > DEPTH {
            return Err(String::from("too many brackets"));
        }
        if self.take(&['-']).is_some() {
            return Ok(Expr::One('n', Box::new(self.one(deep + 1)?)));
        }
        if self.take(&['(']).is_some() {
            let e = self.sum(deep + 1)?;
            self.need(')')?;
            return Ok(e);
        }
        let from = self.at;
        while self.c.get(self.at).is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.')) {
            self.at += 1;
        }
        let w: String = self.c[from..self.at].iter().collect();
        if w.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
            return w.parse().map(Expr::Num).map_err(|_| format!("{w} is no number"));
        }
        let two = matches!(w.as_str(), "min" | "max");
        let sign = match w.as_str() {
            "" => return Err(String::from("a number or a name is missing")),
            "sqrt" => 'q',
            "sin" => 's',
            "cos" => 'c',
            "tan" => 't',
            "min" => 'm',
            "max" => 'M',
            _ => return self.names.iter().find(|n| **n == w).map(|n| Expr::Name(n)).ok_or(format!("{w} is not one of the numbers ({})", self.names.join(", "))),
        };
        self.need('(')?;
        let a = Box::new(self.sum(deep + 1)?);
        let e = if two {
            self.need(',')?;
            Expr::Two(sign, a, Box::new(self.sum(deep + 1)?))
        } else {
            Expr::One(sign, a)
        };
        self.need(')')?;
        Ok(e)
    }
}

#[cfg(test)]
mod tests;
