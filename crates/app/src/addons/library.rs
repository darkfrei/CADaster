// what every LIBRARY OF STANDARD PARTS shares (fasteners, pins, bearings, and those to come:
// steel sections ...). A library is an add-on whose parts come from a TABLE OF SIZES:
//
//   size table (a file of rows) -> row -> numbers of the part -> command lines -> body
//
// The library supplies: the file of sizes (library_edit.rs `FileTable`), its parts (`Item`: the
// names of the numbers, how a row gives them, the lines that build the body) and the buttons of
// its panel. This module supplies: reading `<library>.<part> <size> length 30`, writing the
// numbers of the row into the command (the project log never depends on a table), building the
// row of the tree, the panel, and the table window with the columns preferred and used.
//
// The word `from <key>` in the written-out command names the table row the numbers came from.
// The part keeps it (`Doc::made_from`), so the column "used" and the command `list` know the row
// even after the table was changed. Numbers typed by hand have no `from`.
use crate::panels::{self, Panel};
use crate::app::App;
use crate::doc::{short, Doc};
use crate::library::SizeRow;
use crate::library_edit::{FileTable, Kind};
use crate::luaml;
use crate::pairs::{self, Form, Norm, Out, Pairs};
use crate::tables::{self, Field, Row, Rows, TableImpl};
use crate::view::{Canvas, CHAR_W};

/// the numbers of a part, in the order of `Item::numbers`, and its name when none is given
pub(crate) type Made = Result<(Vec<f64>, String), String>;

/// one part of a library: a bolt, a nut, a pin. (`&dyn Fn`: the functions of a library that is
/// data carry its templates with them, data.rs)
pub(crate) struct Item {
    /// the command `<library>.<part>`: its names (the size word, the numbers, flags, `from`,
    /// `name`) and its example
    pub form: Form,
    /// the names of the numbers that describe the part completely, in the order of `lines`
    pub numbers: &'static [&'static str],
    /// words that choose another row of numbers (thick, pt)
    pub flags: &'static [&'static str],
    /// the numbers of the part from the row of its size: the library (for a second table), the
    /// row, the length (0 for a part without one) and the flags that were given
    pub from_row: &'static (dyn Fn(&crate::library::Library, &SizeRow, f64, &[&str]) -> Made + Sync),
    /// what the part is, from its numbers: "Bolt M8x30"
    pub label: &'static (dyn Fn(&[f64]) -> String + Sync),
    /// the command lines that build the body, or why these numbers make none
    pub lines: &'static (dyn Fn(&[f64]) -> Result<Vec<String>, String> + Sync),
    /// the first sketch stands upright (a turned body: the axis of the turn is the Z of the part)
    pub upright: bool,
    /// what else the part gets (the thread for printing)
    pub finish: fn(&mut Doc, &[f64]),
    /// a part of several bodies (a bearing): those beside the one the lines make, in the
    /// coordinates of the part. None: one body
    pub bodies: Option<fn(&[f64]) -> Result<Vec<cadaster_kernel::Body>, String>>,
    /// where the origin lies, for the answer
    pub says: &'static str,
    /// the norms it follows and the executions (strength, material, coating) each of them offers; the first is that of a
    /// command without a flag. Empty: nothing is known, every word is taken as it is given
    pub norms: &'static [Norma],
}

/// a norm of a part of a library, with its file of executions
#[derive(Clone, Copy)]
pub(crate) struct Norma {
    pub name: &'static str,
    /// the flag of the command that chooses it (thick); empty: without a flag
    pub flag: &'static str,
    /// one row per execution that can be had: rows are switched off in the settings, like sizes
    pub offers: Kind,
}

/// the words of an execution in a command, in the order of the log; the forms of all parts have them
pub(crate) const EXECUTION: [&str; 4] = ["strength", "material", "coating", "density"];

/// the fields of a row of a file of executions
pub(crate) const OFFER_FIELDS: &[crate::library_edit::Field] = &[
    crate::library_edit::f("strength", false, crate::library_edit::FieldKind::Text, "strength class or hardness, as it is called when ordering: 8.8, A2-70, 200 HV"),
    crate::library_edit::f("material", true, crate::library_edit::FieldKind::Text, "steel, stainless ..."),
    crate::library_edit::f("coating", false, crate::library_edit::FieldKind::Text, "plain, zinc, hot-dip ..."),
    crate::library_edit::f("density", true, crate::library_edit::FieldKind::Num, "g/cm3"),
];

/// the file holds executions (texts), not sizes
pub(crate) fn is_offers(k: &Kind) -> bool {
    k.0.owner.is_some() && k.fields().iter().any(|f| f.kind == crate::library_edit::FieldKind::Text)
}

/// the start of the description of a file of executions (`..OFFER_FILE`)
pub(crate) const OFFER_FILE: FileTable = FileTable {
    fields: OFFER_FIELDS,
    sorted: false,
    identity: &|r| ["strength", "material", "coating"].iter().filter_map(|n| r.text(n)).collect::<Vec<_>>().join(" "),
    line: &|r| format!("{:<10} {:<22} {:<14} {:>5}", r.text("strength").unwrap_or("-"), r.text("material").unwrap_or("-"), r.text("coating").unwrap_or("-"), crate::library_edit::cell(r, "density")),
    head: "   strength   material               coating        g/cm3",
    ..SIZE_FILE
};

impl Item {
    /// the word after the dot
    fn word(&self) -> &'static str {
        self.form.cmd.split_once('.').map_or(self.form.cmd, |w| w.1)
    }
    fn long(&self) -> bool {
        self.numbers.contains(&"length")
    }
    /// every number is written out
    fn complete(&self, p: &Pairs) -> bool {
        self.numbers.iter().all(|n| p.has(n))
    }
}

/// a number of the parts that is written as a WORD (suffix 2Z, detail simple): the command and
/// the project line hold the word, the functions of the part get its place in the list, from 1.
/// Left out, it is taken from the setting <library>.<name> and written into the command
pub(crate) struct Choice {
    pub name: &'static str,
    /// its line in the panel
    pub label: &'static str,
    pub words: &'static [&'static str],
    /// the names of its three boxes in the panel: the one before, the word itself, the next one
    pub boxes: [&'static str; 3],
}

impl Choice {
    /// the place of a word from 0, capitals or not
    pub(crate) fn place(&self, word: &str) -> Option<usize> {
        self.words.iter().position(|w| w.eq_ignore_ascii_case(word.trim_matches('"')))
    }
}

/// one of several size tables of a library (a series): its name in the panel, its file, and the
/// name of its list in the command `table`
pub(crate) struct Series {
    pub name: &'static str,
    pub sizes: Kind,
    pub table: &'static str,
}

/// a command in a second form, turned into the one with the size; None: it is not in that form
pub(crate) type Second = fn(&crate::library::Library, &str) -> Option<Result<String, String>>;

/// how many words of a command the panel can choose
const CHOICES: usize = 4;

/// a button of the panel: its place name, its text and the command it runs (the size, and the
/// length for a part that has one, are written after the first word)
pub(crate) struct Button {
    pub what: &'static str,
    pub text: &'static str,
    pub cmd: &'static str,
    /// words after the size
    pub tail: &'static str,
}

/// a wide button under the others that does something else (the printed thread)
pub(crate) struct Extra {
    pub what: &'static str,
    /// how many of the three columns it takes
    pub columns: usize,
    pub text: fn(&App) -> String,
    pub press: fn(&mut App),
}

/// what the parts of a library are to the project
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PartKind {
    /// bought as they are (bolts, pins): nothing changes them (protect.rs), a copy is an
    /// ordinary part
    Protected,
    /// stock (profiles): sawn, drilled and cut like any part; a copy is stock too
    Stock,
}

/// what a part is: made by a library, or marked by hand with fasteners.standard (protected
/// too, until the mark is taken off); None: an ordinary part
pub(crate) fn kind_of(d: &Doc) -> Option<PartKind> {
    d.standard.as_ref()?;
    Some(d.library.and_then(super::find).and_then(|a| a.library.map(|l| l.kind).or(a.parts)).unwrap_or(PartKind::Protected))
}

pub(crate) fn protected(d: &Doc) -> bool {
    kind_of(d) == Some(PartKind::Protected)
}

/// the colour a part of a library is drawn in: that of its library, else the one of the look
/// settings; None: an ordinary part
pub(crate) fn colour_of(d: &Doc, set: &crate::settings::Settings) -> Option<u32> {
    let kind = kind_of(d)?;
    let own = d.library.and_then(super::find).and_then(|a| a.library).and_then(|l| l.color);
    Some(own.unwrap_or_else(|| set.color(if kind == PartKind::Stock { "colors.stock_part" } else { "colors.standard_part" })))
}

/// a library of standard parts
pub(crate) struct PartLibrary {
    /// the name of the add-on
    pub name: &'static str,
    /// what its parts are, and a colour of their own instead of that of the settings
    pub kind: PartKind,
    pub color: Option<u32>,
    /// the file of sizes; its first field is the size. A library with several files lists all of
    /// them in `series` (the first one is `sizes` too); empty: only this one
    pub sizes: Kind,
    pub series: &'static [Series],
    /// the numbers that are written as words
    pub choices: &'static [Choice],
    /// another way to name the size (d 20 series 62)
    pub second: Option<Second>,
    /// how a command names the size: `size M8` or `diameter 6`, and the letter before the number
    pub size_word: &'static str,
    pub prefix: &'static str,
    /// the last part of the setting with the starting size, and a size for the messages
    pub size_key: &'static str,
    pub size_like: f64,
    /// what the panel writes before the size
    pub size_text: &'static str,
    pub items: &'static [Item],
    /// the panel: its key (the ribbon action sends it), its title, the note when it opens
    pub key: char,
    pub title: &'static str,
    pub hint: &'static str,
    pub buttons: &'static [Button],
    pub extra: Option<Extra>,
    /// what OK in the header (and Enter) makes before the panel closes; None: it only closes
    pub ok: Option<Button>,
    /// the name of the table in the command `table` (its list opens from the panel)
    pub table: &'static str,
}

impl PartLibrary {
    /// the size of a row of the table of sizes
    pub(crate) fn size_of(&self, r: &SizeRow) -> f64 {
        self.sizes.fields().first().map_or(0.0, |f| r.n(f.name))
    }
    /// the key of a size: M8, or 6
    pub(crate) fn key_of(&self, size: f64) -> String {
        format!("{}{size}", self.prefix)
    }
    fn item(&self, cmd_word: &str) -> Option<&'static Item> {
        self.items.iter().find(|i| i.form.cmd == cmd_word)
    }
    fn set_size(&self) -> String {
        format!("{}.{}", self.name, self.size_key)
    }
    fn like(&self) -> String {
        self.key_of(self.size_like)
    }
    fn choice(&self, number: &str) -> Option<&'static Choice> {
        self.choices.iter().find(|c| c.name == number)
    }
    /// its files of sizes and the names of their lists
    pub(crate) fn tables(&self) -> Vec<(Kind, &'static str)> {
        match self.series {
            [] => vec![(self.sizes, self.table)],
            all => all.iter().map(|s| (s.sizes, s.table)).collect(),
        }
    }
    fn table_of(&self, series: usize) -> (Kind, &'static str) {
        self.series.get(series).map_or((self.sizes, self.table), |s| (s.sizes, s.table))
    }
    fn set_length(&self) -> String {
        format!("{}.length_mm", self.name)
    }
}

// ---------------------------------------------------------------- the commands

/// the form of a command of a library
pub(crate) fn form_of(l: &PartLibrary, cmd: &str) -> Option<&'static Form> {
    l.item(cmd).map(|i| &i.form)
}

/// a size as a number: `M8`, `m8` or `8` (a library without a letter: only the number)
fn size_number(l: &PartLibrary, text: &str) -> Option<f64> {
    let t = text.trim_matches('"');
    let t = match l.prefix {
        "" => t,
        p => t.strip_prefix(p).or_else(|| t.strip_prefix(&p.to_lowercase()))?,
    };
    t.replace(',', ".").parse::<f64>().ok().filter(|d| d.is_finite() && *d > 0.0)
}

// the pairs of a command, checked as far as this can be done without the table
fn read(l: &PartLibrary, it: &Item, args: &[String]) -> Result<Pairs, String> {
    let f = &it.form;
    if args.first().is_some_and(|a| pairs::is_number(a) || (!l.prefix.is_empty() && size_number(l, a).is_some())) {
        return Err(pairs::refuse(f, &format!("write name value pairs, not the bare {}", args[0])));
    }
    let p = pairs::parse(f, args)?;
    for c in l.choices {
        if let Some(w) = p.one(c.name).filter(|w| c.place(w).is_none()) {
            return Err(pairs::refuse(f, &format!("{} is {}, not {w}", c.name, c.words.join(", "))));
        }
    }
    if it.complete(&p) {
        return Ok(p);
    }
    let Some(s) = p.one(l.size_word) else {
        // without a size every number is needed: the first one that is missing is named
        let missing = it.numbers.iter().find(|n| !p.has(n)).unwrap_or(&"");
        return Err(pairs::refuse(f, &format!("{missing} is missing (or give a {} of the table: {} {})", l.size_word, l.size_word, l.like())));
    };
    if size_number(l, s).is_none() {
        return Err(pairs::refuse(f, &format!("{} looks like {}, not {s}", l.size_word, l.like())));
    }
    if let Some(n) = it.numbers.iter().find(|n| p.has(n) && **n != "length" && **n != l.size_word && l.choice(n).is_none()) {
        return Err(pairs::refuse(f, &format!("with a {} the numbers come from the library: do not give {n} (or give all of them)", l.size_word)));
    }
    if it.long() && !p.has("length") {
        return Err(pairs::refuse(f, "length is missing"));
    }
    Ok(p)
}

/// `<library>.<part> ...` for the project: `pos` is the text its arm library.part reads
pub(crate) fn normalize(l: &PartLibrary, word: &str, args: &[String]) -> Option<Result<Norm, String>> {
    let it = l.item(word)?;
    Some(read(l, it, args).map(|p| {
        let mut o = Out::new();
        // the canonical order is that of the form
        for (n, _) in it.form.names {
            if let Some(v) = p.get(n).filter(|_| *n == "norm" || EXECUTION[..3].contains(n)) {
                // (texts with spaces: one word of the line)
                o.put(n, vec![format!("\"{}\"", v.iter().map(|w| w.trim_matches('"')).collect::<Vec<_>>().join(" "))]);
            } else if let Some(v) = p.get(n) {
                o.put(n, v.clone());
            }
        }
        let name = p.get("name").map(|v| v.join(" ")).unwrap_or_default();
        let numbers = match it.complete(&p) {
            true => {
                let number = |n: &&str| {
                    let w = p.one(n).unwrap_or("0");
                    l.choice(n).and_then(|c| c.place(w)).map_or(w.to_string(), |k| (k + 1).to_string())
                };
                it.numbers.iter().map(number).collect::<Vec<_>>().join(" ")
            }
            // the window did not write the numbers in: the arm refuses it
            false => String::from("?"),
        };
        o.finish(it.form.cmd, format!("library.part {} {} \"{}\" {numbers} {name}", l.name, it.word(), p.one("from").unwrap_or("-").trim_matches('"')))
    }))
}

/// the size and the length of the settings for a command that lacks them
pub(crate) fn window_defaults(app: &App, l: &PartLibrary, cmd: &str) -> Option<(String, Vec<String>)> {
    let it = l.item(cmd.split_whitespace().next()?)?;
    let second = match l.second.and_then(|f| f(&app.lib, cmd)) {
        // written_out says what is wrong with it
        Some(Err(_)) => return None,
        found => found.and_then(Result::ok),
    };
    let cmd = second.as_deref().unwrap_or(cmd);
    let given = |n: &str| pairs::has_word(cmd, n);
    let numbers = it.numbers.iter().any(|n| *n != "length" && *n != l.size_word && l.choice(n).is_none() && given(n));
    if numbers && l.choices.is_empty() {
        return None;
    }
    let mut extra: Vec<(&str, String)> = l.choices.iter().filter(|c| it.numbers.contains(&c.name) && !given(c.name)).map(|c| (c.name, app.set.s(&format!("{}.{}", l.name, c.name)).trim().to_string())).collect();
    if numbers {
        return Some(pairs::with_defaults(cmd, &extra));
    }
    if !EXECUTION.iter().any(|n| given(n)) {
        extra.extend(usual(app, l, it, cmd));
    }
    if !given(l.size_word) {
        extra.push((l.size_word, format!("{}{}", l.prefix, app.set.s(&l.set_size()).trim())));
    }
    if it.long() && !given("length") {
        extra.push(("length", app.set.s(&l.set_length()).trim().to_string()));
    }
    Some(pairs::with_defaults(cmd, &extra))
}

/// the execution of the setting <library>.execution, when the norm of the part has it
fn usual(app: &App, l: &PartLibrary, it: &Item, cmd: &str) -> Vec<(&'static str, String)> {
    let text = app.set.s(&format!("{}.execution", l.name)).trim().to_string();
    if text.is_empty() {
        return vec![];
    }
    let t = pairs::tokens(&text);
    let Ok(p) = pairs::parse(&it.form, &t) else { return vec![] };
    let flags: Vec<&str> = it.flags.iter().copied().filter(|f| pairs::has_word(cmd, f)).collect();
    match execution(&app.lib, it, &p, &flags) {
        Ok(_) => EXECUTION.iter().filter_map(|n| Some((*n, format!("\"{}\"", p.get(n)?.join(" ").replace('"', ""))))).map(|(n, v)| (n, if n == "density" { v.replace('"', "") } else { v })).collect(),
        Err(_) => vec![],
    }
}

/// a command with a size, every number of the table row written out; None: not a part of this
/// library, or its numbers are given
pub(crate) fn written_out(lib: &crate::library::Library, l: &PartLibrary, cmd: &str) -> Option<Result<String, String>> {
    let it = l.item(cmd.split_whitespace().next()?)?;
    let second = match l.second.and_then(|f| f(lib, cmd)) {
        Some(Err(e)) => return Some(Err(e)),
        Some(Ok(c)) => Some(c),
        None => None,
    };
    let t = pairs::tokens(second.as_deref().unwrap_or(cmd));
    let p = match read(l, it, &t[1..]) {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    if it.complete(&p) {
        return None;
    }
    Some((|| {
        let size = p.one(l.size_word).and_then(|s| size_number(l, s)).ok_or("no size")?;
        let key = l.key_of(size);
        let same = |r: &&SizeRow| (l.size_of(r) - size).abs() < num!(length.same_point.model);
        let tables = l.tables();
        let found = tables.iter().filter_map(|t| lib.sizes(t.0).iter().filter(same).min_by_key(|r| r.off).map(|r| (r, t.0))).min_by_key(|f| f.0.off);
        let place = format!("addons/{}/{}", l.name, found.map_or(l.sizes, |f| f.1).0.file);
        let row = match found {
            Some((r, k)) if r.off => return Err(format!("{key} is switched off in the settings (settings window, page {})", k.label())),
            Some((r, _)) => r,
            None if !l.series.is_empty() => {
                let have: Vec<String> = l.series.iter().map(|s| {
                    let rows = lib.sizes_on(s.sizes);
                    match (rows.first(), rows.last()) {
                        (Some(a), Some(b)) => format!("series {}: {} to {}", s.name, l.key_of(l.size_of(a)), l.key_of(l.size_of(b))),
                        _ => format!("series {}: no rows", s.name),
                    }
                }).collect();
                return Err(format!("{key} is not in the tables of addons/{} ({}). The list: table {}", l.name, have.join(", "), l.table));
            }
            None => {
                let have: Vec<String> = lib.sizes_on(l.sizes).iter().map(|r| l.key_of(l.size_of(r))).collect();
                return Err(format!("{key} is not in {place} (it has {})", have.join(", ")));
            }
        };
        let length = match it.long() {
            true => p.one("length").map(pairs::value).filter(|x| *x > 0.0).ok_or_else(|| pairs::refuse(&it.form, "length is a number above 0"))?,
            false => 0.0,
        };
        let mut flags: Vec<&str> = it.flags.iter().copied().filter(|f| p.has(f)).collect();
        // the words that were chosen, in the spelling of the list
        flags.extend(l.choices.iter().filter(|c| it.numbers.contains(&c.name)).map(|c| c.words[p.one(c.name).and_then(|w| c.place(w)).unwrap_or(0)]));
        let (v, name) = (it.from_row)(lib, row, length, &flags).map_err(|e| format!("{key}: {e} ({place})"))?;
        let mut out = it.form.cmd.to_string();
        for (n, x) in it.numbers.iter().zip(&v) {
            match l.choice(n).and_then(|c| c.words.get((*x as usize).wrapping_sub(1))) {
                Some(w) => out += &format!(" {n} {w}"),
                None => out += &format!(" {n} {x}"),
            }
        }
        let (words, _) = execution(lib, it, &p, &flags)?;
        out += &words;
        let name = p.get("name").map_or(name, |v| v.join(" "));
        let exact = if p.has("name") && p.has(pairs::EXACT) { " exact_name" } else { "" };
        Ok(format!("{out} from {key} name {name}{exact}"))
    })())
}

/// the words of an execution a command gives, completed from the file of its norm: ` strength "8.8" material "steel" ...`.
/// None given: nothing is said (the setting <library>.execution may name one). A row that is switched off, or none: refused
fn execution(lib: &crate::library::Library, it: &Item, p: &Pairs, flags: &[&str]) -> Result<(String, Option<Norma>), String> {
    let norm = it.norms.iter().find(|n| !n.flag.is_empty() && flags.contains(&n.flag)).or(it.norms.iter().find(|n| n.flag.is_empty())).copied();
    let plain = |v: &str| v.trim_matches('"').trim().to_string();
    let given: Vec<(&str, String)> = EXECUTION.iter().filter_map(|n| Some((*n, plain(&p.get(n)?.join(" "))))).collect();
    let mut out = String::new();
    // (only what the numbers of the part cannot tell again is written out)
    if let Some(n) = norm.filter(|n| !n.flag.is_empty()) {
        out += &format!(" norm \"{}\"", n.name);
    }
    if given.is_empty() {
        return Ok((out, norm));
    }
    let put = |out: &mut String, n: &str, v: &str| *out += &if n == "density" { format!(" {n} {v}") } else { format!(" {n} \"{v}\"") };
    let rows = norm.map_or(&[][..], |n| lib.sizes(n.offers));
    let (Some(norm), false) = (norm, rows.is_empty()) else {
        given.iter().for_each(|(n, v)| put(&mut out, n, v));
        return Ok((out, norm));
    };
    let cell = |r: &SizeRow, n: &str| r.texts.get(n).cloned().unwrap_or_default();
    // (zinc finds "zinc plated", 8.8 only 8.8)
    let near = |have: &str, want: &str, n: &str| have.eq_ignore_ascii_case(want) || (n != "strength" && have.to_lowercase().starts_with(&format!("{} ", want.to_lowercase())));
    let fits = |r: &&SizeRow| given.iter().filter(|g| g.0 != "density").all(|(n, v)| near(&cell(r, n), v, n));
    let words = |r: &SizeRow| ["strength", "material", "coating"].iter().map(|n| cell(r, n)).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ");
    let place = format!("addons/{}/{}", norm.offers.0.owner.unwrap_or(""), norm.offers.0.file);
    let asked = given.iter().map(|g| format!("{} {}", g.0, g.1)).collect::<Vec<_>>().join(", ");
    let row = match (rows.iter().filter(|r| !r.off).find(fits), rows.iter().find(fits)) {
        (Some(r), _) => r,
        (None, Some(r)) => return Err(format!("{}: {} is switched off in the settings (settings window, page {})", norm.name, words(r), norm.offers.label())),
        _ => return Err(format!("{}: no execution with {asked} in {place}. It has: {}", norm.name, rows.iter().filter(|r| !r.off).map(words).collect::<Vec<_>>().join("; "))),
    };
    for n in ["strength", "material", "coating"] {
        let v = cell(row, n);
        if !v.is_empty() {
            put(&mut out, n, &v);
        }
    }
    let density = given.iter().find(|g| g.0 == "density").map_or(format!("{}", row.n("density")), |g| g.1.clone());
    put(&mut out, "density", &density);
    Ok((out, Some(norm)))
}

/// what a library.part line says without building it: the project looks whether the model is there already
pub(crate) struct Said {
    /// what the part is (Bolt M8x30), and the name that was wished for the row
    pub label: String,
    pub wish: Option<String>,
    /// the command with every number: the same text is the same body
    pub model: String,
    pub norm: String,
    pub made_from: Option<(&'static str, String)>,
    pub says: &'static str,
    /// a bought part: rows of the same model share one body. Stock is sawn piece by piece: each has its own
    pub shared: bool,
}

/// a number of a model (`Said::model` without its command) by its name
pub(crate) fn number_of<'a>(cmd: &str, name: &str, numbers: &[&'a str]) -> Option<&'a str> {
    let it = super::ADDONS.iter().filter_map(|a| a.library).find_map(|l| l.item(cmd))?;
    numbers.get(it.numbers.iter().position(|n| *n == name)?).copied()
}

/// `w`: library, part, the table row or -, the numbers, the name (as `make` reads them)
pub(crate) fn read_line(w: &[&str]) -> Result<Said, String> {
    let gone = || format!("no part {} of the library {}", w.get(1).unwrap_or(&""), w.first().unwrap_or(&""));
    let l = w.first().and_then(|n| super::find(n)).and_then(|a| a.library).ok_or_else(gone)?;
    let it = l.items.iter().find(|i| w.get(1) == Some(&i.word())).ok_or_else(gone)?;
    let count = it.numbers.len();
    let v: Vec<f64> = w.iter().skip(3).take(count).filter_map(|s| s.replace(',', ".").parse().ok()).filter(|x: &f64| x.is_finite() && *x > 0.0).collect();
    if v.len() != count {
        return Err(format!("{} needs a {} of the size table or all its numbers, each above 0: {}. Example: {}", it.form.cmd, l.size_word, it.numbers.join(", "), it.form.example));
    }
    let label = (it.label)(&v);
    let wish = w.get(3 + count..).filter(|r| !r.is_empty()).map(|r| r.join(" ")).filter(|n| *n != label);
    Ok(Said {
        model: v.iter().fold(it.form.cmd.to_string(), |s, x| format!("{s} {x}")),
        norm: it.norms.iter().find(|n| n.flag.is_empty()).map_or(String::new(), |n| n.name.to_string()),
        made_from: w.get(2).filter(|k| **k != "-").map(|k| (l.name, k.to_string())),
        says: it.says,
        shared: l.kind == PartKind::Protected,
        label,
        wish,
    })
}

/// the part a library.part line describes: its sketches and body, and where its origin lies.
/// `w`: library, part, the table row or -, the numbers, the name. `name` gives the row its name:
/// from what the part is (Bolt M8x30) and the name that was wished (the body carries it too)
pub(crate) fn make(w: &[&str], height: f64, quality: [f64; 2], name: impl FnOnce(&str, Option<String>) -> String) -> Result<(Doc, &'static str), String> {
    let gone = || format!("no part {} of the library {}", w.get(1).unwrap_or(&""), w.first().unwrap_or(&""));
    let l = w.first().and_then(|n| super::find(n)).and_then(|a| a.library).ok_or_else(gone)?;
    let it = l.items.iter().find(|i| w.get(1) == Some(&i.word())).ok_or_else(gone)?;
    let count = it.numbers.len();
    let v: Vec<f64> = w.iter().skip(3).take(count).filter_map(|s| s.replace(',', ".").parse().ok()).filter(|x: &f64| x.is_finite() && *x > 0.0).collect();
    if v.len() != count {
        return Err(format!("{} needs a {} of the size table or all its numbers, each above 0: {}. Example: {}", it.form.cmd, l.size_word, it.numbers.join(", "), it.form.example));
    }
    let label = (it.label)(&v);
    let frame = match it.upright {
        true => crate::model::Frame { o: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, 1.0], n: [0.0, -1.0, 0.0] },
        false => crate::model::WORLD,
    };
    let wish = w.get(3 + count..).filter(|r| !r.is_empty()).map(|r| r.join(" ")).filter(|n| *n != label);
    let mut doc = Doc::new(&name(&label, wish), frame, "XY");
    (doc.default_height, doc.quality) = (height, quality);
    for line in (it.lines)(&v).map_err(|e| format!("{label}: {e}"))? {
        doc.run(&line).map_err(|e| format!("{label}: {line}: {e}"))?;
    }
    if let Some(more) = it.bodies {
        doc.set_pieces(more(&v).map_err(|e| format!("{label}: {e}"))?).map_err(|e| format!("{label}: {e}"))?;
    }
    (doc.standard, doc.library) = (Some(label.clone()), Some(l.name));
    doc.made_from = w.get(2).filter(|k| **k != "-").map(|k| (l.name, k.to_string()));
    (it.finish)(&mut doc, &v);
    Ok((doc, it.says))
}

// ---------------------------------------------------------------- the panel

/// the open panel of a library: the row of its size table (among those that are on), the length
/// of the parts that have one, the series and the chosen words
#[derive(Clone, Copy)]
pub(crate) struct Open {
    pub lib: &'static PartLibrary,
    pub series: usize,
    pub choice: [usize; CHOICES],
    pub row: usize,
    pub len: f64,
}

/// what the slot of the tool panel (panels.rs) needs to know: one panel for all libraries
pub(crate) static PANEL: Panel = Panel {
    name: "library",
    opens: |_, c| by_key(c).is_some(),
    open: |app, c| {
        if let Some(l) = by_key(c) {
            toggle(app, l);
        }
    },
    owner: |app| app.fast().map_or("", |f| f.lib.name),
    stays: true,
    busy: |app| !app.typed.is_empty() || !app.pending.is_empty(),
    title: |app| app.fast().map(|f| (f.lib.title.to_string(), f.lib.items.first().map_or("", |i| i.form.cmd))),
    tall: |app| app.fast().map(|f| App::fast_height(f.lib)),
    accept: App::fast_ok,
    cancel: |app| app.panel.shut(),
    press: App::fast_press,
    paint: App::fast_panel_paint,
    ..Panel::NONE
};

/// the library whose button has this key
fn by_key(c: char) -> Option<&'static PartLibrary> {
    super::ADDONS.iter().filter_map(|a| a.library).find(|l| l.key == c)
}

/// the panel of a library opens, or closes when it is the one that is open
pub(crate) fn toggle(app: &mut App, l: &'static PartLibrary) {
    if app.fast().as_ref().is_some_and(|f| f.lib.name == l.name) {
        app.panel.shut();
        return;
    }
    let wish = app.set.n(&l.set_size());
    let tables = l.tables();
    // the first table that has the size, else the first one that has rows
    let at = |t: &(Kind, &str)| app.lib.sizes_on(t.0).iter().any(|r| (l.size_of(r) - wish).abs() < num!(length.same_point.model));
    let Some(series) = tables.iter().position(at).or_else(|| tables.iter().position(|t| !app.lib.sizes_on(t.0).is_empty())) else {
        app.note = format!("! {} has no rows", l.sizes.place(&app.set));
        return;
    };
    let row = app.lib.sizes_on(tables[series].0).iter().position(|r| l.size_of(r) >= wish - num!(length.same_point.model)).unwrap_or(0);
    let len = app.set.n(&l.set_length());
    let mut choice = [0; CHOICES];
    for (c, at) in l.choices.iter().zip(&mut choice) {
        *at = c.place(app.set.s(&format!("{}.{}", l.name, c.name)).trim()).unwrap_or(0);
    }
    app.note = l.hint.to_string();
    panels::open(app, &PANEL, Open { lib: l, series, choice, row, len });
}

#[allow(dead_code)]
const WIDTH: f64 = crate::gui_numbers::default::panel::width;

/// a line of the panel over its buttons
#[derive(Clone, Copy)]
enum Line {
    Series,
    Size,
    Length,
    Choice(usize),
}

impl PartLibrary {
    fn panel_lines(&self) -> Vec<Line> {
        let mut v = vec![];
        if !self.series.is_empty() {
            v.push(Line::Series);
        }
        v.push(Line::Size);
        if self.items.iter().any(Item::long) {
            v.push(Line::Length);
        }
        v.extend((0..self.choices.len().min(CHOICES)).map(Line::Choice));
        v
    }
}

impl App {
    pub(crate) fn fast(&self) -> Option<Open> {
        self.panel.get().copied()
    }

    // the open panel has other numbers now
    fn fast_put(&mut self, o: Open) {
        if let Some(f) = self.panel.get_mut::<Open>() {
            *f = o;
        }
    }

    /// OK or Enter: the part of the panel is made (when OK makes one) and the panel closes
    pub(crate) fn fast_ok(&mut self) {
        let Some(l) = self.fast().map(|f| f.lib) else { return };
        if let Some(b) = &l.ok {
            self.fast_make(b);
            if self.note.starts_with('!') {
                return;
            }
        }
        self.panel.shut();
    }

    /// the part of a button, with the size, the length and the words of the open panel
    fn fast_make(&mut self, k: &Button) {
        let Some(f) = self.fast() else { return };
        let l = f.lib;
        let size = l.key_of(self.fast_size().unwrap_or(0.0));
        let item = l.item(k.cmd);
        let length = if item.is_some_and(Item::long) { format!(" length {}", f.len) } else { String::new() };
        let words: String = l.choices.iter().zip(f.choice).filter(|(c, _)| item.is_some_and(|i| i.numbers.contains(&c.name))).map(|(c, k)| format!(" {} {}", c.name, c.words[k.min(c.words.len() - 1)])).collect();
        self.run(&format!("{} {} {size}{length}{words}{}", k.cmd, l.size_word, k.tail));
        if !self.note.starts_with('!') {
            self.model_select();
        }
    }

    /// the size the open panel of a library has
    pub(crate) fn fast_size(&self) -> Option<f64> {
        let f = self.fast()?;
        self.lib.sizes_on(f.lib.table_of(f.series).0).get(f.row).map(|r| f.lib.size_of(r))
    }

    /// after a change of the size table: the panel points to a row that is there
    pub(crate) fn fast_settle(&mut self) {
        if let Some(f) = self.fast() {
            match self.lib.sizes_on(f.lib.table_of(f.series).0).len() {
                0 => self.panel.shut(),
                n => self.fast_put(Open { row: f.row.min(n - 1), ..f }),
            }
        }
    }

    /// a row of a size table was chosen in its list: the open panel takes that size
    pub(crate) fn fast_pick(&mut self, kind: &str, row: &[(String, String)]) -> bool {
        let of = |l: &'static PartLibrary| l.tables().iter().position(|t| tables::find(t.1).is_some_and(|t| t.0.kind() == kind)).map(|k| (l, k));
        let Some((l, series)) = super::ADDONS.iter().filter_map(|a| a.library).find_map(of) else { return false };
        if let Some(f) = self.fast().filter(|f| f.lib.name == l.name) {
            let size = row.first().and_then(|r| size_number(l, &r.1));
            let at = self.lib.sizes_on(l.table_of(series).0).iter().position(|r| size.is_some_and(|d| (l.size_of(r) - d).abs() < 1e-9));
            if let Some(row) = at {
                self.fast_put(Open { row, series, ..f });
            }
        }
        true
    }

    // the panel: its height, and the lines of buttons under size and length
    fn fast_height(l: &PartLibrary) -> f64 {
        let cells = l.buttons.len() + l.extra.as_ref().map_or(0, |e| e.columns);
        40.0 + 28.0 * (l.panel_lines().len() + cells.div_ceil(3)) as f64
    }

    /// the buttons of the open panel: x, y, width, height, what it is
    pub(crate) fn fast_boxes(&self) -> Vec<(f64, f64, f64, f64, &'static str)> {
        let Some(f) = self.fast() else { return vec![] };
        let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
        let lines = f.lib.panel_lines();
        let mut v = vec![];
        for (k, line) in lines.iter().enumerate() {
            let [less, value, more] = match line {
                Line::Series => ["qminus", "series", "qplus"],
                Line::Size => ["sminus", "size", "splus"],
                Line::Length => ["lminus", "", "lplus"],
                Line::Choice(i) => f.lib.choices[*i].boxes,
            };
            let ly = y + 30.0 + 28.0 * k as f64;
            v.push((x + 96.0, ly, 26.0, 22.0, less));
            if !value.is_empty() {
                v.push((x + 124.0, ly, 88.0, 22.0, value));
            }
            v.push((x + 214.0, ly, 26.0, 22.0, more));
        }
        let under = y + 32.0 + 28.0 * lines.len() as f64;
        let cell = |k: usize| (x + 10.0 + 78.0 * (k % 3) as f64, under + 28.0 * (k / 3) as f64);
        for (k, b) in f.lib.buttons.iter().enumerate() {
            let (bx, by) = cell(k);
            v.push((bx, by, 74.0, 24.0, b.what));
        }
        if let Some(e) = &f.lib.extra {
            let (bx, by) = cell(f.lib.buttons.len());
            v.push((bx, by, 78.0 * e.columns as f64 - 4.0, 24.0, e.what));
        }
        // the header: OK makes the part when the library says so, OK and Cancel close the panel, Help
        v.into_iter().chain(Self::head_boxes(x, y, gn!(panel.width) - 2.0)).collect()
    }

    /// a click on the open panel; true: it was used
    fn fast_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some(f) = self.fast() else { return false };
        let l = f.lib;
        let Some(b) = self.fast_boxes().into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3) else {
            let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
            return sx >= x && sx < x + gn!(panel.width) && sy >= y && sy < y + Self::fast_height(l);
        };
        let last = self.lib.sizes_on(l.table_of(f.series).0).len().saturating_sub(1);
        // a click on a chosen word takes the next one, round
        for (i, c) in l.choices.iter().enumerate().take(CHOICES) {
            if let Some(k) = c.boxes.iter().position(|x| *x == b.4) {
                let (mut choice, n) = (f.choice, c.words.len());
                choice[i] = if k == 0 { (choice[i] + n - 1) % n } else { (choice[i] + 1) % n };
                self.fast_put(Open { choice, ..f });
                return true;
            }
        }
        match b.4 {
            // the sizes as a table list with preferred and used
            "size" => self.open_table_list(l.table_of(f.series).1),
            // another series: the row at the same place (the same bore, when no row is off)
            "series" | "qplus" | "qminus" => {
                let n = l.series.len().max(1);
                let series = if b.4 == "qminus" { (f.series + n - 1) % n } else { (f.series + 1) % n };
                let rows = self.lib.sizes_on(l.table_of(series).0).len();
                if rows == 0 {
                    self.note = format!("! {} has no rows", l.table_of(series).0.place(&self.set));
                } else {
                    self.fast_put(Open { series, row: f.row.min(rows - 1), ..f });
                }
            }
            "sminus" => self.fast_put(Open { row: f.row.saturating_sub(1), ..f }),
            "splus" => self.fast_put(Open { row: (f.row + 1).min(last), ..f }),
            "lminus" => self.fast_put(Open { len: (f.len - 5.0).max(5.0), ..f }),
            "lplus" => self.fast_put(Open { len: f.len + 5.0, ..f }),
            what => match (l.buttons.iter().find(|k| k.what == what), &l.extra) {
                (Some(k), _) => self.fast_make(k),
                (None, Some(e)) if e.what == what => (e.press)(self),
                _ => {}
            },
        }
        true
    }

    fn fast_panel_paint(&self, c: &mut Canvas) {
        let (Some(f), Some(size)) = (self.fast(), self.fast_size()) else { return };
        let l = f.lib;
        let col = |n: &str| self.set.color(&format!("colors.{n}"));
        let (words, dim, hi, button) = (col("text"), col("text_dim"), col("highlight"), col("button"));
        let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
        let (pw, ph) = (gn!(panel.width), Self::fast_height(l));
        c.rect(x - 1.0, y - 1.0, pw, ph, hi);
        c.rect(x, y, pw - 2.0, ph - 2.0, col("panel"));
        self.head_paint(c, x, y, pw - 2.0, l.title);
        for (k, line) in l.panel_lines().iter().enumerate() {
            let ly = y as isize + 33 + 28 * k as isize;
            let text = match line {
                Line::Series => "Series",
                Line::Size => l.size_text,
                Line::Length => {
                    c.letters(x as isize + 130, ly, &short(f.len), words);
                    "Length mm"
                }
                Line::Choice(i) => l.choices[*i].label,
            };
            c.letters(x as isize + 10, ly, text, dim);
        }
        for (bx, by, bw, bh, what) in self.fast_boxes() {
            let label = match what {
                "size" => format!("{}{} v", l.prefix, short(size)),
                "sminus" | "lminus" | "qminus" => String::from("-"),
                "splus" | "lplus" | "qplus" => String::from("+"),
                "series" => l.series.get(f.series).map_or(String::new(), |s| s.name.to_string()),
                what if l.choices.iter().any(|c| c.boxes.contains(&what)) => l.choices.iter().zip(f.choice).find_map(|(c, at)| match c.boxes.iter().position(|b| *b == what)? {
                    0 => Some(String::from("-")),
                    1 => Some(c.words[at.min(c.words.len() - 1)].to_string()),
                    _ => Some(String::from("+")),
                }).unwrap_or_default(),
                _ => match (l.buttons.iter().find(|k| k.what == what), &l.extra) {
                    (Some(k), _) => k.text.to_string(),
                    (None, Some(e)) if e.what == what => (e.text)(self),
                    _ => continue,
                },
            };
            c.rect(bx, by, bw, bh, button);
            c.letters((bx + bw / 2.0) as isize - (label.len() * CHAR_W / 2) as isize, (by + bh / 2.0) as isize - 8, &label, words);
        }
    }
}

// ---------------------------------------------------------------- the table of sizes

/// a table of sizes as a list window: the command `table <name>`, the columns preferred and
/// used, the row editor
pub(crate) struct SizeTable {
    /// the command `table <name>`, the name of the list window, its title and its page
    pub name: &'static str,
    pub kind: &'static str,
    pub title: &'static str,
    pub page: &'static str,
    /// the add-on
    pub owner: &'static str,
    pub file: Kind,
    pub columns: &'static [&'static str],
    /// the fields of the row editor (the last one is preferred)
    pub fields: &'static [Field],
    /// the key of a row, and the cells of its columns
    pub key: &'static (dyn Fn(&luaml::Table) -> String + Sync),
    pub cells: &'static (dyn Fn(&App, &luaml::Table) -> Vec<String> + Sync),
    /// the keys a part uses beside the row it was made from (a part whose numbers were typed)
    pub uses: fn(&App, &Doc) -> Vec<String>,
    /// the row the open panel has
    pub current: &'static (dyn Fn(&App) -> Option<String> + Sync),
}

impl SizeTable {
    fn index(&self, app: &App, key: &str) -> Result<usize, String> {
        let rows = tables::lib_rows(app, self.file)?;
        rows.iter().position(|r| !r.off && tables::same_key(&(self.key)(&r.row), key)).ok_or(format!("table {} has no row {key} (table {} list shows them)", self.name, self.name))
    }

    // the key a row of these values will have
    fn new_key(&self, app: &App, old: Option<&str>, vals: &[(String, String)]) -> String {
        let mut row = luaml::Table::default();
        for (f, v) in self.fields.iter().zip(old.map(|k| self.values(app, k)).unwrap_or_default()) {
            if pairs::is_number(&v) && !vals.iter().any(|x| x.0 == f.name) {
                row.named.push((f.name.to_string(), luaml::Value::Num(pairs::value(&v))));
            }
        }
        row.named.extend(vals.iter().filter(|v| pairs::is_number(&v.1)).map(|v| (v.0.clone(), luaml::Value::Num(pairs::value(&v.1)))));
        (self.key)(&row)
    }
}

impl TableImpl for SizeTable {
    fn name(&self) -> &'static str {
        self.name
    }
    fn kind(&self) -> &'static str {
        self.kind
    }
    fn title(&self) -> &'static str {
        self.title
    }
    fn file(&self, app: &App) -> String {
        self.file.place(&app.set).replace('/', "\\")
    }
    fn rows(&self, app: &App) -> Result<Rows, String> {
        let rows = tables::lib_rows(app, self.file)?
            .into_iter()
            .filter(|r| !r.off)
            .map(|r| Row { page: 0, key: (self.key)(&r.row), cells: (self.cells)(app, &r.row), preferred: tables::preferred_of(&r.row), standard: !r.added })
            .collect();
        Ok(Rows { pages: vec![self.page.to_string()], columns: self.columns.iter().map(|c| c.to_string()).collect(), rows })
    }
    fn uses(&self, app: &App, d: &Doc) -> Vec<String> {
        match &d.made_from {
            Some((owner, key)) if *owner == self.owner && super::find(owner).and_then(|a| a.library).is_some_and(|l| l.tables().iter().any(|t| t.1 == self.name)) => vec![key.clone()],
            _ => (self.uses)(app, d),
        }
    }
    fn fields(&self) -> Vec<Field> {
        self.fields.to_vec()
    }
    fn values(&self, app: &App, key: &str) -> Vec<String> {
        let rows = tables::lib_rows(app, self.file).unwrap_or_default();
        let Some(r) = rows.iter().find(|r| tables::same_key(&(self.key)(&r.row), key)) else { return vec![String::new(); self.fields.len()] };
        let on = String::from(if tables::preferred_of(&r.row) { "on" } else { "off" });
        self.fields.iter().map(|f| if f.name == "preferred" { on.clone() } else { tables::num_cell(&r.row, f.name) }).collect()
    }
    fn prefer(&self, app: &mut App, key: &str, on: bool) -> Result<String, String> {
        let i = self.index(app, key)?;
        tables::lib_set(app, self.file, i, &[(String::from("preferred"), on.to_string())])?;
        Ok(format!("{key}: {}", if on { "preferred" } else { "not preferred" }))
    }
    fn add(&self, app: &mut App, vals: &[(String, String)]) -> Result<String, String> {
        tables::lib_add(app, self.file, vals)?;
        Ok(format!("{} added to {}", self.new_key(app, None, vals), TableImpl::file(self, app)))
    }
    fn edit(&self, app: &mut App, key: &str, vals: &[(String, String)]) -> Result<String, String> {
        let i = self.index(app, key)?;
        let new = self.new_key(app, Some(key), vals);
        if !tables::same_key(&new, key) && self.index(app, &new).is_ok() {
            return Err(format!("the table has a row {new} already"));
        }
        tables::lib_set(app, self.file, i, vals)?;
        Ok(format!("{key} changed in {}", TableImpl::file(self, app)))
    }
    fn remove(&self, app: &mut App, key: &str) -> Result<String, String> {
        let i = self.index(app, key)?;
        tables::lib_remove(app, self.file, i)?;
        Ok(format!("{key} deleted from {}", TableImpl::file(self, app)))
    }
    fn current(&self, app: &App) -> Option<String> {
        (self.current)(app)
    }
}

/// the row of the open panel of this library as the key of its table
pub(crate) fn current(app: &App, l: &PartLibrary) -> Option<String> {
    app.fast().as_ref().filter(|f| f.lib.name == l.name)?;
    app.fast_size().map(|d| format!("{}{}", l.prefix, short(d)))
}

/// the start of the description of a file of sizes (`..SIZE_FILE`)
pub(crate) const SIZE_FILE: FileTable = FileTable {
    label: "",
    table: "",
    file: "",
    file_key: "",
    owner: None,
    builtin: "",
    fields: &[],
    sorted: true,
    identity: &|_| String::new(),
    line: &|_| String::new(),
    head: "",
    blanks: &[],
    count: None,
};
