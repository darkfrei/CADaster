// PICTURES OF PARTS, made with the renderer (picture.rs): the preview a .cdg file keeps, the commands `picture file` and
// `picture atlas file`, the panel File > Save picture, and what the list File > Open shows beside a file.
//
//   picture file x.png [row A B ...] [size 1024] [view corner|front|back|left|right|top|bottom]
//   picture atlas file x.png [rows A B ...] [columns 12] [names on|off] [scale one|each] [size 430] [view ...]
//
// Without rows: the selected ones; nothing selected: every shown part. A part stands as it is exported: alone in its own
// coordinates or as in the project (setting stl.pose), the up axis of the project up; several parts in ONE picture stand at
// their places. Not commands of the model: nothing goes into the project.
use crate::app::App;
use crate::panels::{self, Panel};
use crate::picture::{self, Camera, Outline, Place, Solid, Style, Triangle, VIEWS};
use crate::project::{apply, Kind, Turn};
use crate::view::Canvas;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// the largest side of one picture and of one cell of an atlas, pixels
#[allow(dead_code)] const MOST_SIDE: usize = cadaster_kernel::numbers::DEFAULT.limit.most.model_most_side as usize;
/// the most pixels of an atlas
#[allow(dead_code)] const MOST_ATLAS: usize = cadaster_kernel::numbers::DEFAULT.limit.most.model_most_atlas as usize;

/// the settings of this file: what may be typed for them. None: not one of them
pub(crate) fn check(key: &str, typed: &str) -> Option<Result<String, String>> {
    let v = typed.trim();
    let one_of = |list: &[&str]| Some(if list.contains(&v) { Ok(v.to_string()) } else { Err(format!("{key}: one of {}", list.join(", "))) });
    let whole = |low: f64, high: f64| {
        let n = v.replace(',', ".").parse::<f64>().ok().filter(|n| n.fract() == 0.0 && (low..=high).contains(n));
        Some(n.map(|n| format!("{n}")).ok_or_else(|| format!("{key}: a whole number, {low} to {high}")))
    };
    match key {
        "picture.view" => one_of(&VIEWS),
        "picture.outline" => one_of(&["off", "silhouette", "edges"]),
        "picture.colour" => one_of(&["grey", "part"]),
        "picture.what" => one_of(&["one", "atlas"]),
        "picture.atlas_names" => one_of(&["on", "off"]),
        "picture.atlas_scale" => one_of(&["one", "each"]),
        "files.preview_look" => one_of(&["render", "view"]),
        "picture.size" => whole(32.0, int!(limit.most.model_most_side, usize) as f64),
        "picture.atlas_cell" => whole(64.0, num!(limit.largest_size.model_check)),
        "picture.atlas_columns" => whole(1.0, 100.0),
        "picture.supersample" => whole(1.0, 4.0),
        "picture.smooth_deg" => Some(v.replace(',', ".").parse::<f64>().ok().filter(|n| (0.0..=90.0).contains(n)).map(|n| format!("{n}")).ok_or_else(|| format!("{key}: degrees, 0 to 90"))),
        "picture.background" => {
            let hex = v.strip_prefix('#').is_some_and(|h| h.len() == 6 && h.bytes().all(|c| c.is_ascii_hexdigit()));
            Some(if hex { Ok(v.to_lowercase()) } else { Err(format!("{key}: a colour as #rrggbb, for example #ffffff")) })
        }
        _ => None,
    }
}

fn bytes_of(colour: u32) -> [u8; 3] {
    [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8]
}

/// how the pictures look now
pub(crate) fn style(app: &App) -> Style {
    let outline = match app.set.s("picture.outline").trim() {
        "off" => Outline::Off,
        "edges" => Outline::Edges,
        _ => Outline::Silhouette,
    };
    Style {
        background: bytes_of(app.set.color("picture.background")),
        outline,
        grey: app.set.s("picture.colour").trim() != "part",
        smooth_deg: app.set.n("picture.smooth_deg"),
        supersample: app.set.n("picture.supersample") as usize,
    }
}

fn is_place(app: &App, i: usize) -> bool {
    matches!(app.project.nodes[i].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_))
}

/// every part that is shown and has a body, in the order of the tree
fn shown(app: &App) -> Vec<usize> {
    (0..app.project.nodes.len()).filter(|&i| is_place(app, i) && app.project.visible(i) && app.part_of(i).is_some()).collect()
}

impl App {
    /// the preview of the project: every shown part at its place in one picture of size x size, fitted. The triangles are
    /// those of the window (they are there already). None: nothing is shown, or no picture is wanted
    pub(crate) fn preview_picture(&self, size: usize) -> Option<(usize, usize, Vec<u8>)> {
        if self.set.s("files.preview_look").trim() == "view" {
            return self.bodies_picture(size);
        }
        self.preview_rows(size, &|_| true)
    }

    /// the same of the rows that `of` takes, by the picture renderer whatever files.preview_look says
    pub(crate) fn preview_rows(&self, size: usize, of: &dyn Fn(usize) -> bool) -> Option<(usize, usize, Vec<u8>)> {
        let turn = self.project.export_turn('z');
        let solids: Vec<Solid> = shown(self).into_iter().filter(|i| of(*i)).filter_map(|i| Some(screen_solid(self, i, &turn)?)).collect();
        let camera = Camera::named(self.set.s("picture.view").trim());
        let e = picture::extent(&camera, &solids).filter(|_| size > 0)?;
        let margin = (size as f64 * 0.04).max(2.0);
        let room = (size as f64 - 2.0 * margin).max(1.0);
        let place = Place::standing(e, Place::fitting(e[2] - e[0], e[3] - e[1], room, room), [0.0, 0.0, size as f64, size as f64], false);
        Some((size, size, picture::render(&solids, &camera, &style(self), size, size, place)))
    }
}

// the body of a row as the window has it, at its place
fn screen_solid(app: &App, i: usize, turn: &Turn) -> Option<Solid> {
    let p = app.part_of(i)?;
    let triangles = p.triangles.iter().map(|t| t.map(|k| apply(turn, p.points[k as usize]))).collect();
    Some(Solid { triangles, colour: bytes_of(app.color_of(i)) })
}

/// the meshes made for one export: of every model once
struct Meshes {
    made: HashMap<usize, Option<crate::stl::Soup>>,
    /// rows that are drawn with the triangles of the window, because no finer ones could be made
    rough: usize,
}

impl Meshes {
    /// the body of a row as the STL export meshes it, `chord` from the true surface. `alone`: posed as the STL of one part
    fn solid(&mut self, app: &App, i: usize, chord: f64, alone: bool, turn: &Turn) -> Option<Solid> {
        let owner = app.project.owner(i);
        let Kind::Part(d) = &app.project.nodes[owner].kind else { return None };
        d.part.as_ref()?;
        let made = self.made.entry(owner).or_insert_with(|| {
            let options = crate::stl::Options { chord, angle: 0.0, edge: 0.0, ..app.stl_options() };
            crate::stl::own_net(d, &options).ok()
        });
        let Some((points, triangles)) = made else {
            self.rough += 1;
            return screen_solid(app, i, turn);
        };
        let (t, s) = if alone && !app.stl_placed() { (crate::project::ID, [0.0; 3]) } else { app.project.pose_of(i) };
        let put = |q: [f64; 3]| {
            let r = apply(&t, q);
            apply(turn, [r[0] + s[0], r[1] + s[1], r[2] + s[2]])
        };
        let triangles: Vec<Triangle> = triangles.iter().map(|tr| tr.map(|k| put(points[k as usize]))).collect();
        Some(Solid { triangles, colour: bytes_of(app.color_of(i)) })
    }
}

// the distance from the true surface that a picture needs where this many pixels show this many mm
fn chord_for(mm: f64, pixels: f64) -> f64 {
    (num!(mesh.chord.model_chord_for) * mm / pixels.max(num!(guard.division.model_chord_for))).clamp(mm * num!(mesh.chord.model_fine), mm * num!(mesh.chord.model_next_body)).max(num!(mesh.chord.model_fine))
}

fn size_of_row(app: &App, i: usize) -> f64 {
    app.part_of(i).map_or(1.0, |p| 2.0 * p.reach).max(num!(guard.division.model_size_of_row))
}

// what a row puts into a picture: itself, or everything an assembly or an array holds where it stands, as the files of it write it
// (Project::written_rows). An atlas shows every part once: no instances
fn parts_of_row(app: &App, i: usize, atlas: bool) -> Vec<usize> {
    let once = |c: &usize| *c == i || !(atlas && matches!(app.project.nodes[*c].kind, Kind::Instance(_)));
    app.project.written_rows(Some(i), &app.not_exported()).into_iter().filter(once).collect()
}

/// the rows of a picture: the named ones, else the selected ones, else all that are shown. `atlas`: a part that only stands
/// there once more (an instance) gets no cell of its own when all are taken
fn rows_for(app: &App, named: &[String], atlas: bool) -> Result<Vec<usize>, String> {
    let selected = app.selected_labels();
    let given = if named.is_empty() { &selected } else { named };
    let mut rows = vec![];
    for name in given {
        let i = app.project.find(name)?;
        let inside: Vec<usize> = parts_of_row(app, i, atlas).into_iter().filter(|&c| app.part_of(c).is_some()).collect();
        if inside.is_empty() && !named.is_empty() {
            return Err(format!("{name} has no body"));
        }
        rows.extend(inside);
    }
    if rows.is_empty() && named.is_empty() {
        let without = app.not_exported();
        rows = shown(app).into_iter().filter(|i| !without.contains(i) && !(atlas && matches!(app.project.nodes[*i].kind, Kind::Instance(_)))).collect();
    }
    let mut seen = std::collections::HashSet::new();
    rows.retain(|i| seen.insert(*i));
    if rows.is_empty() {
        return Err(String::from("there is no body to draw"));
    }
    Ok(rows)
}

/// what the command `picture` asks for
#[derive(Debug, PartialEq)]
pub(crate) struct Wish {
    pub atlas: bool,
    pub file: String,
    pub rows: Vec<String>,
    pub size: Option<usize>,
    pub columns: Option<usize>,
    pub names: Option<bool>,
    pub each: Option<bool>,
    pub view: Option<String>,
}

const FORM: &str = "picture file x.png [row A B] [size 1024] [view corner]   or   picture atlas file x.png [rows A B] [columns 12] [names on|off] [scale one|each] [size 430]";
const WORDS: [&str; 7] = ["row", "rows", "size", "columns", "names", "scale", "view"];

pub(crate) fn parse(rest: &str) -> Result<Wish, String> {
    let mut t = crate::pairs::tokens(rest).into_iter().peekable();
    let atlas = t.next_if(|w| w == "atlas").is_some();
    if t.next().as_deref() != Some("file") {
        return Err(format!("picture: {FORM}"));
    }
    let bare = |w: String| w.replace('"', "").trim().to_string();
    let file = t.next().map(bare).filter(|f| !f.is_empty()).ok_or_else(|| format!("picture: which file   ({FORM})"))?;
    let file = if file.to_lowercase().ends_with(".png") { file } else { format!("{file}.png") };
    let mut wish = Wish { atlas, file, rows: vec![], size: None, columns: None, names: None, each: None, view: None };
    while let Some(word) = t.next() {
        if word == "row" || word == "rows" {
            let before = wish.rows.len();
            while let Some(name) = t.next_if(|w| !WORDS.contains(&w.as_str())) {
                wish.rows.push(bare(name));
            }
            if wish.rows.len() == before {
                return Err(format!("picture: {word} without a name"));
            }
            continue;
        }
        if !WORDS.contains(&word.as_str()) {
            return Err(format!("picture: \"{word}\" is not a word of this command   ({FORM})"));
        }
        let value = t.next().ok_or_else(|| format!("picture: {word} without a value"))?;
        let number = |key: &str| check(key, &value).unwrap_or_else(|| Err(String::new())).map_err(|e| e.replace(key, &word)).and_then(|v| v.parse::<usize>().map_err(|e| e.to_string()));
        let one_of = |list: [&str; 2]| if list.contains(&value.as_str()) { Ok(value == list[1]) } else { Err(format!("picture: {word} {} or {}", list[0], list[1])) };
        match word.as_str() {
            "size" => wish.size = Some(number(if atlas { "picture.atlas_cell" } else { "picture.size" })?),
            "view" if VIEWS.contains(&value.as_str()) => wish.view = Some(value.clone()),
            "view" => return Err(format!("picture: view {}", VIEWS.join("|"))),
            "columns" if atlas => wish.columns = Some(number("picture.atlas_columns")?),
            "names" if atlas => wish.names = Some(!one_of(["on", "off"])?),
            "scale" if atlas => wish.each = Some(one_of(["one", "each"])?),
            _ => return Err(format!("picture: {word} belongs to the atlas   ({FORM})")),
        }
    }
    Ok(wish)
}

/// one picture drawn: wide, high, the pixels, and what there is to say of it
type Made = (usize, usize, Vec<u8>, String);

fn one(app: &App, wish: &Wish, camera: &Camera) -> Result<Made, String> {
    let rows = rows_for(app, &wish.rows, false)?;
    let size = wish.size.unwrap_or(app.set.n("picture.size") as usize).clamp(32, int!(limit.most.model_most_side, usize));
    let turn = app.project.export_turn('z');
    let alone = rows.len() == 1;
    let whole = rows.iter().map(|&i| size_of_row(app, i)).fold(0.0, f64::max);
    let mut meshes = Meshes { made: HashMap::new(), rough: 0 };
    let solids: Vec<Solid> = rows.iter().filter_map(|&i| meshes.solid(app, i, chord_for(whole, size as f64), alone, &turn)).collect();
    let e = picture::extent(camera, &solids).ok_or("there is no body to draw")?;
    let margin = size as f64 * 0.04;
    let room = size as f64 - 2.0 * margin;
    let place = Place::standing(e, Place::fitting(e[2] - e[0], e[3] - e[1], room, room), [0.0, 0.0, size as f64, size as f64], false);
    let rgb = picture::render(&solids, camera, &style(app), size, size, place);
    let triangles: usize = solids.iter().map(|s| s.triangles.len()).sum();
    Ok((size, size, rgb, format!("{}, {triangles} triangles{}", count(rows.len(), "thing"), rough(meshes.rough))))
}

pub(crate) fn count(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

fn rough(n: usize) -> String {
    if n == 0 { String::new() } else { format!(", {n} with the triangles of the window (no finer ones could be made)") }
}

/// the sizes of an atlas: columns, rows of cells, width and height of a cell
pub(crate) fn grid(parts: usize, columns: usize, cell: usize) -> (usize, usize, usize, usize) {
    let columns = columns.clamp(1, parts.max(1));
    (columns, parts.div_ceil(columns), (cell * 250 + 215) / 430, cell)
}

fn atlas(app: &App, wish: &Wish, camera: &Camera) -> Result<Made, String> {
    let rows = rows_for(app, &wish.rows, true)?;
    let cell = wish.size.unwrap_or(app.set.n("picture.atlas_cell") as usize);
    let (columns, lines, cw, ch) = grid(rows.len(), wish.columns.unwrap_or(app.set.n("picture.atlas_columns") as usize), cell);
    let (w, h) = (columns * cw, lines * ch);
    if w * h > int!(limit.most.model_most_atlas, usize) {
        return Err(format!("the atlas would have {w} x {h} pixels, more than {} millions: a smaller size or fewer parts", int!(limit.most.model_most_atlas, usize) / 1_000_000));
    }
    let names = wish.names.unwrap_or(app.set.s("picture.atlas_names").trim() != "off");
    let each = wish.each.unwrap_or(app.set.s("picture.atlas_scale").trim() == "each");
    // in a cell: a margin all round, the band of the name at the bottom
    let margin = ch as f64 * 0.025;
    let band = if names { ch as f64 * 40.0 / 430.0 } else { 0.0 };
    let (area_w, area_h) = (cw as f64 - 2.0 * margin, ch as f64 - band - 2.0 * margin);
    let turn = app.project.export_turn('z');
    let mut meshes = Meshes { made: HashMap::new(), rough: 0 };
    let largest = rows.iter().map(|&i| size_of_row(app, i)).fold(0.0, f64::max);
    let solids: Vec<Solid> = rows.iter().filter_map(|&i| {
        let size = if each { size_of_row(app, i) } else { largest };
        meshes.solid(app, i, chord_for(size, area_h), true, &turn)
    }).collect();
    if solids.len() != rows.len() {
        return Err(String::from("a part has no body"));
    }
    let boxes: Vec<[f64; 4]> = solids.iter().map(|s| picture::extent(camera, std::slice::from_ref(s)).unwrap_or([0.0; 4])).collect();
    let widest = boxes.iter().map(|e| e[2] - e[0]).fold(0.0, f64::max);
    let tallest = boxes.iter().map(|e| e[3] - e[1]).fold(0.0, f64::max);
    let common = Place::fitting(widest, tallest, area_w, area_h);
    let look = style(app);
    let dark = look.background.iter().map(|&v| v as u32).sum::<u32>() < 384;
    let mut rgb: Vec<u8> = look.background.iter().copied().cycle().take(w * h * 3).collect();
    for (k, ((solid, e), &row)) in solids.iter().zip(&boxes).zip(&rows).enumerate() {
        let scale = if each { Place::fitting(e[2] - e[0], e[3] - e[1], area_w, area_h) } else { common };
        let place = Place::standing(*e, scale, [margin, margin, margin + area_w, margin + area_h], true);
        let one = picture::render(std::slice::from_ref(solid), camera, &look, cw, ch, place);
        let (left, top) = ((k % columns) * cw, (k / columns) * ch);
        for y in 0..ch {
            let to = ((top + y) * w + left) * 3;
            rgb[to..to + cw * 3].copy_from_slice(&one[y * cw * 3..(y + 1) * cw * 3]);
        }
        if names {
            let at = (top + ch) as f64 - band - margin * 0.5;
            picture::write(&mut rgb, w, h, &app.project.nodes[row].name, (left + cw / 2) as f64, at, ch as f64 * 24.0 / 430.0, cw as f64 - 4.0, if dark { 255 } else { 0 });
        }
    }
    // a thin line between the rows of cells
    let grey = if dark { 65 } else { 190 };
    let thick = (ch / 215).max(1);
    for line in 1..lines {
        for y in line * ch - thick / 2..line * ch - thick / 2 + thick {
            rgb[y * w * 3..(y + 1) * w * 3].fill(grey);
        }
    }
    let scaled = if each { String::from("each at a scale of its own") } else { format!("all at one scale, {common:.3} pixels per mm") };
    Ok((w, h, rgb, format!("{}, {columns} x {lines} cells of {cw} x {ch}, {scaled}{}", count(rows.len(), "part"), rough(meshes.rough))))
}

/// `picture ...`
pub(crate) fn command(app: &mut App, rest: &str) -> bool {
    // (what another open panel only shows is no part of the project)
    if app.panel.get::<Open>().is_none() {
        crate::panels::leave_bodies(app);
    }
    app.project.cancel_preview();
    let done = parse(rest).and_then(|wish| {
        let camera = Camera::named(wish.view.as_deref().unwrap_or(app.set.s("picture.view").trim()));
        let (w, h, rgb, said) = if wish.atlas { atlas(app, &wish, &camera)? } else { one(app, &wish, &camera)? };
        let png = crate::mcp::png(w, h, &rgb);
        let size = crate::export_said::bytes(png.len() as u64);
        crate::show::write(&wish.file, png).map_err(|e| format!("{}: {e}", wish.file))?;
        Ok(format!("saved {} ({size}): {w} x {h}, {said}", wish.file))
    });
    let ok = done.is_ok();
    app.note = crate::stepin::ascii(&done.unwrap_or_else(|e| format!("! {e}")));
    if let Ok(wish) = parse(rest) {
        crate::show::said_saved(app, std::path::Path::new(&wish.file), "");
    }
    ok
}

// ---------------------------------------------------------------- the panel File > Save picture

pub(crate) const KEY: char = '\u{e0d0}';

/// the panel keeps nothing of its own: what it offers are the settings picture.*
pub(crate) struct Open;

pub(crate) static PANEL: Panel = Panel {
    name: "picture",
    opens: |_, c| c == KEY,
    open: |app, _| panels::open(app, &PANEL, Open),
    title: |app| app.panel.get::<Open>().map(|_| (String::from("Save picture"), "picture")),
    tall: |app| app.panel.get::<Open>().map(|_| tall(app)),
    accept,
    cancel: |app| {
        app.panel.shut();
        app.note = String::from("picture: cancelled");
    },
    // another tool begins: the panel goes. The keys of the view (and Enter, Esc) leave it
    key: |app, c| {
        if !matches!(c, 'f' | 'h' | 'x' | '\n' | '\x1b' | crate::panel_head::HELP_KEY) {
            panels::leave(app);
        }
        false
    },
    press,
    paint,
    ..Panel::NONE
};

const TOP: f64 = 30.0;
#[allow(dead_code)]
const LINE: f64 = crate::gui_numbers::default::panel::field_row;

// the lines: the name, the setting it changes, the values it goes through
fn lines(app: &App) -> Vec<(&'static str, &'static str, &'static [&'static str])> {
    let what = ("What", "picture.what", &["one", "atlas"][..]);
    let view = ("View", "picture.view", &VIEWS[..]);
    let outline = ("Outline", "picture.outline", &["silhouette", "edges", "off"][..]);
    let colour = ("Colour", "picture.colour", &["grey", "part"][..]);
    match app.set.s("picture.what").trim() {
        "atlas" => vec![what, ("Cell height", "picture.atlas_cell", &["215", "430", "860"][..]), ("Columns", "picture.atlas_columns", &["1", "2", "3", "4", "5", "6", "8", "10", "12", "14", "16"][..]), ("Names", "picture.atlas_names", &["on", "off"][..]), ("Scale", "picture.atlas_scale", &["one", "each"][..]), view, outline, colour],
        _ => vec![what, ("Size", "picture.size", &["256", "512", "1024", "2048", "4096"][..]), view, outline, colour],
    }
}

fn tall(app: &App) -> f64 {
    TOP + gn!(panel.field_row) * lines(app).len() as f64 + 26.0
}

fn value_box(app: &App, k: usize) -> [f64; 4] {
    let (x, y) = panels::corner(app);
    [x + 106.0, y + TOP + gn!(panel.field_row) * k as f64, gn!(panel.width) - 118.0, gn!(menu.head_button)]
}

/// the value after this one in the list (the first when it is none of them)
fn next<'a>(list: &[&'a str], now: &str) -> &'a str {
    list[list.iter().position(|v| *v == now).map_or(0, |i| (i + 1) % list.len())]
}

fn press(app: &mut App, sx: f64, sy: f64) -> bool {
    for (k, (_, key, values)) in lines(app).into_iter().enumerate() {
        let b = value_box(app, k);
        if sx >= b[0] && sx < b[0] + b[2] && sy >= b[1] && sy < b[1] + b[3] {
            let to = next(values, app.set.s(key).trim());
            app.run(&format!("set {key} {to}"));
            return true;
        }
    }
    false
}

fn paint(app: &App, c: &mut Canvas) {
    if app.panel.get::<Open>().is_none() {
        return;
    }
    let col = |n: &str| app.col(n);
    let (x, y) = panels::corner(app);
    let h = tall(app);
    app.panel_box(c, x, y, h);
    app.head_paint(c, x, y, gn!(panel.width) - 2.0, "Save picture");
    for (k, (name, key, _)) in lines(app).into_iter().enumerate() {
        let b = value_box(app, k);
        c.letters(x as isize + 10, b[1] as isize + 2, name, col("text_dim"));
        app.chooser(c, (b[0], b[1], b[2], b[3]), app.set.s(key), false);
    }
    let n = app.selected_labels().len();
    let which = if n == 0 { String::from("all shown parts") } else { format!("{} selected", count(n, "row")) };
    c.letters(x as isize + 10, (y + h) as isize - 22, &which, col("text"));
}

/// OK of the panel: the window of the system asks for the name, or the picture goes into exports
fn accept(app: &mut App) {
    if app.wants_file(crate::filedialog::What::SavePicture) {
        return;
    }
    let dir = app.folder();
    let _ = std::fs::create_dir_all(crate::places::exports(&dir));
    let to = crate::places::export_file(&dir, &format!("{}.png", app.picture_name()));
    app.save_picture_to(&to);
}

impl App {
    /// the name a picture gets when none is typed: of the one selected row, else of the project
    pub(crate) fn picture_name(&self) -> String {
        let atlas = self.set.s("picture.what").trim() == "atlas";
        let name = match self.selected_labels().as_slice() {
            [one] if !atlas => one.clone(),
            _ => format!("{}{}", self.project_name.as_deref().unwrap_or("Project"), if atlas { "-atlas" } else { "" }),
        };
        crate::app::plain_file_name(&name)
    }

    /// the picture the panel describes, written to this path
    pub(crate) fn save_picture_to(&mut self, to: &Path) {
        let Some(path) = to.to_str() else {
            self.note = String::from("! not saved: the name of the file is not valid text");
            return;
        };
        let atlas = if self.set.s("picture.what").trim() == "atlas" { "atlas " } else { "" };
        let done = command(self, &format!("{atlas}file \"{path}\""));
        self.record(&format!("  command: picture {atlas}file"));
        if done && self.panel.get::<Open>().is_some() {
            self.panel.shut();
        }
    }
}

// ---------------------------------------------------------------- beside a file of the list File > Open

/// has this full file a picture (looked up once, the list asks at every move of the mouse)
fn has_picture(path: &Path) -> bool {
    static LAST: std::sync::Mutex<Option<(PathBuf, Option<std::time::SystemTime>, bool)>> = std::sync::Mutex::new(None);
    let time = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    let Ok(mut last) = LAST.lock() else { return false };
    if last.as_ref().is_none_or(|l| l.0 != path || l.1 != time) {
        *last = Some((path.to_path_buf(), time, crate::fullfile::preview(path).is_ok()));
    }
    last.as_ref().is_some_and(|l| l.2)
}

impl App {
    /// as `list_picture`; a file without a picture (a formula, a full file that keeps none) gets a neutral sign and its
    /// name. Nothing is built for it
    pub(crate) fn list_picture_or_sign(&self, c: &mut Canvas, item: Option<&str>, x: (f64, f64), y: f64) {
        let Some(item) = item.filter(|i| crate::fullfile::ends(i, &crate::fullfile::PROJECTS)) else { return };
        let (folder, name) = item.split_once(": ").unwrap_or(("projects", item));
        if crate::fullfile::ends(name, &[".cdg"]) && has_picture(&crate::places::named(&self.folder(), folder).join(name)) {
            return self.list_picture(c, Some(item), x, y);
        }
        let (w, h) = (160.0, 160.0);
        let left = if x.1 + 12.0 + w <= self.size.0 as f64 { x.1 + 10.0 } else { x.0 - 10.0 - w };
        self.window_box(c, (left, y, w, h), 0.0);
        // a sheet of paper with a folded corner and some lines on it
        let (px, py) = (left + 52.0, y + 28.0);
        let (ink, ground) = (self.col("text_dim"), self.col("text_box"));
        c.rect(px, py, 56.0, 76.0, ink);
        c.rect(px + 2.0, py + 2.0, 52.0, 72.0, ground);
        c.rect(px + 38.0, py, 18.0, 18.0, ink);
        c.rect(px + 40.0, py, 16.0, 16.0, self.col("panel"));
        for k in 0..4 {
            c.rect(px + 10.0, py + 28.0 + 11.0 * k as f64, 36.0, 3.0, ink);
        }
        c.letters_mid(left + w / 2.0, (y + 120.0) as isize, &crate::letters::fit_dots(name, w - 12.0), self.col("text"));
        c.letters_mid(left + w / 2.0, (y + 138.0) as isize, "no picture", ink);
    }
}
