// the page "Look" of the settings window: the theme, the tint (hue and strength: rows with - and
// + and typing, the picture changes while you do it), the accent (typed, or chosen from a list
// of 12 standard colors and your own), the background of the 3D view (one, two or three colors,
// the place of the middle one, the angle, a small picture of the gradient) and the PRESETS (a list
// with a row per look; "Save as preset" asks for a name). Every change goes through the settings
// (look.rs checks the text) and is written to the file at once in the real program.
use super::{inside, say, Geo};
use crate::app::App;
use crate::backdrop;
use crate::look::{self, Preset};
use crate::tint::{self, from_hsl, hex, hsl, parse_hex};
use crate::view::Canvas;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Field {
    Hue,
    Strength,
    Accent,
    Lines,
    Color(usize),
    Middle,
    Angle,
    Ground(usize),
    PresetName,
}

const GROUND: [&str; 3] = ["colors.ground_top", "colors.ground_middle", "colors.ground_bottom"];

impl Field {
    fn key(self) -> &'static str {
        match self {
            Field::Hue => "view.tint_hue",
            Field::Strength => "view.tint_strength",
            Field::Accent => "view.accent",
            Field::Lines => "view.lines",
            Field::Color(_) => "view.background",
            Field::Middle => "view.background_middle",
            Field::Angle => "view.background_angle",
            Field::Ground(i) => GROUND[i.min(2)],
            Field::PresetName => "",
        }
    }

    // the step of the - and + buttons and where the number wraps (hue and angle) or stops
    fn step(self) -> (f64, f64, bool) {
        match self {
            Field::Hue => (10.0, 360.0, true),
            Field::Strength => (5.0, 100.0, false),
            Field::Middle => (5.0, 100.0, false),
            _ => (15.0, 360.0, true),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Btn {
    Theme(bool),
    Seams(bool),
    Ground(bool),
    Minus(Field),
    Plus(Field),
    Box(Field),
    HueSwatch(usize),
    AccentList,
    Kind(usize),
    Presets,
    SaveAs,
}

#[derive(Default)]
pub struct Page {
    typing: Option<(Field, String)>,
}

const LABEL: f64 = 136.0;

/// the places of every label (text, x, y) and widget
struct Layout {
    labels: Vec<(String, f64, f64, bool)>,
    widgets: Vec<(Btn, (f64, f64, f64, f64))>,
    /// the box of the picture of the gradient
    preview: (f64, f64, f64, f64),
}

fn kind_of(app: &App) -> usize {
    colors_of(app).len().clamp(1, 3)
}

/// the ground of the view is the gradient of the theme
fn themed_ground(app: &App) -> bool {
    app.set.s("view.background") == "theme" && app.set.s("look.ground_gradient") != "off"
}

/// the colors of the background now (the color of the theme when the setting says theme)
fn colors_of(app: &App) -> Vec<u32> {
    match backdrop::parse(app.set.s("view.background")) {
        Ok(Some(c)) if !c.is_empty() => c,
        _ => vec![app.set.color("colors.background")],
    }
}

fn layout(app: &App, g: &Geo) -> Layout {
    let rx = g.x + g.pane + 8.0;
    let avail = g.x + g.w - rx - 8.0;
    let two = avail >= 700.0;
    let pitch = g.row + 2.0;
    let kind = kind_of(app);
    let num = |l: &mut Layout, f: Field, x: f64, y: f64| {
        l.widgets.push((Btn::Minus(f), (x, y, 22.0, g.row - 2.0)));
        l.widgets.push((Btn::Box(f), (x + 24.0, y, 76.0, g.row - 2.0)));
        l.widgets.push((Btn::Plus(f), (x + 102.0, y, 22.0, g.row - 2.0)));
    };
    let wx = |x: f64| x + LABEL;
    // the interface
    let interface = |l: &mut Layout, lx: f64, mut ly: f64| -> f64 {
        l.labels.push((String::from("Interface"), lx, ly, true));
        ly += pitch;
        l.labels.push((String::from("Theme"), lx, ly, false));
        l.widgets.push((Btn::Theme(false), (wx(lx), ly, 64.0, g.row - 2.0)));
        l.widgets.push((Btn::Theme(true), (wx(lx) + 66.0, ly, 64.0, g.row - 2.0)));
        ly += pitch;
        l.labels.push((String::from("Tint hue"), lx, ly, false));
        num(l, Field::Hue, wx(lx), ly);
        ly += pitch;
        for i in 0..12 {
            l.widgets.push((Btn::HueSwatch(i), (wx(lx) + i as f64 * 15.0, ly, 14.0, g.row - 2.0)));
        }
        ly += pitch;
        l.labels.push((String::from("Tint strength"), lx, ly, false));
        num(l, Field::Strength, wx(lx), ly);
        ly += pitch;
        l.labels.push((String::from("Accent"), lx, ly, false));
        l.widgets.push((Btn::Box(Field::Accent), (wx(lx), ly, 76.0, g.row - 2.0)));
        l.widgets.push((Btn::AccentList, (wx(lx) + 100.0, ly, 64.0, g.row - 2.0)));
        ly += pitch;
        l.labels.push((String::from("Lines"), lx, ly, false));
        l.widgets.push((Btn::Box(Field::Lines), (wx(lx), ly, 76.0, g.row - 2.0)));
        ly += pitch;
        l.labels.push((String::from("Seam edges"), lx, ly, false));
        l.widgets.push((Btn::Seams(false), (wx(lx), ly, 64.0, g.row - 2.0)));
        l.widgets.push((Btn::Seams(true), (wx(lx) + 66.0, ly, 64.0, g.row - 2.0)));
        ly + pitch * 1.5
    };
    let presets = |l: &mut Layout, lx: f64, mut ly: f64| -> f64 {
        l.labels.push((String::from("Presets"), lx, ly, true));
        ly += pitch;
        l.widgets.push((Btn::Presets, (lx, ly, 96.0, g.row - 2.0)));
        l.widgets.push((Btn::SaveAs, (lx + 104.0, ly, 136.0, g.row - 2.0)));
        ly + pitch * 2.0
    };
    let background = |l: &mut Layout, cx: f64, mut cy: f64| -> f64 {
        l.labels.push((String::from("Background of the 3D view"), cx, cy, true));
        cy += pitch;
        l.labels.push((String::from("Kind"), cx, cy, false));
        for (i, w) in [96.0, 56.0, 64.0].into_iter().enumerate() {
            let before: f64 = [96.0, 56.0, 64.0][..i].iter().map(|v| v + 2.0).sum();
            l.widgets.push((Btn::Kind(i + 1), (wx(cx) + before, cy, w, g.row - 2.0)));
        }
        cy += pitch;
        let names = match kind {
            1 if themed_ground(app) => vec![],
            1 => vec!["Color"],
            2 => vec!["Top", "Bottom"],
            _ => vec!["Top", "Middle", "Bottom"],
        };
        let one = kind == 1;
        for (i, n) in names.into_iter().enumerate() {
            l.labels.push((if one { n.to_string() } else { format!("{n} color") }, cx, cy, false));
            l.widgets.push((Btn::Box(Field::Color(i)), (wx(cx), cy, 76.0, g.row - 2.0)));
            cy += pitch;
        }
        l.labels.push((String::from("Middle at (%)"), cx, cy, kind < 3));
        if kind == 3 {
            num(l, Field::Middle, wx(cx), cy);
        }
        cy += pitch;
        l.labels.push((String::from("Angle (degrees)"), cx, cy, kind < 2));
        if kind >= 2 {
            num(l, Field::Angle, wx(cx), cy);
        }
        cy += pitch;
        // the ground of the theme: only while the background follows the theme
        if app.set.s("view.background") == "theme" {
            l.labels.push((String::from("Theme ground"), cx, cy, false));
            l.widgets.push((Btn::Ground(false), (wx(cx), cy, 96.0, g.row - 2.0)));
            l.widgets.push((Btn::Ground(true), (wx(cx) + 98.0, cy, 80.0, g.row - 2.0)));
            cy += pitch;
            if app.set.s("look.ground_gradient") != "off" {
                for (i, n) in ["Top color", "Middle color", "Bottom color"].into_iter().enumerate() {
                    l.labels.push((String::from(n), cx, cy, false));
                    l.widgets.push((Btn::Box(Field::Ground(i)), (wx(cx), cy, 76.0, g.row - 2.0)));
                    cy += pitch;
                }
            }
        }
        let pw = (avail / if two { 2.0 } else { 1.0 } - 12.0).clamp(120.0, 300.0);
        l.preview = (cx, cy + 2.0, pw, 44.0);
        cy + 44.0 + pitch * 2.0
    };
    // two columns when the window is wide: the interface and the presets at the left, the
    // background at the right; else one below the other
    let mut l = Layout { labels: vec![], widgets: vec![], preview: (0.0, 0.0, 0.0, 0.0) };
    if two {
        let y = interface(&mut l, rx, g.tool_y);
        presets(&mut l, rx, y);
        background(&mut l, rx + avail / 2.0 + 4.0, g.tool_y);
    } else {
        let y = interface(&mut l, rx, g.tool_y);
        let y = background(&mut l, rx, y);
        presets(&mut l, rx, y);
    }
    l
}

// the text of a number as the setting has it
fn shown(app: &App, f: Field) -> String {
    match f {
        Field::Hue | Field::Strength | Field::Middle | Field::Angle => app.set.s(f.key()).to_string(),
        Field::Accent => app.set.s("view.accent").to_string(),
        Field::Lines => app.set.s("view.lines").to_string(),
        Field::Color(i) => colors_of(app).get(i).map(|c| hex(*c)).unwrap_or_default(),
        Field::Ground(_) => hex(app.set.color(f.key())),
        Field::PresetName => String::new(),
    }
}

impl App {
    /// a value for a setting of the look: written to its file in the real program, for this run
    /// only in a script without `files`
    pub(crate) fn store_setting(&mut self, key: &str, value: &str) -> Result<(), String> {
        match self.swin.files {
            true => {
                let dir = self.folder();
                self.set.put_checked(&dir, key, value)
            }
            false => {
                self.set.put_quiet(key, value);
                Ok(())
            }
        }
    }

    /// a preset: every value is checked first, then all are set (a wrong one changes nothing)
    pub(crate) fn look_apply(&mut self, p: &Preset) -> Result<(), String> {
        let mut checked = vec![];
        for (k, v) in &p.values {
            checked.push((*k, look::check(k, v).ok_or("not a key of the look")??));
        }
        for (k, v) in &checked {
            self.store_setting(k, v)?;
        }
        Ok(())
    }

    /// a row chosen in the list of presets or of accents
    pub(crate) fn look_pick(&mut self, kind: &str, row: &[(String, String)]) {
        let cell = |c: &str| row.iter().find(|r| r.0 == c).map(|r| r.1.clone()).unwrap_or_default();
        let result = match kind {
            "look_accent" => accept_accent(self, &cell("color")).map(|_| format!("accent {}", cell("color"))),
            _ => look::from_row(row).and_then(|p| self.look_apply(&p).map(|_| format!("preset {} applied", p.name))),
        };
        self.note = match result {
            Ok(done) => done,
            Err(e) => format!("! {e}"),
        };
        if self.swin.open {
            self.swin.msg = self.note.clone();
        }
    }

    fn look_mine(&mut self) -> Vec<Preset> {
        match self.swin.files {
            true => {
                let (list, note) = look::load(&self.folder());
                if !note.is_empty() {
                    self.note = note;
                }
                list
            }
            false => self.swin.look_mine.clone(),
        }
    }
}

fn accept_accent(app: &mut App, typed: &str) -> Result<(), String> {
    let color = look::check("view.accent", typed).ok_or("not a key")??;
    let custom = look::remember_accent(&app.set, &color);
    app.store_setting("view.accent", &color)?;
    app.store_setting("view.accent_custom", &custom)
}

// a change of the background: the colors become the text of the setting
fn put_colors(app: &mut App, colors: &[u32]) -> Result<(), String> {
    app.store_setting("view.background", &backdrop::text_of(colors))
}

fn set_kind(app: &mut App, n: usize) -> Result<(), String> {
    let mut c = colors_of(app);
    c.truncate(n);
    while c.len() < n {
        let (h, s, l) = hsl(c[0]);
        let next = match c.len() {
            1 => from_hsl(h, s, if l < 0.5 { (l + 0.12).min(1.0) } else { (l - 0.12).max(0.0) }),
            _ => c[0],
        };
        c.push(next);
    }
    put_colors(app, &c)
}

fn commit(app: &mut App, f: Field, typed: &str) -> Result<String, String> {
    match f {
        Field::Accent => accept_accent(app, typed).map(|_| format!("view.accent = {}", parse_hex(typed).map(hex).unwrap_or_default())),
        Field::Color(i) => {
            let c = parse_hex(typed).ok_or_else(|| format!("\"{}\" is not a color like #1c2028", typed.trim()))?;
            let mut list = colors_of(app);
            if i < list.len() {
                list[i] = c;
            }
            put_colors(app, &list).map(|_| format!("view.background = {}", backdrop::text_of(&list)))
        }
        Field::Ground(_) => {
            let c = parse_hex(typed).map(hex).ok_or_else(|| format!("\"{}\" is not a color like #1c2028", typed.trim()))?;
            app.store_setting(f.key(), &c)?;
            Ok(format!("{} = {c}", f.key()))
        }
        Field::PresetName => {
            let name = typed.trim();
            if name.is_empty() || name.len() > 40 || !name.chars().all(|c| (' '..='~').contains(&c)) || name.contains('"') {
                return Err(String::from("a name of 1 to 40 plain letters, without quotes"));
            }
            let p = look::current(&app.set, name);
            let mine = look::with(app.look_mine(), p);
            match app.swin.files {
                true => look::save(&app.folder(), &mine)?,
                false => app.swin.look_mine = mine,
            }
            Ok(format!("preset {name} saved{}", if app.swin.files { " in settings\\look-presets.lua" } else { "" }))
        }
        _ => {
            let v = look::check(f.key(), typed).ok_or("not a key")??;
            app.store_setting(f.key(), &v)?;
            Ok(format!("{} = {v}", f.key()))
        }
    }
}

/// a text is being typed on this page
pub(super) fn typing(app: &App) -> bool {
    app.swin.look.typing.is_some()
}

pub(super) fn key(app: &mut App, c: char) -> bool {
    let Some((f, mut typed)) = app.swin.look.typing.clone() else { return false };
    match c {
        '\n' => match commit(app, f, &typed) {
            Ok(done) => {
                app.swin.look.typing = None;
                say(app, done);
            }
            Err(e) => say(app, format!("! {e}")),
        },
        '\x1b' => {
            app.swin.look.typing = None;
            say(app, String::from("cancelled"));
        }
        _ => {
            match c {
                '\x08' => {
                    typed.pop();
                }
                c if (' '..='~').contains(&c) && typed.len() < 40 => typed.push(c),
                _ => {}
            }
            app.swin.look.typing = Some((f, typed));
        }
    }
    true
}

fn nudge(app: &mut App, f: Field, up: bool) -> Result<String, String> {
    let (step, top, wrap) = f.step();
    let now = app.set.n(f.key());
    let mut v = now + if up { step } else { -step };
    v = if wrap { v.rem_euclid(top) } else { v.clamp(0.0, top) };
    let text = look::check(f.key(), &format!("{v}")).ok_or("not a key")??;
    app.store_setting(f.key(), &text)?;
    Ok(format!("{} = {text}", f.key()))
}

pub(super) fn press(app: &mut App, sx: f64, sy: f64) {
    let g = super::geo(app, &app.swin);
    let lay = layout(app, &g);
    let hit = lay.widgets.iter().find(|w| inside(sx, sy, w.1)).map(|w| w.0);
    // a click anywhere while a text is typed ends the typing without writing (Enter writes)
    let was_typing = app.swin.look.typing.take();
    let Some(b) = hit else {
        if was_typing.is_some() {
            say(app, String::from("cancelled"));
        }
        return;
    };
    let result = match b {
        Btn::Theme(light) => app.store_setting("view.theme", if light { "light" } else { "dark" }).map(|_| format!("view.theme = {}", if light { "light" } else { "dark" })),
        Btn::Seams(on) => {
            let v = if on { "on" } else { "off" };
            app.hover_edge = None;
            app.store_setting("view.seams", v).map(|_| format!("view.seams = {v}"))
        }
        Btn::Ground(on) => {
            let v = if on { "on" } else { "off" };
            app.store_setting("look.ground_gradient", v).map(|_| format!("look.ground_gradient = {v}"))
        }
        Btn::Minus(f) => nudge(app, f, false),
        Btn::Plus(f) => nudge(app, f, true),
        Btn::Box(f) => {
            app.swin.look.typing = Some((f, shown(app, f)));
            Ok(format!("{}: type the new value{}, Enter writes it, Esc cancels", if f == Field::Accent { "accent" } else { f.key() }, if f == Field::Lines { " (theme or a color)" } else { "" }))
        }
        Btn::HueSwatch(i) => {
            let v = format!("{}", i * 30);
            app.store_setting("view.tint_hue", &v).map(|_| format!("view.tint_hue = {v}"))
        }
        Btn::AccentList => {
            let tables = look::accent_tables(&app.set);
            app.popup_open_tables("look_accent", tables, 0);
            Ok(String::from("choose an accent; the Custom tab holds the ones you typed"))
        }
        Btn::Kind(n) => set_kind(app, n).map(|_| format!("view.background = {}", app.set.s("view.background"))),
        Btn::Presets => {
            let mine = app.look_mine();
            let tables = vec![(String::from("Standard"), look::table(&look::builtin())), (String::from("Mine"), look::table(&mine))];
            app.popup_open_tables("look_preset", tables, 0);
            Ok(String::from("choose a preset: it sets theme, tint, accent and background"))
        }
        Btn::SaveAs => {
            app.swin.look.typing = Some((Field::PresetName, String::new()));
            Ok(String::from("type a name for the present look, Enter saves it, Esc cancels"))
        }
    };
    match result {
        Ok(m) => say(app, m),
        Err(e) => say(app, format!("! {e}")),
    }
}

pub(super) fn paint(app: &App, c: &mut Canvas, g: &Geo) {
    let col = |n: &str| app.set.color(&format!("colors.{n}"));
    let (text, hidden, strip) = (col("text"), col("text_hidden"), col("strip"));
    let (mx, my) = app.mouse;
    let lay = layout(app, g);
    let typing = app.swin.look.typing.clone();
    let rx = g.x + g.pane + 8.0;
    let kind = kind_of(app);
    let theme_light = app.set.s("view.theme") == "light";
    for (t, x, y, head) in &lay.labels {
        if t == "Interface" || t == "Presets" || t == "Background of the 3D view" {
            let w = if t == "Presets" { 240.0 } else { ((g.x + g.w - rx) / if g.x + g.w - rx - 8.0 >= 700.0 { 2.0 } else { 1.0 } - 16.0).max(200.0) };
            c.letters_bold(*x as isize, *y as isize + 1, t, text);
            app.groove(c, *x, *y + g.row - 2.0, w);
        } else {
            c.letters(*x as isize, *y as isize + 2, t, if *head { hidden } else { text });
        }
    }
    for (b, r) in &lay.widgets {
        let over = inside(mx, my, *r);
        let lit = match b {
            Btn::Theme(l) => *l == theme_light,
            Btn::Seams(on) => *on == app.seams_on(),
            Btn::Kind(n) => *n == kind && !themed_ground(app),
            Btn::Ground(on) => *on == (app.set.s("look.ground_gradient") != "off"),
            _ => false,
        };
        let label = match b {
            Btn::Theme(l) => String::from(if *l { "Light" } else { "Dark" }),
            Btn::Seams(on) => String::from(if *on { "Shown" } else { "Hidden" }),
            Btn::Minus(_) => String::from("-"),
            Btn::Plus(_) => String::from("+"),
            Btn::AccentList => String::from("List"),
            Btn::Kind(n) => String::from(["One color", "Two", "Three"][n - 1]),
            Btn::Ground(on) => String::from(if *on { "Gradient" } else { "One color" }),
            Btn::Presets => String::from("Presets..."),
            Btn::SaveAs => String::from("Save as preset..."),
            Btn::HueSwatch(i) => {
                super::swatch(app, c, *r, from_hsl(*i as f64 * 30.0, 0.65, if over { 0.65 } else { 0.5 }));
                continue;
            }
            Btn::Box(f) => {
                let editing = typing.as_ref().is_some_and(|t| t.0 == *f);
                let value = match &typing {
                    Some((tf, t)) if tf == f => t.clone(),
                    _ => shown(app, *f),
                };
                app.field(c, *r, &value, editing, text);
                // the swatch of a color box
                if let (Field::Accent | Field::Lines | Field::Color(_) | Field::Ground(_), Some(rgb)) = (f, parse_hex(&shown(app, *f))) {
                    super::swatch(app, c, (r.0 + r.2 + 6.0, r.1 + 1.0, 15.0, r.3 - 2.0), rgb);
                }
                continue;
            }
        };
        app.plate(c, *r, &label, lit, true);
    }
    // the name of a preset that is being typed
    if let Some((Field::PresetName, t)) = &typing {
        let (x, y) = (rx, lay.widgets.iter().find(|w| w.0 == Btn::SaveAs).map_or(g.tool_y, |w| w.1 .1) + g.row + 2.0);
        c.letters(x as isize, y as isize + 2, "Name:", text);
        app.field(c, (x + 48.0, y, 220.0, g.row - 1.0), t, true, text);
    }
    // the picture of the gradient
    let (px, py, pw, ph) = lay.preview;
    c.rect(px - 1.0, py - 1.0, pw + 2.0, ph + 2.0, crate::icons_paint::mix(strip, 0, app.relief().line()));
    // (the small picture is a whole one, not the rows of the view)
    let b = crate::backdrop::Backdrop { rows: None, ..app.set.backdrop() };
    match b.single() {
        Some(flat) => c.rect(px, py, pw, ph, flat),
        None => {
            let cell = 4.0;
            let (nx, ny) = ((pw / cell).floor() as usize, (ph / cell).floor() as usize);
            for j in 0..ny {
                for i in 0..nx {
                    let col = b.plain(i as f64 + 0.5, j as f64 + 0.5, nx as f64, ny as f64);
                    c.rect(px + i as f64 * cell, py + j as f64 * cell, cell, cell, col);
                }
            }
        }
    }
    c.letters(px as isize, (py + ph + 4.0) as isize, if app.set.s("view.background") == "theme" { "the background follows the theme" } else { "the background of the 3D view" }, hidden);
}

#[allow(dead_code)]
fn _unused(_: &tint::Tint) {}
