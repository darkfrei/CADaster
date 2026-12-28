// editing the library files as text: a row is switched off or on, added or removed, and
// everything else in the file stays as it was (the comment header, the other rows, the
// line ends). The rows of the library files stand one per line; a switched off row has
// "off = true," as its first field (a row without it is on, "off = false" is never written).
// The settings window (settings_window.rs) uses this; the readers of library.rs read the field.
use crate::luaml::{self, Table, Value};

/// what the program knows of one file of rows: a table of the core (materials) or of an
/// add-on. An add-on lists its own in its description (addons/mod.rs `Addon::files`); the
/// settings window, the row editor and the readers take everything from here
pub struct FileTable {
    /// the page of the settings window
    pub label: &'static str,
    /// the name of the table in the file
    pub table: &'static str,
    pub file: &'static str,
    /// the setting that names another file; empty: always `file`
    pub file_key: &'static str,
    /// the add-on whose folder holds the file; None: the folder library
    pub owner: Option<&'static str>,
    /// the text the program writes when the file is missing
    pub builtin: &'static str,
    pub fields: &'static [Field],
    /// the rows are kept in the order of the first field, not in that of the file
    pub sorted: bool,
    /// what tells one row from another (a name, a thickness, a diameter with a pitch ...)
    pub identity: &'static (dyn Fn(&Table) -> String + Sync),
    /// the line of the settings window for a row, and the heading over the lines
    pub line: &'static (dyn Fn(&Table) -> String + Sync),
    pub head: &'static str,
    /// fields that are written when they are left out: name and text
    pub blanks: &'static [(&'static str, &'static str)],
    /// a reader of its own: the number of rows and what was wrong; None: a table of sizes
    pub count: Option<fn(&str) -> Result<(usize, Option<String>), String>>,
}

/// one file of rows
#[derive(Clone, Copy)]
pub struct Kind(pub &'static FileTable);

impl PartialEq for Kind {
    fn eq(&self, other: &Kind) -> bool {
        self.0.owner == other.0.owner && self.0.file == other.0.file
    }
}

impl std::fmt::Debug for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0.label)
    }
}

/// how the text of a field is checked and written
#[derive(Clone, Copy, PartialEq)]
pub enum FieldKind {
    Text,
    /// a number above 0
    Num,
    /// #rrggbb
    Color,
    /// numbers above 0 separated by spaces or commas
    NumList,
    /// "auto" or a number above 0 up to 1
    K,
    /// true or false
    Bool,
}

pub struct Field {
    pub name: &'static str,
    pub required: bool,
    pub kind: FieldKind,
    pub hint: &'static str,
}

pub(crate) const fn f(name: &'static str, required: bool, kind: FieldKind, hint: &'static str) -> Field {
    Field { name, required, kind, hint }
}

const MATERIAL_FIELDS: &[Field] = &[
    f("name", true, FieldKind::Text, "as shown in the lists"),
    f("density", true, FieldKind::Num, "g/cm3"),
    f("elasticity", false, FieldKind::Num, "MPa"),
    f("color", false, FieldKind::Color, "#rrggbb"),
    f("thicknesses", false, FieldKind::NumList, "sheet thicknesses in mm, with spaces; none: not a sheet material"),
];
const SHEET_FIELDS: &[Field] = &[
    f("thickness", true, FieldKind::Num, "mm"),
    f("inside_radius", false, FieldKind::Num, "mm; none: as thick as the sheet"),
    f("k_factor", false, FieldKind::K, "auto, or a number up to 1"),
    f("v_die", false, FieldKind::Num, "mm, width of the die"),
    f("smallest_flange", false, FieldKind::Num, "mm"),
    f("checked", false, FieldKind::Bool, "true: numbers of your own shop"),
];

/// a number of a row for the lines of the settings window ("-": the row has none)
pub(crate) fn cell(row: &Table, name: &str) -> String {
    row.num(name).map_or(String::from("-"), |v| format!("{v}"))
}

fn text_cell(row: &Table, name: &str) -> String {
    row.text(name).unwrap_or("-").to_string()
}

const MATERIALS: FileTable = FileTable {
    label: "Materials",
    table: "materials",
    file: "materials.lua",
    file_key: "",
    owner: None,
    builtin: crate::library::MATERIAL_FILE,
    fields: MATERIAL_FIELDS,
    sorted: false,
    identity: &|r| r.text("name").unwrap_or("?").trim().to_string(),
    line: &|r| {
        let name: String = text_cell(r, "name").chars().take(26).collect();
        format!("{:<26} {:>6} {:>8}  {:<8}  {} thicknesses", name, cell(r, "density"), cell(r, "elasticity"), text_cell(r, "color"), r.table("thicknesses").map_or(0, |t| t.list.len()))
    },
    head: "   name                        g/cm3      MPa   color     sheet thicknesses",
    blanks: &[("thicknesses", "{  }")],
    count: Some(|t| Ok((crate::library::read_materials(t)?.len(), None))),
};

// the sheet thicknesses of the sheet-metal add-on (it lists this table in its description)
const SHEET: FileTable = FileTable {
    label: "Sheet thicknesses",
    table: "sheets",
    file: "sheet-steel.lua",
    file_key: "sheet.library_file",
    owner: Some("sheet"),
    builtin: crate::library::SHEET_FILE,
    fields: SHEET_FIELDS,
    sorted: false,
    identity: &|r| r.num("thickness").map_or(String::from("?"), |v| format!("{v}")),
    line: &|r| {
        let k = r.num("k_factor").map_or(text_cell(r, "k_factor"), |v| format!("{v}"));
        format!("t {:>6}  radius {:>6}  K {:<6}  die {:>4}  flange {:>4}", cell(r, "thickness"), cell(r, "inside_radius"), k, cell(r, "v_die"), cell(r, "smallest_flange"))
    },
    head: "   thickness and bending numbers (mm); K and die in mm too",
    blanks: &[("k_factor", "\"auto\""), ("checked", "false")],
    count: Some(|t| {
        let l = crate::library::Library::read(t);
        Ok((l.sheet.len() + l.sheet_off.len(), l.problem))
    }),
};

#[allow(non_upper_case_globals)]
impl Kind {
    pub const Materials: Kind = Kind(&MATERIALS);
    pub const Sheet: Kind = Kind(&SHEET);

    /// the files of the core and of every add-on
    #[cfg(test)]
    pub fn all() -> Vec<Kind> {
        std::iter::once(Kind::Materials).chain(crate::addons::ADDONS.iter().flat_map(|a| a.files.iter().copied())).collect()
    }

    pub fn label(self) -> &'static str {
        self.0.label
    }

    /// the name of the table in the file
    pub fn table(self) -> &'static str {
        self.0.table
    }

    /// the name of the file (the sheet file is the one named in the settings)
    pub fn file(self, set: &crate::settings::Settings) -> String {
        match self.0.file_key {
            "" => self.0.file.to_string(),
            key => set.s(key).to_string(),
        }
    }

    /// the file with its folder, for the messages
    pub fn place(self, set: &crate::settings::Settings) -> String {
        match self.0.owner {
            None => format!("library/{}", self.file(set)),
            Some(a) => format!("addons/{a}/{}", self.file(set)),
        }
    }

    /// the text the program writes when the file is missing
    pub fn builtin(self) -> &'static str {
        self.0.builtin
    }

    pub fn fields(self) -> &'static [Field] {
        self.0.fields
    }

    /// what tells one row from another (a name, a thickness, a diameter with a pitch ...)
    pub fn identity(self, row: &Table) -> String {
        (self.0.identity)(row)
    }
}

/// one row of a table as it stands in the file
pub struct RowInfo {
    /// the number of its line in the file, counted from 0
    pub line: usize,
    pub row: Table,
    pub off: bool,
    /// not one of the rows the program writes itself: it may be removed
    pub added: bool,
}

// the brace depth after a line, outside of strings and comments, and the byte after the last
// closing brace that brought it to 0 (None while the row is still open)
fn scan(line: &str) -> (i32, Option<usize>) {
    let (mut depth, mut end, mut quote, mut skip) = (0i32, None, None::<char>, false);
    let mut chars = line.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if skip {
            skip = false;
            continue;
        }
        match quote {
            Some(q) => {
                if c == '\\' {
                    skip = true;
                } else if c == q {
                    quote = None;
                }
            }
            None => match c {
                '"' | '\'' => quote = Some(c),
                '-' if line[i..].starts_with("--") => break,
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(i + 1);
                    }
                }
                _ => {}
            },
        }
    }
    (depth, end)
}

// the line of "name = {" and the lines of the rows after it
fn row_lines(lines: &[&str], table: &str) -> Result<(usize, Vec<usize>), String> {
    let open = lines
        .iter()
        .position(|l| {
            let t = l.trim();
            t.strip_prefix(table).map(str::trim_start).and_then(|r| r.strip_prefix('=')).map(str::trim).is_some_and(|r| r == "{" || r.starts_with("{ --") || r.starts_with("{--"))
        })
        .ok_or(format!("the table {table} = {{ is not written on a line of its own"))?;
    let mut rows = vec![];
    for (i, l) in lines.iter().enumerate().skip(open + 1) {
        let t = l.trim();
        if t.is_empty() || t.starts_with("--") {
            continue;
        }
        if t == "}" || t == "}," {
            return Ok((open, rows));
        }
        if !t.starts_with('{') {
            return Err(format!("line {}: a row of {table} must start with {{ and stand on one line", i + 1));
        }
        match scan(t) {
            (0, Some(end)) if t[end..].trim_start_matches([' ', '\t', '\r']).trim_start_matches(',').trim().is_empty() || t[end..].trim_start_matches([' ', ',']).starts_with("--") => rows.push(i),
            _ => return Err(format!("line {}: this row of {table} stands on several lines; edit it by hand", i + 1)),
        }
    }
    Err(format!("the table {table} has no closing }}"))
}

fn lines_of(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

/// the rows of a table, in the order of the file. An error says why the file cannot be edited
/// from the window (a syntax error, a row over several lines)
pub fn rows(kind: Kind, text: &str) -> Result<Vec<RowInfo>, String> {
    let root = luaml::read(text)?;
    let table = root.table(kind.table()).ok_or(format!("the table {} = {{ ... }} is missing", kind.table()))?;
    let tables: Vec<&Table> = table.list.iter().filter_map(|v| if let Value::Table(t) = v { Some(t) } else { None }).collect();
    let lines = lines_of(text);
    let (_, at) = row_lines(&lines, kind.table())?;
    if at.len() != tables.len() {
        return Err(format!("the rows of {} are not one per line: edit the file by hand", kind.table()));
    }
    let built: Vec<String> = luaml::read(kind.builtin()).ok().and_then(|r| r.table(kind.table()).map(|t| t.list.iter().filter_map(|v| if let Value::Table(t) = v { Some(kind.identity(t)) } else { None }).collect())).unwrap_or_default();
    Ok(at
        .into_iter()
        .zip(tables)
        .map(|(line, t)| RowInfo { line, off: crate::library::is_off(t), added: !built.contains(&kind.identity(t)), row: t.clone() })
        .collect())
}

fn join(lines: &[String]) -> String {
    lines.concat()
}

/// switches row number `index` of the table off or on; the text is returned
pub fn set_off(kind: Kind, text: &str, index: usize, off: bool) -> Result<String, String> {
    let info = rows(kind, text)?;
    let r = info.get(index).ok_or("no such row")?;
    if r.off == off {
        return Ok(text.to_string());
    }
    let mut lines: Vec<String> = lines_of(text).iter().map(|l| l.to_string()).collect();
    let line = lines[r.line].clone();
    let open = line.find('{').ok_or("no { in the row")?;
    let at = open + 1 + usize::from(line[open + 1..].starts_with(' '));
    lines[r.line] = if off {
        match r.row.get("off") {
            // a hand-written "off = false" is turned over
            Some(_) if line.contains("off = false") => line.replacen("off = false", "off = true", 1),
            _ => format!("{}off = true, {}", &line[..at], &line[at..]),
        }
    } else if line[at..].starts_with("off = true, ") {
        format!("{}{}", &line[..at], &line[at + "off = true, ".len()..])
    } else if let Some(p) = line.find(", off = true") {
        format!("{}{}", &line[..p], &line[p + ", off = true".len()..])
    } else if let Some(p) = line.find("off = true,") {
        format!("{}{}", &line[..p], line[p + "off = true,".len()..].trim_start_matches(' '))
    } else if let Some(p) = line.find("off = true") {
        format!("{}{}", &line[..p], &line[p + "off = true".len()..])
    } else {
        return Err(String::from("the row has no off = true to take away"));
    };
    let out = join(&lines);
    // the change must show in the reader and nothing else may have changed
    let again = rows(kind, &out)?;
    match again.get(index) {
        Some(n) if n.off == off && again.len() == info.len() => Ok(out),
        _ => Err(String::from("this row could not be switched here: edit the file by hand")),
    }
}

/// appends a row (as "{ ... }") to the table, after its last row
pub fn add_row(kind: Kind, text: &str, body: &str) -> Result<String, String> {
    let info = rows(kind, text)?;
    let lines = lines_of(text);
    let (open, at) = row_lines(&lines, kind.table())?;
    let last = at.last().copied().unwrap_or(open);
    let eol = if lines[last].ends_with("\r\n") { "\r\n" } else { "\n" };
    let indent: String = if at.is_empty() { String::from("  ") } else { lines[last].chars().take_while(|c| *c == ' ' || *c == '\t').collect() };
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    // the row before needs its comma
    if !at.is_empty() {
        let (_, end) = scan(lines[last].trim());
        let l = &lines[last];
        let cut = l.find(lines[last].trim()).unwrap_or(0) + end.unwrap_or(0);
        if !l[cut..].trim_start().starts_with(',') {
            out[last] = format!("{},{}", &l[..cut], &l[cut..]);
        }
    }
    out.insert(last + 1, format!("{indent}{body},{eol}"));
    let new = join(&out);
    let again = rows(kind, &new)?;
    if again.len() != info.len() + 1 {
        return Err(String::from("the row was not accepted as a row of the table"));
    }
    Ok(new)
}

/// takes row number `index` out of the table (the line is removed)
pub fn remove_row(kind: Kind, text: &str, index: usize) -> Result<String, String> {
    let info = rows(kind, text)?;
    let r = info.get(index).ok_or("no such row")?;
    let mut lines: Vec<String> = lines_of(text).iter().map(|l| l.to_string()).collect();
    lines.remove(r.line);
    let out = join(&lines);
    match rows(kind, &out) {
        Ok(n) if n.len() + 1 == info.len() => Ok(out),
        _ => Err(String::from("the row could not be removed here: edit the file by hand")),
    }
}

fn number(name: &str, v: &str, upper: Option<f64>) -> Result<String, String> {
    let x: f64 = v.trim().replace(',', ".").parse().map_err(|_| format!("{name}: \"{}\" is not a number", v.trim()))?;
    if !x.is_finite() || x <= 0.0 || x.abs() > 1e9 {
        return Err(format!("{name}: must be a number above 0"));
    }
    if upper.is_some_and(|u| x > u) {
        return Err(format!("{name}: must be {} at most", upper.unwrap_or(0.0)));
    }
    Ok(format!("{x}"))
}

/// the text of the new row from what was typed, one value per field of `kind.fields()`.
/// Refuses a wrong value, a missing required one and a row the table has already. The row is
/// checked once more by the reader of the library (see `check_added`) before it is written.
pub fn build_row(kind: Kind, values: &[String], text: &str) -> Result<String, String> {
    let mut parts: Vec<String> = vec![];
    for (fld, v) in kind.fields().iter().zip(values.iter().chain(std::iter::repeat(&String::new()))) {
        let v = v.trim();
        if v.is_empty() {
            if fld.required {
                return Err(format!("{} is required", fld.name));
            }
            if let Some((n, text)) = kind.0.blanks.iter().find(|b| b.0 == fld.name) {
                parts.push(format!("{n} = {text}"));
            }
            continue;
        }
        if !v.chars().all(|c| (' '..='~').contains(&c)) {
            return Err(format!("{}: only plain ASCII letters are possible", fld.name));
        }
        let w = match fld.kind {
            FieldKind::Text => luaml::quote(v),
            FieldKind::Num => number(fld.name, v, None)?,
            FieldKind::Color => {
                let h = v.trim_start_matches('#');
                if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
                    return Err(format!("{}: must look like #a0b0c0", fld.name));
                }
                luaml::quote(&format!("#{}", h.to_ascii_lowercase()))
            }
            FieldKind::NumList => {
                let items: Result<Vec<String>, String> = v.split([' ', ',', ';']).filter(|s| !s.is_empty()).map(|s| number(fld.name, s, None)).collect();
                format!("{{ {} }}", items?.join(", "))
            }
            FieldKind::K => match v.to_ascii_lowercase().as_str() {
                "auto" => String::from("\"auto\""),
                _ => number(fld.name, v, Some(1.0))?,
            },
            FieldKind::Bool => match v.to_ascii_lowercase().as_str() {
                "true" | "yes" | "1" => String::from("true"),
                "false" | "no" | "0" => String::from("false"),
                _ => return Err(format!("{}: true or false", fld.name)),
            },
        };
        parts.push(format!("{} = {w}", fld.name));
    }
    let body = format!("{{ {} }}", parts.join(", "));
    // the same row twice is no use
    let probe = luaml::read(&format!("r = {body}")).map_err(|e| format!("the row is not valid: {e}"))?;
    let Some(Value::Table(new)) = probe.get("r").cloned() else { return Err(String::from("the row is not valid")) };
    let id = kind.identity(&new);
    if rows(kind, text)?.iter().any(|r| kind.identity(&r.row) == id) {
        return Err(format!("a row like this is in the table already ({id})"));
    }
    Ok(body)
}

/// the reader of the library must take the new text with one row more and no new complaint
pub fn check_added(kind: Kind, before: &str, after: &str) -> Result<(), String> {
    let count = |t: &str| -> Result<(usize, Option<String>), String> {
        match kind.0.count {
            Some(own) => own(t),
            None => crate::library::read_rows(kind, t).map(|r| (r.0.len(), r.1)),
        }
    };
    let (a, b) = (count(before)?, count(after)?);
    if b.0 != a.0 + 1 || b.1 != a.1 {
        return Err(match b.1 {
            Some(p) if b.1 != a.1 => p,
            _ => String::from("the library reader does not accept this row"),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::addons::fasteners::tables::{SIZES as FASTENERS, THREADS};
    use crate::library::Library;

    fn builtin(k: Kind) -> String {
        k.builtin().to_string()
    }

    #[test]
    fn reads_every_builtin_table() {
        for k in Kind::all() {
            let r = rows(k, &builtin(k)).unwrap_or_else(|e| panic!("{k:?}: {e}"));
            // (the executions of a norm are few: an own file per norm)
            let least = if crate::addons::library::is_offers(&k) { 2 } else { 10 };
            assert!(r.len() >= least, "{k:?}");
            assert!(r.iter().all(|x| !x.off && !x.added));
        }
    }

    #[test]
    fn off_and_on_again_gives_the_same_text() {
        for k in Kind::all() {
            let t = builtin(k);
            let n = rows(k, &t).unwrap().len();
            for i in [0, n / 2, n - 1] {
                let off = set_off(k, &t, i, true).unwrap();
                assert_ne!(off, t);
                assert!(rows(k, &off).unwrap()[i].off);
                // only the one line differs
                let (a, b): (Vec<&str>, Vec<&str>) = (t.lines().collect(), off.lines().collect());
                assert_eq!(a.len(), b.len());
                assert_eq!(a.iter().zip(&b).filter(|(x, y)| x != y).count(), 1);
                assert!(off.contains("off = true"));
                // the reader sees the field
                assert_eq!(rows(k, &off).unwrap().iter().filter(|r| r.off).count(), 1);
                assert_eq!(set_off(k, &off, i, false).unwrap(), t);
            }
        }
    }

    #[test]
    fn crlf_files_keep_their_line_ends() {
        let t = builtin(THREADS).replace('\n', "\r\n");
        let off = set_off(THREADS, &t, 3, true).unwrap();
        assert_eq!(off.matches('\n').count(), off.matches("\r\n").count());
        assert_eq!(set_off(THREADS, &off, 3, false).unwrap(), t);
        let body = build_row(THREADS, &[String::from("7"), String::from("1")], &t).unwrap();
        let added = add_row(THREADS, &t, &body).unwrap();
        assert_eq!(added.matches('\n').count(), added.matches("\r\n").count());
    }

    #[test]
    fn added_row_is_read_again_and_removed() {
        let t = builtin(Kind::Materials);
        let v: Vec<String> = ["Test alloy", "3.5", "50000", "#AABBCC", "1 2, 3"].iter().map(|s| s.to_string()).collect();
        let body = build_row(Kind::Materials, &v, &t).unwrap();
        let new = add_row(Kind::Materials, &t, &body).unwrap();
        check_added(Kind::Materials, &t, &new).unwrap();
        let m = crate::library::read_materials(&new).unwrap();
        let last = m.last().unwrap();
        assert_eq!((last.name.as_str(), last.density, last.color, last.thicknesses.clone()), ("Test alloy", 3.5, 0xaabbcc, vec![1.0, 2.0, 3.0]));
        let r = rows(Kind::Materials, &new).unwrap();
        assert!(r.last().unwrap().added && !r[0].added);
        // the same name twice is refused
        assert!(build_row(Kind::Materials, &v, &new).is_err());
        assert_eq!(remove_row(Kind::Materials, &new, r.len() - 1).unwrap(), t);
    }

    #[test]
    fn sheet_and_fastener_rows_can_be_added() {
        let t = builtin(Kind::Sheet);
        let body = build_row(Kind::Sheet, &["1.5".into(), "1.5".into(), "0.33".into(), "12".into(), "9".into(), "true".into()], &t).unwrap();
        let new = add_row(Kind::Sheet, &t, &body).unwrap();
        check_added(Kind::Sheet, &t, &new).unwrap();
        // the comment lines after the rows stay where they were
        assert!(new.contains("-- more rows are fine"));
        let lib = crate::library::Library::read(&new);
        assert!(lib.problem.is_none() && lib.sheet.iter().any(|r| r.t == 1.5 && r.k == Some(0.33)));
        let t = builtin(FASTENERS);
        let mut v: Vec<String> = vec!["33", "50", "20", "28", "34", "60", "5", "36"].into_iter().map(String::from).collect();
        v.resize(FASTENERS.fields().len(), String::new());
        let body = build_row(FASTENERS, &v, &t).unwrap();
        let new = add_row(FASTENERS, &t, &body).unwrap();
        check_added(FASTENERS, &t, &new).unwrap();
    }

    #[test]
    fn wrong_values_are_refused() {
        let t = builtin(Kind::Materials);
        let ok: Vec<String> = ["X", "2", "", "#112233", ""].iter().map(|s| s.to_string()).collect();
        assert!(build_row(Kind::Materials, &ok, &t).is_ok());
        for (i, bad) in [(0, ""), (1, "abc"), (1, "-2"), (1, "0"), (1, "1e999"), (3, "red"), (3, "#12"), (4, "1 x"), (2, "nan")] {
            let mut v = ok.clone();
            v[i] = bad.to_string();
            assert!(build_row(Kind::Materials, &v, &t).is_err(), "{i} {bad}");
        }
        let t = builtin(Kind::Sheet);
        let mut v: Vec<String> = vec!["7".into()];
        v.resize(6, String::new());
        assert!(build_row(Kind::Sheet, &v, &t).is_ok());
        v[2] = "1.5".into();
        assert!(build_row(Kind::Sheet, &v, &t).is_err());
        v[2] = "".into();
        v[5] = "maybe".into();
        assert!(build_row(Kind::Sheet, &v, &t).is_err());
    }

    #[test]
    fn broken_or_odd_files_give_messages_not_panics() {
        for text in ["", "materials = {", "materials = { { name = ", "materials = {\n  { name = \"a\",\n    density = 1 },\n}\n", "x = 1", "materials = {\n  1,\n}\n", "materials = {\n}\n"] {
            let _ = rows(Kind::Materials, text);
            let _ = set_off(Kind::Materials, text, 0, true);
            let _ = add_row(Kind::Materials, text, "{ name = \"x\" }");
            let _ = remove_row(Kind::Materials, text, 3);
        }
        assert!(rows(Kind::Materials, "materials = {\n  { name = \"a\",\n    density = 1 },\n}\n").is_err());
        // an empty table takes a first row
        let t = "materials = {\n}\n";
        let n = add_row(Kind::Materials, t, "{ name = \"a\" }").unwrap();
        assert_eq!(rows(Kind::Materials, &n).unwrap().len(), 1);
    }

    #[test]
    fn a_sheet_thickness_that_is_off_is_not_offered_but_still_bends() {
        let t = builtin(Kind::Sheet);
        let i = rows(Kind::Sheet, &t).unwrap().iter().position(|r| r.row.num("thickness") == Some(3.0)).unwrap();
        let off = set_off(Kind::Sheet, &t, i, true).unwrap();
        let lib = Library::from_texts(&|k| if k == Kind::Sheet { off.clone() } else { builtin(k) });
        assert!(lib.problem.is_none());
        assert!(lib.thicknesses("Steel S235").iter().all(|t| *t != 3.0));
        assert!(lib.thicknesses("Steel S235").contains(&2.0));
        assert!(lib.sheet.iter().all(|r| r.t != 3.0));
        // a part that has 3 mm keeps its bending numbers
        assert_eq!(lib.row(3.0).r, 3.0);
        assert_eq!(lib.step(2.0, 1), 4.0);
    }

    #[test]
    fn off_rows_leave_the_lists_but_stay_findable() {
        let t = set_off(Kind::Materials, &builtin(Kind::Materials), 0, true).unwrap();
        let lib = Library::from_texts(&|k| if k == Kind::Materials { t.clone() } else { builtin(k) });
        assert!(!lib.materials.iter().any(|m| m.name == "Steel S235"));
        assert!(lib.material("Steel S235").is_some());
        let i = rows(FASTENERS, &builtin(FASTENERS)).unwrap().iter().position(|r| r.row.num("size") == Some(8.0)).unwrap();
        let f = set_off(FASTENERS, &builtin(FASTENERS), i, true).unwrap();
        let lib = Library::from_texts(&|k| if k == FASTENERS { f.clone() } else { builtin(k) });
        let answer = crate::addons::written_out(&lib, "fasteners.bolt size M8 length 30").unwrap();
        assert!(answer.unwrap_err().contains("switched off"));
        assert!(crate::addons::written_out(&lib, "fasteners.bolt size M10 length 30").unwrap().is_ok());
    }
}
