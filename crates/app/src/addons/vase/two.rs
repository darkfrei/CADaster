// A VASE OF TWO SPIRALS (0.0.99): the same section and profile pulled up twice, `twist` the one way and `counter` the other way, and both
// united into one body: one row, one command. `counter` is an angle, a ratio of the two angles (golden: 1.618..) or a list by heights.
//   Counter      what the line says of it, and what the part keeps (Kept::counter)
//   halves       the two vases it is made of, each with numbers of its own
//   build        the union (kernel::combine_crossing_unless), with a wall less the union of the two hollows; where it is refused a PAIR: both
//                bodies in one part, and Kept::apart says why
//   sketched     the two as coarse nets through each other, in some milliseconds: from outside that is the look of the union
//   Work         the exact body made in a thread behind the panel; when it is dropped the thread is told to stop
use super::{Built, Kept};
use crate::built_with::With;
use crate::doc::short;
use crate::model::Part;
use crate::stepin::ReadPart;
use cadaster_kernel as kernel;
use kernel::{Body, Refusal, VaseLean};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// the turn of the second spiral, always the other way than the first
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Counter {
    /// at every height the angle of the first divided by this, as it was typed: golden, 3/2, 1.5
    Ratio(String),
    /// [height, degrees the other way]
    Law(Vec<[f64; 2]>),
}

/// what a line says of the second spiral
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CounterAsk {
    /// none: a vase of one spiral
    Off,
    /// (empty: the ratio of the settings)
    Ratio(String),
    /// an even turn, degrees the other way
    Turn(f64),
    At(Vec<[f64; 2]>),
}

/// the ratio that has a name everywhere: (1 + sqrt 5) / 2
pub(crate) const GOLDEN: &str = "golden";

/// the number a ratio stands for: golden, a number, or a fraction 3/2
pub(crate) fn ratio(word: &str) -> Option<f64> {
    let n = |s: &str| s.trim().replace(',', ".").parse::<f64>().ok();
    let v = match word.split_once('/') {
        _ if word == GOLDEN => Some(0.5 * (1.0 + 5f64.sqrt())),
        Some((a, b)) => Some(n(a)? / n(b)?),
        None => n(word),
    };
    v.filter(|v| v.is_finite() && *v > 0.0)
}

/// the ready ratios of the setting vase.counter_ratios: name and ratio; `steep=2.5` gives a number a name
pub(crate) fn ready(list: &str) -> Vec<(String, String)> {
    list.split(',').map(str::trim).filter(|w| !w.is_empty()).filter_map(|w| {
        let (name, value) = w.split_once('=').map_or((w, w), |(a, b)| (a.trim(), b.trim()));
        ratio(value).map(|_| (name.to_string(), value.to_string()))
    }).collect()
}

impl CounterAsk {
    /// the words behind `counter`; Err: what they should be
    pub(crate) fn read(v: &[&str]) -> Result<CounterAsk, String> {
        match v {
            ["off"] => Ok(CounterAsk::Off),
            ["ratio"] => Ok(CounterAsk::Ratio(String::new())),
            // (a name of the setting vase.counter_ratios is written out before the line comes to the project)
            ["ratio", w] => Ok(CounterAsk::Ratio(w.to_string())),
            [w] => match w.replace(',', ".").parse::<f64>() {
                Ok(t) if t.is_finite() && t >= 0.0 => Ok(CounterAsk::Turn(t)),
                Ok(t) if t.is_finite() => Err(format!("counter is an angle the OTHER way than twist, 0 or more, not {w}")),
                _ => Err(format!("counter is an angle, ratio <number|{GOLDEN}|3/2> or off, not {w}")),
            },
            _ => Err(format!("counter is an angle, ratio <number|{GOLDEN}|3/2> or off, not {}", v.join(" "))),
        }
    }

    /// name and values in the line
    pub(crate) fn words(&self) -> (&'static str, Vec<String>) {
        match self {
            CounterAsk::Off => ("counter", vec![String::from("off")]),
            CounterAsk::Ratio(w) => ("counter", vec![String::from("ratio"), if w.is_empty() { String::from(GOLDEN) } else { w.clone() }]),
            CounterAsk::Turn(t) => ("counter", vec![format!("{t}")]),
            CounterAsk::At(p) => ("counter_at", p.iter().flatten().map(|x| format!("{x}")).collect()),
        }
    }

    /// what a vase of this height keeps of it
    pub(crate) fn kept(&self, height: f64) -> Result<Option<Counter>, String> {
        Ok(match self {
            CounterAsk::Off => None,
            CounterAsk::Ratio(w) => {
                let w = if w.is_empty() { GOLDEN } else { w.as_str() };
                ratio(w).ok_or(format!("vase: {w} is no ratio: a number above 0, a fraction such as 3/2, {GOLDEN}, or a name of the setting vase.counter_ratios"))?;
                Some(Counter::Ratio(w.to_string()))
            }
            CounterAsk::Turn(t) => Some(Counter::Law(vec![[0.0, 0.0], [height, *t]])),
            CounterAsk::At(p) => Some(Counter::Law(p.clone())),
        })
    }
}

impl Counter {
    pub(crate) fn ask(&self, height: f64) -> CounterAsk {
        match self {
            Counter::Ratio(w) => CounterAsk::Ratio(w.clone()),
            Counter::Law(p) => match &p[..] {
                [a, b] if a[1] == 0.0 && b[0] == height => CounterAsk::Turn(b[1]),
                _ => CounterAsk::At(p.clone()),
            },
        }
    }
}

// ---------------------------------------------------------------- the two halves

impl Kept {
    /// the twist of the second spiral, as `twist` is written: [height, degrees], + counter-clockwise
    pub(crate) fn other_way(&self) -> Option<Vec<[f64; 2]>> {
        Some(match self.counter.as_ref()? {
            Counter::Ratio(w) => {
                let r = ratio(w).unwrap_or(1.0);
                self.twist.iter().map(|p| [p[0], -p[1] / r]).collect()
            }
            Counter::Law(p) => {
                // the first turns clockwise when its last angle that is not 0 is negative
                let way = self.twist.iter().rev().find(|p| p[1] != 0.0).map_or(1.0, |p| p[1].signum());
                p.iter().map(|p| [p[0], -way * p[1]]).collect()
            }
        })
    }

    /// the two vases it is made of, each of one spiral
    pub(crate) fn halves(&self) -> Option<[Kept; 2]> {
        let other = self.other_way()?;
        // (an arc that is parted at the peak of a lobe is a corner just where the two walls are tangent: the joint goes)
        let drawn = self.drawn.as_ref().map(kernel::without_splits);
        let of = |twist: Vec<[f64; 2]>| Kept { twist: if twist.iter().all(|p| p[1] == 0.0) { vec![] } else { twist }, counter: None, apart: None, blend: 0.0, rings: false, band: 0.0, left: vec![], drawn: drawn.clone(), ..self.clone() };
        Some([of(self.twist.clone()), of(other)])
    }

    /// can there be two spirals of these numbers
    pub(crate) fn counter_fits(&self) -> Result<(), String> {
        let Some([a, b]) = self.halves() else {
            return if self.blend > 0.0 { Err(String::from("vase: counter_round rounds the creases in which TWO spirals meet, and this vase has one: twist 60 counter 60 counter_round 3")) } else { Ok(()) };
        };
        if a.twist.is_empty() && b.twist.is_empty() {
            return Err(String::from("vase: two spirals need a twist: twist 60 counter 37, or twist 60 counter ratio golden. counter off: a vase of one"));
        }
        let round = match (self.kind, &a.drawn) {
            (3, _) => true,
            (4, Some(kernel::Outline::Circle { center, .. })) => center[0].hypot(center[1]) <= num!(length.lies_on.sheet_app),
            _ => false,
        };
        if round {
            return Err(String::from("vase: a circle about the axis turns into itself, two spirals of it are one and the same vase: counter off, or another section"));
        }
        Ok(())
    }

    /// ", two spirals: 60 deg and 37.082 deg the other way (ratio golden)"
    pub(crate) fn counter_words(&self) -> String {
        let (Some(c), Some(other)) = (&self.counter, self.other_way()) else { return String::new() };
        let end = |p: &[[f64; 2]]| p.last().map_or(0.0, |p| p[1].abs());
        let of = match c {
            Counter::Ratio(w) => format!(" (ratio {w})"),
            Counter::Law(p) if p.len() > 2 || p[0][1] != 0.0 => String::from(" (counter_at)"),
            Counter::Law(_) => String::new(),
        };
        let round = if self.blend > 0.0 { format!(", {}creases rounded, radius {}", if self.rings { "level " } else { "" }, short(self.blend)) } else { String::new() };
        format!(", two spirals: {} deg and {} deg the other way{of}{round}", short(super::tidy(end(&self.twist))), short(super::tidy(end(&other))))
    }

    /// is there a crease to round: the level ones alone may be none, then the two are united as they are
    fn softens(&self) -> bool {
        self.blend > 0.0 && (!self.rings || self.rings().is_some_and(|r| self.staying(&r.heights).len() < r.heights.len()))
    }

    /// the rings that keep their crease, by their places in the list of heights
    fn staying(&self, heights: &[f64]) -> Vec<usize> {
        let near = |z: f64| (0..heights.len()).min_by(|&i, &j| (heights[i] - z).abs().total_cmp(&(heights[j] - z).abs()));
        let mut v: Vec<usize> = self.left.iter().filter_map(|z| near(*z)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// where the sections of the two lie on each other
    pub(crate) fn rings(&self) -> Option<kernel::Rings> {
        let [a, b] = self.halves()?;
        kernel::two_spirals_rings(&a.outline().ok()?, &a.laws(), &b.laws()).ok()
    }

    /// ", they lie on each other at z = 100 (a level crease)", for the line of a part
    pub(crate) fn ring_note(&self) -> String {
        let Some(r) = self.rings().filter(|r| !r.heights.is_empty() && self.apart.is_none()) else { return String::new() };
        let at = r.heights.iter().map(|z| short(super::tidy(*z))).collect::<Vec<_>>().join(", ");
        format!(", they lie on each other at z = {at} ({})", if self.blend > 0.0 && self.left.is_empty() { "rounded" } else if self.blend > 0.0 { "rounded but where counter_left says" } else { "a level crease all round" })
    }

    /// "the two spirals lie on each other at z = 100: a level crease all round; none up to a twist of 60 and 60"
    pub(crate) fn ring_words(&self, bands: &[[f64; 2]]) -> String {
        let (Some(r), Some(other)) = (self.rings(), self.other_way()) else { return String::new() };
        let at = r.heights.iter().map(|z| short(super::tidy(*z))).collect::<Vec<_>>().join(", ");
        // a section without equal parts lies on itself after a whole turn only
        let parts = if r.parts == 1 { String::from(" (this section has no equal parts: it lies on itself only after a whole turn of 360 deg)") } else { String::new() };
        let end = |p: &[[f64; 2]]| short(super::tidy(p.iter().map(|p| p[1].abs()).fold(0.0, f64::max) * r.most));
        let most = if r.most.is_finite() { format!("none up to a twist of {} and {}{parts}", end(&self.twist), end(&other)) } else { String::from("they turn the same way together") };
        let mm = |z: f64| short((z * 10.0).round() / 10.0);
        let stay = self.staying(&r.heights).iter().map(|&i| short(super::tidy(r.heights[i]))).collect::<Vec<_>>().join(", ");
        let stay = if stay.is_empty() || !self.rings { String::new() } else { format!("; the level crease at z = {stay} stays (counter_left)") };
        let one = bands.len() == 1;
        let bands = bands.iter().map(|b| format!("between z {} and z {}", mm(b[0]), mm(b[1]))).collect::<Vec<_>>().join(", ");
        match (r.heights.len(), self.blend > 0.0) {
            (0, true) if self.rings => format!("the two spirals lie on each other at no height inside: no level crease that counter_round could round ({most}); counter_round {} all rounds the upright seams", short(self.blend)),
            (n, true) if self.rings && !bands.is_empty() => format!("the two spirals lie on each other at z = {at}: {} rounded {bands}, the upright seams stay sharp outside{stay}", if n == 1 { "that ring is" } else if stay.is_empty() { "these rings are" } else if one { "the other one is" } else { "the others are" }),
            (0, _) => format!("the two spirals lie on each other at no height inside: no level crease ({most})"),
            (_, true) => format!("the two spirals lie on each other at z = {at}: that ring is rounded too"),
            (1, _) => format!("the two spirals lie on each other at z = {at}: a level crease all round; {most}; counter_round 3 rounds it"),
            _ => format!("the two spirals lie on each other at z = {at}: a level crease all round at each; {most}; counter_round 3 rounds them"),
        }
    }

    /// the largest lean of the outside of the two united, by the formula; false: a place below it, what is steeper lies inside the other spiral or
    /// between the places looked at
    pub(crate) fn lean_of_two(&self) -> Result<(VaseLean, bool), String> {
        let Some([a, b]) = self.halves() else { return Ok((self.lean()?, true)) };
        let o = a.outline().map_err(|e| self.refusal(&e))?;
        let solid = |k: &Kept| kernel::Vase { wall: None, ..k.laws() };
        kernel::two_spirals_lean(&o, &solid(&a), &solid(&b)).map_err(|e| self.refusal(&e))
    }
}

// ---------------------------------------------------------------- the body

/// how the largest lean was found
pub(crate) const BY_FORMULAS: &str = "by the formulas of both spirals: the steepest place lies on the outside";
pub(crate) const BY_TRIANGLES: &str = "by the triangles of the united body: the steepest place of the formulas lies inside it";
pub(crate) const BY_ROUNDED: &str = "by the triangles of the rounded body";
pub(crate) const OF_THE_PAIR: &str = "by the formulas: the steeper of the two bodies";

/// what the last ones came to, refusals too: an undo runs all lines again and a union takes seconds to minutes
type Answer = Result<Arc<Built>, String>;
static ANSWERS: Mutex<Vec<(String, Answer)>> = Mutex::new(Vec::new());
const REMEMBERED: usize = 16;

fn key(k: &Kept, quality: [f64; 2]) -> String {
    format!("{:?} {quality:?} {:?}", Kept { apart: None, ..k.clone() }, crate::built_with::script())
}

fn known(key: &str) -> Option<Answer> {
    let mut all = ANSWERS.lock().unwrap_or_else(|e| e.into_inner());
    let i = all.iter().position(|a| a.0 == key)?;
    let a = all.remove(i);
    all.push(a.clone());
    Some(a.1)
}

/// the body of two spirals, or why there is none
pub(crate) fn build(k: &Kept, quality: [f64; 2]) -> Answer {
    build_unless(k, quality, &|| false).unwrap_or_else(|| Err(String::from("vase: stopped")))
}

/// the same, told to stop by `halt`: then None. Asked with the numbers of the script that counts in this thread
pub(crate) fn build_unless(k: &Kept, quality: [f64; 2], halt: &dyn Fn() -> bool) -> Option<Answer> {
    let key = key(k, quality);
    if let Some(a) = known(&key) {
        return Some(a);
    }
    let made = match made(k, quality, halt) {
        Err(No::Stopped) => return None,
        Err(No::Why(why)) => Err(why),
        Ok(b) => Ok(Arc::new(b)),
    };
    let mut all = ANSWERS.lock().unwrap_or_else(|e| e.into_inner());
    all.push((key, made.clone()));
    let over = all.len().saturating_sub(REMEMBERED);
    all.drain(..over);
    Some(made)
}

enum No {
    Stopped,
    Why(String),
}

fn made(k: &Kept, quality: [f64; 2], halt: &dyn Fn() -> bool) -> Result<Built, No> {
    let why = |e: kernel::VaseRefusal| No::Why(k.refusal(&e));
    k.counter_fits().map_err(No::Why)?;
    let halves = k.halves().ok_or_else(|| No::Why(String::from("vase: it has one spiral")))?;
    if k.softens() {
        return rounded(k, &halves, quality).map_err(No::Why);
    }
    let solid = halves.clone().map(|h| Kept { wall: 0.0, floor: 0.0, ..h });
    let mut both = vec![];
    for h in &solid {
        both.push(kernel::vase(&h.outline().map_err(why)?, &h.laws()).map_err(why)?);
    }
    // (a wall that does not fit is refused before anything is united)
    let mut hollows = vec![];
    if k.wall > 0.0 {
        for h in &halves {
            hollows.push(kernel::vase_hollow(&h.outline().map_err(why)?, &h.laws()).map_err(why)?);
        }
    }
    let foot = k.foot();
    let [narrow, wide] = both[0].scale.map(|s| [s[0], s[1] * foot]);
    let pair = |a: &Body, b: &Body| crate::combining::united_spirals(a, b, halt);
    let united = match pair(&both[0].body, &both[1].body) {
        None => return Err(No::Stopped),
        Some(Err(e)) => Err(e),
        Some(Ok(outside)) if hollows.is_empty() => Ok((outside.clone(), outside)),
        Some(Ok(outside)) => match pair(&hollows[0], &hollows[1]) {
            None => return Err(No::Stopped),
            Some(Err(e)) => Err(format!("the hollows inside: {e}")),
            Some(Ok(hollow)) => kernel::hollowed(&outside, &hollow, k.height).map(|b| (b, outside)).map_err(|s| s.text),
        },
    };
    let uncertainty = k.tolerance.max(num!(iterate.integral.addons_made));
    let (by_formula, exact) = k.lean_of_two().map_err(No::Why)?;
    match united {
        Ok((body, outside)) => {
            let volume = body.volume_measured().map_err(|_| No::Why(String::from("vase: the united body cannot be measured")))?.value;
            let (lean, lean_by) = if exact { (by_formula, BY_FORMULAS) } else { (by_triangles(&outside, false).unwrap_or(by_formula), BY_TRIANGLES) };
            let faces = body.faces.len();
            if halt() {
                return Err(No::Stopped);
            }
            Ok(Built { read: ReadPart::made("vase", body, volume, uncertainty, quality), formula: volume, volume, faces, lean, narrow, wide, apart: None, lean_by, filled: 0.0, bands: vec![] })
        }
        Err(e) if !k.pair => Err(No::Why(format!("vase: the two spirals do not unite: {e}. A little more or less twist, another ratio or a section without corners at its peaks often does; if_refused pair makes two bodies in one model instead"))),
        Err(e) => {
            // both bodies in one: two shells that run through each other, written to files as two solids
            let mut bodies = vec![];
            for h in &halves {
                bodies.push(kernel::vase(&h.outline().map_err(why)?, &h.laws()).map_err(why)?);
            }
            let volume = bodies.iter().map(|b| b.volume + b.volume_gap).sum();
            let mut body = bodies[0].body.clone();
            crate::model::put_beside(&mut body, &bodies[1].body);
            let faces = body.faces.len();
            let lean = steeper(&halves).map_err(No::Why)?;
            Ok(Built { read: ReadPart::made("vase", body, volume, uncertainty, quality), formula: volume, volume, faces, lean, narrow, wide, apart: Some(e), lean_by: OF_THE_PAIR, filled: 0.0, bands: vec![] })
        }
    }
}

/// the two with their creases rounded: nothing is united, one wall is made from both sections at once (kernel vase_blend.rs)
fn rounded(k: &Kept, halves: &[Kept; 2], quality: [f64; 2]) -> Result<Built, String> {
    let o = halves[0].outline().map_err(|e| k.refusal(&e))?;
    let [one, two] = [halves[0].laws(), halves[1].laws()];
    let made = match k.rings {
        true => kernel::vase_ringed(&o, &one, &two, k.blend, (k.band > 0.0).then_some(k.band), &k.left, num!(iterate.residual.addons_rings).max(k.tolerance)),
        false => kernel::vase_blended(&o, &one, &two, k.blend, num!(iterate.residual.addons_blend).max(k.tolerance)),
    };
    let b = made.map_err(|e| match e.why {
        Refusal::RoundTooLarge => String::from("vase: counter_round needs a section without sharp corners: this one has one. Round it (round 3, or an arc in the sketch), or counter_round 0"),
        Refusal::SelfOverlap => String::from("vase: counter_round blends the two spirals by their radius at every angle, and a ray from the axis meets this section twice: a section that is open to the axis all round, or counter_round 0"),
        Refusal::Empty => String::from("vase: counter_round finds no crease: the two spirals lie on each other all the way up"),
        Refusal::Pieces => format!("vase: counter_round .. rings follows the seams from foot to top, and in this section seams of the two spirals begin or end at the height {} mm: counter_round {} all rounds all creases, counter_round 0 none", short(super::tidy(e.z.unwrap_or(0.0))), short(k.blend)),
        Refusal::LawTooFast => String::from("vase: the rounded wall changes too fast to be drawn: a larger counter_round, or less twist"),
        _ => k.refusal(&e),
    })?;
    let lean = by_triangles(&b.body, k.wall > 0.0).ok_or("vase: the rounded body has no wall")?;
    let faces = b.body.faces.len();
    let uncertainty = k.tolerance.max(num!(iterate.integral.addons_made));
    Ok(Built { read: ReadPart::made("vase", b.body, b.volume, uncertainty, quality), formula: b.volume, volume: b.volume, faces, lean, narrow: b.narrow, wide: b.wide, apart: None, lean_by: BY_ROUNDED, filled: b.filled, bands: b.bands })
}

fn steeper(halves: &[Kept; 2]) -> Result<VaseLean, String> {
    let [a, b] = [halves[0].lean()?, halves[1].lean()?];
    Ok(if a.degrees >= b.degrees { a } else { b })
}

/// What a part of two spirals was made to, without uniting anything again: a file brings its body along
pub(crate) fn built_of(k: &Kept, d: &crate::doc::Doc, quality: [f64; 2]) -> Result<Arc<Built>, String> {
    if k.softens() {
        // (nothing is united for it: a second at most, and what was made is remembered)
        return build(k, quality);
    }
    let read = d.read.as_ref().ok_or("the vase has no body")?.clone();
    let halves = k.halves().ok_or("the vase has one spiral")?;
    let first = super::build(&Kept { wall: 0.0, floor: 0.0, ..halves[0].clone() }, quality)?;
    let (lean, lean_by) = match (&k.apart, k.lean_of_two()?) {
        (Some(_), _) => (steeper(&halves)?, OF_THE_PAIR),
        (None, (l, true)) => (l, BY_FORMULAS),
        (None, (l, false)) => (by_triangles(&read.part.body, k.wall > 0.0).unwrap_or(l), BY_TRIANGLES),
    };
    let volume = read.part.volume;
    let faces = read.part.body.faces.len();
    Ok(Arc::new(Built { read, formula: volume, volume, faces, lean, narrow: first.narrow, wide: first.wide, apart: k.apart.clone(), lean_by, filled: 0.0, bands: vec![] }))
}

/// the largest lean of the walls of a body by its triangles, with the normals of the true walls at their corners. `hollow`: walls that look to the
/// axis are the inside and are left out
fn by_triangles(b: &Body, hollow: bool) -> Option<VaseLean> {
    let m = b.mesh(num!(mesh.chord.addons_walls));
    let mut worst: Option<VaseLean> = None;
    for (t, n) in m.triangles.iter().zip(kernel::surface_normals(b, &m)) {
        // (flat ends have none; the walls of such a vase are free-form)
        let Some(n) = n else { continue };
        for (i, n) in t.iter().zip(n) {
            let p = m.points[*i as usize];
            let lean = kernel::normal_lean(n);
            if lean.abs() > num!(angle.limit.addons_leans) || hollow && n[0] * p[0] + n[1] * p[1] < 0.0 || worst.is_some_and(|w| w.degrees >= lean.abs()) {
                continue;
            }
            worst = Some(VaseLean { degrees: lean.abs(), outwards: lean > 0.0, point: p, side: 0, place: [p[0], p[1]] });
        }
    }
    worst
}

/// `delete face ..` on a vase of two spirals whose creases are rounded: the rounding is no step that could be deleted, it is a number of the vase. On the
/// band of a ring the line becomes the change of that number, and the crease comes back; anywhere else on its wall the answer says how the rounding
/// is taken away. None: another face of the part, or another part
pub(super) fn unrounded(app: &crate::app::App, words: &[String]) -> Option<Result<crate::addons::profiles::bar::Full, String>> {
    let p = &app.project;
    let i = Some(p.part).filter(|_| p.has_part())?;
    let k = super::kept_at(p, i)?.clone();
    if k.blend <= 0.0 {
        return None;
    }
    let crate::project::Kind::Part(d) = &p.nodes[p.owner(i)].kind else { return None };
    let (body, frame) = d.bare_body().ok()?;
    let picks = crate::deleting::ask(words).ok()?;
    let b = super::built_at(p, i, &k).ok()?;
    let own = &b.read.part.body;
    let wall = |f: &kernel::Face| matches!(&f.surface, kernel::Surface::Spline(s) if own.faces.iter().any(|o| matches!(&o.surface, kernel::Surface::Spline(t) if s == t)));
    let faces: Vec<&kernel::Face> = picks.iter().map(|q| crate::deleting::find(&body, &frame, q).ok().and_then(|f| body.faces.get(f as usize))).collect::<Option<_>>()?;
    if !faces.iter().any(|f| wall(f)) {
        return None;
    }
    let name = p.nodes[p.owner(i)].name.clone();
    let near = num!(length.same_geometry.solids);
    let band = |f: &kernel::Face| {
        let kernel::Surface::Spline(s) = &f.surface else { return None };
        let z = s.points.iter().fold([f64::MAX, f64::MIN], |m, p| [m[0].min(p[2]), m[1].max(p[2])]);
        b.bands.iter().position(|b| (b[0] - z[0]).abs() < near && (b[1] - z[1]).abs() < near)
    };
    let mut hit: Vec<usize> = match faces.iter().map(|f| band(f).filter(|_| wall(f))).collect::<Option<_>>() {
        Some(v) => v,
        None => {
            let how = if b.bands.is_empty() { String::from("the rounding of the creases belongs to the vase and is no face of its own") } else { String::from("that is the wall of the vase; only the band of a rounded ring can be taken away with the scissors") };
            return Some(Err(format!("delete face: {how}: vase.change row \"{name}\" counter_round 0 takes the rounding away, or empty the field Crease radius of the panel Vase")));
        }
    };
    hit.sort_unstable();
    hit.dedup();
    // (a band and its ring: the bands stand in the order of the rings that are rounded)
    let heights = k.rings()?.heights;
    let stay = k.staying(&heights);
    let round: Vec<f64> = (0..heights.len()).filter(|i| !stay.contains(i)).map(|i| heights[i]).collect();
    let of = |b: &[f64; 2]| round.iter().copied().find(|z| *z > b[0] && *z < b[1]);
    let gone: Vec<f64> = hit.iter().filter_map(|&i| of(&b.bands[i])).collect();
    let line = if gone.len() == b.bands.len() {
        // (the last one: a vase without a rounding, the very body it was before)
        format!("vase.change row \"{name}\" counter_round 0")
    } else {
        let mut all: Vec<f64> = stay.iter().map(|&i| heights[i]).chain(gone.iter().copied()).map(super::tidy).collect();
        all.sort_by(f64::total_cmp);
        format!("vase.change row \"{name}\" counter_left {}", all.iter().map(|z| format!("{z}")).collect::<Vec<_>>().join(" "))
    };
    let at = gone.iter().map(|z| short(super::tidy(*z))).collect::<Vec<_>>().join(", ");
    Some(Ok(crate::addons::profiles::bar::Full { line, said: vec![], warning: None, became: Some(format!("the rounding of the ring at z {at} taken away, the crease is back")) }))
}

/// what an answer says of the two spirals: united, or loudly that they are not
pub(crate) fn says(k: &Kept, b: &Built) -> String {
    match (&k.counter, &b.apart) {
        (None, _) => String::new(),
        (_, None) => {
            // (what the rounding adds: the vase is a little thicker there)
            let filled = if b.filled > 0.0 { format!("; the creases are filled by up to {:.2} mm", b.filled) } else { String::new() };
            format!("{}, united into one body; {}{filled}", k.counter_words(), k.ring_words(&b.bands))
        }
        (_, Some(why)) => format!("{}. NOT UNITED: delivered as a PAIR, two bodies in one model that run through each other (the volume counts what both have twice), because {why}. set vase.counter_refused refuse makes nothing instead", k.counter_words()),
    }
}

// ---------------------------------------------------------------- the quick picture

/// the two spirals as coarse nets, one through the other: nothing is united, a wall is left out. `chord`: how far the net may lie from the wall
pub(crate) fn sketched(k: &Kept, chord: f64) -> Result<Part, String> {
    k.counter_fits()?;
    let halves = k.halves().ok_or("the vase has one spiral")?.map(|h| Kept { wall: 0.0, floor: 0.0, ..h });
    let net = |h: &Kept| -> Result<kernel::Mesh, String> {
        let o = h.outline().map_err(|e| k.refusal(&e))?;
        Ok(kernel::vase_mesh(&o, &h.laws(), chord, num!(mesh.heuristic.addons_sketched) * chord).map_err(|e| k.refusal(&e))?.mesh)
    };
    let [one, two] = halves;
    // (with the numbers this thread works with)
    let with = crate::built_with::script();
    let [a, b] = std::thread::scope(|s| {
        let other = s.spawn(|| { let _numbers = with.scope(); net(&two) });
        let first = net(&one);
        [first, other.join().unwrap_or_else(|_| Err(String::from("vase: no picture")))]
    });
    let (mut m, b) = (a?, b?);
    let (at, faces) = (m.points.len() as u32, m.face_of.iter().max().map_or(0, |f| f + 1));
    m.points.extend(b.points);
    m.triangles.extend(b.triangles.iter().map(|t| t.map(|i| i + at)));
    m.face_of.extend(b.face_of.iter().map(|f| f + faces));
    m.edges = vec![];
    Ok(crate::project::underlay::plain(&m))
}

// ---------------------------------------------------------------- the exact body behind the panel

/// The exact body in a thread of its own. Dropped: the thread is told to stop (it does within a stage of the union, some tenths of a second to
/// some seconds), and nobody hears of its answer
pub(crate) struct Work {
    stop: Arc<AtomicBool>,
    said: Arc<Mutex<Option<Answer>>>,
    thread: std::thread::JoinHandle<()>,
    pub since: std::time::Instant,
}

/// threads that were told to stop and still run: another one waits for them, so that never two work at once
static LAST: Mutex<()> = Mutex::new(());

impl Work {
    pub(crate) fn begin(k: &Kept, quality: [f64; 2], with: &With) -> Option<Work> {
        let (stop, said) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None)));
        let (k, with, halt, out) = (k.clone(), with.clone(), stop.clone(), said.clone());
        let work = move || {
            let _one = LAST.lock().unwrap_or_else(|e| e.into_inner());
            let _numbers = crate::built_with::runs(&with);
            let answer = if halt.load(Ordering::Acquire) { None } else { build_unless(&k, quality, &|| halt.load(Ordering::Acquire)) };
            *out.lock().unwrap_or_else(|e| e.into_inner()) = answer;
        };
        let thread = std::thread::Builder::new().name(String::from("vase")).stack_size(64 << 20).spawn(work).ok()?;
        Some(Work { stop, said, thread, since: std::time::Instant::now() })
    }

    /// the answer once it is there
    pub(crate) fn answer(&self) -> Option<Answer> {
        if !self.thread.is_finished() {
            return None;
        }
        let said = self.said.lock().unwrap_or_else(|e| e.into_inner()).take();
        Some(said.unwrap_or_else(|| Err(String::from("vase: the exact body was not made"))))
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

/// the exact body when it was made already
pub(crate) fn ready_made(k: &Kept, quality: [f64; 2]) -> Option<Answer> {
    known(&key(k, quality))
}
