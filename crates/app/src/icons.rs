// the pictures on the buttons: our own, a few strokes each in a box of 24 x 24
use crate::icons_paint::{self, Paints, Palette};
use crate::view::Canvas;
use std::sync::RwLock;

/// the strokes of a picture: a polyline each, in the box of 24 x 24
pub type Strokes = Vec<Vec<(f64, f64)>>;

/// a row of the file settings\icons.lua: name, strokes and (when the row gives them) the colour
/// roles of its strokes
pub(crate) type UserRow = (String, Strokes, Option<Paints>);

/// the pictures of the file settings\icons.lua (they come before the built-in ones of the same name)
static USER: RwLock<Vec<UserRow>> = RwLock::new(Vec::new());

fn builtin(name: &str) -> Option<Strokes> {
    let set = crate::icons_set::set();
    set.index.get(crate::spelling::american(name).as_ref()).map(|i| set.pictures[*i].1.clone())
}

/// the strokes of the built-in picture of this name (never the one of icons.lua)
#[cfg_attr(not(test), allow(dead_code))] // the tests read the file this way
pub fn builtin_strokes(name: &str) -> Option<Strokes> {
    builtin(name)
}

/// the strokes of a picture, the file's before the built-in (empty: no such picture)
pub fn strokes_of(name: &str) -> Strokes {
    if let Ok(u) = USER.read() {
        if let Some((_, s, _)) = u.iter().find(|(n, _, _)| n == name) {
            return s.clone();
        }
    }
    builtin(name).unwrap_or_default()
}

/// the thing a built-in name belongs to: the name itself when it has roles, else <id> of <id>.<letter>
fn thing_of(name: &str) -> Option<&str> {
    let roles = icons_paint::builtin_roles();
    if roles.contains_key(name) {
        return Some(name);
    }
    let (base, v) = name.rsplit_once('.')?;
    (v.len() == 1 && v.chars().all(|c| c.is_ascii_lowercase()) && roles.contains_key(base)).then_some(base)
}

/// the colour roles of the strokes of a built-in picture. A thing takes the tokens of
/// icons_roles.txt; a variant takes the token of every stroke that is the same as a stroke of
/// its thing, its other strokes the role of the thing's first token without a fill
pub(crate) fn builtin_paints(name: &str) -> Paints {
    let name = &*crate::spelling::american(name);
    let strokes = builtin(name).unwrap_or_default();
    let Some(thing) = thing_of(name) else { return icons_paint::spread(&vec![], strokes.len()) };
    let tokens = &icons_paint::builtin_roles()[thing];
    let base = builtin(thing).unwrap_or_default();
    let own = icons_paint::spread(tokens, base.len());
    if thing == name {
        return own;
    }
    let main = tokens.first().and_then(|t| t.first()).map_or(icons_paint::Paint::PLAIN, |p| icons_paint::Paint { role: p.role, fill: icons_paint::Fill::None });
    strokes.iter().map(|s| base.iter().position(|b| b == s).map_or_else(|| vec![main], |i| own[i].clone())).collect()
}

/// a picture with the roles of its strokes: the file's row first (a row without roles is drawn
/// in the ink of the role line), then the built-in one
pub(crate) fn picture_of(name: &str) -> (Strokes, Paints) {
    if let Ok(u) = USER.read() {
        if let Some((_, s, p)) = u.iter().find(|(n, _, _)| n == name) {
            let paints = p.clone().map_or_else(|| icons_paint::spread(&vec![], s.len()), |p| icons_paint::spread(&p, s.len()));
            return (s.clone(), paints);
        }
    }
    (builtin(name).unwrap_or_default(), builtin_paints(name))
}

/// the picture in its colours in a square of `size` pixels
pub(crate) fn draw_in(c: &mut Canvas, name: &str, x: f64, y: f64, size: f64, pal: &Palette) {
    let (s, p) = picture_of(name);
    icons_paint::paint(c, &s, &p, x, y, size, pal);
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

/// the names of the first 24 pictures (the picker of the settings window shows these; the
/// ribbon file and the file icons.lua may use every name of `all_names`)
pub const NAMES: [&str; 24] = [
    "select", "line", "rect", "circle", "parallel", "perp", "angle", "grid", "snap", "hex", "measure", "move", "section", "chamfer", "sheet", "revolve", "extrude", "sketch", "cube", "assembly", "front", "undo", "clear", "save",
];

/// every built-in name: the first 24, then the rest of the set
pub fn builtin_names() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = NAMES.to_vec();
    v.extend(crate::icons_set::set().pictures.iter().map(|(n, _)| n.as_str()).filter(|n| !NAMES.contains(n)));
    v
}

/// is there a picture of this name (built in, or in the file)
pub fn known(name: &str) -> bool {
    NAMES.contains(&name) || crate::icons_set::set().index.contains_key(name) || USER.read().is_ok_and(|u| u.iter().any(|(n, _, _)| n == name))
}

// ---------------------------------------------------------------- the file icons.lua

pub(crate) const FILE: &str = "icons.lua";
const MAX_NAME: usize = 40;
const MAX_STROKES: usize = 40;
const MAX_POINTS: usize = 400;

/// the rows of a file and the notes about what was skipped (names and strokes only)
#[cfg_attr(not(test), allow(dead_code))] // the tests read the file this way
pub(crate) fn read_file(text: &str) -> (Vec<(String, Strokes)>, Vec<String>) {
    let (rows, _, notes) = read_full(text);
    (rows.into_iter().map(|r| (r.0, r.1)).collect(), notes)
}

/// reads `colors = { body = "#6fa8ee #1f5fb8", ... }`: the ink of a role on the dark and on the
/// light ground; "-" keeps the starting one
fn read_colors(table: &crate::luaml::Table, notes: &mut Vec<String>) -> icons_paint::UserColors {
    use crate::luaml::Value;
    let mut out = vec![];
    let Some(t) = table.table("colors") else { return out };
    for (k, v) in &t.named {
        let Some(role) = icons_paint::Role::of_word(k) else {
            notes.push(format!("colors: no role {k} (roles: {})", icons_paint::ROLES.map(|r| r.word()).join(", ")));
            continue;
        };
        let Value::Str(text) = v else {
            notes.push(format!("colors.{k}: a text \"#dark #light\""));
            continue;
        };
        let parts: Vec<&str> = text.split_whitespace().collect();
        let one = |w: Option<&&str>| -> Result<Option<u32>, ()> {
            match w {
                None | Some(&"-") => Ok(None),
                Some(w) => crate::tint::parse_hex(w).map(Some).ok_or(()),
            }
        };
        match (parts.len() <= 2, one(parts.first()), one(parts.get(1))) {
            (true, Ok(d), Ok(l)) => out.push((role, d, l)),
            _ => notes.push(format!("colors.{k}: two colors like \"#6fa8ee #1f5fb8\" (dark ground, light ground; - keeps one)")),
        }
    }
    out
}

/// the rows of a file with their roles, the colours of the roles, and the notes about what was skipped
pub(crate) fn read_full(text: &str) -> (Vec<UserRow>, icons_paint::UserColors, Vec<String>) {
    use crate::luaml::{self, Value};
    let mut notes = vec![];
    let mut out: Vec<UserRow> = vec![];
    let table = match luaml::read(text) {
        Ok(t) => t,
        Err(e) => return (out, vec![], vec![format!("cannot be read ({e}); the built-in icons are used")]),
    };
    let colors = read_colors(&table, &mut notes);
    let Some(rows) = table.table("icons") else {
        notes.push(String::from("no table icons = { ... }; the built-in icons are used"));
        return (out, colors, notes);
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
        // the roles of the strokes: a text of tokens as in icons_roles.txt ("b* b*^ b* a")
        let paints = match row.get("roles") {
            None | Some(Value::Nil) => None,
            Some(Value::Str(t)) => match icons_paint::parse_tokens(t) {
                Some(p) if !p.is_empty() => Some(p),
                _ => {
                    notes.push(format!("{name}: roles must be tokens like \"b* b*^ a\" (letters l b s p a r k m d, marks * + ^ #); drawn in the ink of line"));
                    None
                }
            },
            Some(_) => {
                notes.push(format!("{name}: roles must be a text"));
                None
            }
        };
        match bad {
            Some(b) => notes.push(format!("{name}: {b}")),
            None => {
                out.retain(|(m, _, _)| *m != name);
                out.push((name, strokes, paints));
            }
        }
    }
    (out, colors, notes)
}

/// takes these rows as the pictures of the file
pub(crate) fn set_user(rows: Vec<UserRow>) {
    if let Ok(mut u) = USER.write() {
        *u = rows;
    }
}

fn num(v: f64) -> String {
    let t = format!("{:.1}", v);
    t.strip_suffix(".0").map_or(t.clone(), |s| s.to_string())
}

/// one row of the file
#[cfg_attr(not(test), allow(dead_code))] // the tests read the file this way
pub(crate) fn row_text(name: &str, strokes: &Strokes) -> String {
    row_text_with(name, strokes, None)
}

/// one row of the file with the roles of its strokes
pub(crate) fn row_text_with(name: &str, strokes: &Strokes, paints: Option<&Paints>) -> String {
    let parts: Vec<String> = strokes.iter().map(|s| format!("{{{}}}", s.iter().map(|p| format!("{},{}", num(p.0), num(p.1))).collect::<Vec<_>>().join(", "))).collect();
    let roles = paints.map_or(String::new(), |p| format!(", roles = \"{}\"", icons_paint::tokens_text(p)));
    format!("  {{ name = \"{}\", strokes = {{ {} }}{} }},", name, parts.join(", "), roles)
}

/// the text a new file starts with
pub(crate) fn default_file_text() -> String {
    "\
--[[
  CADaster icons: the pictures on the buttons and in the tree. Format: LuaML (Lua syntax as
  data, nothing is run). The program reads this file at the start (and at the script word files).

  A picture is a box of 24 x 24 units (x to the right, y down), a list of strokes; a stroke is
  a line through points that are joined by straight segments: {x1,y1, x2,y2, x3,y3, ...}.
  No text. Keep the strokes within 0..24. The picture is drawn as lines at any size (sharp at
  every size; the lines get wider on large buttons).

  One row per picture:
    { name = \"tree.part\", strokes = { {4,9, 15,9, 15,20, 4,20, 4,9}, {4,9, 9,4, 20,4, 15,9} } },

  COLOURS: a row may say what each stroke shows, one token per stroke (a stroke without a token
  of its own takes the last one; a row without roles is drawn in the colour of line):
    { name = \"my.box\", strokes = { ... }, roles = \"b* b*^ b* a\" },
  The letter is the role:  l line (neutral ink)  b body  s sketch  p plane / aid  a accent (what
  the tool makes or acts on)  r remove  k ok (add, yes, run)  m metal (sheet, bolts)  d dim.
  The marks after it:  *  the stroke is part of an outline: the hull of all such strokes of that
  role is filled light;  +  the stroke itself is filled light (closed by a straight line);
  ^  the same, lighter;  #  filled with the ink;  *+ or *^  both.
  The ink of each role on the dark and on the light theme (left out: the starting colours;
  \"-\" keeps one of the two). On a black-and-white printout every role is black:
    colors = { body = \"#6fa8ee #1f5fb8\", accent = \"#ffb040 -\" }

  A name that is built in (the first 24 like select, line, cube, and the sets like tree.part,
  tree.part.a, sketch.arc ...) is REPLACED by the row here. A new name is a new picture that a
  row of a ribbon set (settings\\ribbons\\*.lua) may use (icon = \"my.picture\"). Every thing has its variants
  <id>, <id>.a, <id>.b ...: to use another one on a button, change the word icon = in the set file.
  The script word  icons dump f.lua  writes ALL built-in pictures in this format into f.lua,
  with their roles (copy the rows you want to change into this file).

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
            s.push_str(&row_text_with(n, &st, Some(&builtin_paints(n))));
            s.push('\n');
        }
    }
    s.push_str("}\n");
    s
}

/// the script word, macro line or MCP command `icons reload`: icons\icons-set.txt and
/// icons\icons-roles.txt are read again
pub(crate) fn reload(app: &mut crate::app::App) -> bool {
    if !app.swin.files {
        app.note = String::from("! icons reload: this run uses no files (the script word files)");
        return false;
    }
    let notes = crate::icons_set::load(&app.folder());
    app.note = if notes.is_empty() { String::from("icons read again") } else { notes.join(" | ") };
    true
}

/// reads the files of the built-in pictures, then settings\icons.lua (each is written when it
/// is not there) and takes their pictures
pub(crate) fn load_files(app: &mut crate::app::App) {
    let built = crate::icons_set::load(&app.folder()).join(" | ");
    if !built.is_empty() {
        app.note = if app.note.is_empty() { built } else { format!("{} | {built}", app.note) };
    }
    let path = crate::places::icons_file(&app.folder());
    let mut note = String::new();
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let (rows, colors, notes) = read_full(&text);
            if !notes.is_empty() {
                note = format!("! {FILE}: {}", notes.iter().take(6).cloned().collect::<Vec<_>>().join("; "));
            }
            set_user(rows);
            icons_paint::set_user_colors(colors);
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            set_user(vec![]);
            icons_paint::set_user_colors(vec![]);
            if let Err(e) = crate::keeping::write(&path, default_file_text()) {
                note = format!("! {FILE} not written: {e}");
            }
        }
        Err(e) => {
            set_user(vec![]);
            icons_paint::set_user_colors(vec![]);
            note = format!("! {FILE} cannot be read: {e}; the built-in icons are used");
        }
    }
    if !note.is_empty() {
        app.note = if app.note.is_empty() { note } else { format!("{} | {note}", app.note) };
    }
}

#[cfg(test)]
mod tests;
