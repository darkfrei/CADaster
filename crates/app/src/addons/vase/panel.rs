// the panel of the button Vase, and of the menu line "Change vase": the section with its numbers, the height, a table
// height | radius | twist whose rows are added and taken away, wall and floor. Under them stand the volume and the largest
// lean, and the vase is shown as it would be. It is made anew when a field is left (Enter, Tab, a click elsewhere), not at every
// key: that takes 0.4 to 2.3 s. Two spirals (counter) are shown at once as coarse nets, one through the other, and their exact union, which takes
// seconds to minutes, is made in a thread (two.rs `Work`, looked at by `tick`); another number drops it. Nothing here changes the model: OK sends ONE command (vase.make or vase.change).
use super::two::{self, Counter, Work};
use super::{build, vase_of, Ask, Built, Kept, CHANGE_FORM, KEY, KINDS, MAKE};
use crate::app::App;
use crate::doc::short;
use crate::model::{Frame, Part};
use crate::letters::lines;
use crate::panels::{self, Panel};
use crate::project::{apply, Kind, Pose};
use crate::view::Canvas;
use cadaster_kernel::Between;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// a field that takes numbers
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Field {
    Count,
    /// the depth of lobes, the inner radius of a star
    Shape,
    Round,
    Height,
    /// row and column of the table
    Cell(usize, usize),
    Wall,
    Floor,
    /// the angle or the ratio of the second spiral
    Counter,
    /// the radius of the creases between the two
    Blend,
}

/// the second spiral as the panel has it
#[derive(Clone, PartialEq, Debug)]
pub(super) enum Second {
    None,
    Ratio(String),
    Turn(String),
    /// by heights (counter_at): it stays as it is, the table has no column for it
    Heights,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Hit {
    Kind,
    /// the open sketch is taken (again) as the section
    Take,
    Between,
    Counter,
    /// which creases are rounded
    Rings,
    Field(Field),
    Remove(usize),
    Add,
}

pub(crate) struct Open {
    /// the vase that is changed (its label); None: a new one
    pub row: Option<String>,
    kind: usize,
    count: String,
    depth: String,
    inner: String,
    round: String,
    /// the radius depth, inner and round are said for, when it is not that of the foot
    size: Option<f64>,
    height: String,
    /// height, radius, twist; radius and twist may be empty: no point there
    pub rows: Vec<[String; 3]>,
    between: Between,
    wall: String,
    floor: String,
    /// the section of a changed vase stays its own drawn outline until the open sketch is taken
    keep: bool,
    now: Field,
    /// what is typed for that field and not taken yet
    typed: Option<String>,
    scroll: usize,
    /// the vase of these numbers, or why there is none
    pub shown: Result<Arc<Built>, String>,
    /// how it is drawn, at its place in space
    pub(super) picture: Option<Rc<Part>>,
    pub(super) counter: Second,
    /// the radius of the creases between the two spirals, empty: they stay; and had the vase that is changed one
    blend: (String, bool),
    /// only their level creases
    rings: bool,
    /// the settings: a new vase would get a second spiral, and nothing is made of two that do not unite
    settings: (bool, bool),
    /// of two spirals the coarse nets are shown, `shown` says nothing yet: the lean by the formula, and is it exact
    pub(super) waits: Option<(cadaster_kernel::VaseLean, bool)>,
    /// the exact body on its way, and that OK was given already
    pub(super) work: Option<Work>,
    accepted: bool,
}

pub(crate) static PANEL: Panel = Panel {
    name: "vase",
    opens: |_, c| c == KEY,
    open: |app, _| open(app, None),
    owner: |_| "vase",
    title: |app| app.vasing().map(|o| if o.row.is_some() { (String::from("Change vase"), "vase.change") } else { (String::from("Vase"), "vase.make") }),
    tall: |app| app.vasing().map(|o| height(app, o)),
    accept,
    cancel: |app| {
        app.panel.shut();
        app.note = String::from("vase: cancelled");
    },
    key,
    press,
    wheel,
    paint,
    ..Panel::NONE
};

impl App {
    pub(crate) fn vasing(&self) -> Option<&Open> {
        self.panel.get()
    }
}

fn mine(app: &mut App) -> Option<&mut Open> {
    app.panel.get_mut()
}

/// the panel for a new vase, or for the one in this row
pub(crate) fn open(app: &mut App, row: Option<usize>) {
    panels::leave(app);
    let kept = row.and_then(|i| super::kept_at(&app.project, i)).cloned();
    let o = match (row, &kept) {
        (Some(i), Some(k)) => of(k, Some(app.project.nodes[app.project.owner(i)].name.clone())),
        (Some(i), None) => {
            app.note = format!("! {} is no vase", app.project.nodes[i].name);
            return;
        }
        _ => fresh(app),
    };
    let o = Open { settings: (app.set.s("vase.counter").trim() != "off", app.set.s("vase.counter_refused").trim() == "refuse"), ..o };
    app.menu = None;
    app.look_at_bodies();
    app.note = String::from("vase: type the numbers (Tab: the next field); Enter takes a number and shows the vase, Enter once more makes it; Esc cancels");
    panels::open(app, &PANEL, o);
    refresh(app);
    // nothing is there yet: the new vase fills the window
    let empty = !app.project.nodes.iter().any(|n| matches!(&n.kind, Kind::Part(d) if d.part.is_some()));
    if let Some((m, r)) = app.vasing().and_then(|o| o.picture.as_ref()).filter(|_| empty).map(|p| (p.middle, p.reach)) {
        let limits = (app.set.n("view.zoom_min"), app.set.n("view.zoom_max"));
        app.view.fit(m, r, app.set.n("view.fit_part_of_window"), limits);
    }
}

fn text(v: f64) -> String {
    format!("{v}")
}

fn of(k: &Kept, row: Option<String>) -> Open {
    // one table for both laws: a height of one that the other lacks has an empty place there
    let mut z: Vec<f64> = k.radius.iter().chain(&k.twist).map(|p| p[0]).chain([0.0, k.height]).collect();
    z.sort_by(f64::total_cmp);
    z.dedup();
    let at = |law: &[[f64; 2]], z: f64| law.iter().find(|p| p[0] == z).map_or(String::new(), |p| text(p[1]));
    let flat = [[0.0, k.size], [k.height, k.size]];
    let radius = if k.radius.is_empty() { &flat[..] } else { &k.radius[..] };
    Open {
        row,
        kind: k.kind,
        count: k.count.to_string(),
        depth: text(k.depth),
        inner: text(k.inner),
        round: text(k.round),
        size: (k.size != k.foot()).then_some(k.size),
        height: text(k.height),
        rows: z.iter().map(|&z| [text(z), at(radius, z), at(&k.twist, z)]).collect(),
        between: k.between,
        wall: if k.wall > 0.0 { text(k.wall) } else { String::new() },
        floor: if k.wall > 0.0 { text(k.floor) } else { String::from("2") },
        keep: true,
        now: Field::Height,
        typed: None,
        scroll: 0,
        shown: Err(String::new()),
        picture: None,
        counter: match &k.counter {
            None => Second::None,
            Some(Counter::Ratio(w)) => Second::Ratio(w.clone()),
            Some(Counter::Law(p)) if p.len() == 2 && p[0][1] == 0.0 => Second::Turn(text(p[1][1])),
            Some(Counter::Law(_)) => Second::Heights,
        },
        blend: (if k.blend > 0.0 { text(k.blend) } else { String::new() }, k.blend > 0.0),
        rings: k.rings || k.blend == 0.0,
        settings: (false, false),
        waits: None,
        work: None,
        accepted: false,
    }
}

// a new one: belly, neck and lip in the size of the settings
fn fresh(app: &App) -> Open {
    let (h, r) = (app.set.n("vase.height_mm"), app.set.n("vase.radius_mm"));
    let half = |v: f64| (v * 2.0).round() / 2.0;
    let word = app.set.s("vase.section").to_string();
    let (kind, count) = Ask::of(&format!("vase.make section {word}")).ok().and_then(|a| a.section).unwrap_or((0, None));
    let radius = vec![[0.0, half(0.75 * r)], [half(h / 3.0), r], [half(0.72 * h), half(0.57 * r)], [h, half(0.78 * r)]];
    let ask = Ask { section: Some((if kind == 4 { 0 } else { kind }, count)), height: Some(h), radius_at: Some(radius), twist: Some(90.0), ..Ask::default() };
    // (numbers that do not go together, from odd settings: a plain one)
    let k = Kept::new(&ask, None).or_else(|_| Kept::new(&Ask::default(), None));
    let mut o = of(&k.unwrap_or_else(|_| unreachable!("the plain vase")), None);
    o.between = if app.set.s("vase.between").trim() == "straight" { Between::Straight } else { Between::Smooth };
    let second = app.set.s("vase.counter").to_string();
    if let Ok(Some(c)) = two::CounterAsk::read(&second.split_whitespace().collect::<Vec<_>>()).and_then(|c| c.kept(h)) {
        o.counter = match c {
            Counter::Ratio(w) => Second::Ratio(w),
            Counter::Law(p) => Second::Turn(text(p[1][1])),
        };
    }
    let wall = app.set.n("vase.wall_mm");
    (o.wall, o.floor) = (if wall > 0.0 { text(wall) } else { String::new() }, text(app.set.n("vase.floor_mm")));
    o
}

fn rounds_word(rings: bool) -> &'static str {
    if rings { "rings" } else { "all" }
}

/// the one command the panel stands for
pub(crate) fn command(o: &Open) -> Result<String, String> {
    let n = |s: &str| s.parse::<f64>().ok();
    let mut cmd = match &o.row {
        Some(r) => format!("{} row \"{r}\"", CHANGE_FORM.cmd),
        None => String::from(MAKE.cmd),
    };
    if !(o.kind == 4 && o.keep && o.row.is_some()) {
        cmd += &format!(" section {}", KINDS[o.kind]);
        if o.kind < 3 {
            cmd += &format!(" {}", o.count);
        }
    }
    let column = |c: usize| o.rows.iter().filter_map(|r| Some([n(&r[0])?, n(&r[c])?])).collect::<Vec<[f64; 2]>>();
    let (radius, mut twist) = (column(1), column(2));
    let foot = o.rows.first().and_then(|r| n(&r[1])).ok_or("vase: the first row needs a radius: that of the foot")?;
    o.rows.last().and_then(|r| n(&r[1])).ok_or("vase: the last row needs a radius: that of the top")?;
    if o.kind < 3 && (o.row.is_some() || o.size.is_some()) {
        cmd += &format!(" radius {}", o.size.unwrap_or(foot));
    }
    match o.kind {
        0 => cmd += &format!(" depth {}", o.depth),
        1 => cmd += &format!(" inner {} round {}", o.inner, o.round),
        2 => cmd += &format!(" round {}", o.round),
        _ => {}
    }
    let h = n(&o.height).ok_or("vase: the height needs a number")?;
    let words = |v: &[[f64; 2]]| v.iter().map(|p| format!(" {} {}", p[0], p[1])).collect::<String>();
    cmd += &format!(" height {h} radius_at{}", words(&radius));
    if !twist.is_empty() {
        // an empty angle at the foot is 0, at the top it is the last one that is said
        if twist[0][0] != 0.0 {
            twist.insert(0, [0.0; 2]);
        }
        let last = twist[twist.len() - 1];
        if last[0] != h {
            twist.push([h, last[1]]);
        }
    }
    cmd += &match &twist[..] {
        [] if o.row.is_some() => String::from(" twist 0"),
        [] => String::new(),
        [a, b] if a[1] == 0.0 => format!(" twist {}", b[1]),
        t => format!(" twist_at{}", words(t)),
    };
    cmd += &match &o.counter {
        Second::None if o.row.is_some() || o.settings.0 => String::from(" counter off"),
        Second::None | Second::Heights => String::new(),
        Second::Ratio(w) => format!(" counter ratio {w}"),
        Second::Turn(t) => format!(" counter {t}"),
    };
    cmd += if o.between == Between::Smooth { " between smooth" } else { " between straight" };
    match n(&o.wall).filter(|w| *w > 0.0) {
        Some(w) => cmd += &format!(" wall {w} floor {}", n(&o.floor).unwrap_or(0.0)),
        None => cmd += " wall 0",
    }
    match n(&o.blend.0).filter(|r| *r > 0.0) {
        Some(r) if o.counter != Second::None => cmd += &format!(" counter_round {r} counter_where {}", rounds_word(o.rings)),
        _ if o.blend.1 => cmd += " counter_round 0",
        _ => {}
    }
    Ok(cmd)
}

// the numbers as they are now, and where the vase stands
fn planned(app: &App, o: &Open) -> Result<(Kept, Pose), String> {
    let mut ask = Ask::of(&command(o)?)?;
    if o.counter != Second::None {
        ask.pair = Some(!o.settings.1);
    }
    let (drawn, stand) = if ask.sketch() || o.row.is_none() { app.project.vase_stand(ask.sketch())? } else { (None, app.project.pose_of(0)) };
    let (kept, pose) = match &o.row {
        Some(r) => {
            let old = vase_of(app, Some(r)).ok_or(format!("vase: {r} is gone"))?;
            (old.with(&ask, drawn)?, app.project.pose_of(app.project.find(r)?))
        }
        None => (Kept::new(&ask, drawn)?, stand),
    };
    Ok((kept, pose))
}

// the vase of these numbers
fn made(app: &App, o: &Open) -> Result<(Arc<Built>, Pose), String> {
    let (kept, pose) = planned(app, o)?;
    Ok((build(&kept, app.project.quality)?, pose))
}

/// a body made on XY, where the vase stands
fn placed(mut p: Part, (t, s): &Pose) -> Rc<Part> {
    let axis = |k: usize| [t[0][k], t[1][k], t[2][k]];
    p.stand_on(&Frame { o: *s, u: axis(0), v: axis(1), n: axis(2) });
    Rc::new(p)
}

// a vase with later steps or cut by others is not shown with other numbers before OK: the picture would lack them
fn plain(app: &App, o: &Open) -> bool {
    o.row.as_ref().and_then(|r| app.project.find(r).ok()).is_none_or(|i| matches!(&app.project.nodes[app.project.owner(i)].kind, Kind::Part(d) if d.sketches().0.len() == 1 && d.untouched()))
}

// two spirals: the exact body when it is known, else the coarse nets at once and the exact one behind them
fn refresh_two(app: &mut App) {
    // (with the numbers a command would be run with, so that the body made here is the one OK takes)
    let _numbers = crate::built_with::runs(&app.project.with);
    // what ran for the numbers before is not wanted any more
    if let Some(o) = mine(app) {
        (o.work, o.waits, o.accepted) = (None, None, false);
    }
    let Some(o) = app.vasing() else { return };
    let plain = plain(app, o);
    let quality = app.project.quality;
    let (shown, picture, waits, work) = match planned(app, o) {
        Err(e) => (Err(e), None, None, None),
        Ok((k, pose)) => match two::ready_made(&k, quality) {
            Some(a) => {
                let picture = a.as_ref().ok().filter(|_| plain).map(|b| placed(b.read.drawn().clone(), &pose));
                (a, picture, None, None)
            }
            None => match two::sketched(&k, app.set.n("vase.counter_coarse_mm").max(num!(length.margin.addons_section))).and_then(|p| Ok((p, k.lean_of_two()?))) {
                Err(e) => (Err(e), None, None, None),
                Ok((p, lean)) => {
                    let beside = app.builds_beside && app.set.s("vase.counter_exact").trim() != "off";
                    (Err(String::new()), plain.then(|| placed(p, &pose)), Some(lean), beside.then(|| Work::begin(&k, quality, &app.project.with)).flatten())
                }
            },
        },
    };
    if let Some(o) = mine(app) {
        (o.shown, o.picture, o.waits, o.work) = (shown, picture, waits, work);
    }
}

/// called whenever the window is about to sleep: takes the exact body of two spirals when it is ready. Whether to draw again, and when to look again
pub(crate) fn tick(app: &mut App) -> (bool, Option<Instant>) {
    let Some(o) = app.vasing() else { return (false, None) };
    let Some(w) = &o.work else { return (false, None) };
    let look = Duration::from_millis(gn!(time.behind_look, u64));
    let Some(answer) = w.answer() else {
        // (the seconds that it takes stand in the panel)
        let t = w.since.elapsed();
        return ((t.as_secs() > 0 && Duration::from_millis(u64::from(t.subsec_millis())) < look), Some(Instant::now() + look));
    };
    let picture = answer.as_ref().ok().filter(|_| plain(app, o)).and_then(|b| Some(placed(b.read.drawn().clone(), &planned(app, o).ok()?.1)));
    let Some(o) = mine(app) else { return (false, None) };
    let accepted = o.accepted;
    (o.shown, o.picture, o.waits, o.work, o.accepted) = (answer, picture, None, None, false);
    // OK was given while it was made
    if accepted && o.typed.is_none() {
        accept(app);
    }
    (true, None)
}

fn refresh(app: &mut App) {
    let Some(o) = app.vasing() else { return };
    if o.counter != Second::None {
        return refresh_two(app);
    }
    let done = made(app, o);
    let picture = done.as_ref().ok().filter(|_| plain(app, o)).map(|(b, pose)| placed(b.read.drawn().clone(), pose));
    let shown = done.map(|d| d.0);
    if let Some(o) = mine(app) {
        (o.shown, o.picture) = (shown, picture);
        (o.waits, o.work, o.accepted) = (None, None, false);
    }
}

/// the picture of a vase that is being changed, in place of its body (paint.rs)
pub(crate) fn picture(app: &App, i: usize) -> Option<Rc<Part>> {
    let o = app.vasing()?;
    let row = app.project.find(o.row.as_ref()?).ok()?;
    if row != i { None } else { o.picture.clone() }
}

impl Open {
    fn fields(&self) -> Vec<Field> {
        let mut v = vec![];
        if self.kind < 3 {
            v.push(Field::Count);
        }
        if self.kind < 2 {
            v.push(Field::Shape);
        }
        if matches!(self.kind, 1 | 2) {
            v.push(Field::Round);
        }
        v.push(Field::Height);
        v.extend((0..self.rows.len()).flat_map(|r| (0..3).map(move |c| Field::Cell(r, c))).filter(|f| *f != Field::Cell(0, 0)));
        v.push(Field::Wall);
        if !self.wall.is_empty() {
            v.push(Field::Floor);
        }
        if matches!(self.counter, Second::Ratio(_) | Second::Turn(_)) {
            v.push(Field::Counter);
        }
        if self.counter != Second::None {
            v.push(Field::Blend);
        }
        v
    }

    fn value(&mut self, f: Field) -> &mut String {
        match f {
            Field::Count => &mut self.count,
            Field::Shape if self.kind == 0 => &mut self.depth,
            Field::Shape => &mut self.inner,
            Field::Round => &mut self.round,
            Field::Height => &mut self.height,
            Field::Cell(r, c) => &mut self.rows[r][c],
            Field::Wall => &mut self.wall,
            Field::Floor => &mut self.floor,
            Field::Blend => &mut self.blend.0,
            Field::Counter => {
                if !matches!(self.counter, Second::Ratio(_) | Second::Turn(_)) {
                    self.counter = Second::Ratio(String::from(two::GOLDEN));
                }
                match &mut self.counter {
                    Second::Ratio(w) | Second::Turn(w) => w,
                    _ => unreachable!("set above"),
                }
            }
        }
    }

    // the heights of the table for another height of the vase
    fn stretch(&mut self, to: f64) {
        let Ok(from) = self.height.parse::<f64>() else { return };
        let last = self.rows.len() - 1;
        for (i, r) in self.rows.iter_mut().enumerate() {
            let z = r[0].parse::<f64>().unwrap_or(0.0);
            r[0] = text(if i == last { to } else { super::tidy(z * to / from) });
        }
        self.height = text(to);
    }

    /// what was typed goes into its field. true: something changed. Err: it is no number for it
    fn take(&mut self) -> Result<bool, String> {
        let Some(t) = self.typed.clone() else { return Ok(false) };
        let f = self.now;
        // (a text that is refused stays in the field)
        if t.is_empty() {
            self.typed = None;
            // an emptied place of the table: no point at this height; an emptied wall: solid
            return match f {
                Field::Cell(_, 1 | 2) | Field::Wall | Field::Blend => {
                    self.value(f).clear();
                    Ok(true)
                }
                _ => Err(String::from("vase: this field needs a number")),
            };
        }
        let v: f64 = t.parse().map_err(|_| format!("vase: {t} is no number"))?;
        let sign = matches!(f, Field::Cell(_, 2));
        if (!sign && v < 0.0) || ((matches!(f, Field::Height | Field::Cell(_, 1)) || f == Field::Counter && matches!(self.counter, Second::Ratio(_))) && v == 0.0) {
            return Err(format!("vase: {t} does not go here: above 0"));
        }
        self.typed = None;
        match f {
            Field::Count => self.count = (v.round() as usize).to_string(),
            Field::Height => self.stretch(v),
            Field::Cell(r, 0) => {
                self.rows[r][0] = text(v);
                if r + 1 == self.rows.len() {
                    self.height = text(v);
                }
                // typed in any order, the table is sorted
                self.rows[1..].sort_by(|a, b| a[0].parse().unwrap_or(0.0f64).total_cmp(&b[0].parse().unwrap_or(0.0)));
                self.height = self.rows[self.rows.len() - 1][0].clone();
                self.now = Field::Cell(self.rows.iter().position(|x| x[0] == text(v)).unwrap_or(r), 0);
            }
            Field::Wall if v == 0.0 => self.wall.clear(),
            Field::Blend if v == 0.0 => self.blend.0.clear(),
            _ => *self.value(f) = text(v),
        }
        Ok(true)
    }

    fn add(&mut self) {
        let last = self.rows.len() - 1;
        let k = match self.now {
            Field::Cell(r, _) => r.min(last - 1),
            _ => last - 1,
        };
        let n = |r: usize, c: usize| self.rows[r][c].parse::<f64>().ok();
        let mid = |c: usize| Some(text(super::tidy((n(k, c)? + n(k + 1, c)?) / 2.0)));
        let new = [mid(0).unwrap_or_default(), mid(1).unwrap_or_default(), mid(2).unwrap_or_default()];
        self.rows.insert(k + 1, new);
        self.now = Field::Cell(k + 1, 0);
    }
}

// takes what was typed; the vase is made anew when that changed something. false: it was refused
fn commit(app: &mut App) -> bool {
    let Some(o) = mine(app) else { return true };
    match o.take() {
        Ok(changed) => {
            if changed {
                refresh(app);
            }
            true
        }
        Err(e) => {
            app.note = format!("! {e}");
            app.pui.entry.refused = true;
            false
        }
    }
}

fn accept(app: &mut App) {
    // the first Enter takes the number and shows what it gives, the next one makes the vase
    if app.vasing().is_some_and(|o| o.typed.is_some()) {
        commit(app);
        return;
    }
    // the exact body of two spirals is still on its way: it is taken when it comes, and the window does not wait
    if let Some(o) = mine(app).filter(|o| o.work.is_some()) {
        o.accepted = true;
        app.note = String::from("vase: the two spirals are being united; the vase is made as soon as they are (another number or Esc drops it)");
        return;
    }
    let Some(o) = app.vasing() else { return };
    if o.waits.is_some() {
        // (nothing works behind the panel: the command itself makes it)
        if command(o).is_ok_and(|cmd| app.run(&cmd)) {
            app.panel.shut();
            app.look_at_bodies();
        }
        return;
    }
    let cmd = match o.shown.as_ref().map_err(String::clone).and_then(|_| command(o)) {
        Ok(cmd) => cmd,
        Err(e) => {
            app.note = format!("! {e}");
            return;
        }
    };
    if app.run(&cmd) {
        app.panel.shut();
        app.look_at_bodies();
    }
}

fn step(app: &mut App) {
    if !commit(app) {
        return;
    }
    let Some(o) = mine(app) else { return };
    let all = o.fields();
    let at = all.iter().position(|f| *f == o.now).map_or(0, |i| (i + 1) % all.len());
    o.now = all[at];
    follow(app);
}

// the row with the marked field is one of those that are seen
fn follow(app: &mut App) {
    let vis = app.vasing().map_or(1, |o| seen(app, o));
    if let Some(o) = mine(app) {
        if let Field::Cell(r, _) = o.now {
            o.scroll = o.scroll.clamp((r + 1).saturating_sub(vis), r);
        }
        o.scroll = o.scroll.min(o.rows.len().saturating_sub(vis));
    }
}

fn key(app: &mut App, c: char) -> bool {
    let Some(o) = mine(app) else { return false };
    match c {
        '0'..='9' | '.' | ',' | '-' => o.typed.get_or_insert_default().push(if c == ',' { '.' } else { c }),
        '\x08' => {
            // with nothing typed yet it empties the field
            if o.typed.get_or_insert_default().pop().is_none() {
                app.note = String::from("vase: Enter leaves this place empty (no point at this height; without a wall: solid)");
            }
        }
        '\t' => step(app),
        // the first Esc takes back what was typed, the next one closes
        '\x1b' if o.typed.is_some() => o.typed = None,
        // the button once more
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

/// how a ready ratio stands in the list of the second spiral
const RATIO: &str = "ratio ";

/// a line of the list of sections was chosen, or of that of the second spiral
pub(crate) fn pick(app: &mut App, kind: &str, row: &[(String, String)]) -> bool {
    if kind == "vase_counter" {
        let Some(item) = row.first().map(|r| r.1.clone()) else { return false };
        let named = two::ready(app.set.s("vase.counter_ratios")).into_iter().find(|r| item == format!("{RATIO}{}", r.0));
        if let Some(o) = mine(app) {
            o.counter = match named {
                Some((_, value)) => Second::Ratio(value),
                None if item.starts_with("angle") => {
                    // the angle that the golden ratio would give
                    let end = o.rows.iter().rev().find_map(|r| r[2].parse::<f64>().ok()).unwrap_or(0.0);
                    Second::Turn(text(super::tidy(end.abs() / two::ratio(two::GOLDEN).unwrap_or(1.0))))
                }
                None => Second::None,
            };
            o.typed = None;
            o.now = if o.counter == Second::None { Field::Height } else { Field::Counter };
            refresh(app);
        }
        return true;
    }
    let (true, Some(item)) = (kind == "vase_section", row.first().map(|r| r.1.clone())) else { return false };
    if let (Some(k), Some(o)) = (KINDS.iter().position(|k| item.starts_with(k)), mine(app)) {
        if k != o.kind {
            (o.kind, o.keep) = (k, false);
            o.count = super::COUNTS[k].to_string();
            let foot = o.size.or_else(|| o.rows[0][1].parse().ok()).unwrap_or(40.0);
            (o.depth, o.inner, o.round) = (text(super::tidy(0.2 * foot)), text(super::tidy(0.8 * foot)), String::from("0"));
            (o.now, o.typed) = (Field::Height, None);
        }
        refresh(app);
    }
    true
}

fn press(app: &mut App, sx: f64, sy: f64) -> bool {
    if !panels::over(app, sx, sy) {
        return false;
    }
    let Some(o) = app.vasing() else { return true };
    let hit = boxes(app, o).into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3).map(|b| b.4);
    if !commit(app) {
        return true;
    }
    let Some(o) = mine(app) else { return true };
    match hit {
        Some(Hit::Field(f)) => o.now = f,
        Some(Hit::Between) => {
            o.between = if o.between == Between::Smooth { Between::Straight } else { Between::Smooth };
            refresh(app);
        }
        Some(Hit::Rings) => {
            o.rings = !o.rings;
            if !o.blend.0.is_empty() {
                refresh(app);
            }
        }
        Some(Hit::Take) => {
            o.keep = false;
            refresh(app);
        }
        Some(Hit::Add) => {
            o.add();
            refresh(app);
            follow(app);
        }
        Some(Hit::Remove(r)) => {
            o.rows.remove(r);
            o.now = Field::Height;
            refresh(app);
            follow(app);
        }
        Some(Hit::Counter) => {
            let mut list = vec![String::from("none (one spiral)"), String::from("angle (of its own)")];
            list.extend(two::ready(app.set.s("vase.counter_ratios")).into_iter().map(|r| format!("{RATIO}{}", r.0)));
            app.popup_open("vase_counter", list);
        }
        Some(Hit::Kind) => app.popup_open("vase_section", ["lobes (waves outwards)", "star", "polygon", "circle", "sketch (the open one)"].map(String::from).to_vec()),
        None => {}
    }
    true
}

fn wheel(app: &mut App, notches: f64) -> bool {
    if !panels::over(app, app.mouse.0, app.mouse.1) {
        return false;
    }
    let vis = app.vasing().map_or(1, |o| seen(app, o));
    if let Some(o) = mine(app) {
        o.scroll = (o.scroll as f64 - notches).clamp(0.0, o.rows.len().saturating_sub(vis) as f64) as usize;
    }
    true
}

// ---------------------------------------------------------------- where things stand

#[allow(dead_code)]
const LINE: f64 = crate::gui_numbers::default::panel::field_row;
/// the lines under the numbers
const TAIL: usize = 6;

/// the top of the table under the top of the panel
fn table_top(o: &Open) -> f64 {
    32.0 + gn!(panel.field_row) * if o.kind < 3 { 3.0 } else { 2.0 } + 20.0
}

/// the rows under the table: a height more, wall, second spiral, and with one the radius of the creases
fn under(o: &Open) -> f64 {
    if o.counter == Second::None { 3.0 } else { 4.0 }
}

/// how many rows of the table fit
fn seen(app: &App, o: &Open) -> usize {
    let room = app.size.1 as f64 - app.bar_h() - 60.0 - table_top(o) - under(o) * gn!(panel.field_row) - 12.0 - 16.0 * TAIL as f64;
    o.rows.len().min((room / gn!(panel.field_row)).floor().clamp(2.0, gn!(panel.vase_rows)) as usize)
}

fn height(app: &App, o: &Open) -> f64 {
    table_top(o) + gn!(panel.field_row) * (seen(app, o) as f64 + under(o)) + 12.0 + 16.0 * TAIL as f64
}

pub(super) type Box5 = (f64, f64, f64, f64, Hit);

fn boxes(app: &App, o: &Open) -> Vec<Box5> {
    let (x, y) = panels::corner(app);
    let h = gn!(panel.field_row) - 2.0;
    let mut v = vec![(x + 74.0, y + 32.0, 104.0, h, Hit::Kind)];
    match o.kind {
        0..=2 => v.push((x + 182.0, y + 32.0, 58.0, h, Hit::Field(Field::Count))),
        4 => v.push((x + 182.0, y + 32.0, 58.0, h, Hit::Take)),
        _ => {}
    }
    let mut at = y + 32.0 + gn!(panel.field_row);
    if o.kind < 2 {
        v.push((x + 74.0, at, 60.0, h, Hit::Field(Field::Shape)));
    }
    if matches!(o.kind, 1 | 2) {
        v.push((x + 186.0, at, 54.0, h, Hit::Field(Field::Round)));
    }
    if o.kind < 3 {
        at += gn!(panel.field_row);
    }
    v.push((x + 74.0, at, 60.0, h, Hit::Field(Field::Height)));
    v.push((x + 154.0, at, 86.0, h, Hit::Between));
    let (top, vis) = (y + table_top(o), seen(app, o));
    for (k, r) in (o.scroll..o.rows.len()).take(vis).enumerate() {
        let ry = top + gn!(panel.field_row) * k as f64;
        for c in 0..3 {
            if (r, c) != (0, 0) {
                v.push((x + 10.0 + 66.0 * c as f64, ry, 62.0, h, Hit::Field(Field::Cell(r, c))));
            }
        }
        if r > 0 && r + 1 < o.rows.len() {
            v.push((x + 212.0, ry, 22.0, h, Hit::Remove(r)));
        }
    }
    let at = top + gn!(panel.field_row) * vis as f64;
    v.push((x + 10.0, at, 230.0, h, Hit::Add));
    v.push((x + 50.0, at + gn!(panel.field_row), 62.0, h, Hit::Field(Field::Wall)));
    if !o.wall.is_empty() {
        v.push((x + 178.0, at + gn!(panel.field_row), 62.0, h, Hit::Field(Field::Floor)));
    }
    v.push((x + 74.0, at + 2.0 * gn!(panel.field_row), 104.0, h, Hit::Counter));
    if matches!(o.counter, Second::Ratio(_) | Second::Turn(_)) {
        v.push((x + 182.0, at + 2.0 * gn!(panel.field_row), 58.0, h, Hit::Field(Field::Counter)));
    }
    if o.counter != Second::None {
        v.push((x + 108.0, at + 3.0 * gn!(panel.field_row), 70.0, h, Hit::Rings));
        v.push((x + 182.0, at + 3.0 * gn!(panel.field_row), 58.0, h, Hit::Field(Field::Blend)));
    }
    v
}

/// the middle of a box, for tests
#[cfg(test)]
pub(super) fn spot(app: &App, hit: Hit) -> (f64, f64) {
    let o = app.vasing().unwrap();
    boxes(app, o).into_iter().find(|b| b.4 == hit).map(|b| (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)).unwrap_or_else(|| panic!("no {hit:?}"))
}

/// all boxes, for tests
#[cfg(test)]
pub(super) fn boxes_of(app: &App) -> Vec<Box5> {
    app.vasing().map_or(vec![], |o| boxes(app, o))
}

// at which heights the two spirals lie on each other
fn ring_line(app: &App, o: &Open) -> Option<(String, bool)> {
    let k = planned(app, o).ok()?.0;
    let at: Vec<String> = k.rings()?.heights.iter().map(|z| short(super::tidy((z * 10.0).round() / 10.0))).collect();
    Some((match &at[..] {
        [] => String::from("no level crease"),
        [a, b, c, _, ..] => format!("{} level rings: z {a}, {b}, {c} ..", at.len()),
        some => format!("level {} at z {}", if k.blend > 0.0 { "ring, rounded," } else { "crease" }, some.join(", ")),
    }, false))
}

/// the lines under the numbers and whether each is a warning
fn tail(app: &App, o: &Open) -> Vec<(String, bool)> {
    // two spirals before they are united: what the formulas know, and that the rest comes
    if let Some((l, exact)) = &o.waits {
        let over = l.degrees > app.set.n("vase.lean_limit_deg");
        let mut v = vec![(String::from("two spirals, coarse picture"), false), (format!("lean {}{:.1} deg at height {:.0}", if *exact { "" } else { "~" }, l.degrees, l.point[2]), over)];
        match &o.work {
            Some(w) => {
                v.push((format!("uniting them ... {} s", w.since.elapsed().as_secs()), false));
                if o.accepted {
                    v.push((String::from("made as soon as it is ready"), false));
                }
            }
            None => v.push((String::from("united when it is made"), false)),
        }
        v.extend(ring_line(app, o));
        if o.picture.is_none() {
            v.push((String::from("shown after OK (later steps)"), false));
        }
        return v;
    }
    let mut v: Vec<(String, bool)> = match &o.shown {
        Err(e) => lines(e.trim_start_matches("vase: "), gn!(panel.width) - 20.0).into_iter().map(|l| (l, true)).collect(),
        Ok(b) => {
            let l = &b.lean;
            let mut v = vec![(format!("volume {:.1} cm3", b.volume / 1000.0), false), (format!("radius {} to {}", short(super::tidy(b.narrow[1])), short(super::tidy(b.wide[1]))), false)];
            v.push((format!("lean {:.1} deg at height {:.0}", l.degrees, l.point[2]), false));
            if let Some(why) = &b.apart {
                v.insert(0, (String::from("! NOT UNITED: 2 bodies"), true));
                v.extend(lines(why, gn!(panel.width) - 20.0).into_iter().map(|l| (l, true)));
            } else if o.counter != Second::None {
                v.insert(0, (String::from("united: one body"), false));
                v.extend(ring_line(app, o));
            }
            let limit = app.set.n("vase.lean_limit_deg");
            if l.degrees > limit {
                v.push((format!("! over {}: prints overhang", short(limit)), true));
            }
            if o.picture.is_none() {
                v.push((String::from("shown after OK (later steps)"), false));
            }
            v
        }
    };
    v.truncate(TAIL);
    v
}

fn paint(app: &App, c: &mut Canvas) {
    let Some(o) = app.vasing() else { return };
    let col = |n: &str| app.set.color(&format!("colors.{n}"));
    let (words, dim) = (col("text"), col("text_dim"));
    // the new vase stands where it will stand
    if let (None, Some(p)) = (&o.row, &o.picture) {
        c.part(p, &app.view, col("draft"), col("edge"), &[], None, false);
    }
    let (x, y) = panels::corner(app);
    let ph = height(app, o);
    app.panel_box(c, x, y, ph);
    app.head_paint(c, x, y, gn!(panel.width) - 2.0, if o.row.is_some() { "Change vase" } else { "Vase" });
    let mut label = |dx: f64, dy: f64, t: &str| c.letters((x + dx) as isize, (y + dy) as isize + 3, t, dim);
    label(10.0, 32.0, "Section");
    let mut at = 32.0 + gn!(panel.field_row);
    if o.kind < 2 {
        label(10.0, at, if o.kind == 0 { "Depth" } else { "Inner r" });
    }
    if matches!(o.kind, 1 | 2) {
        label(142.0, at, "Round");
    }
    // these are not said for the foot but for another radius
    if let (Some(s), 0) = (o.size, o.kind) {
        label(142.0, at, &format!("at r {}", short(super::tidy(s))));
    }
    if o.kind < 3 {
        at += gn!(panel.field_row);
    }
    label(10.0, at, "Height");
    for (k, t) in ["Height", "Radius", "Twist"].iter().enumerate() {
        label(12.0 + 66.0 * k as f64, table_top(o) - 20.0, t);
    }
    let low = table_top(o) + gn!(panel.field_row) * seen(app, o) as f64;
    label(10.0, low + gn!(panel.field_row), "Wall");
    label(if o.wall.is_empty() { 122.0 } else { 130.0 }, low + gn!(panel.field_row), if o.wall.is_empty() { "none: solid" } else { "Floor" });
    label(10.0, low + 2.0 * gn!(panel.field_row), "Counter");
    if o.counter != Second::None {
        label(10.0, low + 3.0 * gn!(panel.field_row), "Crease radius");
    }
    if o.scroll == 0 {
        label(16.0, table_top(o), "0");
    }
    for (k, (t, bad)) in tail(app, o).into_iter().enumerate() {
        c.letters(x as isize + 10, (y + low + under(o) * gn!(panel.field_row) + 6.0 + 16.0 * k as f64) as isize, &t, if bad { col("warning") } else { words });
    }
    for (bx, by, bw, bh, hit) in boxes(app, o) {
        let (shown, middle) = match hit {
            Hit::Kind => (KINDS[o.kind].to_string(), false),
            Hit::Take => (String::from("Take"), true),
            Hit::Between => (String::from(super::between_word(o.between)), true),
            Hit::Rings => (String::from(rounds_word(o.rings)), true),
            Hit::Counter => (String::from(match &o.counter {
                Second::None => "none",
                Second::Ratio(_) => "ratio",
                Second::Turn(_) => "angle",
                Second::Heights => "by heights",
            }), false),
            Hit::Remove(_) => (String::from("-"), true),
            Hit::Add => (String::from("+ a height"), true),
            Hit::Field(f) => {
                let now = f == o.now;
                let v = match f {
                    Field::Count => &o.count,
                    Field::Shape if o.kind == 0 => &o.depth,
                    Field::Shape => &o.inner,
                    Field::Round => &o.round,
                    Field::Height => &o.height,
                    Field::Cell(r, k) => &o.rows[r][k],
                    Field::Wall => &o.wall,
                    Field::Floor => &o.floor,
                    Field::Blend => &o.blend.0,
                    Field::Counter => match &o.counter {
                        Second::Ratio(w) | Second::Turn(w) => w,
                        _ => &o.floor,
                    },
                };
                let v = match (&o.typed, now) {
                    (Some(t), true) => t.clone(),
                    _ if v.is_empty() => String::from("-"),
                    _ => v.clone(),
                };
                app.field(c, (bx, by, bw, bh), &v, now, words);
                continue;
            }
        };
        // (what is not in the middle opens a list)
        match middle {
            true => app.plate(c, (bx, by, bw, bh), &shown, false, true),
            false => app.chooser(c, (bx, by, bw, bh), &shown, false),
        }
    }
}

/// where a row stands turned so that its own Z is up in space: used by the answer of the commands
pub(crate) fn axis_of(pose: &Pose) -> [f64; 3] {
    apply(&pose.0, [0.0, 0.0, 1.0])
}

#[cfg(test)]
impl App {
    /// the field that is typed into, and is it in the last row of the table
    pub(crate) fn vase_field_now(&self) -> (&'static str, bool) {
        let o = self.vasing().expect("the panel Vase is open");
        match o.now {
            Field::Cell(r, c) => (["height", "radius", "twist"][c], r + 1 == o.rows.len()),
            _ => ("", false),
        }
    }
}
