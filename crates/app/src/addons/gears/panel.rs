// the panel of the button Gear, and of the menu line "Change gear". Its numbers are one per line; under them stand diameters and volume, and
// the gear is shown as it would be (made anew when a field is left). Nothing here changes the model: OK sends ONE command: gears.make,
// gears.pair (when the partner has a number of teeth) or gears.change. When a bore or later holes and the teeth are in each other's way
// it asks what to do and keeps the answer as the setting gears.misfit.
use super::{build_line, changed_line, from_settings, kept_at, Built, Kept, CHANGE_FORM, KEY, MAKE, MISFIT, MISFITS, PAIR, PROFILES};
use crate::app::App;
use crate::doc::short;
use crate::model::{Frame, Part};
use crate::panel_head::wrap;
use crate::panels::{self, Panel};
use crate::project::{apply, mul, Kind};
use crate::view::{Canvas, CHAR_W};
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Field {
    Teeth,
    /// teeth of a second gear; empty: one gear
    Partner,
    Module,
    Width,
    /// pressure angle, or the rolling circle of a cycloid
    Form,
    Shift,
    Helix,
    Backlash,
    /// bore, or the rim of a ring
    Hole,
    Chamfer,
}

const FIELDS: [(Field, &str); 10] = [
    (Field::Teeth, "Teeth"), (Field::Partner, "Partner"), (Field::Module, "Module"), (Field::Width, "Width"), (Field::Form, "Angle"), (Field::Shift, "Shift"), (Field::Helix, "Helix"), (Field::Backlash, "Backlash"), (Field::Hole, "Bore"),
    (Field::Chamfer, "End chamfer"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Hit {
    Field(Field),
    Profile,
    Inner,
    Herringbone,
    /// teeth on or off
    Off,
}

pub(crate) struct Open {
    /// the gear that is changed (its label); None: a new one
    pub row: Option<String>,
    profile: usize,
    inner: bool,
    herringbone: bool,
    off: bool,
    values: [String; FIELDS.len()],
    now: Field,
    typed: Option<String>,
    /// the gear (or the two) of these numbers, or why there is none
    pub shown: Result<Vec<(Kept, Arc<Built>)>, String>,
    picture: Vec<Rc<Part>>,
}

pub(crate) static PANEL: Panel = Panel {
    name: "gears",
    opens: |_, c| c == KEY,
    open: |app, _| open(app, None),
    owner: |_| "gears",
    title: |app| app.gearing().map(|o| if o.row.is_some() { (String::from("Change gear"), "gears.change") } else { (String::from("Gear"), "gears.make") }),
    tall: |app| app.gearing().map(|_| tall()),
    accept,
    cancel: |app| {
        app.panel.shut();
        app.note = String::from("gears: cancelled");
    },
    key,
    press,
    paint,
    ..Panel::NONE
};

impl App {
    pub(crate) fn gearing(&self) -> Option<&Open> {
        self.panel.get()
    }
}

fn mine(app: &mut App) -> Option<&mut Open> {
    app.panel.get_mut()
}

fn text(v: f64) -> String {
    format!("{v}")
}

/// the panel for a new gear, or for the one in this row
pub(crate) fn open(app: &mut App, row: Option<usize>) {
    panels::leave(app);
    let kept = match row {
        None => from_settings(&app.set),
        Some(i) => match kept_at(&app.project, i) {
            Some(k) => (**k).clone(),
            None => {
                app.note = format!("! {} is no gear", app.project.nodes[i].name);
                return;
            }
        },
    };
    let form = if kept.profile == 0 { kept.angle } else { kept.roll };
    let o = Open {
        row: row.map(|i| app.project.nodes[app.project.owner(i)].name.clone()),
        profile: kept.profile,
        inner: kept.inner,
        herringbone: kept.herringbone,
        off: kept.off,
        values: [
            kept.teeth.to_string(), String::new(), text(kept.module), text(kept.width), text(form), text(kept.shift), text(kept.helix), text(kept.backlash), text(if kept.inner { kept.rim } else { kept.bore }), text(kept.endchamfer),
        ],
        now: Field::Teeth,
        typed: None,
        shown: Err(String::new()),
        picture: vec![],
    };
    app.menu = None;
    app.look_at_bodies();
    app.note = String::from("gears: type the numbers (Tab: the next field); Enter takes a number and shows the gear, Enter once more makes it; Esc cancels. Partner: the teeth of a second gear that runs in it");
    panels::open(app, &PANEL, o);
    refresh(app);
    // nothing is there yet: the new gear fills the window
    let empty = !app.project.nodes.iter().any(|n| matches!(&n.kind, Kind::Part(d) if d.part.is_some()));
    if let Some((m, r)) = app.gearing().and_then(|o| o.picture.first()).filter(|_| empty).map(|p| (p.middle, p.reach)) {
        let limits = (app.set.n("view.zoom_min"), app.set.n("view.zoom_max"));
        app.view.fit(m, r, app.set.n("view.fit_part_of_window"), limits);
    }
}

impl Open {
    fn at(&self, f: Field) -> &str {
        &self.values[f as usize]
    }

    fn pair(&self) -> bool {
        self.row.is_none() && !self.at(Field::Partner).is_empty()
    }

    fn fields(&self) -> Vec<Field> {
        FIELDS.iter().map(|f| f.0).filter(|f| match f {
            Field::Partner => self.row.is_none(),
            Field::Shift => self.profile == 0,
            _ => true,
        }).collect()
    }
}

/// the one command the panel stands for
pub(crate) fn command(o: &Open) -> String {
    let at = |f| o.at(f);
    let mut cmd = match &o.row {
        Some(r) => format!("{} row \"{r}\"", CHANGE_FORM.cmd),
        None if o.pair() => format!("{} teeth {} {}", PAIR.cmd, at(Field::Teeth), at(Field::Partner)),
        None => format!("{} teeth {}", MAKE.cmd, at(Field::Teeth)),
    };
    if o.row.is_some() {
        // (a number of teeth brings them back)
        cmd += &if o.off { String::from(" teeth off") } else { format!(" teeth {}", at(Field::Teeth)) };
    }
    cmd += &format!(" module {} width {} profile {} {} {}", at(Field::Module), at(Field::Width), PROFILES[o.profile], if o.profile == 0 { "angle" } else { "roll" }, at(Field::Form));
    cmd += &format!(" shift {} helix {} backlash {} endchamfer {}", if o.profile == 0 { at(Field::Shift) } else { "0" }, at(Field::Helix), at(Field::Backlash), at(Field::Chamfer));
    // (the rim of a new ring comes from the settings, whatever its module)
    let hole = at(Field::Hole);
    match (o.inner && !o.pair(), o.inner) {
        (true, _) if o.row.is_some() => cmd += &format!(" rim {hole}"),
        (true, _) | (_, true) => {}
        _ => cmd += &format!(" bore {hole}"),
    }
    cmd += if o.herringbone { " herringbone on" } else { " herringbone off" };
    if o.inner && o.row.is_none() {
        cmd += " inner on";
    }
    cmd
}

type Made = Vec<(Kept, Arc<Built>, f64, f64)>;

fn made(app: &App, o: &Open) -> Result<Made, String> {
    let line = super::written(app, &command(o)).ok_or("gears: nothing to make")??.line;
    match &o.row {
        Some(r) => {
            let old = kept_at(&app.project, app.project.find(r)?).ok_or(format!("gears: {r} is gone"))?.clone();
            // teeth off keeps the number; a change of it with the teeth off waits for teeth on
            let (k, b, _) = changed_line(&old, &line, app.project.quality)?;
            Ok(vec![(k, b, 0.0, 0.0)])
        }
        None => Ok(build_line(&line, app.project.quality)?.0),
    }
}

fn refresh(app: &mut App) {
    let Some(o) = app.gearing() else { return };
    let done = made(app, o);
    // a gear with later steps or cut by others is not shown with other numbers before OK: the picture would lack them
    let at = o.row.as_ref().and_then(|r| app.project.find(r).ok());
    let plain = at.is_none_or(|i| matches!(&app.project.nodes[app.project.owner(i)].kind, Kind::Part(d) if d.sketches().0.len() == 1 && d.untouched()));
    let (t, s) = match at {
        Some(i) => app.project.pose_of(i),
        None => app.project.vase_stand(false).map_or_else(|_| app.project.pose_of(0), |v| v.1),
    };
    let picture = done.iter().flatten().filter(|_| plain).map(|(_, b, turn, x)| {
        let mut p = b.read.drawn().clone();
        let (sn, c) = turn.sin_cos();
        let t2 = mul(&t, &[[c, -sn, 0.0], [sn, c, 0.0], [0.0, 0.0, 1.0]]);
        let to = apply(&t, [*x, 0.0, 0.0]);
        let axis = |k: usize| [t2[0][k], t2[1][k], t2[2][k]];
        p.stand_on(&Frame { o: [0, 1, 2].map(|i| to[i] + s[i]), u: axis(0), v: axis(1), n: axis(2) });
        Rc::new(p)
    }).collect();
    let shown = done.map(|d| d.into_iter().map(|m| (m.0, m.1)).collect());
    if let Some(o) = mine(app) {
        (o.shown, o.picture) = (shown, picture);
    }
}

/// the picture of a gear that is being changed, in place of its body (paint.rs)
pub(crate) fn picture(app: &App, i: usize) -> Option<Rc<Part>> {
    let o = app.gearing()?;
    let row = app.project.find(o.row.as_ref()?).ok()?;
    if row != i { None } else { o.picture.first().cloned() }
}

// takes what was typed; false: it was refused
fn commit(app: &mut App) -> bool {
    let Some(o) = mine(app) else { return true };
    let Some(t) = o.typed.take() else { return true };
    let whole = matches!(o.now, Field::Teeth | Field::Partner);
    let good = match t.parse::<f64>() {
        Ok(v) => (v >= 0.0 || matches!(o.now, Field::Shift | Field::Helix)) && (!whole || v.fract() == 0.0),
        Err(_) => t.is_empty() && o.now == Field::Partner,
    };
    if !good {
        app.note = format!("! gears: {} does not go here", if t.is_empty() { "an empty field" } else { &t });
        return false;
    }
    o.values[o.now as usize] = t;
    refresh(app);
    true
}

fn accept(app: &mut App) {
    // the first Enter takes the number and shows what it gives, the next one makes the gear
    if app.gearing().is_some_and(|o| o.typed.is_some()) {
        commit(app);
        return;
    }
    let Some(o) = app.gearing() else { return };
    let cmd = command(o);
    if app.run(&cmd) {
        app.panel.shut();
        app.look_at_bodies();
    } else if app.note.contains(&format!("gears.{MISFIT}")) && super::misfit_setting(&app.set) == 0 {
        // bore or later holes and teeth in each other's way: ask, the answer is kept
        app.popup_open_w("gears_misfit", ["resize: the bore gets the largest size that fits", "cut: as it is, later holes cut into the teeth", "refuse: change nothing"].map(String::from).to_vec(), Some(400.0));
    }
}

// the answer becomes the setting (in its file when this run uses files)
fn keep(app: &mut App, word: &str) -> bool {
    if !app.swin.files {
        app.set.put_quiet("gears.misfit", word);
        return true;
    }
    let dir = app.folder();
    match app.set.put_checked(&dir, "gears.misfit", word) {
        Ok(()) => true,
        Err(e) => {
            app.note = format!("! {e}");
            false
        }
    }
}

/// a line of the question was chosen
pub(crate) fn pick(app: &mut App, kind: &str, row: &[(String, String)]) -> bool {
    let (true, Some(item)) = (kind == "gears_misfit", row.first().map(|r| r.1.clone())) else { return false };
    if let Some(word) = MISFITS.iter().find(|m| item.starts_with(**m)) {
        let known = super::misfit_setting(&app.set) == MISFITS.iter().position(|m| m == word).unwrap_or(0);
        if known || keep(app, word) {
            refresh(app);
            if *word != MISFITS[0] {
                accept(app);
            }
        }
    }
    true
}

fn key(app: &mut App, c: char) -> bool {
    let Some(o) = mine(app) else { return false };
    match c {
        '0'..='9' | '.' | ',' | '-' => o.typed.get_or_insert_default().push(if c == ',' { '.' } else { c }),
        '\x08' => {
            o.typed.get_or_insert_default().pop();
        }
        '\t' => {
            if commit(app) {
                if let Some(o) = mine(app) {
                    let all = o.fields();
                    o.now = all[all.iter().position(|f| *f == o.now).map_or(0, |i| (i + 1) % all.len())];
                }
            }
        }
        // the first Esc takes back what was typed, the next one closes
        '\x1b' if o.typed.is_some() => o.typed = None,
        KEY => app.panel.shut(),
        '\n' | '\x1b' => return false,
        // keys that only change the view leave the panel alone
        'x' | 'h' | 'f' | '!' | 'g' | '~' => return false,
        _ => {
            app.panel.shut();
            return false;
        }
    }
    true
}

fn press(app: &mut App, sx: f64, sy: f64) -> bool {
    if !panels::over(app, sx, sy) {
        return false;
    }
    let Some(o) = app.gearing() else { return true };
    let hit = boxes(app, o).into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3).map(|b| b.4);
    if !commit(app) {
        return true;
    }
    let (roll, angle) = (app.set.n("gears.roll_modules"), app.set.n("gears.angle_deg"));
    let slant = app.set.n("gears.helix_deg");
    let Some(o) = mine(app) else { return true };
    match hit {
        Some(Hit::Field(f)) => {
            o.now = f;
            return true;
        }
        Some(Hit::Profile) => {
            o.profile = 1 - o.profile;
            o.values[Field::Form as usize] = text(if o.profile == 0 { angle } else { roll });
            if o.now == Field::Shift {
                o.now = Field::Form;
            }
        }
        // (a gear that is there stays what it is: outer or inner teeth)
        Some(Hit::Inner) if o.row.is_none() => o.inner = !o.inner,
        Some(Hit::Herringbone) => {
            o.herringbone = !o.herringbone;
            if o.herringbone && o.at(Field::Helix).parse() == Ok(0.0) {
                o.values[Field::Helix as usize] = text(slant);
            }
        }
        Some(Hit::Off) if o.row.is_some() => o.off = !o.off,
        _ => return true,
    }
    refresh(app);
    true
}

// ---------------------------------------------------------------- where things stand

#[allow(dead_code)]
const LINE: f64 = crate::gui_numbers::default::panel::field_row;
const TOP: f64 = 32.0;
/// the lines under the numbers
const TAIL: usize = 7;

fn tall() -> f64 {
    TOP + gn!(panel.field_row) * (FIELDS.len() as f64 + 2.0) + 12.0 + 16.0 * TAIL as f64
}

pub(super) type Box5 = (f64, f64, f64, f64, Hit);

fn boxes(app: &App, o: &Open) -> Vec<Box5> {
    let (x, y) = panels::corner(app);
    let h = gn!(panel.field_row) - 2.0;
    let mut v = vec![(x + 10.0, y + TOP, 112.0, h, Hit::Inner), (x + 128.0, y + TOP, 112.0, h, Hit::Profile), (x + 10.0, y + TOP + gn!(panel.field_row), 112.0, h, Hit::Herringbone)];
    if o.row.is_some() {
        v.push((x + 128.0, y + TOP + gn!(panel.field_row), 112.0, h, Hit::Off));
    }
    v.extend(o.fields().into_iter().map(|f| (x + 128.0, y + TOP + gn!(panel.field_row) * (2.0 + f as usize as f64), 112.0, h, Hit::Field(f))));
    v
}

/// the middle of a box, for tests
#[cfg(test)]
pub(super) fn spot(app: &App, hit: Hit) -> (f64, f64) {
    let o = app.gearing().unwrap();
    boxes(app, o).into_iter().find(|b| b.4 == hit).map(|b| (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)).unwrap_or_else(|| panic!("no {hit:?}"))
}

/// the lines under the numbers and whether each is a warning
fn tail(o: &Open) -> Vec<(String, bool)> {
    let mut v: Vec<(String, bool)> = match &o.shown {
        Err(e) => wrap(e.trim_start_matches("gears: "), 29).into_iter().map(|l| (l, true)).collect(),
        Ok(all) => {
            let d = |r: f64| short(super::tidy(2.0 * r));
            let mut v = vec![];
            for (k, b) in all {
                v.push((format!("{} teeth: {:.2} cm3", k.teeth, b.volume / 1000.0), false));
                v.push((format!("pitch dia {}, tip {}", d(b.teeth.pitch), d(b.teeth.tip)), false));
                if let (Some(r), false) = (b.teeth.undercut, k.off) {
                    v.push((format!("! undercut up to dia {}", d(r)), true));
                }
            }
            if o.picture.is_empty() {
                v.push((String::from("shown after OK (later steps)"), false));
            }
            v
        }
    };
    v.truncate(TAIL);
    v
}

fn paint(app: &App, c: &mut Canvas) {
    let Some(o) = app.gearing() else { return };
    let col = |n: &str| app.set.color(&format!("colors.{n}"));
    let (words, dim, button) = (col("text"), col("text_dim"), col("button"));
    if o.row.is_none() {
        for p in &o.picture {
            c.part(p, &app.view, col("highlight"), col("edge"), &[], None, false);
        }
    }
    let (x, y) = panels::corner(app);
    c.rect(x - 1.0, y - 1.0, gn!(panel.width), tall(), col("highlight"));
    c.rect(x, y, gn!(panel.width) - 2.0, tall() - 2.0, col("panel"));
    app.head_paint(c, x, y, gn!(panel.width) - 2.0, if o.row.is_some() { "Change gear" } else { "Gear" });
    for f in o.fields() {
        let name = match f {
            Field::Form if o.profile == 1 => "Roll (modules)",
            Field::Hole if o.inner && !o.pair() => "Rim",
            f => FIELDS[f as usize].1,
        };
        c.letters(x as isize + 10, (y + TOP + gn!(panel.field_row) * (2.0 + f as usize as f64)) as isize + 3, name, dim);
    }
    for (k, (t, bad)) in tail(o).into_iter().enumerate() {
        c.letters(x as isize + 10, (y + TOP + gn!(panel.field_row) * (FIELDS.len() as f64 + 2.0) + 6.0 + 16.0 * k as f64) as isize, &t, if bad { col("warning") } else { words });
    }
    for (bx, by, bw, bh, hit) in boxes(app, o) {
        let shown = match hit {
            Hit::Profile => PROFILES[o.profile],
            Hit::Inner => if o.inner { "ring (inner)" } else { "outer teeth" },
            Hit::Herringbone => if o.herringbone { "herringbone" } else { "one slant" },
            Hit::Off => if o.off { "teeth off" } else { "teeth on" },
            Hit::Field(f) => {
                let now = f == o.now;
                if now {
                    app.field_mark(c, bx, by, bw, bh);
                } else {
                    c.rect(bx, by, bw, bh, button);
                    c.rect(bx + 1.0, by + 1.0, bw - 2.0, bh - 2.0, col("text_box"));
                }
                let v = match (&o.typed, now) {
                    (Some(t), true) => format!("{t}_"),
                    _ if f == Field::Partner && o.at(f).is_empty() => String::from("none"),
                    _ if f == Field::Hole && o.inner && o.row.is_none() => String::from("by setting"),
                    _ => o.at(f).to_string(),
                };
                c.letters(bx as isize + 6, by as isize + 3, &v, words);
                continue;
            }
        };
        c.rect(bx, by, bw, bh, button);
        c.letters((bx + bw / 2.0 - (shown.len() * CHAR_W) as f64 / 2.0) as isize, by as isize + 3, shown, words);
    }
}

#[cfg(test)]
impl App {
    /// the label of the field that is typed into
    pub(crate) fn gear_field_now(&self) -> &'static str {
        let o = self.gearing().expect("the panel Gear is open");
        FIELDS.iter().find(|f| f.0 == o.now).map_or("", |f| f.1)
    }
}
