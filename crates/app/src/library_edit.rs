// editing the library files as text: a row is switched off or on, added or removed, and
// everything else in the file stays as it was (the comment header, the other rows, the
// line ends). The rows of the library files stand one per line; a switched off row has
// "off = true," as its first field (a row without it is on, "off = false" is never written).
// The settings window (settings_window.rs) uses this; the readers of library.rs read the field.
use crate::luaml::{self, Table, Value};

/// the four library files
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Materials,
    Sheet,
    Threads,
    Fasteners,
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

const fn f(name: &'static str, required: bool, kind: FieldKind, hint: &'static str) -> Field {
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
const THREAD_FIELDS: &[Field] = &[f("diameter", true, FieldKind::Num, "mm, nominal"), f("pitch", true, FieldKind::Num, "mm")];
const FASTENER_FIELDS: &[Field] = &[
    f("size", true, FieldKind::Num, "thread diameter, 20 = M20; needs a row in Threads"),
    f("across_flats", true, FieldKind::Num, "hexagon of bolt and nut"),
    f("head_height", true, FieldKind::Num, "bolt head"),
    f("nut_height", true, FieldKind::Num, ""),
    f("washer_inside", true, FieldKind::Num, ""),
    f("washer_outside", true, FieldKind::Num, ""),
    f("washer_thickness", true, FieldKind::Num, ""),
    f("hole", true, FieldKind::Num, "the hole a bolt gets"),
    f("thick_washer_outside", false, FieldKind::Num, "DIN 7349"),
    f("thick_washer_thickness", false, FieldKind::Num, ""),
    f("countersunk_head", false, FieldKind::Num, "ISO 10642"),
    f("countersunk_socket", false, FieldKind::Num, ""),
    f("countersunk_socket_depth", false, FieldKind::Num, ""),
    f("countersink", false, FieldKind::Num, "DIN 74 F"),
    f("cap_head", false, FieldKind::Num, "ISO 4762"),
    f("cap_head_height", false, FieldKind::Num, ""),
    f("cap_socket", false, FieldKind::Num, ""),
    f("cap_socket_depth", false, FieldKind::Num, ""),
    f("counterbore", false, FieldKind::Num, "DIN 974-1"),
    f("counterbore_depth", false, FieldKind::Num, ""),
    f("stud_collar", false, FieldKind::Num, "weld stud PD, ISO 13918"),
    f("stud_collar_height", false, FieldKind::Num, ""),
    f("stud_thread_from", false, FieldKind::Num, ""),
    f("stud_pt_flange", false, FieldKind::Num, "weld stud PT"),
    f("stud_pt_flange_height", false, FieldKind::Num, ""),
];

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Materials, Kind::Sheet, Kind::Threads, Kind::Fasteners];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Materials => "Materials",
            Kind::Sheet => "Sheet thicknesses",
            Kind::Threads => "Threads",
            Kind::Fasteners => "Fasteners",
        }
    }

    /// the name of the table in the file
    pub fn table(self) -> &'static str {
        match self {
            Kind::Materials => "materials",
            Kind::Sheet => "sheets",
            Kind::Threads => "threads",
            Kind::Fasteners => "fasteners",
        }
    }

    /// the file in the folder library; the sheet file is the one named in the settings
    pub fn file(self, sheet_file: &str) -> String {
        match self {
            Kind::Materials => String::from("materials.lua"),
            Kind::Sheet => sheet_file.to_string(),
            Kind::Threads => String::from("thread-metric.lua"),
            Kind::Fasteners => String::from("fasteners-metric.lua"),
        }
    }

    /// the text the program writes when the file is missing
    pub fn builtin(self) -> &'static str {
        match self {
            Kind::Materials => crate::library::MATERIAL_FILE,
            Kind::Sheet => crate::library::SHEET_FILE,
            Kind::Threads => crate::library::THREAD_FILE,
            Kind::Fasteners => crate::library::FASTENER_FILE,
        }
    }

    pub fn fields(self) -> &'static [Field] {
        match self {
            Kind::Materials => MATERIAL_FIELDS,
            Kind::Sheet => SHEET_FIELDS,
            Kind::Threads => THREAD_FIELDS,
            Kind::Fasteners => FASTENER_FIELDS,
        }
    }

    /// what tells one row from another (a name, a thickness, a diameter with a pitch ...)
    pub fn identity(self, row: &Table) -> String {
        let n = |k: &str| row.num(k).map_or(String::from("?"), |v| format!("{v}"));
        match self {
            Kind::Materials => row.text("name").unwrap_or("?").trim().to_string(),
            Kind::Sheet => n("thickness"),
            Kind::Threads => format!("{} {}", n("diameter"), n("pitch")),
            Kind::Fasteners => n("size"),
        }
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
            match (kind, fld.name) {
                (Kind::Materials, "thicknesses") => parts.push(String::from("thicknesses = {  }")),
                (Kind::Sheet, "k_factor") => parts.push(String::from("k_factor = \"auto\"")),
                (Kind::Sheet, "checked") => parts.push(String::from("checked = false")),
                _ => {}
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
        Ok(match kind {
            Kind::Materials => (crate::library::read_materials(t)?.len(), None),
            Kind::Threads => (crate::library::read_threads(t)?.len(), None),
            Kind::Fasteners => (crate::library::read_fasteners(t)?.len(), None),
            Kind::Sheet => {
                let l = crate::library::Library::read(t);
                (l.sheet.len() + l.sheet_off.len(), l.problem)
            }
        })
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

    fn builtin(k: Kind) -> String {
        k.builtin().to_string()
    }

    #[test]
    fn reads_every_builtin_table() {
        for k in Kind::ALL {
            let r = rows(k, &builtin(k)).unwrap_or_else(|e| panic!("{k:?}: {e}"));
            assert!(r.len() > 10, "{k:?}");
            assert!(r.iter().all(|x| !x.off && !x.added));
        }
    }

    #[test]
    fn off_and_on_again_gives_the_same_text() {
        for k in Kind::ALL {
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
        let t = builtin(Kind::Threads).replace('\n', "\r\n");
        let off = set_off(Kind::Threads, &t, 3, true).unwrap();
        assert_eq!(off.matches('\n').count(), off.matches("\r\n").count());
        assert_eq!(set_off(Kind::Threads, &off, 3, false).unwrap(), t);
        let body = build_row(Kind::Threads, &[String::from("7"), String::from("1")], &t).unwrap();
        let added = add_row(Kind::Threads, &t, &body).unwrap();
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
        let t = builtin(Kind::Fasteners);
        let mut v: Vec<String> = vec!["33", "50", "20", "28", "34", "60", "5", "36"].into_iter().map(String::from).collect();
        v.resize(Kind::Fasteners.fields().len(), String::new());
        let body = build_row(Kind::Fasteners, &v, &t).unwrap();
        let new = add_row(Kind::Fasteners, &t, &body).unwrap();
        check_added(Kind::Fasteners, &t, &new).unwrap();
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
        let lib = crate::library::Library::from_texts(&off, &builtin(Kind::Threads), &builtin(Kind::Materials), &builtin(Kind::Fasteners));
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
        let lib = crate::library::Library::from_texts(&builtin(Kind::Sheet), &builtin(Kind::Threads), &t, &builtin(Kind::Fasteners));
        assert!(!lib.materials.iter().any(|m| m.name == "Steel S235"));
        assert!(lib.material("Steel S235").is_some());
        let i = rows(Kind::Fasteners, &builtin(Kind::Fasteners)).unwrap().iter().position(|r| r.row.num("size") == Some(8.0)).unwrap();
        let f = set_off(Kind::Fasteners, &builtin(Kind::Fasteners), i, true).unwrap();
        let lib = crate::library::Library::from_texts(&builtin(Kind::Sheet), &builtin(Kind::Threads), &builtin(Kind::Materials), &f);
        let answer = lib.standard("bolt size M8 length 30").unwrap();
        assert!(answer.unwrap_err().contains("switched off"));
        assert!(lib.standard("bolt size M10 length 30").unwrap().is_ok());
    }
}
