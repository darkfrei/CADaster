// the pictures on the buttons: our own, a few strokes each in a box of 24 x 24
use crate::view::Canvas;
use std::sync::RwLock;

type Stroke = &'static [(f64, f64)];

const CUBE: &[Stroke] = &[
    &[(4.0, 9.0), (15.0, 9.0), (15.0, 20.0), (4.0, 20.0), (4.0, 9.0)],
    &[(4.0, 9.0), (9.0, 4.0), (20.0, 4.0), (15.0, 9.0)],
    &[(20.0, 4.0), (20.0, 15.0), (15.0, 20.0)],
];

fn old(name: &str) -> &'static [Stroke] {
    match name {
        "select" => &[&[(6.0, 3.0), (6.0, 19.0), (10.0, 15.0), (13.0, 21.0), (15.0, 20.0), (12.0, 14.0), (18.0, 14.0), (6.0, 3.0)]],
        "line" => &[&[(5.0, 19.0), (19.0, 5.0)], &[(3.0, 17.0), (7.0, 17.0), (7.0, 21.0), (3.0, 21.0), (3.0, 17.0)], &[(17.0, 3.0), (21.0, 3.0), (21.0, 7.0), (17.0, 7.0), (17.0, 3.0)]],
        "rect" => &[&[(3.0, 6.0), (21.0, 6.0), (21.0, 18.0), (3.0, 18.0), (3.0, 6.0)]],
        "circle" => &[
            &[(20.0, 12.0), (18.9, 16.0), (16.0, 18.9), (12.0, 20.0), (8.0, 18.9), (5.1, 16.0), (4.0, 12.0), (5.1, 8.0), (8.0, 5.1), (12.0, 4.0), (16.0, 5.1), (18.9, 8.0), (20.0, 12.0)],
            &[(11.0, 12.0), (13.0, 12.0)],
            &[(12.0, 11.0), (12.0, 13.0)],
        ],
        "parallel" => &[&[(3.0, 17.0), (15.0, 5.0)], &[(9.0, 21.0), (21.0, 9.0)]],
        "perp" => &[&[(3.0, 19.0), (21.0, 19.0)], &[(12.0, 19.0), (12.0, 4.0)], &[(12.0, 15.0), (16.0, 15.0), (16.0, 19.0)]],
        "angle" => &[&[(3.0, 19.0), (21.0, 19.0)], &[(3.0, 19.0), (17.0, 5.0)], &[(12.0, 19.0), (11.0, 15.0), (9.0, 13.0)]],
        "grid" => &[&[(4.0, 9.0), (20.0, 9.0)], &[(4.0, 15.0), (20.0, 15.0)], &[(9.0, 4.0), (9.0, 20.0)], &[(15.0, 4.0), (15.0, 20.0)]],
        "snap" => &[&[(4.0, 4.0), (4.0, 14.0), (8.0, 18.0), (16.0, 18.0), (20.0, 14.0), (20.0, 4.0), (15.0, 4.0), (15.0, 12.0), (9.0, 12.0), (9.0, 4.0), (4.0, 4.0)]],
        "hex" => &[&[(21.0, 12.0), (16.5, 19.8), (7.5, 19.8), (3.0, 12.0), (7.5, 4.2), (16.5, 4.2), (21.0, 12.0)]],
        "measure" => &[&[(3.0, 18.0), (21.0, 18.0)], &[(3.0, 14.0), (3.0, 21.0)], &[(21.0, 14.0), (21.0, 21.0)], &[(6.0, 15.5), (3.0, 18.0), (6.0, 20.5)], &[(18.0, 15.5), (21.0, 18.0), (18.0, 20.5)], &[(8.0, 5.0), (16.0, 5.0), (16.0, 11.0), (8.0, 11.0), (8.0, 5.0)]],
        "move" => &[
            &[(12.0, 3.0), (12.0, 21.0)],
            &[(3.0, 12.0), (21.0, 12.0)],
            &[(9.5, 5.5), (12.0, 3.0), (14.5, 5.5)],
            &[(9.5, 18.5), (12.0, 21.0), (14.5, 18.5)],
            &[(5.5, 9.5), (3.0, 12.0), (5.5, 14.5)],
            &[(18.5, 9.5), (21.0, 12.0), (18.5, 14.5)],
        ],
        "section" => &[
            &[(4.0, 8.0), (12.0, 4.0), (20.0, 8.0), (20.0, 17.0), (12.0, 21.0), (4.0, 17.0), (4.0, 8.0)],
            &[(12.0, 2.0), (12.0, 23.0)],
            &[(14.0, 9.0), (18.0, 7.0)],
            &[(14.0, 13.0), (18.0, 11.0)],
            &[(14.0, 17.0), (18.0, 15.0)],
        ],
        "chamfer" => &[
            &[(3.0, 21.0), (3.0, 9.0), (9.0, 4.0), (21.0, 4.0)],
            &[(3.0, 9.0), (9.0, 9.0), (9.0, 4.0)],
            &[(9.0, 9.0), (21.0, 9.0)],
            &[(9.0, 9.0), (9.0, 21.0)],
        ],
        "sheet" => &[
            &[(3.0, 6.0), (3.0, 16.0), (5.0, 19.0), (8.0, 20.0), (21.0, 20.0)],
            &[(6.0, 6.0), (6.0, 15.0), (7.0, 16.5), (8.5, 17.0), (21.0, 17.0)],
            &[(3.0, 6.0), (6.0, 6.0)],
            &[(21.0, 17.0), (21.0, 20.0)],
        ],
        "revolve" => &[
            &[(12.0, 2.0), (12.0, 22.0)],
            &[(12.0, 6.0), (19.0, 6.0), (19.0, 14.0), (15.0, 18.0), (12.0, 18.0)],
            &[(5.0, 6.0), (3.0, 8.0), (3.0, 12.0), (5.0, 14.0), (8.0, 15.0)],
            &[(6.0, 12.5), (8.0, 15.0), (5.5, 17.0)],
        ],
        "extrude" => &[
            &[(3.0, 21.0), (13.0, 21.0), (19.0, 16.0), (9.0, 16.0), (3.0, 21.0)],
            &[(3.0, 21.0), (3.0, 13.0), (9.0, 8.0), (19.0, 8.0), (19.0, 16.0)],
            &[(13.0, 21.0), (13.0, 13.0), (3.0, 13.0)],
            &[(13.0, 13.0), (19.0, 8.0)],
            &[(21.0, 9.0), (21.0, 2.0)],
            &[(19.0, 4.0), (21.0, 2.0), (23.0, 4.0)],
        ],
        "sketch" => &[&[(3.0, 9.0), (3.0, 21.0), (15.0, 21.0)], &[(3.0, 9.0), (9.0, 9.0)], &[(8.0, 17.0), (7.0, 20.0), (10.0, 19.0), (21.0, 6.0), (19.0, 4.0), (8.0, 17.0)]],
        "cube" => CUBE,
        "assembly" => &[
            &[(2.0, 13.0), (10.0, 13.0), (10.0, 21.0), (2.0, 21.0), (2.0, 13.0)],
            &[(2.0, 13.0), (5.0, 10.0), (13.0, 10.0), (10.0, 13.0)],
            &[(13.0, 10.0), (13.0, 18.0), (10.0, 21.0)],
            &[(13.0, 6.0), (19.0, 6.0), (19.0, 12.0), (15.0, 12.0)],
            &[(13.0, 6.0), (16.0, 3.0), (22.0, 3.0), (19.0, 6.0)],
            &[(22.0, 3.0), (22.0, 9.0), (19.0, 12.0)],
        ],
        "front" => &[&[(4.0, 4.0), (20.0, 4.0), (20.0, 20.0), (4.0, 20.0), (4.0, 4.0)], &[(12.0, 8.0), (12.0, 16.0)], &[(8.0, 12.0), (16.0, 12.0)]],
        "undo" => &[&[(6.0, 9.0), (15.0, 9.0), (19.0, 11.0), (20.0, 15.0), (18.0, 19.0), (14.0, 20.0), (8.0, 20.0)], &[(10.0, 5.0), (6.0, 9.0), (10.0, 13.0)]],
        "clear" => &[&[(5.0, 5.0), (19.0, 19.0)], &[(19.0, 5.0), (5.0, 19.0)]],
        "save" => &[
            &[(3.0, 3.0), (17.0, 3.0), (21.0, 7.0), (21.0, 21.0), (3.0, 21.0), (3.0, 3.0)],
            &[(7.0, 3.0), (7.0, 9.0), (16.0, 9.0), (16.0, 3.0)],
            &[(6.0, 21.0), (6.0, 13.0), (18.0, 13.0), (18.0, 21.0)],
        ],
        _ => &[],
    }
}

/// the strokes of a picture: a polyline each, in the box of 24 x 24
pub type Strokes = Vec<Vec<(f64, f64)>>;

/// the pictures of the file settings\icons.lua (they come before the built-in ones of the same name)
static USER: RwLock<Vec<(String, Strokes)>> = RwLock::new(Vec::new());

fn builtin(name: &str) -> Option<Strokes> {
    let o = old(name);
    if !o.is_empty() {
        return Some(o.iter().map(|s| s.to_vec()).collect());
    }
    let set = crate::icons_set::set();
    set.index.get(name).map(|i| set.pictures[*i].1.clone())
}

/// the strokes of the built-in picture of this name (never the file's)
pub fn builtin_strokes(name: &str) -> Option<Strokes> {
    builtin(name)
}

/// the strokes of a picture, the file's before the built-in (empty: no such picture)
pub fn strokes_of(name: &str) -> Strokes {
    if let Ok(u) = USER.read() {
        if let Some((_, s)) = u.iter().find(|(n, _)| n == name) {
            return s.clone();
        }
    }
    builtin(name).unwrap_or_default()
}

pub fn draw(c: &mut Canvas, name: &str, x: f64, y: f64, color: u32) {
    for s in strokes_of(name) {
        for w in s.windows(2) {
            c.line([x + w[0].0, y + w[0].1, 0.0], [x + w[1].0, y + w[1].1, 0.0], color, None, false);
        }
    }
}

/// the same picture at two thirds of its size (16 x 16), for the rows of the tree
pub fn draw_small(c: &mut Canvas, name: &str, x: f64, y: f64, color: u32) {
    let k = 2.0 / 3.0;
    for s in strokes_of(name) {
        for w in s.windows(2) {
            c.line([x + w[0].0 * k, y + w[0].1 * k, 0.0], [x + w[1].0 * k, y + w[1].1 * k, 0.0], color, None, false);
        }
    }
}

/// the same picture at any size (a square of `size` pixels), for the contact sheets
pub fn draw_sized(c: &mut Canvas, name: &str, x: f64, y: f64, size: f64, color: u32) {
    let k = size / 24.0;
    for s in strokes_of(name) {
        for w in s.windows(2) {
            c.line([x + w[0].0 * k, y + w[0].1 * k, 0.0], [x + w[1].0 * k, y + w[1].1 * k, 0.0], color, None, false);
        }
    }
}

/// the names of the first 24 pictures (the picker of the settings window shows these; the
/// ribbon file and the file icons.lua may use every name of `all_names`)
pub const NAMES: [&str; 24] = [
    "select", "line", "rect", "circle", "parallel", "perp", "angle", "grid", "snap", "hex", "measure", "move", "section", "chamfer", "sheet", "revolve", "extrude", "sketch", "cube", "assembly", "front", "undo", "clear", "save",
];

/// every built-in name: the first 24, then the set of icons_set.txt
pub fn builtin_names() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = NAMES.to_vec();
    v.extend(crate::icons_set::set().pictures.iter().map(|(n, _)| n.as_str()));
    v
}

/// is there a picture of this name (built in, or in the file)
pub fn known(name: &str) -> bool {
    NAMES.contains(&name) || crate::icons_set::set().index.contains_key(name) || USER.read().is_ok_and(|u| u.iter().any(|(n, _)| n == name))
}

// ---------------------------------------------------------------- the file icons.lua

pub(crate) const FILE: &str = "icons.lua";
const MAX_NAME: usize = 40;
const MAX_STROKES: usize = 40;
const MAX_POINTS: usize = 400;

/// the rows of a file and the notes about what was skipped
pub(crate) fn read_file(text: &str) -> (Vec<(String, Strokes)>, Vec<String>) {
    use crate::luaml::{self, Value};
    let mut notes = vec![];
    let mut out: Vec<(String, Strokes)> = vec![];
    let table = match luaml::read(text) {
        Ok(t) => t,
        Err(e) => return (out, vec![format!("cannot be read ({e}); the built-in icons are used")]),
    };
    let Some(rows) = table.table("icons") else {
        return (out, vec![String::from("no table icons = { ... }; the built-in icons are used")]);
    };
    for (k, row) in rows.list.iter().enumerate() {
        let n = k + 1;
        let Value::Table(row) = row else {
            notes.push(format!("row {n} is not a table"));
            continue;
        };
        let Some(name) = row.text("name").map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && s.len() <= MAX_NAME && s.chars().all(|c| c.is_ascii_graphic())) else {
            notes.push(format!("row {n} has no good name"));
            continue;
        };
        let Some(list) = row.table("strokes") else {
            notes.push(format!("{name}: no strokes"));
            continue;
        };
        let mut strokes: Strokes = vec![];
        let mut bad = None;
        let mut points = 0;
        for s in &list.list {
            let Value::Table(t) = s else {
                bad = Some("a stroke is not a table of numbers");
                break;
            };
            let nums: Vec<f64> = t.list.iter().filter_map(|v| if let Value::Num(x) = v { Some(*x) } else { None }).collect();
            if nums.len() != t.list.len() || nums.len() % 2 != 0 || nums.len() < 4 || nums.iter().any(|v| !v.is_finite() || v.abs() > 100.0) {
                bad = Some("a stroke needs an even count (at least 4) of numbers x, y, x, y ... within -100..100");
                break;
            }
            points += nums.len() / 2;
            strokes.push(nums.chunks(2).map(|p| (p[0], p[1])).collect());
        }
        if bad.is_none() && (strokes.is_empty() || strokes.len() > MAX_STROKES || points > MAX_POINTS) {
            bad = Some("no strokes, more than 40 strokes or more than 400 points");
        }
        match bad {
            Some(b) => notes.push(format!("{name}: {b}")),
            None => {
                out.retain(|(m, _)| *m != name);
                out.push((name, strokes));
            }
        }
    }
    (out, notes)
}

/// takes these rows as the pictures of the file
pub(crate) fn set_user(rows: Vec<(String, Strokes)>) {
    if let Ok(mut u) = USER.write() {
        *u = rows;
    }
}

fn num(v: f64) -> String {
    let t = format!("{:.1}", v);
    t.strip_suffix(".0").map_or(t.clone(), |s| s.to_string())
}

/// one row of the file
pub(crate) fn row_text(name: &str, strokes: &Strokes) -> String {
    let parts: Vec<String> = strokes.iter().map(|s| format!("{{{}}}", s.iter().map(|p| format!("{},{}", num(p.0), num(p.1))).collect::<Vec<_>>().join(", "))).collect();
    format!("  {{ name = \"{}\", strokes = {{ {} }} }},", name, parts.join(", "))
}

/// the text a new file starts with
pub(crate) fn default_file_text() -> String {
    "\
--[[
  CADaster icons: the pictures on the buttons and in the tree. Format: LuaML (Lua syntax as
  data, nothing is run). The program reads this file at the start (and at the script word files).

  A picture is a box of 24 x 24 units (x to the right, y down), a list of strokes; a stroke is
  a line through points that are joined by straight segments: {x1,y1, x2,y2, x3,y3, ...}.
  One line width, one color, no fill, no text. Keep the strokes within 0..24.

  One row per picture:
    { name = \"tree.part\", strokes = { {4,9, 15,9, 15,20, 4,20, 4,9}, {4,9, 9,4, 20,4, 15,9} } },

  A name that is built in (the first 24 like select, line, cube, and the sets like tree.part,
  tree.part.a, sketch.arc ...) is REPLACED by the row here. A new name is a new picture that a
  row of a ribbon set (settings\\ribbons\\*.lua) may use (icon = \"my.picture\"). Every thing has its variants
  <id>, <id>.a, <id>.b ...: to use another one on a button, change the word icon = in the set file.
  The script word  icons dump f.lua  writes ALL built-in pictures in this format into f.lua
  (copy the rows you want to change into this file).

  A row that cannot be used is skipped and the program says so once at the start.
]]

icons = {
}
".to_string()
}

/// all built-in pictures in the format of the file
pub(crate) fn dump_text() -> String {
    let mut s = default_file_text();
    s.truncate(s.rfind("icons = {").unwrap_or(s.len()));
    s.push_str("icons = {\n");
    for n in builtin_names() {
        if let Some(st) = builtin(n) {
            s.push_str(&row_text(n, &st));
            s.push('\n');
        }
    }
    s.push_str("}\n");
    s
}

/// reads settings\icons.lua (writes it when it is not there) and takes its pictures
pub(crate) fn load_files(app: &mut crate::app::App) {
    let path = crate::places::icons_file(&app.folder());
    let mut note = String::new();
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let (rows, notes) = read_file(&text);
            if !notes.is_empty() {
                note = format!("! {FILE}: {}", notes.iter().take(6).cloned().collect::<Vec<_>>().join("; "));
            }
            set_user(rows);
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            set_user(vec![]);
            if let Err(e) = std::fs::write(&path, default_file_text()) {
                note = format!("! {FILE} not written: {e}");
            }
        }
        Err(e) => {
            set_user(vec![]);
            note = format!("! {FILE} cannot be read: {e}; the built-in icons are used");
        }
    }
    if !note.is_empty() {
        app.note = if app.note.is_empty() { note } else { format!("{} | {note}", app.note) };
    }
}

#[cfg(test)]
mod tests;
