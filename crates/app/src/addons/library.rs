// what every LIBRARY OF STANDARD PARTS shares (fasteners, pins, and those to come: bearings,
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
    /// where the origin lies, for the answer
    pub says: &'static str,
}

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
    Some(d.library.and_then(super::find).and_then(|a| a.library).map_or(PartKind::Protected, |l| l.kind))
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
    /// the file of sizes; its first field is the size
    pub sizes: Kind,
    /// how a command names the size: `size M8` or `diameter 6`, and the letter before the number
    pub size_word: &'static str,
    pub prefix: &'static str,
    /// what the panel writes before the size
    pub size_text: &'static str,
    pub items: &'static [Item],
    /// the panel: its key (the ribbon action sends it), its title, the note when it opens
    pub key: char,
    pub title: &'static str,
    pub hint: &'static str,
    pub buttons: &'static [Button],
    pub extra: Option<Extra>,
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
        format!("{}.size_mm", self.name)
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
    if it.complete(&p) {
        return Ok(p);
    }
    let Some(s) = p.one(l.size_word) else {
        // without a size every number is needed: the first one that is missing is named
        let missing = it.numbers.iter().find(|n| !p.has(n)).unwrap_or(&"");
        return Err(pairs::refuse(f, &format!("{missing} is missing (or give a {} of the table: {} {})", l.size_word, l.size_word, l.key_of(8.0))));
    };
    if size_number(l, s).is_none() {
        return Err(pairs::refuse(f, &format!("{} looks like {}, not {s}", l.size_word, l.key_of(8.0))));
    }
    if let Some(n) = it.numbers.iter().find(|n| p.has(n) && **n != "length" && **n != l.size_word) {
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
            if let Some(v) = p.get(n) {
                o.put(n, v.clone());
            }
        }
        let name = p.get("name").map(|v| v.join(" ")).unwrap_or_default();
        let numbers = match it.complete(&p) {
            true => it.numbers.iter().map(|n| p.one(n).unwrap_or("0")).collect::<Vec<_>>().join(" "),
            // the window did not write the numbers in: the arm refuses it
            false => String::from("?"),
        };
        o.finish(it.form.cmd, format!("library.part {} {} \"{}\" {numbers} {name}", l.name, it.word(), p.one("from").unwrap_or("-").trim_matches('"')))
    }))
}

/// the size and the length of the settings for a command that lacks them
pub(crate) fn window_defaults(app: &App, l: &PartLibrary, cmd: &str) -> Option<(String, Vec<String>)> {
    let it = l.item(cmd.split_whitespace().next()?)?;
    let given = |n: &str| pairs::has_word(cmd, n);
    if it.numbers.iter().any(|n| *n != "length" && *n != l.size_word && given(n)) {
        return None;
    }
    let mut extra: Vec<(&str, String)> = vec![];
    if !given(l.size_word) {
        extra.push((l.size_word, format!("{}{}", l.prefix, app.set.s(&l.set_size()).trim())));
    }
    if it.long() && !given("length") {
        extra.push(("length", app.set.s(&l.set_length()).trim().to_string()));
    }
    Some(pairs::with_defaults(cmd, &extra))
}

/// a command with a size, every number of the table row written out; None: not a part of this
/// library, or its numbers are given
pub(crate) fn written_out(lib: &crate::library::Library, l: &PartLibrary, cmd: &str) -> Option<Result<String, String>> {
    let t = pairs::tokens(cmd);
    let it = l.item(t.first()?)?;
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
        let same = |r: &&SizeRow| (l.size_of(r) - size).abs() < 1e-9;
        let place = format!("addons/{}/{}", l.name, l.sizes.0.file);
        let row = match lib.sizes(l.sizes).iter().filter(same).min_by_key(|r| r.off) {
            Some(r) if r.off => return Err(format!("{key} is switched off in the settings (settings window, page {})", l.sizes.label())),
            Some(r) => r,
            None => {
                let have: Vec<String> = lib.sizes_on(l.sizes).iter().map(|r| l.key_of(l.size_of(r))).collect();
                return Err(format!("{key} is not in {place} (it has {})", have.join(", ")));
            }
        };
        let length = match it.long() {
            true => p.one("length").map(pairs::value).filter(|x| *x > 0.0).ok_or_else(|| pairs::refuse(&it.form, "length is a number above 0"))?,
            false => 0.0,
        };
        let flags: Vec<&str> = it.flags.iter().copied().filter(|f| p.has(f)).collect();
        let (v, name) = (it.from_row)(lib, row, length, &flags).map_err(|e| format!("{key}: {e} ({place})"))?;
        let mut out = it.form.cmd.to_string();
        for (n, x) in it.numbers.iter().zip(&v) {
            out += &format!(" {n} {x}");
        }
        let name = p.get("name").map_or(name, |v| v.join(" "));
        let exact = if p.has("name") && p.has(pairs::EXACT) { " exact_name" } else { "" };
        Ok(format!("{out} from {key} name {name}{exact}"))
    })())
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
    (doc.standard, doc.library) = (Some(label.clone()), Some(l.name));
    doc.made_from = w.get(2).filter(|k| **k != "-").map(|k| (l.name, k.to_string()));
    (it.finish)(&mut doc, &v);
    Ok((doc, it.says))
}

// ---------------------------------------------------------------- the panel

/// the open panel of a library: the row of its size table (among those that are on) and the
/// length of the parts that have one
#[derive(Clone, Copy)]
pub(crate) struct Open {
    pub lib: &'static PartLibrary,
    pub row: usize,
    pub len: f64,
}

/// the panel of a library opens, or closes when it is the one that is open
pub(crate) fn toggle(app: &mut App, l: &'static PartLibrary) {
    if app.fast.as_ref().is_some_and(|f| f.lib.name == l.name) {
        app.fast = None;
        return;
    }
    let rows = app.lib.sizes_on(l.sizes);
    if rows.is_empty() {
        app.note = format!("! {} has no rows", l.sizes.place(&app.set));
        return;
    }
    let wish = app.set.n(&l.set_size());
    let row = rows.iter().position(|r| l.size_of(r) >= wish - 1e-9).unwrap_or(0);
    app.note = l.hint.to_string();
    // its panel stands where that of the tool Move does
    if app.tool == crate::app::Tool::Move {
        app.tool(crate::app::Tool::Select);
    }
    app.fast = Some(Open { lib: l, row, len: app.set.n(&l.set_length()) });
}

const WIDTH: f64 = 252.0;

impl App {
    /// the size the open panel of a library has
    pub(crate) fn fast_size(&self) -> Option<f64> {
        let f = self.fast.as_ref()?;
        self.lib.sizes_on(f.lib.sizes).get(f.row).map(|r| f.lib.size_of(r))
    }

    /// after a change of the size table: the panel points to a row that is there
    pub(crate) fn fast_settle(&mut self) {
        if let Some(f) = self.fast {
            self.fast = match self.lib.sizes_on(f.lib.sizes).len() {
                0 => None,
                n => Some(Open { row: f.row.min(n - 1), ..f }),
            };
        }
    }

    /// a row of a size table was chosen in its list: the open panel takes that size
    pub(crate) fn fast_pick(&mut self, kind: &str, row: &[(String, String)]) -> bool {
        let Some(l) = super::ADDONS.iter().filter_map(|a| a.library).find(|l| tables::find(l.table).is_some_and(|t| t.0.kind() == kind)) else { return false };
        if let Some(f) = self.fast.filter(|f| f.lib.name == l.name) {
            let size = row.first().and_then(|r| size_number(l, &r.1));
            let at = self.lib.sizes_on(l.sizes).iter().position(|r| size.is_some_and(|d| (l.size_of(r) - d).abs() < 1e-9));
            if let Some(row) = at {
                self.fast = Some(Open { row, ..f });
            }
        }
        true
    }

    // the panel: its height, and the lines of buttons under size and length
    fn fast_height(l: &PartLibrary) -> f64 {
        let cells = l.buttons.len() + l.extra.as_ref().map_or(0, |e| e.columns);
        96.0 + 28.0 * cells.div_ceil(3) as f64
    }

    /// the buttons of the open panel: x, y, width, height, what it is
    pub(crate) fn fast_boxes(&self) -> Vec<(f64, f64, f64, f64, &'static str)> {
        let Some(f) = &self.fast else { return vec![] };
        let (x, y) = (self.size.0 as f64 - 262.0, self.bar_h() + 10.0);
        let mut v = vec![
            (x + 96.0, y + 30.0, 26.0, 22.0, "sminus"),
            (x + 124.0, y + 30.0, 88.0, 22.0, "size"),
            (x + 214.0, y + 30.0, 26.0, 22.0, "splus"),
            (x + 96.0, y + 58.0, 26.0, 22.0, "lminus"),
            (x + 214.0, y + 58.0, 26.0, 22.0, "lplus"),
        ];
        let cell = |k: usize| (x + 10.0 + 78.0 * (k % 3) as f64, y + 88.0 + 28.0 * (k / 3) as f64);
        for (k, b) in f.lib.buttons.iter().enumerate() {
            let (bx, by) = cell(k);
            v.push((bx, by, 74.0, 24.0, b.what));
        }
        if let Some(e) = &f.lib.extra {
            let (bx, by) = cell(f.lib.buttons.len());
            v.push((bx, by, 78.0 * e.columns as f64 - 4.0, 24.0, e.what));
        }
        // the header: OK and Cancel close the panel (it has nothing pending), Help
        v.into_iter().chain(Self::head_boxes(x, y, WIDTH - 2.0)).collect()
    }

    /// a click on the open panel; true: it was used
    pub(crate) fn fast_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some(f) = self.fast else { return false };
        let l = f.lib;
        let Some(b) = self.fast_boxes().into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3) else {
            let (x, y) = (self.size.0 as f64 - 262.0, self.bar_h() + 10.0);
            return sx >= x && sx < x + WIDTH && sy >= y && sy < y + Self::fast_height(l);
        };
        let last = self.lib.sizes_on(l.sizes).len().saturating_sub(1);
        match b.4 {
            // the sizes as a table list with preferred and used
            "size" => self.open_table_list(l.table),
            "help" => self.help_toggle(),
            "sminus" => self.fast = Some(Open { row: f.row.saturating_sub(1), ..f }),
            "splus" => self.fast = Some(Open { row: (f.row + 1).min(last), ..f }),
            "lminus" => self.fast = Some(Open { len: (f.len - 5.0).max(5.0), ..f }),
            "lplus" => self.fast = Some(Open { len: f.len + 5.0, ..f }),
            what => match (l.buttons.iter().find(|k| k.what == what), &l.extra) {
                (Some(k), _) => {
                    let size = l.key_of(self.fast_size().unwrap_or(0.0));
                    let length = if l.item(k.cmd).is_some_and(Item::long) { format!(" length {}", f.len) } else { String::new() };
                    self.run(&format!("{} {} {size}{length}{}", k.cmd, l.size_word, k.tail));
                    if !self.note.starts_with('!') {
                        self.model_select();
                    }
                }
                (None, Some(e)) if e.what == what => (e.press)(self),
                _ => self.fast = None,
            },
        }
        true
    }

    pub(crate) fn fast_panel_paint(&self, c: &mut Canvas) {
        let (Some(f), Some(size)) = (&self.fast, self.fast_size()) else { return };
        if self.pull.is_some() {
            return;
        }
        let l = f.lib;
        let col = |n: &str| self.set.color(&format!("colors.{n}"));
        let (words, dim, hi, button) = (col("text"), col("text_dim"), col("highlight"), col("button"));
        let (x, y) = (self.size.0 as f64 - 262.0, self.bar_h() + 10.0);
        let (pw, ph) = (WIDTH, Self::fast_height(l));
        c.rect(x - 1.0, y - 1.0, pw, ph, hi);
        c.rect(x, y, pw - 2.0, ph - 2.0, col("panel"));
        self.head_paint(c, x, y, pw - 2.0, l.title);
        c.letters(x as isize + 10, y as isize + 33, l.size_text, dim);
        c.letters(x as isize + 10, y as isize + 61, "Length mm", dim);
        c.letters(x as isize + 130, y as isize + 61, &short(f.len), words);
        for (bx, by, bw, bh, what) in self.fast_boxes() {
            let label = match what {
                "size" => format!("{}{} v", l.prefix, short(size)),
                "sminus" | "lminus" => String::from("-"),
                "splus" | "lplus" => String::from("+"),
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
            Some((owner, key)) if *owner == self.owner && super::find(owner).and_then(|a| a.library).is_some_and(|l| l.table == self.name) => vec![key.clone()],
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
    app.fast.as_ref().filter(|f| f.lib.name == l.name)?;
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
