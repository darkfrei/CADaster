// add-on: vases. A section (lobes, star, polygon, circle, or the outline of the open sketch) is pulled up while it
// turns and grows or shrinks by numbers: a radius and an angle at given heights. The kernel makes the body
// (cadaster_kernel::vase, docs/research-spiral-vase.md); here are the commands, the numbers a part keeps, the words
// for what is refused, and the lean of walls for printing.
//   vase.make    a new part                      vase.change  other numbers for one that is there
//   vase.list    its numbers                     measure lean, view.lean   how far walls hang over
//   panel.rs     the panel (new and Change vase)
//   two.rs       two spirals of one section in opposite directions, united (counter ...)
// A vase is an ORDINARY part. It keeps the numbers it was made from (`Kept`), as a part keeps the numbers of a fillet
// step, and is made again from them. Its body is held like the solid of a STEP file (doc.rs `set_vase`, `read`): its
// walls are free-form faces as those of a file are, and later steps, cuts and holes go the way that is checked for them.
mod asked;
pub(crate) mod panel;
pub(crate) mod two;

use super::profiles::bar::Full;
use super::{Addon, Place};
use crate::app::App;
use crate::doc::short;
use crate::pairs::{self, Ctx, Form, Norm, Out, Pairs, EXACT, REST};
use crate::project::{Kind, Project};
use crate::ribbon::{Action, Registry, Size};
use crate::stepin::ReadPart;
use cadaster_kernel as kernel;
use kernel::{Between, Outline, Refusal, VaseLean, VaseRefusal, VaseWall};
use std::sync::{Arc, Mutex};
use two::{Counter, CounterAsk};

pub(super) const KEY: char = '\u{e061}';
/// the line of the right-click menu
pub(crate) const CHANGE: &str = "Change vase";
/// the sections the program draws itself, and the outline of the open sketch
pub(crate) const KINDS: [&str; 5] = ["lobes", "star", "polygon", "circle", "sketch"];
/// how many lobes, tips and sides when it is not said
const COUNTS: [usize; 5] = [6, 12, 6, 0, 0];

// ---------------------------------------------------------------- the forms

pub(crate) const MAKE: Form = Form {
    cmd: "vase.make",
    example: "vase.make section lobes 6 depth 8 height 180 radius_at 0 34 60 46 130 26 180 36 twist 120 wall 1.2 floor 2   or   vase.make section sketch height 100 radius 30",
    names: &[
        ("section", REST), ("radius", 1), ("depth", 1), ("inner", 1), ("round", 1), ("height", 1), ("radius_at", REST), ("radius_from", REST), ("twist", 1), ("twist_at", REST), ("counter", REST), ("counter_at", REST), ("if_refused", 1),
        ("between", 1), ("wall", 1), ("floor", 1), ("tolerance", 1), ("counter_round", REST), ("counter_where", 1), ("counter_band", 1), ("counter_left", REST), ("name", REST), (EXACT, 0),
    ],
    repeat: &["radius_at", "twist_at", "counter_at", "counter_left"],
    text: &["section", "radius_from", "counter", "counter_round", "counter_where", "counter_left", "if_refused", "between", "name"],
};

const CHANGE_FORM: Form = Form {
    cmd: "vase.change",
    example: "vase.change row \"Vase.1\" height 200 twist 90   (what is not named stays; a new height takes the points of radius_at and twist_at along)",
    names: &[
        ("row", REST), ("section", REST), ("radius", 1), ("depth", 1), ("inner", 1), ("round", 1), ("height", 1), ("radius_at", REST), ("radius_from", REST), ("twist", 1), ("twist_at", REST), ("counter", REST), ("counter_at", REST), ("if_refused", 1),
        ("between", 1), ("wall", 1), ("floor", 1), ("tolerance", 1), ("counter_round", REST), ("counter_where", 1), ("counter_band", 1), ("counter_left", REST),
    ],
    repeat: &["radius_at", "twist_at", "counter_at", "counter_left"],
    text: &["row", "section", "radius_from", "counter", "counter_round", "counter_where", "counter_left", "if_refused", "between"],
};

const LIST: Form = Form { cmd: "vase.list", example: "vase.list row \"Vase.1\"   (without a row: all vases)", names: &[("row", REST)], repeat: pairs::NO, text: &["row"] };
const LEAN: Form = Form { cmd: "measure lean", example: "measure lean row \"Vase.1\"   (without a row: the active part; up x|y|z: the axis of the part that points up in the printer, z when left out)", names: &[("row", REST), ("up", 1)], repeat: pairs::NO, text: &["row", "up"] };
const COLOURS: Form = Form { cmd: "view.lean", example: "view.lean on   (up x|y|z: the axis of the part that points up in the printer, z when left out)", names: &[("on", 0), ("off", 0), ("up", 1)], repeat: pairs::NO, text: &["up"] };

/// the numbers of a line `vase.make` or `vase.change`: only what it says
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Ask {
    pub section: Option<(usize, Option<usize>)>,
    pub radius: Option<f64>,
    pub depth: Option<f64>,
    pub inner: Option<f64>,
    pub round: Option<f64>,
    pub height: Option<f64>,
    pub radius_at: Option<Vec<[f64; 2]>>,
    pub twist: Option<f64>,
    pub twist_at: Option<Vec<[f64; 2]>>,
    pub between: Option<Between>,
    pub wall: Option<f64>,
    pub floor: Option<f64>,
    pub tolerance: Option<f64>,
    /// a second spiral the other way (two.rs)
    pub counter: Option<CounterAsk>,
    /// two spirals that do not unite: a pair of bodies (true), or nothing
    pub pair: Option<bool>,
    /// the creases between two spirals rounded with this radius (two.rs); 0: they stay
    pub blend: Option<f64>,
    /// only the level creases (true), or the upright seams too. A line of a file without it is one of 0.0.120: all of them (nothing is filled in while a file is read)
    pub rings: Option<bool>,
    /// how high the wall is changed round a ring, mm; 0: as the radius takes it
    pub band: Option<f64>,
    /// heights: the level crease nearest to each stays as it is; empty: none does
    pub left: Option<Vec<f64>>,
}

fn between_word(b: Between) -> &'static str {
    if b == Between::Smooth { "smooth" } else { "straight" }
}

impl Ask {
    fn read(f: &Form, p: &Pairs) -> Result<Ask, String> {
        let no = |what: String| pairs::refuse(f, &what);
        // (the numbers were read by pairs::parse already)
        let one = |n: &str| p.one(n).map(pairs::value);
        let points = |n: &'static str| -> Result<Option<Vec<[f64; 2]>>, String> {
            // `radius_at 0 34 60 46`, `radius_at 0 34, 60 46` and `radius_at 0 34 radius_at 60 46` are the same
            let v: Vec<f64> = p.items.iter().filter(|i| i.0 == n).flat_map(|i| i.1.iter().map(|x| pairs::value(x.trim_end_matches(',')))).collect();
            match v.len() {
                0 => Ok(None),
                k if k % 2 == 1 => Err(no(format!("{n} takes pairs of a height and a {}: {k} numbers are not pairs", if n != "radius_at" { "angle" } else { "radius" }))),
                _ => Ok(Some(v.chunks(2).map(|c| [c[0], c[1]]).collect())),
            }
        };
        let section = match p.get("section") {
            None => None,
            Some(v) => {
                let v: Vec<&str> = v.iter().map(|w| w.trim_matches('"')).flat_map(str::split_whitespace).collect();
                let k = KINDS.iter().position(|k| *k == v[0]).ok_or_else(|| no(format!("section is one of {}, not {}", KINDS.join(", "), v[0])))?;
                match (&v[1..], k < 3) {
                    ([], _) => Some((k, None)),
                    ([n], true) => Some((k, Some(pairs::whole(f, "section", n)?))),
                    _ => return Err(no(format!("section {} takes {}", v[0], if k < 3 { "one whole number: how many" } else { "no number" }))),
                }
            }
        };
        for (a, b) in [("twist", "twist_at"), ("counter", "counter_at"), ("radius_from", "radius_at")] {
            pairs::only_one(f, p, a, b)?;
        }
        let between = match p.one("between") {
            None => None,
            Some("smooth") => Some(Between::Smooth),
            Some("straight") => Some(Between::Straight),
            Some(w) => return Err(no(format!("between is smooth or straight, not {w}"))),
        };
        let counter = match p.get("counter") {
            Some(v) => Some(CounterAsk::read(&v.iter().map(|w| w.trim_matches('"')).collect::<Vec<_>>()).map_err(no)?),
            None => points("counter_at")?.map(CounterAsk::At),
        };
        let pair = match p.one("if_refused") {
            None => None,
            Some("pair") => Some(true),
            Some("refuse") => Some(false),
            Some(w) => return Err(no(format!("if_refused is pair or refuse, not {w}"))),
        };
        // `counter_round 3 rings` is `counter_round 3 counter_where rings`
        let place = |w: &str| match w {
            "rings" => Ok(true),
            "all" => Ok(false),
            "seams" => Err(no(String::from("counter_where seams (only the upright seams) is not built: rings (only the level creases) or all"))),
            _ => Err(no(format!("counter_where is rings (only the level creases between two spirals) or all, not {w}"))),
        };
        let (mut blend, mut rings) = (None, p.one("counter_where").map(place).transpose()?);
        if let Some(v) = p.get("counter_round") {
            let r = v[0].replace(',', ".").parse::<f64>().ok().filter(|r| r.is_finite()).ok_or_else(|| no(format!("counter_round is a radius in mm, not {}", v[0])))?;
            blend = Some(r);
            match &v[1..] {
                [] => {}
                [w] if rings.is_none() => rings = Some(place(w)?),
                _ => return Err(no(format!("counter_round takes a radius and rings or all, not {}", v.join(" ")))),
            }
        }
        // (once with all heights, or once for each; `off`: none any more)
        let words: Vec<&String> = p.items.iter().filter(|i| i.0 == "counter_left").flat_map(|i| &i.1).collect();
        let left = match &words[..] {
            [] => None,
            [w] if *w == "off" => Some(vec![]),
            w => Some(w.iter().map(|w| w.trim_end_matches(',').replace(',', ".").parse::<f64>().ok().filter(|z| z.is_finite()).ok_or_else(|| no(format!("counter_left takes heights in mm (the level creases that stay), or off, not {w}")))).collect::<Result<_, _>>()?),
        };
        let ask = Ask { counter, pair, blend, rings, left, band: one("counter_band"), section, radius: one("radius"), depth: one("depth"), inner: one("inner"), round: one("round"), height: one("height"), radius_at: points("radius_at")?, twist: one("twist"), twist_at: points("twist_at")?, between, wall: one("wall"), floor: one("floor"), tolerance: one("tolerance") };
        for (n, v, zero) in [("radius", ask.radius, false), ("height", ask.height, false), ("depth", ask.depth, false), ("inner", ask.inner, false), ("round", ask.round, true), ("counter_round", ask.blend, true), ("counter_band", ask.band, true), ("wall", ask.wall, true), ("floor", ask.floor, true), ("tolerance", ask.tolerance, false)] {
            if v.is_some_and(|v| v < 0.0 || (v == 0.0 && !zero)) {
                return Err(no(format!("{n} is {} mm; it must be {}", v.unwrap_or(0.0), if zero { "0 or more" } else { "above 0" })));
            }
        }
        Ok(ask)
    }

    /// the numbers of a complete line of the project
    pub fn of(line: &str) -> Result<Ask, String> {
        let t = pairs::tokens(line);
        let f = if t[0] == MAKE.cmd { &MAKE } else { &CHANGE_FORM };
        Ask::read(f, &pairs::parse(f, &t[1..])?)
    }

    pub fn sketch(&self) -> bool {
        self.section.is_some_and(|s| s.0 == 4)
    }

    fn put(&self, o: &mut Out) {
        let flat = |v: &Option<Vec<[f64; 2]>>| v.as_ref().map(|v| v.iter().flatten().map(|x| format!("{x}")).collect::<Vec<_>>());
        if let Some((k, n)) = self.section {
            o.put("section", std::iter::once(KINDS[k].to_string()).chain(n.map(|n| n.to_string())).collect());
        }
        let mut one = |n: &'static str, v: Option<f64>| {
            if let Some(v) = v {
                o.put(n, vec![format!("{v}")]);
            }
        };
        one("radius", self.radius);
        one("depth", self.depth);
        one("inner", self.inner);
        one("round", self.round);
        one("height", self.height);
        if let Some(v) = flat(&self.radius_at) {
            o.put("radius_at", v);
        }
        if let Some(v) = self.twist {
            o.put("twist", vec![format!("{v}")]);
        }
        if let Some(v) = flat(&self.twist_at) {
            o.put("twist_at", v);
        }
        if let Some(c) = &self.counter {
            let (name, values) = c.words();
            o.put(name, values);
        }
        if let Some(p) = self.pair {
            o.put("if_refused", vec![String::from(if p { "pair" } else { "refuse" })]);
        }
        if let Some(b) = self.between {
            o.put("between", vec![between_word(b).to_string()]);
        }
        for (n, v) in [("wall", self.wall), ("floor", self.floor), ("tolerance", self.tolerance), ("counter_round", self.blend)] {
            if let Some(v) = v {
                o.put(n, vec![format!("{v}")]);
            }
        }
        if let Some(r) = self.rings {
            o.put("counter_where", vec![String::from(if r { "rings" } else { "all" })]);
        }
        if let Some(b) = self.band {
            o.put("counter_band", vec![format!("{b}")]);
        }
        if let Some(l) = &self.left {
            o.put("counter_left", if l.is_empty() { vec![String::from("off")] } else { l.iter().map(|z| format!("{z}")).collect() });
        }
    }

    /// the words of the line behind `vase.make` or `vase.change row ..`
    pub fn words(&self) -> String {
        let mut o = Out::new();
        self.put(&mut o);
        o.finish("", String::new()).canon.trim().to_string()
    }
}

// ---------------------------------------------------------------- the numbers a vase keeps

/// what a vase was made from: the part keeps it, `vase.change` and the panel change it
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Kept {
    /// a place in KINDS, and how many lobes, tips or sides
    pub kind: usize,
    pub count: usize,
    /// the outline of the sketch, for `section sketch`
    pub drawn: Option<Outline>,
    /// the radius of the section for which depth, inner and round are said (the section is then made as large as the foot)
    pub size: f64,
    pub depth: f64,
    pub inner: f64,
    pub round: f64,
    pub height: f64,
    /// [height, largest radius of the section there]; empty: `size` everywhere
    pub radius: Vec<[f64; 2]>,
    /// [height, degrees]; empty: no twist
    pub twist: Vec<[f64; 2]>,
    pub between: Between,
    /// 0: solid
    pub wall: f64,
    pub floor: f64,
    pub tolerance: f64,
    /// a second spiral of the same section the other way, united with the first (two.rs)
    pub counter: Option<Counter>,
    /// where the two do not unite: a pair of bodies in one part (else nothing is made)
    pub pair: bool,
    /// they did not: why. The part has two bodies then
    pub apart: Option<String>,
    /// of two spirals: the radius (mm) of the sharpest seam between them, their creases are rounded; 0: they stay
    pub blend: f64,
    /// only their level creases, the upright seams stay (false: all, as 0.0.120 did it)
    pub rings: bool,
    /// the height of the band round a ring in which the wall is changed, mm; 0: as the radius takes it
    pub band: f64,
    /// heights: the level crease nearest to each is not rounded (the scissors on a rounded band put its height here)
    pub left: Vec<f64>,
}

/// mm to a thousandth: for values the program chooses
fn tidy(v: f64) -> f64 {
    (v * num!(output.rounding.addons_tidy)).round() / num!(output.rounding.addons_tidy)
}

// the heights of the points of a law, for a vase of another height
fn stretched(p: &mut [[f64; 2]], from: f64, to: f64) {
    for q in p {
        q[0] = if q[0] == from { to } else { q[0] * to / from };
    }
}

impl Kept {
    /// a new vase from the numbers of a line
    pub fn new(ask: &Ask, drawn: Option<Outline>) -> Result<Kept, String> {
        let (kind, count) = ask.section.unwrap_or((0, None));
        let last = |v: &Option<Vec<[f64; 2]>>| v.as_ref().and_then(|v| v.last()).map(|p| p[0]);
        let height = ask.height.or(last(&ask.radius_at)).or(last(&ask.twist_at)).unwrap_or(150.0);
        let foot = ask.radius_at.as_ref().map(|v| v[0][1]);
        let size = ask.radius.or(foot).or(drawn.as_ref().map(kernel::reach)).unwrap_or(40.0);
        let k = Kept {
            kind,
            count: count.unwrap_or(COUNTS[kind]),
            drawn,
            size,
            depth: tidy(0.2 * size),
            inner: tidy(0.8 * size),
            round: 0.0,
            height,
            radius: ask.radius_at.clone().unwrap_or_default(),
            twist: vec![],
            between: Between::Smooth,
            wall: 0.0,
            floor: 0.0,
            tolerance: num!(iterate.residual.fillet_general_tolerance),
            counter: None,
            pair: true,
            apart: None,
            blend: 0.0,
            rings: false,
            band: 0.0,
            left: vec![],
        };
        k.with(&Ask { section: None, radius: None, height: None, radius_at: None, ..ask.clone() }, None)
    }

    /// the same vase with other numbers: what the line does not name stays
    pub fn with(&self, ask: &Ask, drawn: Option<Outline>) -> Result<Kept, String> {
        let mut k = self.clone();
        if let Some((kind, count)) = ask.section {
            if kind != k.kind {
                (k.kind, k.count, k.round) = (kind, COUNTS[kind], 0.0);
                (k.depth, k.inner) = (tidy(0.2 * k.size), tidy(0.8 * k.size));
            }
            k.count = count.unwrap_or(k.count);
            k.drawn = drawn;
        }
        // another height takes the points along
        let last = |v: &Option<Vec<[f64; 2]>>| v.as_ref().and_then(|v| v.last()).map(|p| p[0]);
        let height = ask.height.or(last(&ask.radius_at)).or(last(&ask.twist_at)).unwrap_or(k.height);
        if height != k.height {
            stretched(&mut k.radius, k.height, height);
            stretched(&mut k.twist, k.height, height);
            if let Some(Counter::Law(p)) = &mut k.counter {
                stretched(p, k.height, height);
            }
            k.left.iter_mut().for_each(|z| *z *= height / k.height);
            k.height = height;
        }
        match (ask.radius, &ask.radius_at) {
            (r, Some(p)) => {
                k.radius = p.clone();
                k.size = r.unwrap_or(k.size);
            }
            // the whole vase wider or slimmer, its shape stays
            (Some(r), None) => {
                let by = r / k.radius.first().map_or(k.size, |p| p[1]);
                k.radius.iter_mut().for_each(|p| p[1] *= by);
                if k.radius.is_empty() {
                    k.size = r;
                } else {
                    k.radius[0][1] = r;
                    k.size *= by;
                }
                (k.depth, k.inner, k.round) = (k.depth * by, k.inner * by, k.round * by);
            }
            _ => {}
        }
        // a law that never changes is none
        if k.radius.iter().all(|p| p[1] == k.size) && k.laws_fit(&k.radius) {
            k.radius.clear();
        }
        k.depth = ask.depth.unwrap_or(k.depth);
        k.inner = ask.inner.unwrap_or(k.inner);
        k.round = ask.round.unwrap_or(k.round);
        if let Some(t) = ask.twist {
            k.twist = if t == 0.0 { vec![] } else { vec![[0.0, 0.0], [k.height, t]] };
        }
        if let Some(t) = &ask.twist_at {
            k.twist = t.clone();
        }
        k.between = ask.between.unwrap_or(k.between);
        k.wall = ask.wall.unwrap_or(k.wall);
        k.floor = ask.floor.unwrap_or(if k.wall > 0.0 && self.wall == 0.0 && ask.floor.is_none() { 2.0 } else { k.floor });
        k.tolerance = ask.tolerance.unwrap_or(k.tolerance);
        if let Some(c) = &ask.counter {
            k.counter = c.kept(k.height)?;
        }
        (k.pair, k.apart) = (ask.pair.unwrap_or(k.pair), None);
        k.blend = ask.blend.unwrap_or(if k.counter.is_some() { k.blend } else { 0.0 });
        (k.rings, k.band) = if k.blend > 0.0 { (ask.rings.unwrap_or(k.rings), ask.band.unwrap_or(k.band)) } else { (false, 0.0) };
        k.left = if k.blend > 0.0 && k.rings { ask.left.clone().unwrap_or(k.left) } else { vec![] };
        k.check(ask)?;
        k.counter_fits()?;
        Ok(k)
    }

    fn laws_fit(&self, p: &[[f64; 2]]) -> bool {
        p.first().is_none_or(|p| p[0] == 0.0) && p.last().is_none_or(|p| p[0] == self.height) && p.windows(2).all(|w| w[0][0] < w[1][0])
    }

    // what does not go together, before the kernel is asked
    fn check(&mut self, ask: &Ask) -> Result<(), String> {
        let name = KINDS[self.kind];
        for (n, given, kinds) in [("depth", ask.depth.is_some(), &["lobes"][..]), ("inner", ask.inner.is_some(), &["star"]), ("round", ask.round.is_some_and(|r| r > 0.0), &["star", "polygon"])] {
            if given && !kinds.contains(&name) {
                let more = if n == "round" { ". Lobes are round already; the corners of a sketch are rounded in the sketch (poly ... arc)" } else { "" };
                return Err(format!("vase: {n} belongs to section {}, not to {name}{more}", kinds.join(" and ")));
            }
        }
        if ask.floor.is_some_and(|f| f > 0.0) && self.wall == 0.0 {
            return Err(String::from("vase: a floor needs a wall: wall 1.2 floor 2. Without a wall the vase is solid (what the vase mode of a slicer wants)"));
        }
        let least = [2, 3, 3, 0, 0][self.kind];
        if self.kind < 3 && !(least..=200).contains(&self.count) {
            return Err(format!("vase: section {name} {}: {least} to 200", self.count));
        }
        if self.kind == 0 && self.depth >= self.size {
            return Err(format!("vase: lobes {} deep do not fit into a radius of {} mm: a smaller depth", short(self.depth), short(self.size)));
        }
        if self.kind == 1 && self.inner > self.size {
            return Err(format!("vase: the inner radius {} of the star is larger than its radius {}: a smaller inner", short(self.inner), short(self.size)));
        }
        if self.wall > 0.0 && self.floor >= self.height {
            return Err(format!("vase: a floor of {} mm is as thick as the vase is high ({} mm)", short(self.floor), short(self.height)));
        }
        // what the section does not use is not kept
        if self.kind != 0 {
            self.depth = tidy(0.2 * self.size);
        }
        if self.kind != 1 {
            self.inner = tidy(0.8 * self.size);
        }
        if !matches!(self.kind, 1 | 2) {
            self.round = 0.0;
        }
        if self.wall == 0.0 {
            self.floor = 0.0;
        }
        Ok(())
    }

    /// the largest radius of the foot
    pub fn foot(&self) -> f64 {
        self.radius.first().map_or(self.size, |p| p[1])
    }

    /// the section as the kernel takes it: the foot
    pub(crate) fn outline(&self) -> Result<Outline, VaseRefusal> {
        let made = match self.kind {
            0 => kernel::lobes(self.count, self.size, self.depth),
            1 => kernel::star(self.count, self.size, self.inner, self.round),
            2 => {
                let at = |i: usize| (std::f64::consts::TAU * i as f64 / self.count as f64).sin_cos();
                kernel::rounded(&(0..self.count).map(|i| [self.size * at(i).1, self.size * at(i).0]).collect::<Vec<_>>(), self.round)
            }
            3 => Ok(Outline::Circle { center: [0.0; 2], radius: self.size }),
            _ => self.drawn.clone().ok_or(Refusal::TooFewPoints),
        };
        let o = made.map_err(|why| VaseRefusal { why, z: None, text: String::from("the section") })?;
        let by = self.foot() / kernel::reach(&o);
        Ok(if (by - 1.0).abs() < num!(relative.result_check.addons_outline) { o } else { kernel::scaled(&o, by) })
    }

    pub(crate) fn laws(&self) -> kernel::Vase {
        let mut twist = self.twist.clone();
        // An even twist alone is a body of screw faces in the kernel (the twisted pull): no later cut, no fillet. Turned by a
        // billionth of a degree at the foot (1e-9 mm at a radius of 50) it goes the way of all other vases
        if self.wall == 0.0 && self.radius.iter().all(|p| p[1] == self.foot()) && twist.first().is_some_and(|p| p[1] == 0.0) {
            twist.iter_mut().for_each(|p| p[1] += num!(march.nudge.addons_laws));
        }
        kernel::Vase { height: self.height, radius: self.radius.clone(), twist, between: self.between, wall: (self.wall > 0.0).then_some(VaseWall { thickness: self.wall, floor: self.floor }), tolerance: self.tolerance }
    }

    /// the largest lean of the outside, by the formula: no body is made
    pub fn lean(&self) -> Result<VaseLean, String> {
        self.outline().and_then(|o| kernel::wall_lean(&o, &self.laws())).map_err(|e| self.refusal(&e))
    }

    fn section_words(&self) -> String {
        let at = |v: f64| if self.size == self.foot() { short(v) } else { format!("{} (at the radius {})", short(v), short(self.size)) };
        let round = if self.round > 0.0 { format!(", corners round {}", at(self.round)) } else { String::new() };
        match self.kind {
            0 => format!("{} lobes, {} deep", self.count, at(self.depth)),
            1 => format!("star of {} points, inner radius {}{round}", self.count, at(self.inner)),
            2 => format!("polygon of {} sides{round}", self.count),
            3 => String::from("circle"),
            _ => String::from("outline of a sketch"),
        }
    }

    /// the line of the history of the part
    pub fn words(&self) -> String {
        let law = |v: &[[f64; 2]]| v.iter().map(|p| format!("{} at {}", short(p[1]), short(p[0]))).collect::<Vec<_>>().join(", ");
        let radius = if self.radius.is_empty() { short(self.size) } else { law(&self.radius) };
        let twist = match &self.twist[..] {
            [] => String::new(),
            [a, b] if a[1] == 0.0 => format!(", twist {} deg", short(b[1])),
            t => format!(", twist {}", law(t)),
        };
        let wall = if self.wall > 0.0 { format!(", wall {}, floor {}", short(self.wall), short(self.floor)) } else { String::from(", solid") };
        format!("vase: {}, height {}, radius {radius}{twist}{}{}{wall}{}", self.section_words(), short(self.height), self.counter_words() + &self.ring_note(), if self.between == Between::Straight { ", straight between" } else { "" }, if self.apart.is_some() { "; NOT UNITED: a pair, two bodies" } else { "" })
    }

    /// all numbers as a line that would make it anew
    pub fn ask(&self) -> Ask {
        let straight = matches!(&self.twist[..], [a, b] if a[1] == 0.0 && b[0] == self.height);
        Ask {
            section: Some((self.kind, (self.kind < 3).then_some(self.count))),
            radius: (self.radius.is_empty() || (self.size != self.foot() && self.kind < 3)).then_some(self.size),
            depth: (self.kind == 0).then_some(self.depth),
            inner: (self.kind == 1).then_some(self.inner),
            round: (self.round > 0.0).then_some(self.round),
            height: Some(self.height),
            radius_at: (!self.radius.is_empty()).then(|| self.radius.clone()),
            twist: straight.then(|| self.twist[1][1]),
            twist_at: (!straight && !self.twist.is_empty()).then(|| self.twist.clone()),
            between: Some(self.between),
            wall: (self.wall > 0.0).then_some(self.wall),
            floor: (self.wall > 0.0).then_some(self.floor),
            tolerance: (self.tolerance != num!(iterate.residual.fillet_general_tolerance)).then_some(self.tolerance),
            counter: self.counter.as_ref().map(|c| c.ask(self.height)),
            pair: (self.counter.is_some() && !self.pair).then_some(false),
            blend: (self.blend > 0.0).then_some(self.blend),
            rings: (self.blend > 0.0).then_some(self.rings),
            band: (self.blend > 0.0 && self.band > 0.0).then_some(self.band),
            left: (!self.left.is_empty()).then(|| self.left.clone()),
        }
    }

    /// why there is no vase: what is wrong, at which height, and what to change
    fn refusal(&self, e: &VaseRefusal) -> String {
        let at = e.z.map_or(String::new(), |z| format!(" at the height {} mm", short(z)));
        let Some((_, what, todo)) = WORDS.iter().find(|w| w.0 == e.why) else {
            // a section that is no outline, a number that is none
            return format!("vase{at}: {}", crate::model::why(e.why).trim_start_matches("refused: "));
        };
        // the kernel says the thickest wall that fits
        let most = match e.why {
            Refusal::WallTooThick => e.text.rsplit(": ").next().and_then(|t| t.split(' ').next()).filter(|t| pairs::is_number(t)).map_or(String::new(), |t| format!("; the thickest wall that fits is {t} mm")),
            _ => String::new(),
        };
        format!("vase: {what}{at}{most}. {}", todo.replace("{height}", &short(self.height)).replace("{wall}", &short(self.wall)))
    }
}

/// the refusals only a vase has: what is wrong (the height comes behind it), and what to change
pub(crate) const WORDS: &[(Refusal, &str, &str)] = &[
    (Refusal::LawPoints, "the points of radius_at and twist_at must begin at 0, rise from point to point and end at the height of the vase; this does not hold", "The vase is {height} mm high: the first point at 0, the last one at {height}, no height twice"),
    (Refusal::RadiusNotPositive, "the radius goes down to 0", "A smooth curve swings a little past its points: give a larger radius there, or between straight"),
    (Refusal::LawTooFast, "the vase turns or changes its radius too fast to be drawn exactly", "Less twist, or more height between the points; more than 3600 degrees are not taken without a change of the radius"),
    (Refusal::WallTooThick, "a wall this thick does not fit into the section, the hollow would vanish", "A thinner wall than {wall} mm, a larger radius there, or fewer and flatter lobes"),
    (Refusal::WallCorner, "the section has a sharp corner between an arc and its neighbour: while the size changes, a wall cannot follow it", "Round that corner in the sketch with a small arc, or leave the wall out (a solid vase is what the vase mode of a slicer wants)"),
    (Refusal::RoundTooLarge, "the round corners do not fit on the sides of the section, two of them would overlap", "A smaller round, or fewer points"),
    (Refusal::VaseUnproven, "a body was made, but its check (closed, volume, triangles) did not hold, so it is not taken", "Nothing is wrong with the numbers as such: change one a little, or give a tolerance, for example 0.00001"),
];

// ---------------------------------------------------------------- the body

/// a vase that was made, and what the kernel says of it
#[derive(Clone)]
pub(crate) struct Built {
    pub read: Arc<ReadPart>,
    /// by the closed formula; the volume measured on the body is within `VaseMade::volume_gap` of it
    #[cfg_attr(not(test), allow(dead_code))]
    pub formula: f64,
    pub volume: f64,
    pub faces: usize,
    pub lean: VaseLean,
    /// [height, largest radius] where it is narrowest and widest
    pub narrow: [f64; 2],
    pub wide: [f64; 2],
    /// of two spirals: why they are two bodies and not one, and how the lean was found
    pub apart: Option<String>,
    pub lean_by: &'static str,
    /// how much a rounding of the creases between two spirals adds to the wall there (mm)
    pub filled: f64,
    /// where only level creases are rounded: the stretches of height in which the wall was changed
    pub bands: Vec<[f64; 2]>,
}

/// the last vases that were made: the panel shows one and OK makes the same, an undo runs all lines again, and a body with
/// its proof takes up to some seconds
static MADE: Mutex<Vec<(String, Arc<Built>)>> = Mutex::new(Vec::new());
const REMEMBERED: usize = 16;

/// the body of these numbers, or why there is none
pub(crate) fn build(k: &Kept, quality: [f64; 2]) -> Result<Arc<Built>, String> {
    if k.counter.is_some() {
        return two::build(k, quality);
    }
    let key = format!("{k:?} {quality:?}");
    if let Ok(mut all) = MADE.lock() {
        if let Some(i) = all.iter().position(|m| m.0 == key) {
            let m = all.remove(i);
            all.push(m.clone());
            return Ok(m.1);
        }
    }
    let o = k.outline().map_err(|e| k.refusal(&e))?;
    let laws = k.laws();
    let m = kernel::vase(&o, &laws).map_err(|e| k.refusal(&e))?;
    let lean = kernel::wall_lean(&o, &laws).map_err(|e| k.refusal(&e))?;
    let (foot, faces) = (k.foot(), m.body.faces.len());
    let [narrow, wide] = m.scale.map(|s| [s[0], s[1] * foot]);
    let read = ReadPart::made("vase", m.body, m.volume + m.volume_gap, k.tolerance.max(num!(iterate.integral.addons_made)), quality);
    let built = Arc::new(Built { read, formula: m.volume, volume: m.volume + m.volume_gap, faces, lean, narrow, wide, apart: None, lean_by: "by the formula", filled: 0.0, bands: vec![] });
    if let Ok(mut all) = MADE.lock() {
        all.push((key, built.clone()));
        let over = all.len().saturating_sub(REMEMBERED);
        all.drain(..over);
    }
    Ok(built)
}

/// the triangles of a vase for STL: points and triangles where the part stands
type Soup = (Vec<[f64; 3]>, Vec<[u32; 3]>);

/// how the triangles of a vase came out
pub(crate) enum Laid {
    /// the regular net, and what it is like
    Net(Soup, String),
    /// those of its faces, and why there is no net
    Faces(Box<crate::model::Part>, String),
}

/// The regular net of a vase (kernel vase_mesh.rs), made from its numbers and put where the part stands. A vase that was cut keeps
/// it: the net is opened round the cuts. `whole`: the part with the triangles of its faces, made only when it is needed
pub(crate) fn net(k: &Kept, d: &crate::doc::Doc, chord: f64, edge: f64, whole: &dyn Fn() -> Result<crate::model::Part, String>) -> Result<Laid, String> {
    let (frame, mirror, alone) = d.stands();
    let turned = |m: &mut Vec<[u32; 3]>| if mirror.is_some() { m.iter_mut().for_each(|t| t.swap(1, 2)) };
    // the mirror image of a point, twice: the point
    let image = |p: [f64; 3]| match mirror {
        None => p,
        Some((at, n)) => {
            let l = n.iter().map(|x| x * x).sum::<f64>();
            let s = 2.0 * (0..3).map(|i| (p[i] - at[i]) * n[i]).sum::<f64>() / l;
            [0, 1, 2].map(|i| p[i] - s * n[i])
        }
    };
    let o = k.outline().map_err(|e| k.refusal(&e))?;
    let laws = k.laws();
    let (made, part) = if alone {
        (kernel::vase_mesh(&o, &laws, chord, edge).map_err(|e| e.text), None)
    } else {
        let p = whole()?;
        let read = d.read.as_ref().ok_or("the vase has no body")?;
        let was = match mirror {
            None => Ok(read.part.body.clone()),
            Some((at, n)) => read.part.body.mirrored(at, n).map_err(|e| crate::model::why(e).to_string()),
        };
        // the triangles as the vase itself lies
        let own = |q: &[f64; 3]| {
            let d = [0, 1, 2].map(|i| q[i] - frame.o[i]);
            image([frame.u, frame.v, frame.n].map(|a| (0..3).map(|i| a[i] * d[i]).sum()))
        };
        let mut m = kernel::Mesh { points: p.points.iter().map(own).collect(), triangles: p.triangles.clone(), face_of: p.face_of.clone(), edges: vec![] };
        turned(&mut m.triangles);
        (was.and_then(|was| kernel::vase_mesh_cut(&o, &laws, &was, &p.solid, &m, chord, edge)), Some(p))
    };
    let mut n = match (made, part) {
        (Ok(n), _) => n,
        (Err(why), Some(p)) => return Ok(Laid::Faces(Box::new(p), why)),
        (Err(why), None) => return Ok(Laid::Faces(Box::new(whole()?), why)),
    };
    turned(&mut n.mesh.triangles);
    let points = n.mesh.points.iter().map(|p| { let p = image(*p); frame.at(p[0], p[1], p[2]) }).collect();
    let open = match n.openings { 0 => String::new(), 1 => String::from(", joined to one cut"), x => format!(", joined to {x} cuts") };
    Ok(Laid::Net((points, n.mesh.triangles), format!("a regular net, {} rings of {} points{open}, spacing at most {} mm", n.rings, n.columns, short(tidy(n.spacing)))))
}

/// what the kernel needs for the net of the screen: the section, the laws, the body of the vase alone, and whether the part still is that.
/// None: a mirrored one and one of two spirals, they are drawn by their faces
pub(crate) fn numbers(k: &Kept, d: &crate::doc::Doc) -> Option<(kernel::Outline, kernel::Vase, kernel::Body, bool)> {
    let (_, mirror, alone) = d.stands();
    if mirror.is_some() || d.body_count() != 1 || k.counter.is_some() {
        return None;
    }
    Some((k.outline().ok()?, k.laws(), d.read.as_ref()?.part.body.clone(), alone))
}

fn lean_words(l: &VaseLean) -> String {
    if l.degrees < num!(angle.full_turn.addons) {
        return String::from("0 degrees: it is upright");
    }
    format!("{:.2} degrees {} at the height {:.1} mm", l.degrees, if l.outwards { "outwards" } else { "inwards" }, l.point[2])
}

/// the numbers of a vase as an answer says them
pub(crate) fn says(k: &Kept, b: &Built) -> String {
    let wall = if k.wall > 0.0 { format!("wall {} mm (measured level), {}", short(k.wall), if k.floor > 0.0 { format!("floor {} mm", short(k.floor)) } else { String::from("no floor: a tube") }) } else { String::from("solid (what the vase mode of a slicer wants)") };
    let radius = match (b.wide[1] - b.narrow[1]).abs() < num!(length.same_geometry.solids) {
        true => format!("radius {}", short(b.wide[1])),
        false => format!("radius {} (at {}) to {} (at {})", short(b.narrow[1]), short(b.narrow[0]), short(b.wide[1]), short(b.wide[0])),
    };
    let by = if k.counter.is_some() { format!(" ({})", b.lean_by) } else { String::new() };
    format!("volume {:.3} mm3, {} faces; {}, height {}, {radius}; {wall}; largest lean of the wall {}{by}{}", b.volume, b.faces, k.section_words(), short(k.height), lean_words(&b.lean), two::says(k, b))
}

/// how it stands: its own axis Z is up in the STL of the part alone; `axis`: that axis in space, `up`: the up axis of the project
pub(crate) fn stands(name: &str, axis: [f64; 3], up: char) -> String {
    let i = if up == 'y' { 1 } else { 2 };
    let how = if axis[i] > num!(angle.same_direction.addons) {
        String::new()
    } else if i == 1 && axis[2] > num!(angle.same_direction.addons) {
        format!("; Y is up in this project, so it lies in the view: turn row \"{name}\" axis x angle -90 stands it up")
    } else {
        String::from("; it does not stand upright in the project")
    };
    format!("for printing save the STL of this part alone: there it stands upright (Z up){how}")
}

// ---------------------------------------------------------------- the commands

const OPERATIONS: &str = "\
vase.make    a section pulled up while it turns and changes its size:  vase.make section lobes 6 height 150 radius_at 0 34 50 46 150 30 twist 90
             two spirals of it the opposite ways, united:  vase.make section lobes 5 twist 60 counter ratio golden   (counter_round 3: their level creases rounded; counter_round 3 all: the seams too)
vase.change  other numbers for a vase that is there:  vase.change row \"Vase.1\" twist 60 wall 1.2 floor 2
vase.list    the numbers of the vases:  vase.list
view.lean    colours the active part by how far its walls lean:  view.lean on      (measure lean says the largest lean)
What is left out is taken from the settings (page Vases).";

const HELP: &str = "\
# vase
vase.make [section lobes <n> [depth <mm>] | star <n> [inner <mm>] [round <mm>] | polygon <n> [round <mm>] | circle | sketch] [height <mm>] [radius <mm>] [radius_at <z> <r> <z> <r> ...] [twist <deg>] [twist_at <z> <deg> ...] [counter <deg>|ratio <r>|off] [counter_at <z> <deg> ...] [if_refused pair|refuse] [between smooth|straight] [wall <mm> [floor <mm>]] [tolerance <mm>] [name <text>]   a vase: the section is pulled up along Z while it turns and grows or shrinks. It is an ordinary part, one solid on z = 0, its axis is +Z through the origin
section sketch: the ONE closed outline of the open sketch, as extrude takes it, also with splines, ellipses and other curves; its middle is the zero point of the sketch, and the vase stands on the plane of the sketch
radius_at: pairs of a height and the largest radius of the section there: radius_at 0 34 60 46 130 26 180 36 (also written 0 34, 60 46, ..., or the word once per pair). The first height is 0, the last one the height of the vase. radius alone: the same radius everywhere. Both: depth, inner and round are meant at that radius, the size comes from radius_at. radius_from <sketch>: the profile is read from a drawn chain of lines (x is the radius, y the height); the log keeps the points
twist: an even twist over the height, + counter-clockwise from above; twist_at 0 0 90 60 180 0 turns and comes back
counter: a SECOND SPIRAL of the same section and profile, turned the other way, and both united into one vase. counter 37: by 37 degrees; counter ratio golden: by the angle of the first divided by 1.618.. (also a number or 3/2; ratio 1: the mirrored pair); counter_at 0 0 60 40 120 10: by heights; counter off: one spiral. The union takes seconds to minutes. Where it is refused the answer says why, and the vase is a PAIR: two bodies in one model (if_refused refuse: nothing is made)
counter_round: rounds the creases in which the two spirals meet. counter_round 3 rings (also when neither is said): only the LEVEL creases, at the heights the answer names; the upright seams stay sharp and run out into the smooth ring; counter_band 40: the band in which that happens is so high, left out the radius makes it; counter_left 50: the ring nearest to the height 50 keeps its crease (deleting the faces of a rounded band writes the same), counter_left off: none does. counter_round 3 all: the seams too, the sharpest gets a radius of 3 mm, flatter creases a larger one. The section needs no sharp corners (round); 0: the creases stay
between smooth (when left out): a curve through the points, it swings a little past them, the answer says the true smallest and largest radius; straight: straight pieces with a ring at each point
wall: without it the vase is solid, that is what the VASE MODE of a slicer wants. wall 1.2 floor 2 makes it hollow and open above, for ordinary printing; the wall is measured level, as a printer lays it; floor 0: a tube
vase.change [row <part>] ...   the same words: what is not named stays; place, name, colour, material and later steps stay. Another height takes the points along; radius alone makes the whole vase wider or slimmer; wall 0 makes it solid; twist 0 takes the twist away. Right click on the part: Change vase
vase.list [row <part>]   the numbers of a vase, as the line that makes it
measure lean [row <part>] [up x|y|z]   the largest lean of the walls from the vertical, and where; a vase by the formula, any other part by its triangles. Not logged
view.lean on|off [up x|y|z]   the active part is coloured by its lean: grey blue = upright, warm = at the limit (setting vase.lean_limit_deg, 45), red = beyond
A vase that leans more than the limit is made, with a warning. Printing: save the STL of the part alone, its Z is up there. Whole project: export.up_axis
What a vase takes afterwards: sketches on its flat top and foot (sketch cut on 1 face top), holes in the floor, bosses on the rim, arrays along its ridges (array ... along edge). A cut THROUGH the free-form wall is refused by the kernel today; a fillet on rim or foot works on smooth sections and takes up to a minute and more
";

fn word_refused(word: &str) -> String {
    match word {
        "vase" => format!("vase alone does nothing: name the operation.\n{OPERATIONS}"),
        _ => format!("{word} is not an operation of the vase add-on. The operations:\n{OPERATIONS}"),
    }
}

fn normalize(word: &str, args: &[String], c: &Ctx) -> Result<Norm, String> {
    let unread = |p: &Pairs| if p.has("radius_from") { Err(String::from("vase: radius_from is read by the window: here give the points with radius_at")) } else { Ok(()) };
    match word {
        "vase.make" => {
            let p = pairs::parse(&MAKE, args)?;
            unread(&p)?;
            let mut o = Out::new();
            Ask::read(&MAKE, &p)?.put(&mut o);
            if let Some(n) = p.get("name") {
                o.put("name", vec![format!("\"{}\"", n.join(" ").replace('"', ""))]);
                if p.has(EXACT) {
                    o.put(EXACT, vec![]);
                }
            }
            Ok(o.finish(MAKE.cmd, String::from(MAKE.cmd)))
        }
        "vase.change" => {
            let p = pairs::parse(&CHANGE_FORM, args)?;
            unread(&p)?;
            let mut o = Out::new();
            let row = pairs::rows_sel(&CHANGE_FORM, &p, c, &mut o, false, true)?;
            let ask = Ask::read(&CHANGE_FORM, &p)?;
            if ask == Ask::default() {
                return Err(pairs::refuse(&CHANGE_FORM, "nothing to change is named"));
            }
            ask.put(&mut o);
            Ok(o.finish(CHANGE_FORM.cmd, format!("{} {}", CHANGE_FORM.cmd, row[0])))
        }
        // `interface` takes these before a line comes here
        "vase.list" | "view.lean" => Err(format!("{word} is no step of a project")),
        _ => Err(word_refused(word)),
    }
}

/// what a drawn profile gives: [height, radius], rising from 0
fn profile(app: &App, row: &str) -> Result<Vec<[f64; 2]>, String> {
    let row = row.trim_start_matches("sketch ").trim().trim_matches('"');
    let i = app.project.find(row)?;
    let Kind::Part(d) = &app.project.nodes[i].kind else { return Err(format!("vase: {row} is no sketch")) };
    if !d.free {
        return Err(format!("vase: {row} is no sketch: radius_from takes a sketch with the profile"));
    }
    let mut p: Vec<[f64; 2]> = vec![];
    for l in (0..d.line_count()).filter(|&l| !d.line_aux(l)) {
        let (a, b) = d.line(l);
        // the outline of a turned body closes along the axis and with level lines to it: those are no wall
        if a[0].abs() < num!(length.lies_on.sheet_app) || b[0].abs() < num!(length.lies_on.sheet_app) {
            continue;
        }
        p.extend(d.line_points(l).iter().map(|q| [q[1], q[0]]));
    }
    p.sort_by(|a, b| a[0].total_cmp(&b[0]));
    p.dedup_by(|a, b| (a[0] - b[0]).abs() < num!(length.lies_on.sheet_app) && (a[1] - b[1]).abs() < num!(length.lies_on.sheet_app));
    if p.len() < 2 {
        return Err(format!("vase: {row} holds no profile: draw a chain of lines from the foot to the top, x is the radius, y the height (chain points 34 0 46 60 26 130 36 180)"));
    }
    if let Some(w) = p.windows(2).find(|w| w[1][0] - w[0][0] < num!(length.smallest_size.round)) {
        return Err(format!("vase: the profile {row} has two radii at the height {} ({} and {}): one radius for each height, no level piece and no undercut", short(w[0][0]), short(w[0][1]), short(w[1][1])));
    }
    let low = p[0][0];
    Ok(p.iter().map(|q| [q[0] - low, q[1]]).collect())
}

/// a line `vase.make` or `vase.change` with everything the settings and the sketches know written out, and a warning when
/// the wall leans too much
fn written(app: &App, cmd: &str) -> Option<Result<Full, String>> {
    let t = pairs::tokens(cmd);
    let make = match t.first().map(String::as_str) {
        Some("vase.make") => true,
        Some("vase.change") => false,
        // the scissors on the rounding of a vase
        Some("delete") if !app.project.replaying && t.get(1).is_some_and(|w| w == "face" || w == "faces") => return two::unrounded(app, &t[1..]),
        _ => return None,
    };
    let f = if make { &MAKE } else { &CHANGE_FORM };
    Some((|| {
        let p = pairs::parse(f, &t[1..])?;
        let (mut ask, mut said) = (Ask::read(f, &p)?, vec![]);
        if let Some(v) = p.get("radius_from") {
            let points = profile(app, &v.join(" "))?;
            said.push(format!("{} points of the profile", points.len()));
            ask.radius_at = Some(points);
        }
        let old = if make { None } else { vase_of(app, p.get("row").map(|r| r.join(" ").replace('"', "")).or_else(|| app.selected_labels().first().cloned()).as_deref()) };
        let word = |k: &str| app.set.s(k).trim().to_string();
        if make {
            if ask.section.is_none() {
                let w = word("vase.section");
                said.push(format!("section {w}"));
                let line = [&[String::from("section")], &w.split_whitespace().map(String::from).collect::<Vec<_>>()[..]].concat();
                ask.section = Ask::read(f, &pairs::parse(f, &line)?)?.section;
            }
            if ask.height.is_none() && ask.radius_at.is_none() && ask.twist_at.is_none() {
                said.push(format!("height {}", app.set.n("vase.height_mm")));
                ask.height = Some(app.set.n("vase.height_mm"));
            }
            if ask.radius.is_none() && ask.radius_at.is_none() && !ask.sketch() {
                said.push(format!("radius {}", app.set.n("vase.radius_mm")));
                ask.radius = Some(app.set.n("vase.radius_mm"));
            }
            if ask.between.is_none() {
                ask.between = Some(if word("vase.between") == "straight" { Between::Straight } else { Between::Smooth });
            }
            if ask.counter.is_none() && word("vase.counter") != "off" {
                let w = word("vase.counter");
                said.push(format!("counter {w}"));
                ask.counter = Some(CounterAsk::read(&w.split_whitespace().collect::<Vec<_>>()).map_err(|e| format!("the setting vase.counter: {e}"))?);
            }
            if ask.wall.is_none() && app.set.n("vase.wall_mm") > 0.0 {
                said.push(format!("wall {}", app.set.n("vase.wall_mm")));
                ask.wall = Some(app.set.n("vase.wall_mm"));
            }
        }
        if ask.floor.is_none() && ask.wall.is_some_and(|w| w > 0.0) && old.is_none_or(|k| k.wall == 0.0) {
            said.push(format!("floor {}", app.set.n("vase.floor_mm")));
            ask.floor = Some(app.set.n("vase.floor_mm"));
        }
        // the ratio of the settings, a name of theirs, and what is done when the two do not unite: written out, a file does not hang on settings
        if let Some(CounterAsk::Ratio(w)) = &mut ask.counter {
            if w.is_empty() {
                *w = word("vase.counter_ratio");
                said.push(format!("counter ratio {w}"));
            }
            if let Some((_, value)) = two::ready(app.set.s("vase.counter_ratios")).into_iter().find(|r| r.0 == *w) {
                *w = value;
            }
        }
        if ask.pair.is_none() && (matches!(&ask.counter, Some(c) if *c != CounterAsk::Off) || old.is_some_and(|k| k.counter.is_some())) {
            let wish = word("vase.counter_refused") != "refuse";
            if wish != old.is_none_or(|k| k.pair) {
                said.push(format!("if_refused {}", if wish { "pair" } else { "refuse" }));
                ask.pair = Some(wish);
            }
        }
        // the ring is what one sees first: a new rounding is for the level creases, unless the line says all. (A file that is read is not: a line of
        // it without the word was written by 0.0.120, which rounded all of them)
        if !app.project.replaying && ask.rings.is_none() && ask.blend.is_some_and(|b| b > 0.0) && old.is_none_or(|k| k.blend == 0.0) {
            said.push(String::from("counter_where rings"));
            ask.rings = Some(true);
        }
        let drawn = if ask.sketch() { app.project.vase_stand(true)?.0 } else { None };
        let kept = match (make, old) {
            (true, _) => Kept::new(&ask, drawn).map(Some)?,
            (_, Some(k)) => k.with(&ask, drawn).map(Some)?,
            // no such row, or no vase: the project says it
            _ => None,
        };
        if let (true, Some(k)) = (make, &kept) {
            // the shape of the section too, so the line says all of it
            let (whole, was) = (k.ask(), ask.clone());
            (ask.section, ask.depth, ask.inner, ask.height) = (whole.section, was.depth.or(whole.depth), was.inner.or(whole.inner), whole.height);
            for (n, had, v) in [("depth", was.depth, ask.depth), ("inner", was.inner, ask.inner)] {
                if let (None, Some(v)) = (had, v) {
                    said.push(format!("{n} {}", short(v)));
                }
            }
        }
        let limit = app.set.n("vase.lean_limit_deg");
        let warning = kept.and_then(|k| k.lean_of_two().ok()).map(|l| l.0).filter(|l| l.degrees > limit).map(|l| format!("prints with overhang: the wall leans {}, more than {} (setting vase.lean_limit_deg)", lean_words(&l), short(limit)));
        let mut o = Out::new();
        if let Some(r) = p.get("row") {
            o.put("row", r.clone());
        }
        ask.put(&mut o);
        for n in ["name", EXACT] {
            if let Some(v) = p.get(n) {
                o.put(if n == "name" { "name" } else { EXACT }, v.clone());
            }
        }
        Ok(Full { line: o.finish(f.cmd, String::new()).canon, said, warning, became: None })
    })())
}

/// the numbers of a row that is a vase (an instance: of its part)
pub(crate) fn vase_of<'a>(app: &'a App, row: Option<&str>) -> Option<&'a Arc<Kept>> {
    let i = app.project.find(row?).ok()?;
    kept_at(&app.project, i)
}

pub(crate) fn kept_at(p: &Project, i: usize) -> Option<&Arc<Kept>> {
    match &p.nodes.get(p.owner(i))?.kind {
        Kind::Part(d) => d.vase.as_ref(),
        _ => None,
    }
}

/// what the vase of a row was made to; two spirals are not united again for it
pub(crate) fn built_at(p: &Project, i: usize, k: &Kept) -> Result<Arc<Built>, String> {
    match &p.nodes[p.owner(i)].kind {
        Kind::Part(d) if k.counter.is_some() => two::built_of(k, d, p.quality),
        _ => build(k, p.quality),
    }
}

fn list(app: &App, args: &[String]) -> Result<String, String> {
    let p = pairs::parse(&LIST, args)?;
    let rows: Vec<usize> = match p.get("row") {
        Some(r) => vec![app.project.find(&r.join(" ").replace('"', ""))?],
        None => (0..app.project.nodes.len()).filter(|&i| matches!(&app.project.nodes[i].kind, Kind::Part(d) if d.vase.is_some())).collect(),
    };
    if rows.is_empty() {
        return Ok(String::from("no vases in this project (vase.make makes one)"));
    }
    let line = |i: usize| -> Result<String, String> {
        let name = &app.project.nodes[i].name;
        let k = kept_at(&app.project, i).ok_or(format!("{name} is no vase"))?;
        let b = built_at(&app.project, i, k)?;
        Ok(format!("{name}: {}\n  vase.make {}", says(k, &b), k.ask().words()))
    };
    Ok(rows.into_iter().map(line).collect::<Result<Vec<_>, _>>()?.join("\n"))
}

fn interface(app: &mut App, word: &str, rest: &str) -> Option<bool> {
    let args = pairs::tokens(rest);
    let done = match word {
        "vase.list" => list(app, &args),
        "view.lean" => lean_switch(app, &args),
        // the other measurements are those of the core
        "measure" if args.first().is_some_and(|a| a == "lean") => measure_lean(app, &args[1..]),
        "measure" if args.first().is_some_and(|a| a == "radius") => asked::radius(app, &args[1..]),
        _ => return None,
    };
    let ok = done.is_ok();
    app.note = done.unwrap_or_else(|e| format!("! {e}"));
    Some(ok)
}

// ---------------------------------------------------------------- lean: what hangs over when it is printed

fn axis_word(f: &Form, p: &Pairs) -> Result<usize, String> {
    match p.one("up") {
        None => Ok(2),
        Some(w) => ["x", "y", "z"].iter().position(|a| *a == w).ok_or_else(|| pairs::refuse(f, &format!("up is x, y or z, not {w}"))),
    }
}

/// what the triangles of a part say: the largest lean outwards and inwards with its place, and the height of flat ceilings
struct Leans {
    out: (f64, [f64; 3]),
    inward: (f64, [f64; 3]),
    /// flat faces that look down over nothing: the lowest one
    ceiling: Option<f64>,
}

fn leans(p: &crate::model::Part, back: &crate::project::Turn, shift: [f64; 3], axis: usize) -> Leans {
    // the axis `axis` of the part becomes Z
    let turned = |v: [f64; 3]| {
        let q = crate::project::apply(back, v);
        [q[(axis + 1) % 3], q[(axis + 2) % 3], q[axis]]
    };
    let own = |q: [f64; 3]| crate::project::apply(back, [0, 1, 2].map(|i| q[i] - shift[i]));
    let low = p.points.iter().map(|q| own(*q)[axis]).fold(f64::MAX, f64::min);
    let mut l = Leans { out: (0.0, [0.0; 3]), inward: (0.0, [0.0; 3]), ceiling: None };
    for (t, n) in p.triangles.iter().zip(&p.normals) {
        for (i, n) in t.iter().zip(n) {
            let (lean, q) = (kernel::normal_lean(turned(n.map(f64::from))), own(p.points[*i as usize]));
            match lean {
                // flat: a top, the foot, or a ceiling
                a if a > num!(angle.limit.addons_leans) && q[axis] > low + num!(angle.limit.addons_leans_2) => l.ceiling = Some(l.ceiling.map_or(q[axis], |c| c.min(q[axis]))),
                a if a.abs() > num!(angle.limit.addons_leans) => {}
                a if a > l.out.0 => l.out = (a, q),
                a if -a > l.inward.0 => l.inward = (-a, q),
                _ => {}
            }
        }
    }
    l
}

fn measure_lean(app: &App, args: &[String]) -> Result<String, String> {
    let p = pairs::parse(&LEAN, args)?;
    let axis = axis_word(&LEAN, &p)?;
    let i = match p.get("row") {
        Some(r) => app.project.find(&r.join(" ").replace('"', ""))?,
        None if app.project.has_part() => app.project.part,
        None => return Err(String::from("measure lean: no part is active: name one, measure lean row \"Vase.1\"")),
    };
    let name = &app.project.nodes[i].name;
    let limit = app.set.n("vase.lean_limit_deg");
    let over = |d: f64| if d > limit { format!("; more than {} degrees (vase.lean_limit_deg): it prints with overhang", short(limit)) } else { format!("; within {} degrees (vase.lean_limit_deg)", short(limit)) };
    if let (Some(k), 2) = (kept_at(&app.project, i), axis) {
        if k.counter.is_some() {
            let b = built_at(&app.project, i, k)?;
            let of = if k.apart.is_some() { "the two bodies lean" } else { "the outside of the united body leans" };
            return Ok(format!("{name}: {of} at most {}{} ({})", lean_words(&b.lean), over(b.lean.degrees), b.lean_by));
        }
        let l = k.lean()?;
        let inside = asked::inner_lean(k, app.project.quality).map_or(String::new(), |w| format!("; {w}"));
        return Ok(format!("{name}: the outside leans at most {}{} (by the formula of the vase){inside}", lean_words(&l), over(l.degrees)));
    }
    let part = app.part_of(i).ok_or(format!("measure lean: {name} has no body"))?;
    let (turn, shift) = app.project.pose_of(i);
    let l = leans(part, &crate::project::back(&turn), shift, axis);
    let at = |(d, q): (f64, [f64; 3])| if d < num!(output.rounding.addons_measure_lean) { String::from("0") } else { format!("{d:.2} degrees at {} {} {}", short(q[0]), short(q[1]), short(q[2])) };
    let ceiling = l.ceiling.map_or(String::new(), |z| format!("; flat ceilings, the lowest at {} mm: they need support", short(z)));
    let what = if l.out.0 < num!(output.rounding.addons_measure_lean) && l.inward.0 < num!(output.rounding.addons_measure_lean) { String::from("all walls are upright") } else { format!("largest lean outwards (overhang) {}, inwards {}{}", at(l.out), at(l.inward), over(l.out.0)) };
    Ok(format!("{name}: {what}{ceiling} (by its triangles, {} is up, in the coordinates of the part)", ["X", "Y", "Z"][axis]))
}

fn lean_switch(app: &mut App, args: &[String]) -> Result<String, String> {
    let p = pairs::parse(&COLOURS, args)?;
    if p.has("on") == p.has("off") {
        return Err(pairs::refuse(&COLOURS, "on or off"));
    }
    let axis = ["x", "y", "z"][axis_word(&COLOURS, &p)?];
    // in the drawing mode all bodies are dark: with no sketch open nothing is lost by leaving it
    if p.has("on") && !app.project.sketch_open() {
        app.look_at_bodies();
    }
    // for this run only: the program starts with the plain colours
    app.set.put_quiet("vase.lean_view", if p.has("on") { axis } else { "off" });
    Ok(match p.has("on") {
        true => format!("the active part shows the lean of its walls ({axis} is up): grey blue = upright, warm = {} degrees, red = more; view.lean off ends it", short(app.set.n("vase.lean_limit_deg"))),
        false => String::from("the parts show their own colours"),
    })
}

/// the colours of a body by lean, corner by corner (view.rs)
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tint {
    /// up in space (length 1), and how high the lowest point of the body lies along it
    up: [f64; 3],
    low: f64,
    limit: f64,
    calm: u32,
    warm: u32,
    over: u32,
}

impl Tint {
    /// the colour of a corner at p whose outward normal is n
    pub fn of(&self, p: [f64; 3], n: [f64; 3]) -> u32 {
        let dot = |a: [f64; 3]| (0..3).map(|i| a[i] * self.up[i]).sum::<f64>();
        let sin = dot(n).clamp(-1.0, 1.0);
        // flat faces: a top is calm and so is what lies on the bed; a ceiling hangs
        if sin.abs() > 1.0 - num!(angle.same_direction.boolean_stacked_2) {
            return if sin < 0.0 && dot(p) > self.low + num!(length.contact.sheet_app) { self.over } else { self.calm };
        }
        let lean = sin.abs().asin().to_degrees();
        if lean > self.limit + num!(length.contact.sheet_app) { self.over } else { crate::view::blend(self.calm, self.warm, (lean / self.limit).powi(2)) }
    }
}

/// the keys of the buttons of the print check (they have no letters)
const LEAN_KEY: char = '\u{e043}';
const LEAN_SAY_KEY: char = '\u{e044}';

/// the colours by lean of row i: only of the active part, while `view.lean on` holds. `dark`: how bright it is drawn
pub(crate) fn tint_of(app: &App, i: usize, dark: f64) -> Option<Tint> {
    let axis = ["x", "y", "z"].iter().position(|a| *a == app.set.s("vase.lean_view").trim())?;
    if !super::is_on(app, "vase") || app.project.part >= app.project.nodes.len() || app.project.owner(i) != app.project.owner(app.project.part) {
        return None;
    }
    let mut z = [0.0; 3];
    z[axis] = 1.0;
    let up = crate::project::apply(&app.project.pose_of(i).0, z);
    let low = app.part_of(i)?.points.iter().map(|q| (0..3).map(|k| q[k] * up[k]).sum::<f64>()).fold(f64::MAX, f64::min);
    let col = |n: &str| crate::view::shade(app.set.color(n), dark);
    Some(Tint { up, low, limit: app.set.n("vase.lean_limit_deg").clamp(1.0, 89.0), calm: col("vase.lean_color_calm"), warm: col("vase.lean_color_limit"), over: col("vase.lean_color_over") })
}

// ---------------------------------------------------------------- the add-on

pub(crate) static ADDON: Addon = Addon {
    name: "vase",
    title: "vases",
    about: "a section pulled up while it turns and changes its size: vases for printing; the lean of walls",
    switch: ("addons.vase", "on", "the add-on for vases: on or off (off: no button, settings page or menu line of it, its typed commands are refused; projects that hold vases still open). Command: set addons.vase off"),
    settings: &[
        ("vase.section", "lobes 6", "the section of a vase whose command names none: lobes 6, star 12, polygon 6 or circle"),
        ("vase.height_mm", "150", "its height, when the command says none"),
        ("vase.radius_mm", "40", "its largest radius, when the command says none"),
        ("vase.between", "smooth", "how radius and twist go from point to point: smooth (a curve) or straight (a ring at every point)"),
        ("vase.wall_mm", "0", "the wall of a vase whose command names none; 0 = solid, as the vase mode of slicers wants it"),
        ("vase.floor_mm", "2", "the floor of a vase with a wall when none is said; 0 = a tube"),
        ("vase.counter", "off", "a second spiral the other way, for a vase whose command says nothing of it: off, an angle in degrees, or ratio golden (vase.make ... counter ...)"),
        ("vase.counter_ratio", "golden", "the ratio of the two angles when a command says counter ratio and no number: golden (1.618..), a number, a fraction 3/2"),
        ("vase.counter_ratios", "golden, 2, 3/2, 1", "the ready ratios the panel offers, with commas between them; steep=2.5 gives a number a name"),
        ("vase.counter_refused", "pair", "two spirals that do not unite: pair (two bodies in one model, the answer says so) or refuse (nothing is made)"),
        ("vase.counter_exact", "on", "while the panel shows two spirals as coarse nets, their exact union is made in the background: on or off (off: only when the vase is made)"),
        ("vase.counter_coarse_mm", "0.5", "how far these coarse nets may lie from the true wall, in mm: more is quicker"),
        ("vase.lean_limit_deg", "45", "a wall that leans more than this from the vertical prints with overhang: vase.make warns, view.lean shows it red. Thinner layers and wider lines allow more"),
        ("vase.lean_color_calm", "#8fa8c0", "view.lean: the colour of upright walls and of flat tops"),
        ("vase.lean_color_limit", "#ffb020", "view.lean: the colour of a wall that leans as much as the limit; from upright to there the colours go over into each other"),
        ("vase.lean_color_over", "#e01010", "view.lean: the colour of a wall that leans more"),
        ("vase.lean_view", "off", "view.lean: off, or the axis of the part that is up (x, y, z). The command view.lean on|off changes it for this run"),
        ("windows.vase_section", "", ""),
        ("windows.vase_counter", "", ""),
    ],
    settings_page: Some("Vases"),
    operations: OPERATIONS,
    help: HELP,
    words: &["view.lean"],
    normalize: &normalize,
    form: |cmd| (cmd == MAKE.cmd).then_some(&MAKE),
    written,
    interface,
    pick: panel::pick,
    menu: &[CHANGE],
    key: |app, c| {
        match c {
            LEAN_KEY => {
                let on = app.set.s("vase.lean_view") != "off";
                app.run(if on { "view.lean off" } else { "view.lean on" });
            }
            LEAN_SAY_KEY => {
                let row = app.picked.filter(|i| *i < app.project.nodes.len()).map(|i| format!(" row {}", app.project.name_of(i))).unwrap_or_default();
                app.run(&format!("measure lean{row}"));
            }
            _ => return false,
        }
        true
    },
    register: &|r: &mut Registry| {
        r.add(Action::new("vase.panel", "Vase", "std.vase", KEY, "a vase: a section (lobes, star, polygon, circle or the open sketch) pulled up while it turns and changes its size; radius and twist at every height you name").lit(|a: &App| a.vasing().is_some()));
        crate::forms_core::register_of(r, "vase");
        r.place("Structure", "New", "vase.panel");
        // the print check is for every part, not only for vases
        r.add(Action::new("vase.lean", "Lean", "vase.lean", LEAN_KEY, "the active part in the colours of its lean: grey blue = upright, warm = at the limit (vase.lean_limit_deg), red = more, it prints with overhang; once more: its own colours (command view.lean on|off)").lit(|a: &App| a.set.s("vase.lean_view") != "off"));
        r.add(Action::new("vase.measure_lean", "Lean deg", "vase.measure_lean", LEAN_SAY_KEY, "how far the walls of the selected part (else of the active one) lean at most, where, and whether it has flat ceilings (command measure lean)"));
        r.place("Print", "Check", "vase.lean");
        r.place("Print", "Check", "vase.measure_lean");
    },
    place: &|set| Place { tab: if set == "direct" { "Applications" } else { "Structure" }, after: &[] },
    rows: &|set| {
        if set != "direct" {
            return crate::ribbon::registry().addon_entries("vase");
        }
        let mut v = vec![];
        crate::ribbon_direct::ui_as(&mut v, "Applications", "Vases", "vase.panel", "Vase", Size::Large);
        crate::ribbon_direct::run(&mut v, "Applications", "Vases", "Lean colours", "std.vase", "colours the active part by how far its walls lean: warm at the limit, red beyond (command view.lean on; view.lean off ends it)", "view.lean on", Size::Row);
        crate::ribbon_direct::run(&mut v, "Applications", "Vases", "Own colours", "std.vase", "the lean colours go (command view.lean off)", "view.lean off", Size::Row);
        crate::ribbon_direct::run(&mut v, "Applications", "Vases", "Measure lean", "helper.angle", "how far the walls of the active part lean at most, and where (command measure lean)", "measure lean", Size::Row);
        v
    },
    sample: &["vase.make section circle height 20 radius 10"],
    ..Addon::NONE
};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod two_tests;
