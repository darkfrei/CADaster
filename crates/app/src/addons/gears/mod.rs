// add-on: gears. Wheels and rings with straight, slanted (helical) or arrow-shaped (herringbone) teeth. The outline of the teeth is
// computed by the kernel (teeth.rs) from the numbers of the tool; here are the commands, the numbers a part keeps, the words for what
// is refused, and a pair at the right distance.
//   gears.make    a new part                     gears.change  other numbers, other tooth form, teeth off or on
//   gears.pair    two that run in each other      gears.list    their numbers
//   body.rs       the blank under the teeth, on which later steps are done       panel.rs   the panel (new and Change gear)
// A gear is an ORDINARY part that keeps the numbers it was made from (`Kept`), like a vase, and is made again from them. The tooth form is
// one of these numbers: nothing of the computed outline is ever kept.
pub(crate) mod body;
pub(crate) mod panel;

use super::profiles::bar::Full;
use super::{Addon, Place};
use crate::app::App;
use crate::doc::short;
use crate::pairs::{self, Ctx, Form, Norm, Out, Pairs, EXACT, REST};
use crate::project::{Kind, Project};
use crate::ribbon::{Action, Registry, Size};
use crate::settings::Settings;
use crate::stepin::ReadPart;
use cadaster_kernel as kernel;
use kernel::{EndCut, Flank, Outline, Teeth, TeethFault, Toothed};
use std::f64::consts::PI;
use std::sync::{Arc, Mutex};

pub(super) const KEY: char = '\u{e062}';
/// the line of the right-click menu
pub(crate) const CHANGE: &str = "Change gear";
pub(crate) const PROFILES: [&str; 2] = ["involute", "cycloid"];
/// what to do when the bore or later holes and the teeth are in each other's way
pub(crate) const MISFITS: [&str; 3] = ["refuse", "resize", "cut"];

// ---------------------------------------------------------------- the forms

pub(crate) const MAKE: Form = Form {
    cmd: "gears.make",
    example: "gears.make teeth 24 module 2 width 10 bore 8   or   gears.make teeth 40 module 2 width 10 inner on",
    names: &[
        ("teeth", 1), ("module", 1), ("width", 1), ("profile", 1), ("angle", 1), ("roll", 1), ("shift", 1), ("helix", 1), ("herringbone", 1), ("inner", 1), ("backlash", 1), ("bore", 1), ("rim", 1),
        ("addendum", 1), ("dedendum", 1), ("round", 1), ("endchamfer", 1), ("endangle", 1), ("tolerance", 1), ("name", REST), (EXACT, 0),
    ],
    repeat: pairs::NO,
    text: &["teeth", "profile", "herringbone", "inner", "name"],
};

const CHANGE_FORM: Form = Form {
    cmd: "gears.change",
    example: "gears.change row \"Gear.1\" teeth 30 helix 20   (teeth off: the plain blank; teeth on: the teeth again; what is not named stays)",
    names: &[
        ("row", REST), ("teeth", 1), ("module", 1), ("width", 1), ("profile", 1), ("angle", 1), ("roll", 1), ("shift", 1), ("helix", 1), ("herringbone", 1), ("backlash", 1), ("bore", 1), ("rim", 1),
        ("addendum", 1), ("dedendum", 1), ("round", 1), ("endchamfer", 1), ("endangle", 1), ("tolerance", 1), ("misfit", 1),
    ],
    repeat: pairs::NO,
    text: &["row", "teeth", "profile", "herringbone", "misfit"],
};

const PAIR: Form = Form {
    cmd: "gears.pair",
    example: "gears.pair teeth 20 35 module 2 width 10 bore 8 12   or   gears.pair teeth 18 60 module 2 width 10 inner on",
    names: &[
        ("teeth", 2), ("module", 1), ("width", 1), ("profile", 1), ("angle", 1), ("roll", 1), ("shift", REST), ("helix", 1), ("herringbone", 1), ("inner", 1), ("backlash", 1), ("bore", REST), ("rim", 1),
        ("addendum", REST), ("dedendum", 1), ("round", 1), ("endchamfer", 1), ("endangle", 1), ("tolerance", 1),
    ],
    repeat: pairs::NO,
    text: &["profile", "herringbone", "inner"],
};

const LIST: Form = Form { cmd: "gears.list", example: "gears.list row \"Gear.1\"   (without a row: all gears)", names: &[("row", REST)], repeat: pairs::NO, text: &["row"] };

/// the numbers of a line `gears.make` or `gears.change`: only what it says
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Ask {
    pub teeth: Option<usize>,
    /// `teeth off`, `teeth on`
    pub off: Option<bool>,
    pub profile: Option<usize>,
    pub herringbone: Option<bool>,
    pub inner: Option<bool>,
    /// the plain numbers, in the order of NUMBERS
    pub n: [Option<f64>; NUMBERS.len()],
}

/// the plain numbers of a gear: name, must be above 0
const NUMBERS: [(&str, bool); 15] = [
    ("module", true), ("width", true), ("angle", true), ("roll", true), ("shift", false), ("helix", false), ("backlash", false), ("bore", false), ("rim", true), ("addendum", true), ("dedendum", true), ("round", false),
    ("endchamfer", false), ("endangle", true), ("tolerance", true),
];
const MODULE: usize = 0;
const WIDTH: usize = 1;
const ANGLE: usize = 2;
const ROLL: usize = 3;
const SHIFT: usize = 4;
const HELIX: usize = 5;
const BACKLASH: usize = 6;
const BORE: usize = 7;
const RIM: usize = 8;
const ADDENDUM: usize = 9;
const ENDCHAMFER: usize = 12;
const ENDANGLE: usize = 13;

/// `herringbone` and `inner` alone mean `on`
fn spoken(args: &[String]) -> Vec<String> {
    let mut out = vec![];
    for (i, w) in args.iter().enumerate() {
        out.push(w.clone());
        if matches!(w.as_str(), "herringbone" | "inner") && !matches!(args.get(i + 1).map(String::as_str), Some("on" | "off")) {
            out.push(String::from("on"));
        }
    }
    out
}

fn on_off(f: &Form, p: &Pairs, n: &str) -> Result<Option<bool>, String> {
    match p.one(n) {
        None => Ok(None),
        Some("on") => Ok(Some(true)),
        Some("off") => Ok(Some(false)),
        Some(w) => Err(pairs::refuse(f, &format!("{n} is on or off, not {w}"))),
    }
}

fn count(f: &Form, w: &str) -> Result<usize, String> {
    match pairs::is_number(w).then(|| pairs::value(w)) {
        Some(v) if v.fract() == 0.0 && (3.0..=1000.0).contains(&v) => Ok(v as usize),
        _ => Err(pairs::refuse(f, &format!("teeth is a whole number from 3 to 1000, not {w}"))),
    }
}

fn number(f: &Form, k: usize, w: &str) -> Result<f64, String> {
    let (v, (n, above)) = (pairs::value(w), NUMBERS[k]);
    let least = if above { v > 0.0 } else { v >= 0.0 || k == SHIFT || k == HELIX };
    match least {
        true => Ok(v),
        false => Err(pairs::refuse(f, &format!("{n} is {w}; it must be {}", if above { "above 0" } else { "0 or more" }))),
    }
}

impl Ask {
    /// `which`: of a pair the first (0) or the second one
    fn read(f: &Form, p: &Pairs, which: usize) -> Result<Ask, String> {
        let mut a = Ask { herringbone: on_off(f, p, "herringbone")?, inner: on_off(f, p, "inner")?, ..Ask::default() };
        match p.get("teeth").map(|v| v[which.min(v.len() - 1)].as_str()) {
            None => {}
            Some(w @ ("on" | "off")) if f.cmd == CHANGE_FORM.cmd => a.off = Some(w == "off"),
            Some(w) => a.teeth = Some(count(f, w)?),
        }
        a.profile = match p.one("profile") {
            None => None,
            Some(w) => Some(PROFILES.iter().position(|k| *k == w).ok_or_else(|| pairs::refuse(f, &format!("profile is {}, not {w}", PROFILES.join(" or "))))?),
        };
        for k in 0..NUMBERS.len() {
            if let Some(v) = p.get(NUMBERS[k].0) {
                if v.len() > 2 {
                    return Err(pairs::refuse(f, &format!("{} takes one number, or two: for the first and the second gear", NUMBERS[k].0)));
                }
                a.n[k] = Some(number(f, k, &v[which.min(v.len() - 1)])?);
            }
        }
        if f.cmd == PAIR.cmd {
            // the second one is the ring; two wheels outside each other are slanted opposite ways
            let ring = a.inner == Some(true);
            a.inner = Some(ring && which == 1);
            if which == 1 && !ring {
                a.n[HELIX] = a.n[HELIX].map(|h| -h);
            }
            if ring && which == 0 {
                a.n[RIM] = None;
            }
            if ring && which == 1 {
                if p.get("bore").is_some_and(|b| b.len() > 1) {
                    return Err(pairs::refuse(f, "the second gear is a ring, it has no bore: give one bore"));
                }
                a.n[BORE] = None;
            }
        }
        Ok(a)
    }

    fn put(&self, o: &mut Out) {
        if let Some(n) = self.teeth {
            o.put("teeth", vec![n.to_string()]);
        }
        if let Some(off) = self.off {
            o.put("teeth", vec![String::from(if off { "off" } else { "on" })]);
        }
        if let Some(k) = self.profile {
            o.put("profile", vec![PROFILES[k].to_string()]);
        }
        for (k, v) in self.n.iter().enumerate() {
            if let Some(v) = v {
                o.put(NUMBERS[k].0, vec![format!("{v}")]);
            }
        }
        for (n, v) in [("herringbone", self.herringbone), ("inner", self.inner)] {
            if let Some(v) = v {
                o.put(n, vec![String::from(if v { "on" } else { "off" })]);
            }
        }
    }

    pub fn words(&self) -> String {
        let mut o = Out::new();
        self.put(&mut o);
        o.finish("", String::new()).canon.trim().to_string()
    }
}

// ---------------------------------------------------------------- the numbers a gear keeps

/// what a gear was made from: the part keeps it, `gears.change` and the panel change it
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Kept {
    pub teeth: usize,
    /// size of a tooth: diameter of the pitch circle / number of teeth; on slanted teeth measured square to the tooth
    pub module: f64,
    pub width: f64,
    /// a place in PROFILES
    pub profile: usize,
    /// how much the sides of the tool lean, in degrees (involute)
    pub angle: f64,
    /// radius of the rolling circle in modules (cycloid)
    pub roll: f64,
    /// in modules, as are the three heights
    pub shift: f64,
    /// degrees, + like a right-hand screw
    pub helix: f64,
    pub herringbone: bool,
    pub inner: bool,
    /// play between two gears of this backlash: each has teeth thinner by half of it
    pub backlash: f64,
    /// diameter; 0: none
    pub bore: f64,
    /// a ring: material behind the feet of the teeth
    pub rim: f64,
    pub addendum: f64,
    pub dedendum: f64,
    pub round: f64,
    pub endchamfer: f64,
    pub endangle: f64,
    pub tolerance: f64,
    /// the teeth are taken off: the blank
    pub off: bool,
}

/// for a line that says nothing (a line written by hand into a project file): the starting values of the settings
const PLAIN: Kept = Kept {
    teeth: 20,
    module: 2.0,
    width: 10.0,
    profile: 0,
    angle: 20.0,
    roll: 3.0,
    shift: 0.0,
    helix: 0.0,
    herringbone: false,
    inner: false,
    backlash: 0.1,
    bore: 0.0,
    rim: 5.0,
    addendum: 1.0,
    dedendum: 1.25,
    round: 0.38,
    endchamfer: 0.0,
    endangle: 45.0,
    tolerance: 0.001,
    off: false,
};

fn tidy(v: f64) -> f64 {
    (v * num!(output.rounding.addons_tidy)).round() / num!(output.rounding.addons_tidy)
}

impl Kept {
    fn numbers(&mut self) -> [&mut f64; NUMBERS.len()] {
        [
            &mut self.module, &mut self.width, &mut self.angle, &mut self.roll, &mut self.shift, &mut self.helix, &mut self.backlash, &mut self.bore, &mut self.rim, &mut self.addendum, &mut self.dedendum, &mut self.round,
            &mut self.endchamfer, &mut self.endangle, &mut self.tolerance,
        ]
    }

    /// the same gear with other numbers: what the line does not name stays
    pub fn with(&self, ask: &Ask) -> Result<Kept, String> {
        let mut k = self.clone();
        k.teeth = ask.teeth.unwrap_or(k.teeth);
        k.profile = ask.profile.unwrap_or(k.profile);
        k.herringbone = ask.herringbone.unwrap_or(k.herringbone);
        k.inner = ask.inner.unwrap_or(k.inner);
        // (a number of teeth brings them back too)
        k.off = ask.off.unwrap_or(k.off && ask.teeth.is_none());
        for (at, v) in k.numbers().into_iter().zip(ask.n) {
            *at = v.unwrap_or(*at);
        }
        let no = |t: String| Err(format!("gears: {t}"));
        if k.inner && k.bore > 0.0 {
            return no(String::from("a ring has no bore; how much material stands behind its teeth says rim"));
        }
        if k.helix.abs() > num!(angle.limit.addons_with_2) {
            return no(format!("helix {}: teeth that slant more than 60 degrees are worms, not gears", short(k.helix)));
        }
        if k.herringbone && k.helix == 0.0 {
            return no(String::from("a herringbone gear needs a helix angle: helix 25"));
        }
        if k.angle >= num!(angle.limit.addons_with) {
            return no(format!("angle {}: the pressure angle lies between 0 and 45 degrees; 20 is usual", short(k.angle)));
        }
        if k.endchamfer > 0.0 && k.endangle >= num!(angle.limit.addons_with_3) {
            return no(format!("endangle {}: the angle between the end chamfer and the end face lies between 0 and 89 degrees", short(k.endangle)));
        }
        if k.profile == 1 && k.shift != 0.0 {
            return no(String::from("shift belongs to involute teeth: a cycloid tooth set in or out does not run smoothly any more (shift 0)"));
        }
        Ok(k)
    }

    /// module and pressure angle in the plane of the end face: slanted teeth are cut longer there
    fn module_t(&self) -> f64 {
        self.module / self.helix.to_radians().cos()
    }

    /// the numbers as the kernel takes them
    fn tool(&self) -> Teeth {
        let (m, c) = (self.module, self.helix.to_radians().cos());
        let flank = match self.profile {
            0 => Flank::Involute { angle: (self.angle.to_radians().tan() / c).atan().to_degrees() },
            _ => Flank::Cycloid { roll: self.roll * self.module_t() },
        };
        Teeth { count: self.teeth, module: self.module_t(), flank, shift: self.shift * m, addendum: self.addendum * m, dedendum: self.dedendum * m, round: self.round * m, thin: 0.5 * self.backlash, inner: self.inner, tolerance: self.tolerance }
    }

    fn toothed(&self) -> Result<Toothed, String> {
        kernel::toothed(&self.tool()).map_err(|e| self.fault(&e))
    }

    /// why there are no such teeth, and what to change
    fn fault(&self, e: &TeethFault) -> String {
        let z = self.teeth;
        let text = match e {
            TeethFault::NotFinite => String::from("a number of the gear is not finite"),
            TeethFault::Number(n) => format!("{n} is out of its range"),
            TeethFault::TooFew => format!("{z} teeth are too few for teeth this high: more teeth, or a smaller dedendum"),
            TeethFault::Pointed { at } if self.profile == 0 && !self.inner => {
                let most = kernel::largest_shift(&self.tool(), 0.05 * self.module) / self.module;
                let shift = if self.shift > 0.0 && most > 0.0 { format!("shift {} at most, or ", (most * 100.0).floor() / 100.0) } else { String::new() };
                format!("the teeth come to a point: their sides meet at the radius {} mm, below the tip. Try {shift}a smaller addendum (now {})", short(tidy(*at)), short(self.addendum))
            }
            TeethFault::Pointed { at } => format!("the teeth come to a point: their sides meet at the radius {} mm. A smaller addendum (now {}), or less backlash", short(tidy(*at)), short(self.addendum)),
            TeethFault::GapPointed => format!("the gap between two teeth comes to a point before its bottom: a smaller dedendum (now {}) or a smaller angle", short(self.dedendum)),
            TeethFault::TipInsideBase { most } => format!("the teeth of a ring with {z} teeth would reach further in than the involute goes, they would foul the wheel in it: addendum {} at most here{}", (most / self.module * 100.0).floor() / 100.0, if *most < 0.3 * self.module { ", which is hardly a tooth: more teeth, or a larger angle" } else { ", or more teeth (34 for full height at 20 degrees), or a larger angle" }),
            TeethFault::Roll { least, most } if least > most => format!("{z} teeth are too few for cycloid teeth this high: more teeth, or a smaller addendum and dedendum"),
            TeethFault::Roll { least, most } => format!("roll {}: the rolling circle of {z} cycloid teeth lies between {} and {} modules (above that the feet of the teeth get thin). Two gears run together only with the SAME roll", short(self.roll), short((least / self.module_t() * 100.0).ceil() / 100.0), short((most / self.module_t() * 100.0).floor() / 100.0)),
            TeethFault::ShiftCycloid => String::from("shift belongs to involute teeth"),
            TeethFault::ShiftTooLarge { most } => format!("shift {}: the tool would not reach the pitch circle any more; {} at most", short(self.shift), short((most / self.module * 100.0).floor() / 100.0)),
            TeethFault::Unproven => String::from("the computed outline did not pass its check, so it is not taken: change one number a little"),
        };
        format!("gears: {text}")
    }

    fn end_cut(&self) -> Option<EndCut> {
        (self.endchamfer > 0.0).then_some(EndCut { depth: self.endchamfer, angle: self.endangle })
    }

    /// [height, degrees] of the outline: how the teeth climb
    fn layers(&self) -> Vec<[f64; 2]> {
        let way = |h: f64| (h * self.helix.to_radians().tan() / (0.5 * self.module_t() * self.teeth as f64)).to_degrees();
        match self.herringbone {
            _ if self.helix == 0.0 => vec![[0.0; 2], [self.width, 0.0]],
            true => vec![[0.0; 2], [0.5 * self.width, way(0.5 * self.width)], [self.width, 0.0]],
            false => vec![[0.0; 2], [self.width, way(self.width)]],
        }
    }

    pub fn ask(&self) -> Ask {
        let mut k = self.clone();
        let all = k.numbers().map(|v| Some(*v));
        let mut a = Ask { teeth: Some(self.teeth), off: None, profile: Some(self.profile), herringbone: self.herringbone.then_some(true), inner: self.inner.then_some(true), n: all };
        // what this gear does not use
        a.n[if self.profile == 0 { ROLL } else { ANGLE }] = None;
        a.n[if self.inner { BORE } else { RIM }] = None;
        for (i, none) in [(SHIFT, 0.0), (HELIX, 0.0), (BORE, 0.0)] {
            a.n[i] = a.n[i].filter(|v| *v != none);
        }
        if self.endchamfer == 0.0 {
            a.n[ENDANGLE] = None;
        }
        a
    }

    /// the line that would make it anew
    pub fn line(&self) -> String {
        format!("gears.make {}", self.ask().words())
    }

    fn kind_words(&self) -> String {
        let form = match (self.helix != 0.0, self.herringbone) {
            (false, _) => String::from("straight"),
            (true, false) => format!("helical, {} degrees {}", short(self.helix.abs()), if self.helix > 0.0 { "right" } else { "left" }),
            (true, true) => format!("herringbone, {} degrees", short(self.helix)),
        };
        let shift = if self.shift != 0.0 { format!(", shift {}", short(self.shift)) } else { String::new() };
        format!("{} of {} teeth, module {}, {} {}{shift}, {form}", if self.inner { "ring" } else { "gear" }, self.teeth, short(self.module), PROFILES[self.profile], if self.profile == 0 { format!("{} degrees", short(self.angle)) } else { format!("roll {}", short(self.roll)) })
    }

    /// the line of the history of the part
    pub fn words(&self) -> String {
        format!("{}, width {}{}", self.kind_words(), short(self.width), if self.off { ", teeth off (the blank)" } else { "" })
    }
}

// ---------------------------------------------------------------- the body

/// a gear that was made
#[derive(Clone)]
pub(crate) struct Built {
    pub read: Arc<ReadPart>,
    pub teeth: Arc<Toothed>,
    pub volume: f64,
    pub faces: usize,
}

/// the last gears that were made: the panel shows one and OK makes the same, and an undo runs all lines again
static MADE: Mutex<Vec<(String, Arc<Built>)>> = Mutex::new(Vec::new());
const REMEMBERED: usize = 16;

/// the body of these numbers, or why there is none
pub(crate) fn build(k: &Kept, quality: [f64; 2]) -> Result<Arc<Built>, String> {
    let key = format!("{k:?} {quality:?}");
    if let Ok(mut all) = MADE.lock() {
        if let Some(i) = all.iter().position(|m| m.0 == key) {
            let m = all.remove(i);
            all.push(m.clone());
            return Ok(m.1);
        }
    }
    let built = Arc::new(made(k, quality)?);
    if let Ok(mut all) = MADE.lock() {
        all.push((key, built.clone()));
        let over = all.len().saturating_sub(REMEMBERED);
        all.drain(..over);
    }
    Ok(built)
}

/// the blank under the teeth of a gear of these numbers and what lies on it, as `made` begins with it: for a gear whose body is there already
pub(crate) fn core_of(k: &Kept) -> Result<body::Core, String> {
    let g = Arc::new(k.toothed()?);
    let round = |r: f64| Outline::Circle { center: [0.0; 2], radius: r };
    let wall = g.root - num!(march.step.addons_others_clear) * if k.inner { -1.0 } else { 1.0 };
    let (outside, hole) = if k.inner { (g.root + k.rim, Some(round(wall))) } else { (wall, (k.bore > 0.0).then(|| round(0.5 * k.bore))) };
    let blank = kernel::prism(&round(outside), &hole.into_iter().collect::<Vec<_>>(), k.width).map_err(crate::model::why)?;
    Ok(body::Core { body: blank, wall, teeth: g, layers: k.layers(), ends: k.end_cut() })
}

fn made(k: &Kept, quality: [f64; 2]) -> Result<Built, String> {
    let g = Arc::new(k.toothed()?);
    let round = |r: f64| Outline::Circle { center: [0.0; 2], radius: r };
    if !k.inner && 0.5 * k.bore > g.root - num!(march.step.addons_made) * k.module {
        return Err(format!("gears: a bore of {} mm does not fit: the feet of the teeth stand on a circle of {} mm (diameter), the gear would fall apart. A smaller bore, more teeth or a larger module{}", short(k.bore), short(tidy(2.0 * g.root)), MISFIT_HINT));
    }
    // the blank up to the radius r of its toothed side
    let blank = |r: f64| {
        let (outside, hole) = if k.inner { (g.root + k.rim, Some(round(r))) } else { (r, (k.bore > 0.0).then(|| round(0.5 * k.bore))) };
        kernel::prism(&round(outside), &hole.into_iter().collect::<Vec<_>>(), k.width).map_err(crate::model::why)
    };
    let hole = if k.inner { PI * (g.root + k.rim).powi(2) } else { -PI * num!(march.step.addons_made_2) * k.bore * k.bore };
    if k.off {
        let b = blank(g.tip)?;
        let (faces, volume) = (b.faces.len(), k.width * (hole + if k.inner { -1.0 } else { 1.0 } * PI * g.tip * g.tip));
        return Ok(Built { read: ReadPart::made("gear", b, volume, num!(iterate.integral.addons_made), quality), teeth: g, volume, faces });
    }
    // the teeth stand on a wall a hair behind their feet
    let wall = g.root - num!(march.step.addons_others_clear) * if k.inner { -1.0 } else { 1.0 };
    let core = body::Core { body: blank(wall)?, wall, teeth: g.clone(), layers: k.layers(), ends: k.end_cut() };
    let b = core.toothed(&core.body).map_err(|e| match (e, core.ends) {
        (kernel::Refusal::TooDeep, Some(c)) => format!("gears: an end chamfer of {} mm at {} degrees does not fit: it reaches {} mm down from each end face, the {} mm wide, and the teeth are {} mm high. A smaller endchamfer or endangle (endchamfer 0: none)", short(k.endchamfer), short(k.endangle), short(tidy(c.high())), if k.herringbone { format!("halves of the teeth are {}", short(0.5 * k.width)) } else { format!("teeth are {}", short(k.width)) }, short(tidy((g.tip - g.root).abs()))),
        (e, _) => format!("gears: {}", crate::model::why(e).trim_start_matches("refused: ")),
    })?;
    // the proof: volume by the outline, and the body as it is measured
    let area = hole + if k.inner { -g.area } else { g.area };
    let taken = 2.0 * core.ends.map_or(0.0, |e| e.volume(&g));
    let volume = b.volume_measured().map_err(|_| String::from("gears: the body cannot be measured, so it is not taken"))?.value;
    if !((volume - (area * k.width - taken)).abs() <= num!(relative.result_check.addons_made) * area * k.width + num!(relative.result_check.addons_made_2) * taken) {
        return Err(format!("gears: the body did not pass its check (volume {volume:.3}, by the outline {:.3}), so it is not taken: change one number a little", area * k.width - taken));
    }
    let faces = b.faces.len();
    let read = ReadPart::made_gear("gear", b, volume, num!(iterate.integral.addons_made), quality, core);
    if let Some(why) = read.drawn().read.as_ref().and_then(|r| r.boxed.clone()) {
        return Err(format!("gears: the body cannot be drawn, so it is not taken: {why}"));
    }
    Ok(Built { read, teeth: g, volume, faces })
}

const MISFIT_HINT: &str = " (setting gears.misfit: resize makes the bore smaller by itself)";

/// the numbers of a gear as an answer says them
pub(crate) fn says(k: &Kept, b: &Built) -> String {
    let g = &b.teeth;
    let d = |r: f64| short(tidy(2.0 * r));
    if k.off {
        return format!("teeth off, the blank: volume {:.3} mm3, {} faces, {} {} mm (teeth on brings back the {})", b.volume, b.faces, if k.inner { "hole" } else { "diameter" }, d(g.tip), k.kind_words());
    }
    let hole = if k.inner { format!(", outside {}", d(g.root + k.rim)) } else if k.bore > 0.0 { format!(", bore {}", short(k.bore)) } else { String::new() };
    let under = g.undercut.map_or(String::new(), |r| format!("; undercut: the foot is hollowed out up to the radius {} mm", short(tidy(r))));
    let ends = if k.endchamfer > 0.0 { format!(", ends chamfered {} mm at {} degrees", short(k.endchamfer), short(k.endangle)) } else { String::new() };
    format!("volume {:.3} mm3, {} faces; {}; diameters: pitch {}, tip {}, root {}{hole}; width {}{ends}; teeth thinner by {} mm for the backlash{under}", b.volume, b.faces, k.kind_words(), d(g.pitch), d(g.tip), d(g.root), short(k.width), short(0.5 * k.backlash))
}

/// a gear of a line: its numbers, its body, how it is turned and where it stands along X
pub(crate) type Placed = (Kept, Arc<Built>, f64, f64);

/// the gears of a complete line of the project, and what is to say of a pair
pub(crate) fn build_line(line: &str, quality: [f64; 2]) -> Result<(Vec<Placed>, String), String> {
    let t = pairs::tokens(line);
    if t[0] == MAKE.cmd {
        let k = PLAIN.with(&Ask::read(&MAKE, &pairs::parse(&MAKE, &t[1..])?, 0)?)?;
        let b = build(&k, quality)?;
        return Ok((vec![(k, b, 0.0, 0.0)], String::new()));
    }
    let p = pairs::parse(&PAIR, &t[1..])?;
    let [a, b] = [0, 1].map(|i| Ask::read(&PAIR, &p, i).and_then(|a| PLAIN.with(&a)));
    let (a, b) = (a?, b?);
    let (x, turn) = stand(&a, &b)?;
    let (ga, gb) = (build(&a, quality)?, build(&b, quality)?);
    Ok((vec![(a, ga, 0.0, 0.0), (b, gb, turn, x)], format!("; distance of the axes {} mm", short((x.abs() * num!(output.rounding.addons_build_line)).round() / num!(output.rounding.addons_build_line)))))
}

/// where the second gear of a pair stands along X, and how it is turned: a tooth of the first points to it, there it has a gap
fn stand(a: &Kept, b: &Kept) -> Result<(f64, f64), String> {
    let (s, t) = (a.tool(), b.tool());
    let far = kernel::axes_apart(&s, &t).filter(|d| *d > 0.0).ok_or_else(|| match b.inner {
        true => format!("gears: the ring ({} teeth) must have more teeth than the wheel in it ({})", b.teeth, a.teeth),
        false => String::from("gears: with these shifts there is no distance at which the two run: less negative shift"),
    })?;
    let gap = PI / b.teeth as f64;
    Ok(if b.inner { (-far, gap) } else { (far, PI + gap) })
}

/// how the teeth of a pair run through one pitch
fn mesh(a: &Kept, b: &Kept, positions: usize) -> Result<kernel::Running, String> {
    let (x, turn) = stand(a, b)?;
    Ok(kernel::running(&a.toothed()?, &b.toothed()?, x, [0.0, turn], positions))
}

/// how many teeth touch on average at once (involute; below 1 a pair does not run evenly), slanted teeth: their overlap besides
fn contact(a: &Kept, b: &Kept) -> Option<[f64; 2]> {
    let (ga, gb) = (a.toothed().ok()?, b.toothed().ok()?);
    let Flank::Involute { angle } = ga.teeth.flank else { return None };
    let far = stand(a, b).ok()?.0.abs();
    let (c, sign) = (angle.to_radians().cos(), if b.inner { -1.0 } else { 1.0 });
    let lead = (ga.base + sign * gb.base) / far;
    let line = far * (1.0 - lead * lead).max(0.0).sqrt();
    // along the line of contact, from the foot of the perpendicular of the first gear: from where the tip (or the end of the true flank) of the
    // second one reaches to where its own does
    let leg = |r: f64, base: f64| (r * r - base * base).max(0.0).sqrt();
    let ends = |tip: f64, foot: f64, base: f64| (leg(foot, base), leg(tip, base));
    let (from_a, to_a) = ends(ga.tip, ga.flank_from, ga.base);
    let (from_b, to_b) = ends(gb.tip, gb.flank_from, gb.base);
    let (lo, hi) = if b.inner { (from_a.max(to_b - line), to_a.min(from_b - line)) } else { (from_a.max(line - to_b), to_a.min(line - from_b)) };
    let pitch = PI * a.module_t() * c;
    let climb = a.width.min(b.width) * a.helix.to_radians().tan().abs() / (PI * a.module_t()) * if a.herringbone { 0.5 } else { 1.0 };
    Some([(hi - lo) / pitch, climb])
}

/// a complete line `gears.change`: the new numbers and body, and whether holes may reach into the teeth
pub(crate) fn changed_line(old: &Kept, line: &str, quality: [f64; 2]) -> Result<(Kept, Arc<Built>, bool), String> {
    let p = pairs::parse(&CHANGE_FORM, &pairs::tokens(line)[1..])?;
    let k = old.with(&Ask::read(&CHANGE_FORM, &p, 0)?)?;
    let b = build(&k, quality)?;
    Ok((k, b, p.one("misfit") == Some("cut")))
}

/// the refusal when later holes would lie in the new teeth
pub(crate) fn reaches(name: &str, b: &Built) -> String {
    format!("gears: what was made on {name} later (a hole, a pocket, a hub) would reach into the new teeth: they stand on a circle of {} mm (diameter). Nothing is changed. Other numbers, or say misfit cut: then the teeth are cut there (setting gears.misfit: refuse, resize, cut; resize changes a bore of the gear itself, not later holes)", short(tidy(2.0 * b.teeth.root)))
}

// ---------------------------------------------------------------- the commands

const OPERATIONS: &str = "\
gears.make    a gear, or a ring with teeth inside:  gears.make teeth 24 module 2 width 10 bore 8     gears.make teeth 40 module 2 width 10 inner
gears.pair    two gears that run in each other, at the right distance:  gears.pair teeth 20 35 module 2 width 10
gears.change  other numbers for a gear that is there, its teeth off or on:  gears.change row \"Gear.1\" teeth 30     gears.change row \"Gear.1\" teeth off
gears.list    the numbers of the gears:  gears.list
What is left out is taken from the settings (page Gears).";

const HELP: &str = "\
# gears
gears.make [teeth <n>] [module <mm>] [width <mm>] [profile involute|cycloid] [angle <deg>] [roll <modules>] [shift <modules>] [helix <deg>] [herringbone] [inner] [backlash <mm>] [bore <mm>] [rim <mm>] [endchamfer <mm>] [endangle <deg>] [addendum|dedendum|round <modules>] [tolerance <mm>] [name <text>]   a gear: an ordinary part, one solid on z = 0, its axis is +Z through the origin, a tooth points to +X
module: size of the teeth; the pitch circle (on which two gears roll on each other) has the diameter module x teeth. Two gears run together only with the same module, profile and angle (cycloid: the same roll)
profile: involute (the usual one, forgives a wrong distance of the axes) or cycloid (clocks; no sliding wear at the foot, wants the exact distance)
shift: the tool is set this many modules further out: few teeth get stronger feet, no undercut. helix: slant of the teeth in degrees, + like a right-hand screw; module and angle are then meant square to the tooth, the pitch circle grows by 1 / cos(helix). herringbone: two halves with opposite slant (no push along the axis)
inner: a ring with teeth inside; rim: the material behind them. bore: diameter of the hole in the middle
backlash: the play between two gears made with it; each has teeth thinner by half of it, measured along the pitch circle
endchamfer <mm> endangle <deg>: a cone takes the corners of the teeth off at both ends, this much at the tip, at this angle to the end face; endchamfer 0: none
addendum, dedendum: height of the teeth above and below the pitch circle, round: the round corner of the tool, all in modules (1, 1.25, 0.38)
gears.pair teeth <n1> <n2> ...   the same words; shift, bore and addendum take two numbers (first and second gear). The first stands at the origin, the second beside it on X, turned so that the teeth fit; inner: the second is a ring around the first. The pair is turned through one tooth pitch before it is made and refused when the teeth would foul. The two are free of each other afterwards
gears.change [row <gear>] ...   the same words: what is not named stays; place, name, colour, material and later steps (holes, pockets, fillets) stay. teeth off: the plain blank with the diameter of the tips; teeth on, or a number of teeth: the teeth again. misfit cut: later holes may cut into the teeth. Right click on the part: Change gear
gears.list [row <gear>]   the numbers of a gear, with the line that makes it
Later steps: everything inside the feet of the teeth (of a ring: outside) works as on a plain disc. Into straight teeth: as far as the kernel can; into slanted teeth: refused
";

fn word_refused(word: &str) -> String {
    match word {
        "gears" => format!("gears alone does nothing: name the operation.\n{OPERATIONS}"),
        _ => format!("{word} is not an operation of the gears add-on. The operations:\n{OPERATIONS}"),
    }
}

fn misfit_of(f: &Form, p: &Pairs) -> Result<Option<usize>, String> {
    p.one("misfit").map(|w| MISFITS.iter().position(|k| *k == w).ok_or_else(|| pairs::refuse(f, &format!("misfit is refuse, resize or cut, not {w}")))).transpose()
}

fn normalize(word: &str, args: &[String], c: &Ctx) -> Result<Norm, String> {
    let args = &spoken(args);
    match word {
        "gears.make" => {
            let p = pairs::parse(&MAKE, args)?;
            let mut o = Out::new();
            Ask::read(&MAKE, &p, 0)?.put(&mut o);
            if let Some(n) = p.get("name") {
                o.put("name", vec![format!("\"{}\"", n.join(" ").replace('"', ""))]);
                if p.has(EXACT) {
                    o.put(EXACT, vec![]);
                }
            }
            Ok(o.finish(MAKE.cmd, String::from(MAKE.cmd)))
        }
        "gears.pair" => {
            let p = pairs::parse(&PAIR, args)?;
            pairs::need(&PAIR, &p, "teeth", &mut Out::new())?;
            for i in 0..2 {
                Ask::read(&PAIR, &p, i)?;
            }
            let mut o = Out::new();
            for (n, v) in p.items {
                o.put(n, v);
            }
            Ok(o.finish(PAIR.cmd, String::from(PAIR.cmd)))
        }
        "gears.change" => {
            let p = pairs::parse(&CHANGE_FORM, args)?;
            let mut o = Out::new();
            let row = pairs::rows_sel(&CHANGE_FORM, &p, c, &mut o, false, true)?;
            let ask = Ask::read(&CHANGE_FORM, &p, 0)?;
            if ask == Ask::default() {
                return Err(pairs::refuse(&CHANGE_FORM, "nothing to change is named"));
            }
            ask.put(&mut o);
            if misfit_of(&CHANGE_FORM, &p)? == Some(2) {
                o.put("misfit", vec![String::from("cut")]);
            }
            Ok(o.finish(CHANGE_FORM.cmd, format!("{} {}", CHANGE_FORM.cmd, row[0])))
        }
        // `interface` takes it before a line comes here
        "gears.list" => Err(format!("{word} is no step of a project")),
        _ => Err(word_refused(word)),
    }
}

/// the gear the settings describe
fn from_settings(set: &Settings) -> Kept {
    let n = |k: &str| set.n(&format!("gears.{k}"));
    let module = n("module_mm");
    Kept {
        teeth: n("teeth") as usize,
        module,
        width: n("width_mm"),
        profile: PROFILES.iter().position(|p| *p == set.s("gears.profile").trim()).unwrap_or(0),
        angle: n("angle_deg"),
        roll: n("roll_modules"),
        backlash: n("backlash_mm"),
        rim: n("rim_modules") * module,
        addendum: n("addendum_modules"),
        dedendum: n("dedendum_modules"),
        round: n("round_modules"),
        endchamfer: n("endchamfer_modules") * module,
        endangle: n("endangle_deg"),
        tolerance: n("tolerance_mm"),
        ..PLAIN
    }
}

/// what the settings and the rules fill in and allow, for one gear. `old`: the gear that is changed
struct Filled {
    ask: Ask,
    kept: Kept,
    said: Vec<String>,
    warn: Vec<String>,
}

fn fill(set: &Settings, mut ask: Ask, old: Option<&Kept>, misfit: usize) -> Result<Filled, String> {
    let (mut said, mut warn) = (vec![], vec![]);
    if old.is_none() {
        let d = from_settings(set);
        if ask.teeth.is_none() {
            said.push(format!("teeth {}", d.teeth));
            ask.teeth = Some(d.teeth);
        }
        ask.profile = ask.profile.or(Some(d.profile));
        let module = ask.n[MODULE].unwrap_or(d.module);
        if ask.herringbone == Some(true) && ask.n[HELIX].is_none() {
            ask.n[HELIX] = Some(set.n("gears.helix_deg"));
            said.push(format!("helix {}", set.n("gears.helix_deg")));
        }
        let mut base = d.clone();
        (base.rim, base.endchamfer) = (tidy(d.rim / d.module * module), tidy(d.endchamfer / d.module * module));
        // not more than a fifth of the width by itself
        if ask.n[ENDCHAMFER].is_none() {
            let slope = ask.n[ENDANGLE].unwrap_or(d.endangle).to_radians().tan();
            base.endchamfer = tidy(base.endchamfer.min(0.2 * ask.n[WIDTH].unwrap_or(d.width) / slope));
        }
        let (ring, cycloid) = (ask.inner == Some(true), ask.profile == Some(1));
        for (k, v) in base.numbers().into_iter().enumerate() {
            let used = match k {
                ANGLE => !cycloid,
                ROLL => cycloid,
                RIM => ring,
                SHIFT | HELIX | BORE => false,
                _ => true,
            };
            if used && ask.n[k].is_none() {
                ask.n[k] = Some(*v);
                if matches!(k, MODULE | WIDTH | BACKLASH | ENDCHAMFER | RIM) {
                    said.push(format!("{} {}", NUMBERS[k].0, short(*v)));
                }
                // the teeth of a small ring are as high as the involute allows
                if k == ADDENDUM && ring && !cycloid {
                    if let Err(TeethFault::TipInsideBase { most }) = kernel::toothed(&PLAIN.with(&ask)?.tool()) {
                        let low = (most / module * 100.0).floor() / 100.0;
                        if low >= 0.3 {
                            ask.n[k] = Some(low);
                            said.push(format!("addendum {low}: as high as the teeth of this ring can be"));
                        }
                    }
                }
            }
        }
    }
    let mut kept = old.unwrap_or(&PLAIN).with(&ask)?;
    let g = kept.toothed()?;
    let m = kept.module;
    // material between bore and teeth
    let wall = set.n("gears.wall_least_modules");
    if !kept.inner && kept.bore > 0.0 && g.root - 0.5 * kept.bore < wall * m - num!(length.smallest_size.solids) {
        let most = ((2.0 * (g.root - wall * m)) * 100.0).floor() / 100.0;
        match misfit {
            1 if most > 0.0 => {
                said.push(format!("bore {most} instead of {}: the largest that leaves {} modules under the teeth", short(kept.bore), short(wall)));
                (kept.bore, ask.n[BORE]) = (most, Some(most));
            }
            2 => warn.push(format!("only {} mm of material between the bore and the feet of the teeth", short(tidy(g.root - 0.5 * kept.bore)))),
            _ => return Err(format!("gears: {MISFIT}: a bore of {} mm leaves only {} mm under the feet of the teeth (setting gears.wall_least_modules: {} modules). The largest here is {} mm. Setting gears.misfit says what happens then: refuse (now), resize (the bore gets that size), cut (as it is)", short(kept.bore), short(tidy((g.root - 0.5 * kept.bore).max(0.0))), short(wall), short(most.max(0.0)))),
        }
    }
    if let (Some(_), false) = (g.undercut, kept.inner) {
        // the shift that ends it: 1 - z sin^2 a / 2 for a tool that is straight down to one module (less what its round corner takes)
        let full = 0.5 * PI * kept.module_t() - 0.5 * kept.backlash;
        let (part, most) = ((1.0 - g.neck / full) * 100.0, set.n("gears.undercut_most_percent"));
        let sin = match g.teeth.flank {
            Flank::Involute { angle } => angle.to_radians().sin(),
            _ => 0.0,
        };
        let cure = kept.dedendum - g.round / m * (1.0 - sin) - 0.5 * g.pitch * 2.0 * sin * sin / m;
        let cure = (cure.max(0.0) * 100.0).ceil() / 100.0;
        let top = (kernel::largest_shift(&kept.tool(), set.n("gears.tip_least_modules") * m) / m * 100.0).floor() / 100.0;
        let cure = if cure <= top { format!("shift {cure} ends it") } else if top > kept.shift { format!("shift {top} makes it less (more would make the teeth pointed)") } else { String::from("more shift would make the teeth pointed, so more teeth or a larger angle") };
        let text = format!("undercut: {} teeth are so few that the tool hollows out their feet, they are {:.0} % thinner than the teeth at the pitch circle; {cure}", kept.teeth, part);
        if part > most {
            return Err(format!("gears: {text}. More than {} % is refused (setting gears.undercut_most_percent)", short(most)));
        }
        if part > 0.5 {
            warn.push(text);
        }
    }
    let least = set.n("gears.tip_least_modules");
    if g.tip_width < least * m {
        let most = kernel::largest_shift(&kept.tool(), least * m) / m;
        let shift = if kept.shift > 0.0 { format!("shift {} at most, or ", (most * 100.0).floor() / 100.0) } else { String::new() };
        return Err(format!("gears: the teeth are nearly pointed: {} mm wide at the tip, the least is {} modules (setting gears.tip_least_modules). Try {shift}a smaller addendum", short(tidy(g.tip_width)), short(least)));
    }
    if g.tip_width < 0.2 * m {
        warn.push(format!("the teeth are only {} mm wide at their tips", short(tidy(g.tip_width))));
    }
    Ok(Filled { ask, kept, said, warn })
}

/// the word by which the window knows a refusal it can ask about
const MISFIT: &str = "misfit";

fn misfit_setting(set: &Settings) -> usize {
    MISFITS.iter().position(|k| *k == set.s("gears.misfit").trim()).unwrap_or(0)
}

/// a line with everything the settings know written out, what was filled in, and warnings
fn written(app: &App, cmd: &str) -> Option<Result<Full, String>> {
    let t = pairs::tokens(cmd);
    let f = [&MAKE, &CHANGE_FORM, &PAIR].into_iter().find(|f| t.first().is_some_and(|w| w == f.cmd))?;
    // a line of a project file is complete (the log writes every number, the tolerance too): it is taken as it is, whatever the settings
    // say now. A short line, of an example written by hand, is filled like a typed one
    if app.project.replaying && (f.cmd == CHANGE_FORM.cmd || t.iter().any(|w| w == "tolerance")) {
        return None;
    }
    Some(pairs::parse(f, &spoken(&t[1..])).and_then(|p| if f.cmd == PAIR.cmd { written_pair(app, &p) } else { written_one(app, f, &p) }))
}

fn full(o: Out, cmd: &str, said: Vec<String>, warn: Vec<String>) -> Full {
    Full { line: o.finish(cmd, String::new()).canon, said, warning: (!warn.is_empty()).then(|| warn.join("; ")), became: None }
}

fn written_one(app: &App, f: &Form, p: &Pairs) -> Result<Full, String> {
    let ask = Ask::read(f, p, 0)?;
    let misfit = misfit_of(f, p)?.unwrap_or_else(|| misfit_setting(&app.set));
    let mut o = Out::new();
    if let Some(r) = p.get("row") {
        o.put("row", r.clone());
    }
    let label = p.get("row").map(|r| r.join(" ").replace('"', "")).or_else(|| app.selected_labels().first().cloned());
    let old = label.and_then(|l| app.project.find(&l).ok()).and_then(|i| kept_at(&app.project, i)).cloned();
    if f.cmd == CHANGE_FORM.cmd && old.is_none() {
        // no such row, or no gear: the project says it
        ask.put(&mut o);
        return Ok(full(o, f.cmd, vec![], vec![]));
    }
    let old = old.filter(|_| f.cmd == CHANGE_FORM.cmd);
    let done = fill(&app.set, ask, old.as_deref(), misfit)?;
    done.ask.put(&mut o);
    if old.is_some() && misfit == 2 {
        o.put("misfit", vec![String::from("cut")]);
    }
    for n in ["name", EXACT] {
        if let Some(v) = p.get(n) {
            o.put(if n == "name" { "name" } else { EXACT }, v.clone());
        }
    }
    Ok(full(o, f.cmd, done.said, done.warn))
}

fn written_pair(app: &App, p: &Pairs) -> Result<Full, String> {
    let misfit = misfit_setting(&app.set);
    pairs::need(&PAIR, p, "teeth", &mut Out::new())?;
    let ring = on_off(&PAIR, p, "inner")? == Some(true);
    let (a, mut b) = (fill(&app.set, Ask::read(&PAIR, p, 0)?, None, misfit)?, fill(&app.set, Ask::read(&PAIR, p, 1)?, None, misfit)?);
    // the second got its own slant from the settings: turn it round
    if !ring && a.kept.helix == b.kept.helix && a.kept.helix != 0.0 {
        b.kept.helix = -a.kept.helix;
    }
    let positions = (app.set.n("gears.mesh_positions") as usize).clamp(20, 2000);
    let worst = -3.0 * a.kept.tolerance.max(b.kept.tolerance);
    let mut run = mesh(&a.kept, &b.kept, positions)?;
    // between the flanks lies half the play on each side, square to them; less than that: a tip comes near a foot
    let flank = |k: &Kept| 0.5 * k.backlash * if k.profile == 0 { k.angle.to_radians().cos() } else { 1.0 };
    let want = (0.9 * flank(&a.kept)).max(0.0) + worst;
    // the tips of a ring dig into the feet of a wheel nearly as large: lower ones, when no height was asked for
    if ring && !p.has("addendum") && run.gap < want {
        let was = b.kept.addendum;
        for low in (6..20).rev().map(|i| i as f64 * 0.05).filter(|x| *x < was) {
            let k = Kept { addendum: tidy(low), ..b.kept.clone() };
            if let Ok(r) = mesh(&a.kept, &k, positions) {
                if r.gap >= want {
                    b.said.push(format!("addendum of the ring {}: higher teeth would come too near to the feet of the wheel", short(k.addendum)));
                    (b.kept, run) = (k, r);
                    break;
                }
            }
        }
    }
    if run.gap < worst {
        let why = if ring { "the tips of one dig into the feet of the other. A ring with more teeth, a lower addendum (two numbers: wheel and ring), or a larger angle" } else { "a tip digs into the foot of the other gear. A lower addendum, a larger dedendum, or more teeth" };
        return Err(format!("gears: the teeth would foul: turned through one tooth pitch the two run {:.3} mm into each other; {why}", -run.gap));
    }
    let mut said = a.said;
    said.extend(b.said.into_iter().filter(|s| !said.contains(s)).collect::<Vec<_>>());
    said.push(format!("checked in {positions} positions over one tooth pitch: smallest gap {:.3} mm, no overlap", run.gap.max(0.0)));
    let mut warn: Vec<String> = a.warn.iter().map(|w| format!("first gear: {w}")).chain(b.warn.iter().map(|w| format!("second gear: {w}"))).collect();
    if run.gap < 0.6 * want {
        warn.push(format!("a tip comes as near as {:.3} mm to a foot: less than the play between the flanks. A lower addendum", run.gap.max(0.0)));
    }
    if let Some([along, climb]) = contact(&a.kept, &b.kept) {
        said.push(format!("teeth in contact {along:.2}{}", if climb > 0.0 { format!(" + {climb:.2} by the slant") } else { String::new() }));
        if along + climb < 1.1 {
            warn.push(format!("only {:.2} teeth are in contact on average: below 1 the pair does not run evenly; more teeth or a higher addendum", along + climb));
        }
    }
    let mut o = Out::new();
    let (x, y) = (&a.kept, &b.kept);
    let one = |v: f64| vec![format!("{v}")];
    let two = |v: f64, w: f64| if v == w { vec![format!("{v}")] } else { vec![format!("{v}"), format!("{w}")] };
    o.put("teeth", vec![x.teeth.to_string(), y.teeth.to_string()]);
    o.put("module", one(x.module));
    o.put("width", one(x.width));
    o.put("profile", vec![PROFILES[x.profile].to_string()]);
    if x.profile == 0 { o.put("angle", one(x.angle)) } else { o.put("roll", one(x.roll)) }
    if x.shift != 0.0 || y.shift != 0.0 {
        o.put("shift", vec![format!("{}", x.shift), format!("{}", y.shift)]);
    }
    if x.helix != 0.0 {
        o.put("helix", one(x.helix));
    }
    o.put("backlash", one(x.backlash));
    if x.bore > 0.0 || y.bore > 0.0 {
        o.put("bore", if ring { one(x.bore) } else { two(x.bore, y.bore) });
    }
    if ring {
        o.put("rim", one(y.rim));
    }
    o.put("addendum", two(x.addendum, y.addendum));
    for (n, v) in [("dedendum", x.dedendum), ("round", x.round), ("endchamfer", x.endchamfer), ("endangle", x.endangle), ("tolerance", x.tolerance)] {
        o.put(n, one(v));
    }
    for (n, v) in [("herringbone", x.herringbone), ("inner", ring)] {
        if v {
            o.put(n, vec![String::from("on")]);
        }
    }
    Ok(full(o, PAIR.cmd, said, warn))
}

pub(crate) fn kept_at(p: &Project, i: usize) -> Option<&Arc<Kept>> {
    match &p.nodes.get(p.owner(i))?.kind {
        Kind::Part(d) => d.gear.as_ref(),
        _ => None,
    }
}

fn list(app: &App, args: &[String]) -> Result<String, String> {
    let p = pairs::parse(&LIST, args)?;
    let rows: Vec<usize> = match p.get("row") {
        Some(r) => vec![app.project.find(&r.join(" ").replace('"', ""))?],
        None => (0..app.project.nodes.len()).filter(|&i| matches!(&app.project.nodes[i].kind, Kind::Part(d) if d.gear.is_some())).collect(),
    };
    if rows.is_empty() {
        return Ok(String::from("no gears in this project (gears.make makes one, gears.pair two)"));
    }
    let line = |i: usize| -> Result<String, String> {
        let name = &app.project.nodes[i].name;
        let k = kept_at(&app.project, i).ok_or(format!("{name} is no gear"))?;
        Ok(format!("{name}: {}\n  {}", says(k, &*build(k, app.project.quality)?), k.line()))
    };
    Ok(rows.into_iter().map(line).collect::<Result<Vec<_>, _>>()?.join("\n"))
}

fn interface(app: &mut App, word: &str, rest: &str) -> Option<bool> {
    if word != "gears.list" {
        return None;
    }
    let done = list(app, &pairs::tokens(rest));
    let ok = done.is_ok();
    app.note = done.unwrap_or_else(|e| format!("! {e}"));
    Some(ok)
}

// ---------------------------------------------------------------- the add-on

pub(crate) static ADDON: Addon = Addon {
    name: "gears",
    title: "gears",
    about: "gears and rings: straight, helical, herringbone; the tooth form stays a number of the part",
    switch: ("addons.gears", "on", "the add-on for gears: on or off (off: no button, settings page or menu line of it, its typed commands are refused; projects that hold gears still open). Command: set addons.gears off"),
    settings: &[
        ("gears.teeth", "20", "teeth of a gear whose command names none"),
        ("gears.module_mm", "2", "its module: size of the teeth, diameter of the pitch circle / number of teeth"),
        ("gears.width_mm", "10", "its width along the axis"),
        ("gears.profile", "involute", "form of the teeth: involute or cycloid"),
        ("gears.angle_deg", "20", "pressure angle of involute teeth: how much their sides lean. 25 makes stronger feet, 14.5 is an old standard"),
        ("gears.roll_modules", "3", "cycloid teeth: radius of the rolling circle in modules. 3 suits all gears from 12 teeth on; gears of one pair need the same"),
        ("gears.helix_deg", "25", "slant of a herringbone gear when none is said"),
        ("gears.backlash_mm", "0.1", "play between two gears; each has teeth thinner by half of it. Printed gears want 0.1 to 0.3, 0 = none"),
        ("gears.rim_modules", "2.5", "a ring: material behind the feet of its teeth, in modules"),
        ("gears.addendum_modules", "1", "height of the teeth above the pitch circle, in modules"),
        ("gears.dedendum_modules", "1.25", "their depth below it"),
        ("gears.round_modules", "0.38", "the round corner of the tool: it makes the feet of the teeth round"),
        ("gears.endchamfer_modules", "0.25", "chamfer at both ends of the teeth, in modules, taken off the tips (never more than a fifth of the width by itself); 0 = none"),
        ("gears.endangle_deg", "45", "angle between this chamfer and the end face"),
        ("gears.tolerance_mm", "0.001", "the largest distance of the arcs of a tooth from the true curve"),
        ("gears.undercut_most_percent", "30", "few teeth have hollowed feet (undercut): the necks of the teeth get thinner than the teeth are at the pitch circle; thinner by more than this many percent is refused (20 degrees, no shift: 8 teeth 18 %, 6 teeth 33 %)"),
        ("gears.tip_least_modules", "0.04", "teeth narrower than this at their tips are refused as pointed"),
        ("gears.wall_least_modules", "1", "the least material between the bore and the feet of the teeth, in modules"),
        ("gears.misfit", "refuse", "what happens when bore or later holes and the teeth are in each other's way: refuse; resize (the bore gets the largest size that fits); cut (as it is: a thin wall, later holes cut into the teeth). The panel asks and keeps the answer here"),
        ("gears.mesh_positions", "24", "gears.pair: in how many positions over one tooth pitch the two are checked (20 at least)"),
        ("windows.gears_misfit", "", ""),
    ],
    settings_page: Some("Gears"),
    operations: OPERATIONS,
    help: HELP,
    normalize: &normalize,
    form: |cmd| (cmd == MAKE.cmd).then_some(&MAKE),
    written,
    interface,
    pick: panel::pick,
    menu: &[CHANGE],
    register: &|r: &mut Registry| {
        r.add(Action::new("gears.panel", "Gear", "std.gear", KEY, "a gear or a ring with teeth inside, or a pair that runs together: straight, helical or herringbone; the tooth form can be changed or taken off at any time").lit(|a: &App| a.gearing().is_some()));
        crate::forms_core::register_of(r, "gears");
        r.place("Structure", "New", "gears.panel");
    },
    place: &|set| Place { tab: if set == "direct" { "Applications" } else { "Structure" }, after: &[] },
    rows: &|set| {
        if set != "direct" {
            return crate::ribbon::registry().addon_entries("gears");
        }
        let mut v = vec![];
        crate::ribbon_direct::ui_as(&mut v, "Applications", "Gears", "gears.panel", "Gear", Size::Large);
        v
    },
    sample: &["gears.make teeth 12 module 1 width 3"],
    ..Addon::NONE
};

#[cfg(test)]
mod tests;

// a gear's numbers in a full project file (.cdg)
inner_fields!(Kept { teeth, module, width, profile, angle, roll, shift, helix, herringbone, inner, backlash, bore, rim, addendum, dedendum, round, endchamfer, endangle, tolerance, off });
