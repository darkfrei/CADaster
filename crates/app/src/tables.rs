// the TABLES the tool panels choose rows from (sheet thicknesses, fastener sizes, flange
// presets, and any later one): one place that knows, for every table, its rows, which rows
// are PREFERRED, how often a row is USED in the open project, and how a row is edited,
// inserted or deleted in the table's own file. The list window (table_list.rs) and the text
// command `table` (below) both work through here, so everything the list buttons do can be
// scripted and tested headless.
//
// A table is a `TableImpl`. The core has `fasteners`; an add-on lists its own in
// addons::tables(<add-on>) (the sheet add-on: `thickness`, `flange_presets`). A table of an
// add-on that is off is not offered (addons::is_on).
//
// PREFERRED is a mark per row, stored in the table's file as `preferred = true|false` (no
// field: preferred). STANDARD rows are those the program ships, the others are the person's
// own (Custom): the mark is independent of that, and "only preferred" filters every tab.
//
// USED: how often the parts of the open project use a row. Each table has ONE function that
// reads a part as it is now and names the rows it uses (`uses`); the count walks the rows of
// the project (instances count too) and gives them by name.
//
// Text commands (interface, never in the project log):
//   table                                    the tables that are offered
//   table <name> [list]                      the rows with preferred and used
//   table <name> prefer row <key> on|off     the mark
//   table <name> add <field> <value> ...     a new row (fields: see `table <name> fields`)
//   table <name> edit row <key> <field> <value> ...
//   table <name> remove row <key>            refused while the row is used in the project
//   table <name> filter preferred on|off     the switch "only preferred" of its list
//   table <name> pin on|off                  the list stays open after a choice
//   table <name> open                        opens its list window
//   table <name> apply row <key>             takes the row as a click in the list does
use crate::app::App;
use crate::doc::short;
use crate::library_edit::{self, FieldKind, Kind as LKind};
use crate::luaml::{self, Value};

/// one field of the row editor (and a name of `table <name> add|edit`)
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Field {
    pub name: &'static str,
    pub hint: &'static str,
    pub required: bool,
}

pub(crate) const fn field(name: &'static str, required: bool, hint: &'static str) -> Field {
    Field { name, hint, required }
}

/// one row as the list shows it: its page (tab), key (the first cell), the cells of the
/// table's own columns, the mark, and whether the program ships it
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub page: usize,
    pub key: String,
    pub cells: Vec<String>,
    pub preferred: bool,
    pub standard: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Rows {
    pub pages: Vec<String>,
    pub columns: Vec<String>,
    pub rows: Vec<Row>,
}

pub(crate) trait TableImpl: Sync {
    /// the name in the command `table <name>`
    fn name(&self) -> &'static str;
    /// the name of its list window (dropdown kind; the setting windows.<kind> keeps its place)
    fn kind(&self) -> &'static str;
    fn title(&self) -> &'static str;
    /// the file the rows are written to, for the messages
    fn file(&self, app: &App) -> String;
    fn rows(&self, app: &App) -> Result<Rows, String>;
    /// the keys of the rows a part uses, read from the part as it is NOW (not from the log: a
    /// deleted part or a changed thickness does not count any more). One entry per use
    fn uses(&self, app: &App, d: &crate::doc::Doc) -> Vec<String>;
    fn fields(&self) -> Vec<Field>;
    /// the values of a row for the row editor, one per field (empty: not set)
    fn values(&self, app: &App, key: &str) -> Vec<String>;
    fn prefer(&self, app: &mut App, key: &str, on: bool) -> Result<String, String>;
    fn add(&self, app: &mut App, vals: &[(String, String)]) -> Result<String, String>;
    fn edit(&self, app: &mut App, key: &str, vals: &[(String, String)]) -> Result<String, String>;
    /// takes the row out of the file (the caller has checked that it is not used)
    fn remove(&self, app: &mut App, key: &str) -> Result<String, String>;
    /// the row the open panel has now (it is selected when the list opens)
    fn current(&self, app: &App) -> Option<String>;
    /// the tab the list opens on when none was kept
    fn first_page(&self, rows: &Rows) -> usize {
        let _ = rows;
        0
    }
}

/// the tables of the core
const CORE: &[&dyn TableImpl] = &[&Fasteners];

/// every table with the add-on it belongs to (None: the core), offered or not
pub(crate) fn all() -> Vec<(&'static dyn TableImpl, Option<&'static str>)> {
    let mut v: Vec<(&'static dyn TableImpl, Option<&'static str>)> = CORE.iter().map(|t| (*t, None)).collect();
    for a in crate::addons::ADDONS {
        v.extend(crate::addons::tables(a).iter().map(|t| (*t, Some(*a))));
    }
    v
}

/// a table by its name or by the kind of its list
pub(crate) fn find(name: &str) -> Option<(&'static dyn TableImpl, Option<&'static str>)> {
    all().into_iter().find(|(t, _)| t.name() == name || t.kind() == name)
}

/// the table is offered: it belongs to the core or to an add-on that is on
pub(crate) fn offered(app: &App, owner: Option<&str>) -> bool {
    owner.is_none_or(|a| crate::addons::is_on(app, a))
}

/// two keys name the same row: the same text, or the same number (M8 = 8, 4 = 4.0)
pub(crate) fn same_key(a: &str, b: &str) -> bool {
    let a = a.trim().trim_matches('"');
    let b = b.trim().trim_matches('"');
    if a == b {
        return true;
    }
    let num = |s: &str| s.trim_start_matches(['M', 'm']).replace(',', ".").parse::<f64>().ok();
    matches!((num(a), num(b)), (Some(x), Some(y)) if (x - y).abs() < 1e-9)
}

/// how often each row is used in the open project and by which parts: (key, count, parts)
pub(crate) fn used(app: &App, t: &dyn TableImpl) -> Vec<(String, usize, Vec<String>)> {
    let mut out: Vec<(String, usize, Vec<String>)> = vec![];
    for (i, node) in app.project.nodes.iter().enumerate() {
        // an instance of a bolt is one more bolt
        let crate::project::Kind::Part(d) = &app.project.nodes[app.project.owner(i)].kind else { continue };
        for key in t.uses(app, d) {
            let at = match out.iter().position(|u| same_key(&u.0, &key)) {
                Some(at) => at,
                None => {
                    out.push((key, 0, vec![]));
                    out.len() - 1
                }
            };
            out[at].1 += 1;
            if !out[at].2.contains(&node.name) {
                out[at].2.push(node.name.clone());
            }
        }
    }
    out
}

/// the count of one row (0: not used)
pub(crate) fn used_of(list: &[(String, usize, Vec<String>)], key: &str) -> (usize, Vec<String>) {
    list.iter().find(|u| same_key(&u.0, key)).map(|u| (u.1, u.2.clone())).unwrap_or_default()
}

/// a value of `on|off` words
pub(crate) fn on_off(v: &str) -> Option<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Some(true),
        "off" | "false" | "no" | "0" => Some(false),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------
// editing a row that stands on one line of a LuaML file: `{ a = 1, b = "x", c = true },`

/// sets field `name` of the row on this line to the value text (as LuaML writes it); a field
/// the row does not have is added before the closing brace. Comments after the row stay.
pub(crate) fn set_field(line: &str, name: &str, value: &str) -> Result<String, String> {
    let open = line.find('{').ok_or("no { in the row")?;
    // the fields at depth 1: (start, end) byte ranges between { , , }
    let (mut depth, mut quote, mut skip) = (1i32, None::<char>, false);
    let (mut start, mut fields, mut close) = (open + 1, vec![], None);
    for (i, c) in line.char_indices().skip_while(|(i, _)| *i <= open) {
        if skip {
            skip = false;
            continue;
        }
        if let Some(q) = quote {
            if c == '\\' {
                skip = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    fields.push((start, i));
                    close = Some(i);
                    break;
                }
            }
            ',' if depth == 1 => {
                fields.push((start, i));
                start = i + 1;
            }
            _ => {}
        }
    }
    let close = close.ok_or("the row has no closing } on its line")?;
    for &(a, b) in &fields {
        let text = &line[a..b];
        if let Some((k, _)) = text.split_once('=') {
            if k.trim() == name {
                let lead = &text[..text.len() - text.trim_start().len()];
                let tail = &text[text.trim_end().len()..];
                return Ok(format!("{}{lead}{name} = {value}{tail}{}", &line[..a], &line[b..]));
            }
        }
    }
    // a new field: after the last one (a trailing comma stays a trailing comma)
    let body = line[open + 1..close].trim_end();
    let at = open + 1 + body.len();
    Ok(if body.trim().is_empty() {
        format!("{}{{ {name} = {value} {}", &line[..open], &line[close..])
    } else if body.ends_with(',') {
        format!("{} {name} = {value},{}", &line[..at], &line[at..])
    } else {
        format!("{}, {name} = {value}{}", &line[..at], &line[at..])
    })
}

/// the value text of a field of a library file, checked as the settings window checks it
pub(crate) fn value_text(kind: FieldKind, name: &str, v: &str) -> Result<String, String> {
    let v = v.trim();
    if !v.chars().all(|c| (' '..='~').contains(&c)) {
        return Err(format!("{name}: only plain ASCII letters are possible"));
    }
    let number = |v: &str, upper: Option<f64>| -> Result<String, String> {
        let x: f64 = v.replace(',', ".").parse().map_err(|_| format!("{name}: \"{v}\" is not a number"))?;
        if !x.is_finite() || x <= 0.0 || x > 1e9 {
            return Err(format!("{name}: must be a number above 0"));
        }
        if upper.is_some_and(|u| x > u) {
            return Err(format!("{name}: must be 1 at most"));
        }
        Ok(short(x))
    };
    match kind {
        FieldKind::Text => Ok(luaml::quote(v)),
        FieldKind::Num | FieldKind::NumList | FieldKind::Color => number(v, None),
        FieldKind::K if v.eq_ignore_ascii_case("auto") => Ok(String::from("\"auto\"")),
        FieldKind::K => number(v, Some(1.0)),
        FieldKind::Bool => on_off(v).map(|b| b.to_string()).ok_or(format!("{name}: on or off")),
    }
}

/// the kind of a field of a library table (preferred: a switch)
fn kind_of(kind: LKind, name: &str) -> Option<FieldKind> {
    if name == "preferred" {
        return Some(FieldKind::Bool);
    }
    kind.fields().iter().find(|f| f.name == name).map(|f| f.kind)
}

/// a library file is changed as text: read (file or memory of a run without files), changed,
/// written, the library read again and the settings window refreshed
pub(crate) fn lib_change(app: &mut App, kind: LKind, f: impl FnOnce(&str) -> Result<String, String>) -> Result<(), String> {
    let text = crate::settings_window::read_text(app, kind)?;
    let new = f(&text)?;
    crate::settings_window::write_text(app, kind, &new)?;
    crate::settings_window::reload(app);
    crate::settings_window::refresh(app);
    Ok(())
}

/// the rows of a library table as they stand in its file
pub(crate) fn lib_rows(app: &App, kind: LKind) -> Result<Vec<library_edit::RowInfo>, String> {
    let text = crate::settings_window::read_text(app, kind)?;
    library_edit::rows(kind, &text)
}

/// whether a row of a file carries the mark
pub(crate) fn preferred_of(row: &luaml::Table) -> bool {
    !matches!(row.get("preferred"), Some(Value::Bool(false)))
}

/// sets fields of row number `index` of a library table; the reader must see the same number
/// of rows afterwards, with the new values
pub(crate) fn lib_set(app: &mut App, kind: LKind, index: usize, vals: &[(String, String)]) -> Result<(), String> {
    let mut texts = vec![];
    for (n, v) in vals {
        let fk = kind_of(kind, n).ok_or(format!("{n} is not a field of this table"))?;
        texts.push((n.clone(), value_text(fk, n, v)?));
    }
    lib_change(app, kind, |text| {
        let info = library_edit::rows(kind, text)?;
        let r = info.get(index).ok_or("no such row")?;
        let mut lines: Vec<String> = text.split_inclusive('\n').map(String::from).collect();
        let mut line = lines[r.line].clone();
        for (n, v) in &texts {
            line = set_field(&line, n, v)?;
        }
        lines[r.line] = line;
        let out = lines.concat();
        let again = library_edit::rows(kind, &out)?;
        if again.len() != info.len() {
            return Err(String::from("the row could not be changed here: edit the file by hand"));
        }
        Ok(out)
    })
}

/// appends a row to a library table: the fields of the file through the checks of the
/// settings window (library_edit::build_row), then the mark
pub(crate) fn lib_add(app: &mut App, kind: LKind, vals: &[(String, String)]) -> Result<(), String> {
    for (n, _) in vals {
        kind_of(kind, n).ok_or(format!("{n} is not a field of this table"))?;
    }
    let get = |n: &str| vals.iter().find(|v| v.0 == n).map(|v| v.1.clone()).unwrap_or_default();
    let ordered: Vec<String> = kind.fields().iter().map(|f| get(f.name)).collect();
    let pref = match get("preferred").trim() {
        "" => None,
        v => Some(on_off(v).ok_or("preferred: on or off")?),
    };
    lib_change(app, kind, |text| {
        let mut body = library_edit::build_row(kind, &ordered, text)?;
        if let Some(p) = pref {
            body = set_field(&body, "preferred", &p.to_string())?;
        }
        let new = library_edit::add_row(kind, text, &body)?;
        library_edit::check_added(kind, text, &new)?;
        Ok(new)
    })
}

pub(crate) fn lib_remove(app: &mut App, kind: LKind, index: usize) -> Result<(), String> {
    lib_change(app, kind, |text| library_edit::remove_row(kind, text, index))
}

/// the numbers of a row of a file as cells (empty: not set)
pub(crate) fn num_cell(row: &luaml::Table, name: &str) -> String {
    match row.get(name) {
        Some(Value::Num(n)) => short(*n),
        Some(Value::Str(s)) => s.clone(),
        Some(Value::Bool(b)) => String::from(if *b { "on" } else { "off" }),
        _ => String::new(),
    }
}

/// the name value pairs of a command line (a value with spaces in double quotes)
pub(crate) fn line_pairs(line: &str) -> Vec<String> {
    crate::pairs::tokens(line).into_iter().map(|t| t.trim_matches('"').to_string()).collect()
}

// ---------------------------------------------------------------------------------------
// the table of the core: sizes of fasteners (library/fasteners-metric.lua)

pub(crate) struct Fasteners;

const FASTENER_FIELDS: [Field; 9] = [
    field("size", true, "thread diameter, 8 = M8; needs a row in Threads"),
    field("across_flats", true, "hexagon of bolt and nut"),
    field("head_height", true, "bolt head"),
    field("nut_height", true, "hexagon nut"),
    field("washer_inside", true, "plain washer"),
    field("washer_outside", true, ""),
    field("washer_thickness", true, ""),
    field("hole", true, "the hole a bolt gets"),
    field("preferred", false, "on or off"),
];

impl Fasteners {
    fn index(app: &App, key: &str) -> Result<usize, String> {
        lib_rows(app, LKind::Fasteners)?.iter().position(|r| !r.off && same_key(&format!("M{}", num_cell(&r.row, "size")), key)).ok_or(format!("table fasteners has no row {key} (table fasteners list shows them)"))
    }
}

impl TableImpl for Fasteners {
    fn name(&self) -> &'static str {
        "fasteners"
    }
    fn kind(&self) -> &'static str {
        "fastener"
    }
    fn title(&self) -> &'static str {
        "Fastener sizes"
    }
    fn file(&self, _app: &App) -> String {
        String::from("library\\fasteners-metric.lua")
    }
    fn rows(&self, app: &App) -> Result<Rows, String> {
        let columns = ["size", "pitch", "hole", "across", "head", "nut"].iter().map(|c| c.to_string()).collect();
        let rows = lib_rows(app, LKind::Fasteners)?
            .into_iter()
            .filter(|r| !r.off)
            .map(|r| {
                let d = r.row.num("size").unwrap_or(0.0);
                let pitch = app.lib.threads.iter().find(|t| (t.0 - d).abs() < 1e-9).map(|t| short(t.1)).unwrap_or_default();
                let key = format!("M{}", short(d));
                let cells = vec![key.clone(), pitch, num_cell(&r.row, "hole"), num_cell(&r.row, "across_flats"), num_cell(&r.row, "head_height"), num_cell(&r.row, "nut_height")];
                Row { page: 0, key, cells, preferred: preferred_of(&r.row), standard: !r.added }
            })
            .collect();
        Ok(Rows { pages: vec![String::from("Metric")], columns, rows })
    }
    /// a standard part says what it is (Doc::standard): "Bolt M8x30", "Nut M8", "Weld stud
    /// M8x20"; a washer says "Washer 8.4x16x1.6": its inside is the washer_inside of its size
    fn uses(&self, app: &App, d: &crate::doc::Doc) -> Vec<String> {
        let Some(name) = &d.standard else { return vec![] };
        let lead = |s: &str| s.split('x').next().and_then(|v| v.parse::<f64>().ok());
        let size = match name.strip_prefix("Washer ") {
            Some(rest) => lead(rest).and_then(|i| app.lib.fasteners.iter().find(|f| (f.washer[0] - i).abs() < 1e-3).map(|f| f.d)),
            None => name.split_whitespace().rev().find_map(|w| lead(w.strip_prefix('M')?)),
        };
        size.map(|d| vec![format!("M{}", short(d))]).unwrap_or_default()
    }
    fn fields(&self) -> Vec<Field> {
        FASTENER_FIELDS.to_vec()
    }
    fn values(&self, app: &App, key: &str) -> Vec<String> {
        let rows = lib_rows(app, LKind::Fasteners).unwrap_or_default();
        let Some(r) = rows.iter().find(|r| same_key(&format!("M{}", num_cell(&r.row, "size")), key)) else { return vec![String::new(); FASTENER_FIELDS.len()] };
        FASTENER_FIELDS.iter().map(|f| if f.name == "preferred" { String::from(if preferred_of(&r.row) { "on" } else { "off" }) } else { num_cell(&r.row, f.name) }).collect()
    }
    fn prefer(&self, app: &mut App, key: &str, on: bool) -> Result<String, String> {
        let i = Self::index(app, key)?;
        lib_set(app, LKind::Fasteners, i, &[(String::from("preferred"), on.to_string())])?;
        Ok(format!("{key}: {}", if on { "preferred" } else { "not preferred" }))
    }
    fn add(&self, app: &mut App, vals: &[(String, String)]) -> Result<String, String> {
        lib_add(app, LKind::Fasteners, vals)?;
        let size = vals.iter().find(|v| v.0 == "size").map(|v| v.1.clone()).unwrap_or_default();
        Ok(format!("M{size} added to {}", self.file(app)))
    }
    fn edit(&self, app: &mut App, key: &str, vals: &[(String, String)]) -> Result<String, String> {
        let i = Self::index(app, key)?;
        if let Some(new) = vals.iter().find(|v| v.0 == "size").map(|v| v.1.clone()) {
            if !same_key(&new, key) && Self::index(app, &new).is_ok() {
                return Err(format!("the table has a row M{new} already"));
            }
        }
        lib_set(app, LKind::Fasteners, i, vals)?;
        Ok(format!("{key} changed in {}", self.file(app)))
    }
    fn remove(&self, app: &mut App, key: &str) -> Result<String, String> {
        let i = Self::index(app, key)?;
        lib_remove(app, LKind::Fasteners, i)?;
        Ok(format!("{key} deleted from {}", self.file(app)))
    }
    fn current(&self, app: &App) -> Option<String> {
        let (row, _) = app.fast?;
        app.lib.fasteners.get(row).map(|f| format!("M{}", short(f.d)))
    }
}

// ---------------------------------------------------------------------------------------
// the text command

pub(crate) const USAGE: &str = "\
table                                     the tables of the lists (thickness, fasteners, flange_presets)
table <name> list                         the rows: key, cells, preferred, used in this project
table <name> fields                       the fields of a row (for add and edit)
table <name> prefer row <key> on|off      the mark preferred of a row
table <name> add <field> <value> ...      a new row:  table thickness add thickness 7 inside_radius 7 k_factor auto
table <name> edit row <key> <field> <value> ...   change fields of a row
table <name> remove row <key>             delete a row (refused while the project uses it)
table <name> filter preferred on|off      the list shows only preferred rows, or all
table <name> pin on|off                   the list stays open after a choice, or closes
table <name> open                         opens the list window
table <name> apply row <key>              takes the row as a click in the list does";

/// `table ...`: the words after `table`. true: done (the note says what)
pub(crate) fn command(app: &mut App, rest: &str) -> bool {
    match command_result(app, rest) {
        Ok(said) => {
            app.note = said;
            true
        }
        Err(e) => {
            app.note = format!("! {e}");
            false
        }
    }
}

fn command_result(app: &mut App, rest: &str) -> Result<String, String> {
    let w = line_pairs(rest);
    let Some(name) = w.first() else {
        let names: Vec<String> = all().into_iter().map(|(t, o)| format!("{}{}", t.name(), match o {
            Some(a) if !crate::addons::is_on(app, a) => format!(" (add-on {a}: off)"),
            Some(a) => format!(" (add-on {a})"),
            None => String::new(),
        })).collect();
        return Ok(format!("tables: {}\n{USAGE}", names.join(", ")));
    };
    let Some((t, owner)) = find(name) else {
        return Err(format!("table: there is no table {name}. Tables: {}", all().iter().map(|t| t.0.name()).collect::<Vec<_>>().join(", ")));
    };
    if !offered(app, owner) {
        return Err(format!("table {}: {}", t.name(), crate::addons::off_line(owner.unwrap_or(""))));
    }
    let op = w.get(1).map(String::as_str).unwrap_or("list");
    let args = &w[(2.min(w.len()))..];
    // the row named by `row <key>`, and the other pairs
    let row_of = |args: &[String]| -> Result<(String, Vec<String>), String> {
        let i = args.iter().position(|a| a == "row").ok_or(format!("table {} {op}: which row? row <key>", t.name()))?;
        let key = args.get(i + 1).cloned().ok_or("row needs the key of the row")?;
        Ok((key, args.iter().enumerate().filter(|(k, _)| *k != i && *k != i + 1).map(|(_, a)| a.clone()).collect()))
    };
    let known = |key: &str, app: &App| -> Result<Row, String> {
        t.rows(app)?.rows.into_iter().find(|r| same_key(&r.key, key)).ok_or(format!("table {} has no row {key} (table {} list shows them)", t.name(), t.name()))
    };
    let fields = t.fields();
    let check = |vals: &[(String, String)]| -> Result<(), String> {
        match vals.iter().find(|v| !fields.iter().any(|f| f.name == v.0)) {
            Some(v) => Err(format!("table {}: {} is not a field. Fields: {}", t.name(), v.0, fields.iter().map(|f| f.name).collect::<Vec<_>>().join(", "))),
            None => Ok(()),
        }
    };
    let said = match op {
        "list" => list_text(app, t)?,
        "fields" => fields.iter().map(|f| format!("{}{}: {}", f.name, if f.required { " (required)" } else { "" }, f.hint)).collect::<Vec<_>>().join("\n"),
        "prefer" => {
            let (key, rest) = row_of(args)?;
            let on = rest.last().and_then(|v| on_off(v)).ok_or(format!("table {} prefer row <key> on|off", t.name()))?;
            let r = known(&key, app)?;
            t.prefer(app, &r.key, on)?
        }
        "add" => {
            let vals = pairs_of(args)?;
            check(&vals)?;
            t.add(app, &vals)?
        }
        "edit" => {
            let (key, rest) = row_of(args)?;
            let vals = pairs_of(&rest)?;
            check(&vals)?;
            if vals.is_empty() {
                return Err(format!("table {} edit row {key}: which fields? (table {} fields)", t.name(), t.name()));
            }
            let r = known(&key, app)?;
            t.edit(app, &r.key, &vals)?
        }
        "remove" | "delete" => {
            let (key, _) = row_of(args)?;
            let r = known(&key, app)?;
            refuse_used(app, t, &r.key)?;
            t.remove(app, &r.key)?
        }
        "filter" => {
            let on = args.last().and_then(|v| on_off(v)).ok_or(format!("table {} filter preferred on|off", t.name()))?;
            crate::table_list::set_flag(app, "windows.only_preferred", t.name(), on);
            format!("table {}: {}", t.name(), if on { "only preferred rows are shown" } else { "all rows are shown" })
        }
        "pin" => {
            let on = args.last().and_then(|v| on_off(v)).ok_or(format!("table {} pin on|off", t.name()))?;
            crate::table_list::set_flag(app, "windows.pinned", t.name(), on);
            format!("table {}: the list {} after a choice", t.name(), if on { "stays open" } else { "closes" })
        }
        "open" => {
            app.open_table_list(t.name());
            return if app.note.starts_with('!') { Err(app.note.trim_start_matches("! ").to_string()) } else { Ok(format!("the list {} is open", t.title())) };
        }
        "apply" => {
            let (key, _) = row_of(args)?;
            let r = known(&key, app)?;
            app.table_apply(t, &r);
            return Ok(if app.note.is_empty() { format!("{} taken", r.key) } else { app.note.clone() });
        }
        _ => return Err(format!("table {}: {op} is not an operation of table. {}", t.name(), USAGE.lines().map(|l| l.split_whitespace().nth(2).unwrap_or("")).filter(|o| !o.is_empty() && !o.starts_with('<')).collect::<Vec<_>>().join(", "))),
    };
    if matches!(op, "prefer" | "add" | "edit" | "remove" | "delete" | "filter") {
        app.tables_changed(t.name());
    }
    Ok(said)
}

/// a row that is used in the open project cannot be deleted: the refusal says where
pub(crate) fn refuse_used(app: &App, t: &dyn TableImpl, key: &str) -> Result<(), String> {
    let (n, parts) = used_of(&used(app, t), key);
    if n > 0 {
        return Err(format!("{key} is used {n} time{} in this project (by {}): it cannot be deleted; switch it to not preferred instead", if n == 1 { "" } else { "s" }, parts.join(", ")));
    }
    Ok(())
}

/// `name value name value ...` (a value in double quotes may have spaces)
fn pairs_of(args: &[String]) -> Result<Vec<(String, String)>, String> {
    if args.len() % 2 == 1 {
        return Err(format!("{} has no value", args.last().cloned().unwrap_or_default()));
    }
    Ok(args.chunks(2).map(|c| (c[0].clone(), c[1].clone())).collect())
}

/// the rows as text for the note: key, cells, preferred, used
pub(crate) fn list_text(app: &App, t: &dyn TableImpl) -> Result<String, String> {
    let rows = t.rows(app)?;
    let use_list = used(app, t);
    let only = crate::table_list::flag(app, "windows.only_preferred", t.name());
    let mut out = vec![format!("table {} ({}): {} | preferred | used", t.name(), t.file(app), rows.columns.join(" "))];
    let mut hidden = 0;
    for r in &rows.rows {
        if only && !r.preferred {
            hidden += 1;
            continue;
        }
        let (n, parts) = used_of(&use_list, &r.key);
        let page = if rows.pages.len() > 1 { format!("[{}] ", rows.pages[r.page]) } else { String::new() };
        out.push(format!("{page}{} | {} | {}{}", r.cells.join(" "), if r.preferred { "yes" } else { "no" }, n, if parts.is_empty() { String::new() } else { format!(" ({})", parts.join(", ")) }));
    }
    out.push(crate::table_list::filter_words(only, hidden, rows.rows.len()));
    Ok(out.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_field_changes_an_existing_field_and_adds_a_missing_one() {
        let line = "  { thickness = 4,  inside_radius = 4, k_factor = \"auto\", checked = false }, -- a note, with { braces }\n";
        let a = set_field(line, "inside_radius", "6").unwrap();
        assert_eq!(a, "  { thickness = 4,  inside_radius = 6, k_factor = \"auto\", checked = false }, -- a note, with { braces }\n");
        let b = set_field(&a, "preferred", "false").unwrap();
        assert_eq!(b, "  { thickness = 4,  inside_radius = 6, k_factor = \"auto\", checked = false, preferred = false }, -- a note, with { braces }\n");
        let c = set_field(&b, "preferred", "true").unwrap();
        assert!(c.contains("preferred = true }"), "{c}");
        // a string with a comma and a brace inside is one value
        let d = set_field("{ name = \"a, {b}\", mode = \"Z\" },", "mode", "\"L\"").unwrap();
        assert_eq!(d, "{ name = \"a, {b}\", mode = \"L\" },");
        assert_eq!(set_field("{ }", "x", "1").unwrap(), "{ x = 1 }");
        assert_eq!(set_field("{ a = 1, }", "x", "1").unwrap(), "{ a = 1, x = 1, }");
        assert!(set_field("{ a = 1", "x", "1").is_err());
    }

    #[test]
    fn keys_compare_as_text_or_as_numbers() {
        assert!(same_key("M8", "8") && same_key("4", "4.0") && same_key("\"L 90/50\"", "L 90/50"));
        assert!(!same_key("M8", "M10") && !same_key("L 90/50", "L 90/100"));
    }

    #[test]
    fn values_are_checked_like_the_settings_window_checks_them() {
        assert_eq!(value_text(FieldKind::K, "k", "AUTO").unwrap(), "\"auto\"");
        assert!(value_text(FieldKind::K, "k", "1.5").is_err());
        assert_eq!(value_text(FieldKind::Num, "t", "2,50").unwrap(), "2.5");
        assert!(value_text(FieldKind::Num, "t", "-1").is_err());
        assert_eq!(value_text(FieldKind::Bool, "preferred", "off").unwrap(), "false");
        assert_eq!(value_text(FieldKind::Text, "name", "a \"b\"").unwrap(), luaml::quote("a \"b\""));
    }
}
