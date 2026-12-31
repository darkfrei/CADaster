// what an open pull PROPOSES: adding material or taking it away.
//
//   THE RULE       is there any material of the rows it works on (the selected ones, else the active one or the part the sketch lies on) in the way
//                  of the pull, however little, it takes away; else it adds: a sketch on a face adds to its part, a free sketch makes a new part.
//                  It is asked again at every height, also on the other side of the sketch. Rows that are not reached are left out of a cut.
//   THE CHOICE     one click on Add or Take away (or New part, Through) holds until a pull of another sketch is opened.
//   ANYWHERE       a pull goes along the arrow from the plane of the sketch, wherever that lies. Up to 0.0.87 a sketch had to lie on a flat face,
//                  material grew out of it and a cut went into it. What cannot be said that way gets the word `anywhere`: the height counts along
//                  the normal of the sketch (minus: against it), whatever is there.
//   INTO IT        `extrude height 16 cut` goes 16 mm INTO the material of the face the sketch lies on. With `anywhere` a height above 0 does the
//                  same where only one side of the plane has material (Project::cut_side): is that the side against the normal, the line is
//                  written with the height that says so in the old form (height -16 ... anywhere). So a line of a file never needs this
//                  question, and one from before reads as ever. Material on both sides, or shift, back, symmetric, each_side: along the normal
use crate::app::{App, Pull};
use crate::doc::Op;
use crate::model::{Frame, How, Outline, Part};
use crate::project::Project;
use cadaster_kernel::space;

type V3 = [f64; 3];

/// what the open pull was told and what it found (a field of PanelUi)
#[derive(Default)]
pub(crate) struct Proposal {
    /// the action the person clicked, and the sketch it was for
    pub held: Option<(String, Op)>,
    /// the switch New part: a free sketch that adds makes a part of its own (off: it adds to the rows)
    pub join: bool,
    /// the switch Through, and what stood there before it
    pub through: Option<(f64, crate::doc::Stand)>,
    /// the line needs the word `anywhere`
    pub anywhere: bool,
    /// the rows a cut reaches, when that is not all of them
    pub rows: Option<Vec<usize>>,
    /// it says so by itself (nothing was clicked)
    pub proposed: bool,
    room: Option<Room>,
}

// the bodies of the rows as the plane of the sketch sees them, and the outline
struct Room {
    key: String,
    outline: Vec<Vec<[f64; 2]>>,
    /// points inside the outline
    inside: Vec<[f64; 2]>,
    bodies: Vec<(usize, Vec<[V3; 3]>)>,
}

/// so deep in the way (mm) counts as material: what only touches does not
#[allow(dead_code)] const HAIR: f64 = cadaster_kernel::numbers::DEFAULT.march.step.model_hair;

impl Room {
    // inside an odd number of the outlines, and how far from the nearest of them
    fn at(&self, p: [f64; 2]) -> (bool, f64) {
        let (mut odd, mut near) = (false, f64::MAX);
        for o in &self.outline {
            for i in 0..o.len() {
                let (a, b) = (o[i], o[(i + 1) % o.len()]);
                if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                    odd = !odd;
                }
                let d = [b[0] - a[0], b[1] - a[1]];
                let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
                near = near.min((a[0] + t * d[0] - p[0]).hypot(a[1] + t * d[1] - p[1]));
            }
        }
        (odd, near)
    }

    fn holds(&self, p: [f64; 2]) -> bool {
        let (odd, near) = self.at(p);
        odd && near > num!(march.step.model_hair)
    }

    // does a piece of a line on the plane run inside the outline
    fn crosses(&self, a: [f64; 2], b: [f64; 2]) -> bool {
        let d = [b[0] - a[0], b[1] - a[1]];
        let mut at = vec![0.0, 1.0];
        for o in &self.outline {
            for i in 0..o.len() {
                let (p, q) = (o[i], o[(i + 1) % o.len()]);
                let e = [q[0] - p[0], q[1] - p[1]];
                let det = d[0] * e[1] - d[1] * e[0];
                if det.abs() > num!(guard.division.model) {
                    let w = [p[0] - a[0], p[1] - a[1]];
                    let (t, s) = ((w[0] * e[1] - w[1] * e[0]) / det, (w[0] * d[1] - w[1] * d[0]) / det);
                    if t > 0.0 && t < 1.0 && (-num!(param.range_end.solids)..=1.0 + num!(param.range_end.solids)).contains(&s) {
                        at.push(t);
                    }
                }
            }
        }
        at.sort_by(f64::total_cmp);
        at.windows(2).any(|w| {
            let t = (w[0] + w[1]) / 2.0;
            self.holds([a[0] + d[0] * t, a[1] + d[1] * t])
        })
    }

    /// has this body material in the way of a pull from the plane to height h
    #[cfg(test)]
    fn meets(&self, body: &[[V3; 3]], h: f64) -> bool {
        self.meets_in(body, (h.min(0.0), h.max(0.0)))
    }

    /// the same between two heights over the plane
    fn meets_in(&self, body: &[[V3; 3]], (lo, hi): (f64, f64)) -> bool {
        let (lo, hi) = (lo + num!(march.step.model_hair), hi - num!(march.step.model_hair));
        if hi <= lo {
            return false;
        }
        // a face of it runs through the way
        for t in body {
            let cut = slab(t, lo, hi);
            if cut.len() < 2 {
                continue;
            }
            let q: Vec<[f64; 2]> = cut.iter().map(|p| [p[0], p[1]]).collect();
            if (0..q.len()).any(|i| self.crosses(q[i], q[(i + 1) % q.len()])) {
                return true;
            }
            // the outline lies wholly in the triangle
            if self.inside.iter().any(|p| within(&q, *p)) {
                return true;
            }
        }
        // or the way lies wholly in it: an odd number of faces over the point
        let mid = (lo + hi) / 2.0;
        self.inside.iter().any(|p| body.iter().filter(|t| over(t, *p).is_some_and(|z| z > mid)).count() % 2 == 1)
    }
}

// the part of a triangle between two heights
fn slab(t: &[V3; 3], lo: f64, hi: f64) -> Vec<V3> {
    let mut p: Vec<V3> = t.to_vec();
    for (k, sign) in [(lo, 1.0), (hi, -1.0)] {
        let mut out = vec![];
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            let (da, db) = ((a[2] - k) * sign, (b[2] - k) * sign);
            if da >= 0.0 {
                out.push(a);
            }
            if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                let s = da / (da - db);
                out.push([0, 1, 2].map(|j| a[j] + (b[j] - a[j]) * s));
            }
        }
        p = out;
    }
    p
}

fn within(q: &[[f64; 2]], p: [f64; 2]) -> bool {
    let side: Vec<f64> = (0..q.len()).map(|i| {
        let (a, b) = (q[i], q[(i + 1) % q.len()]);
        (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
    }).collect();
    q.len() > 2 && (side.iter().all(|s| *s > 0.0) || side.iter().all(|s| *s < 0.0))
}

// how high a triangle lies over a point of the plane
fn over(t: &[V3; 3], p: [f64; 2]) -> Option<f64> {
    let [a, b, c] = *t;
    let det = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if det.abs() < num!(guard.division.model) {
        return None;
    }
    let u = ((p[0] - a[0]) * (c[1] - a[1]) - (p[1] - a[1]) * (c[0] - a[0])) / det;
    let v = ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) / det;
    // (one of two triangles that share a side has a point on it)
    (u >= 0.0 && v > 0.0 && u + v <= 1.0).then(|| a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]))
}

// a point well inside each outline (and in no hole of it): the middle of the widest run on a few lines across it
fn points_in(outline: &[Vec<[f64; 2]>]) -> Vec<[f64; 2]> {
    let mut out = vec![];
    for o in outline {
        let (lo, hi) = (o.iter().map(|p| p[1]).fold(f64::MAX, f64::min), o.iter().map(|p| p[1]).fold(f64::MIN, f64::max));
        let mut best = (0.0, [0.0; 2]);
        for k in [0.4871, 0.2113, 0.7919, 0.0517, 0.9431] {
            let y = lo + (hi - lo) * k;
            let mut x: Vec<(f64, bool)> = vec![];
            for (n, q) in outline.iter().enumerate() {
                for i in 0..q.len() {
                    let (a, b) = (q[i], q[(i + 1) % q.len()]);
                    if (a[1] > y) != (b[1] > y) {
                        x.push((a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]), std::ptr::eq(&outline[n], o)));
                    }
                }
            }
            x.sort_by(|a, b| a.0.total_cmp(&b.0));
            for w in x.chunks_exact(2) {
                if (w[0].1 || w[1].1) && w[1].0 - w[0].0 > best.0 {
                    best = (w[1].0 - w[0].0, [(w[0].0 + w[1].0) / 2.0, y]);
                }
            }
        }
        if best.0 > 0.0 {
            out.push(best.1);
        }
    }
    out
}

// the box around the outlines
fn spread(outline: &[Vec<[f64; 2]>]) -> ([f64; 2], [f64; 2]) {
    let all = || outline.iter().flatten();
    ([0, 1].map(|k| all().map(|p| p[k]).fold(f64::MAX, f64::min)), [0, 1].map(|k| all().map(|p| p[k]).fold(f64::MIN, f64::max)))
}

// the triangles of a body over that box, as the plane of the sketch sees them
fn seen_by(f: &Frame, lo: [f64; 2], hi: [f64; 2], p: &Part) -> Vec<[V3; 3]> {
    let q: Vec<V3> = p.points.iter().map(|q| {
        let d = space::sub(*q, f.o);
        [space::dot(d, f.u), space::dot(d, f.v), space::dot(d, f.n)]
    }).collect();
    p.triangles.iter().map(|t| t.map(|i| q[i as usize])).filter(|t| (0..2).all(|k| t.iter().any(|p| p[k] >= lo[k]) && t.iter().any(|p| p[k] <= hi[k]))).collect()
}

// `extrude .. cut` with its height
fn cut_height(t: &[String]) -> Option<(usize, f64)> {
    if t.first()? != "extrude" || !t.iter().any(|w| w == Op::Cut.word()) {
        return None;
    }
    let at = t.iter().position(|w| w == "height")? + 1;
    Some((at, t.get(at)?.replace(',', ".").parse().ok()?))
}

impl Project {
    /// a new line `extrude height <above 0> cut anywhere` whose material lies only against the normal of the sketch: the line with
    /// the height below 0 that goes there, and what is to be said. None: it stays as it is
    pub(crate) fn cut_side(&self, canon: &str) -> Option<(String, String)> {
        let mut t = crate::pairs::tokens(canon);
        let (at, h) = cut_height(&t)?;
        if h <= 0.0 || !t.iter().any(|w| w == crate::doc::ANYWHERE) || t.iter().any(|w| crate::doc::STANDS.contains(&w.as_str())) {
            return None;
        }
        let other = crate::doc::short(-h);
        let there = match self.sketch_open() {
            true => {
                let from = t.iter().position(|w| crate::doc::TAKES.contains(&w.as_str()));
                let w: Vec<&str> = t.iter().map(String::as_str).collect();
                let d = self.sketch_doc();
                let taken: Vec<Outline> = match from {
                    Some(k) => d.take_pieces(&crate::doc::read_takes(&w[k..]).ok()?.0).ok()?.into_iter().flat_map(|(o, holes)| std::iter::once(o).chain(holes)).collect(),
                    None => d.pulled_outlines(),
                };
                let outline: Vec<Vec<[f64; 2]>> = taken.iter().map(crate::stepin::polygon).filter(|p: &Vec<[f64; 2]>| p.len() > 2).collect();
                let (lo, hi) = spread(&outline);
                let f = self.open_frame();
                let named = t.iter().position(|w| w == "row").map(|k| t[k + 1..].iter().take_while(|w| w.starts_with('"')).filter_map(|n| self.find(n.trim_matches('"')).ok()).collect::<Vec<_>>());
                let rows = named.unwrap_or_else(|| self.pull_wants());
                let bodies: Vec<(usize, Vec<[V3; 3]>)> = rows.into_iter().filter_map(|r| self.placed.get(r)?.as_ref().map(|p| (r, seen_by(&f, lo, hi, p)))).collect();
                let far = bodies.iter().flat_map(|b| &b.1).flatten().map(|p| p[2].abs()).fold(0.0, f64::max) + h;
                let room = Room { key: String::new(), inside: points_in(&outline), outline, bodies };
                let has = |ends: (f64, f64)| room.bodies.iter().any(|b| room.meets_in(&b.1, ends));
                !has((0.0, far)) && has((-far, 0.0))
            }
            // the numbers of a step that was made before: does it do nothing this way and something the other way
            false => {
                if !self.has_part() || !self.part_doc().pulls_anywhere() {
                    return None;
                }
                let does = |line: &str| {
                    let mut d = self.part_doc().clone();
                    d.run(line).is_ok() && self.did_it(Some(self.part_doc()), &d).is_ok()
                };
                t[at] = other.clone();
                !does(canon) && does(&t.join(" "))
            }
        };
        t[at] = other.clone();
        there.then(|| (t.join(" "), format!("the material lies against the normal of the sketch, and the height of a cut goes into it: the line says height {other}")))
    }

    /// the refusal of a cut that takes nothing away, or of a height below 0, with the way it went and what goes the other way
    pub(crate) fn cut_went(&self, canon: &str, turned: bool, e: String) -> String {
        let Some((_, h)) = cut_height(&crate::pairs::tokens(canon)) else { return e };
        let (free, far) = (crate::pairs::has_word(canon, crate::doc::ANYWHERE), crate::doc::short(h.abs()));
        if !free && h < 0.0 && e.contains("must be above 0") {
            return format!("{e}. A cut goes from the face its sketch lies on into the material with a height above 0: height {far}; a height below 0 is for the word anywhere and goes against the normal of the sketch");
        }
        if !e.contains("takes nothing away") {
            return e;
        }
        let n = self.sketch_open().then(|| format!(" ({})", self.open_frame().n.map(crate::doc::short).join(" "))).unwrap_or_default();
        let went = format!("{}. It went {far} mm {} the normal of the sketch{n}", e.trim_end_matches('.'), if free && h > 0.0 { "along" } else { "against" });
        match () {
            () if turned => format!("{went}, the side where the material is, and does not reach it: a larger height goes further"),
            () if free => format!("{went}; height {} goes the other way", crate::doc::short(-h)),
            () => format!("{went}, into the face the sketch lies on; the other way goes a cut with the word anywhere"),
        }
    }

    /// the plane of the open sketch in space
    fn open_frame(&self) -> Frame {
        let ((t, s), f) = (self.pose_of(self.open), self.sketch_doc().frame());
        Frame { o: space::add(crate::project::apply(&t, f.o), s), u: crate::project::apply(&t, f.u), v: crate::project::apply(&t, f.v), n: crate::project::apply(&t, f.n) }
    }

    /// the rows an open pull may change: those that are selected, else the active one, else the part the sketch lies on
    pub(crate) fn pull_wants(&self) -> Vec<usize> {
        match self.pull_rows_now() {
            Ok(Some(v)) => v,
            Ok(None) => self.tied(self.open).into_iter().collect(),
            Err(_) => vec![],
        }
    }
}

impl App {
    /// the sketch the open pull is of, by its label
    fn pull_sketch(&self) -> Option<String> {
        self.project.sketch_open().then(|| self.project.nodes[self.project.open].name.clone())
    }

    /// a pull of the open sketch is opened: what was clicked for another sketch is forgotten
    pub(crate) fn proposal_begins(&mut self) {
        let now = self.pull_sketch();
        let held = self.pui.proposal.held.take().filter(|h| Some(&h.0) == now.as_ref());
        let join = held.is_some() && self.pui.proposal.join;
        self.pui.proposal = Proposal { held, join, anywhere: !self.project.sketch_open() && self.doc().pulls_anywhere(), ..Default::default() };
    }

    /// the person clicked an action: it holds
    pub(crate) fn pull_holds(&mut self, op: Op) {
        self.pui.proposal.held = self.pull_sketch().map(|s| (s, op));
    }

    // the outlines and the bodies are looked up once for a selection (the bodies as they are without the pull)
    fn pull_room(&mut self) -> &Room {
        let rows = self.project.pull_wants();
        let rg = if self.region_tool() { self.doc().region_words() } else { String::new() };
        let key = format!("{:?} {rows:?} {} {rg}", self.project.open, self.project.recipe().len());
        if self.pui.proposal.room.as_ref().is_none_or(|r| r.key != key) {
            self.project.cancel_preview();
            self.project.settle();
            let f = self.sketch_frame();
            let outline: Vec<Vec<[f64; 2]>> = self.doc().pulled_outlines().iter().map(crate::stepin::polygon).filter(|p: &Vec<[f64; 2]>| p.len() > 2).collect();
            let (lo, hi) = spread(&outline);
            let bodies = rows.iter().filter_map(|&r| self.part_of(r).map(|p| (r, seen_by(&f, lo, hi, p)))).collect();
            self.pui.proposal.room = Some(Room { key, inside: points_in(&outline), outline, bodies });
        }
        self.pui.proposal.room.get_or_insert_with(|| Room { key: String::new(), outline: vec![], inside: vec![], bodies: vec![] })
    }

    /// the rows that have material in the way of a pull between these heights
    pub(crate) fn pull_reaches(&mut self, ends: (f64, f64)) -> Vec<usize> {
        if ends.0 == ends.1 || !self.project.sketch_open() {
            return vec![];
        }
        let room = self.pull_room();
        room.bodies.iter().filter(|b| room.meets_in(&b.1, ends)).map(|b| b.0).collect()
    }

    /// add or take away at this height, and which rows: what was clicked, else what the material says. `none`: the cut that was proposed would
    /// leave nothing of the part
    pub(crate) fn pull_decided(&mut self, want: Pull, none: bool) -> Pull {
        let free = self.project.tied(self.project.open).is_none();
        // several sketches at once make parts, and so does a sketch when there is no part to change
        let rows = self.project.pull_wants();
        let alone = !self.pull_rows.is_empty() || (free && rows.is_empty()) || want.screw[0] != 0.0;
        let held = self.pui.proposal.held.as_ref().map(|h| h.1);
        let reached = if alone { vec![] } else { self.pull_reaches(want.ends()) };
        self.pui.proposal.proposed = held.is_none();
        let adds = if free && !self.pui.proposal.join { Op::New } else { Op::Add };
        let op = match held {
            _ if alone => Op::New,
            Some(Op::Cut) => Op::Cut,
            Some(_) => adds,
            None if want.span() == 0.0 => if want.op == Op::Cut { Op::Cut } else { adds },
            None if !reached.is_empty() && !none => Op::Cut,
            None => adds,
        };
        let op = if op == Op::New && !free { Op::Add } else { op };
        let was = self.pull_free;
        if free {
            (self.pui.change, self.pull_free) = (op != Op::New, op == Op::New);
            if was != self.pull_free {
                self.project.cancel_preview();
            }
        }
        self.pui.proposal.rows = (op == Op::Cut && !reached.is_empty() && reached.len() < rows.len()).then_some(reached);
        Pull { op, ..want }
    }

    /// does the old form of the line say it: added out of the face the sketch lies on, cut into it
    pub(crate) fn pull_plainly(p: Pull) -> bool {
        p.stand.plain() && (p.h > 0.0) == (p.op != Op::Cut)
    }

    /// a click on Add or Take away. The side is changed only when it cannot be meant on this one
    pub(crate) fn pull_acts(&mut self, p: Pull, op: Op) -> bool {
        let tied = self.project.tied(self.project.open).is_some();
        let (here, there) = (!self.pull_reaches(p.ends()).is_empty(), !self.pull_reaches(Pull { h: -p.h, ..p }.ends()).is_empty());
        let h = match op {
            // (to both sides there is no other side)
            _ if p.way() >= 2 => p.h,
            Op::Cut if !here && (there || (tied && p.h > 0.0)) => -p.h,
            Op::Cut => p.h,
            _ if tied && here && !there => -p.h,
            _ => p.h,
        };
        self.pui.proposal.through = None;
        let was = (self.pui.proposal.held.take(), self.pui.proposal.join);
        self.pull_holds(op);
        // (Add means: onto the part. A part of its own is the box New part)
        self.pui.proposal.join |= op == Op::Add;
        if self.pull_try(Pull { h, op, ..p }) {
            return true;
        }
        let said = std::mem::take(&mut self.note);
        (self.pui.proposal.held, self.pui.proposal.join) = was;
        self.pull_try(p);
        self.note = said;
        false
    }

    /// the switch New part: on, a free sketch that adds makes a part of its own; off, it adds to the selected rows or the active one
    pub(crate) fn pull_parts(&mut self, p: Pull) -> bool {
        if self.project.tied(self.project.open).is_some() {
            self.note = String::from("! this sketch lies on a face of a part and changes that part: a new part comes from a sketch on no part");
            return false;
        }
        if self.project.pull_wants().is_empty() {
            self.note = String::from("! nothing to change: select the part or the instance first (or make it the active one)");
            return false;
        }
        // (from a cut it goes to a new part at once)
        let join = p.op == Op::New;
        let (was, held) = (std::mem::replace(&mut self.pui.proposal.join, join), self.pui.proposal.held.take());
        self.pull_holds(Op::Add);
        self.pui.proposal.through = None;
        if self.pull_try(Pull { op: Op::Add, ..p }) {
            return true;
        }
        let said = std::mem::take(&mut self.note);
        (self.pui.proposal.join, self.pui.proposal.held) = (was, held);
        self.pull_try(p);
        self.note = said;
        false
    }

    /// the switch Through: as deep as the last material on this side of the place it begins, or on the other one when there is none here;
    /// with two heights and with both sides: through to both
    pub(crate) fn pull_all_through(&mut self, p: Pull) -> bool {
        if let Some((h, stand)) = self.pui.proposal.through.take() {
            return self.pull_try(Pull { h, stand, ..p });
        }
        let room = self.pull_room();
        let (hair, from) = (num!(march.step.model_hair), p.stand.shift);
        let far = |side: f64| {
            let end = from + side * num!(limit.largest_size.model_pull_all_through);
            room.bodies.iter().filter(|b| room.meets_in(&b.1, (from.min(end), from.max(end)))).flat_map(|b| b.1.iter().flatten()).map(|q| (q[2] - from) * side).fold(0.0, f64::max)
        };
        // (the points of a mesh are the true ones but for the last digits)
        let tidy = |v: f64| (v * num!(output.rounding.model_closed_words)).round() / num!(output.rounding.model_closed_words);
        let (back, front) = (tidy(far(-1.0)), tidy(far(1.0)));
        let mut stand = p.stand;
        let h = match p.way() {
            3 => 2.0 * back.max(front),
            4 => back.max(front),
            2 => {
                stand.back = back;
                front
            }
            _ if (p.h > 0.0 && front > hair) || back <= hair => front,
            _ => -back,
        };
        if stand.span(h).abs() <= hair {
            self.note = String::from("! there is no material behind this sketch");
            return false;
        }
        let was = self.pui.proposal.held.take();
        self.pull_holds(Op::Cut);
        self.pui.proposal.through = Some((p.h, p.stand));
        if self.pull_try(Pull { h, stand, op: Op::Cut, ..p }) {
            return true;
        }
        let said = std::mem::take(&mut self.note);
        (self.pui.proposal.held, self.pui.proposal.through) = (was, None);
        self.pull_try(p);
        self.note = said;
        false
    }

    /// what is done and why, for the note
    pub(crate) fn pull_reason(&self, p: Pull) -> String {
        if p.how != How::Pull || !self.project.sketch_open() || !self.pui.proposal.proposed {
            return String::new();
        }
        String::from(match p.op {
            Op::Cut => "; proposed: take away (material in the way)",
            _ => "; proposed: add (no material in the way)",
        })
    }

    /// the words under the switches: what the pull does to which rows
    pub(crate) fn pull_target_words(&self, p: Pull) -> String {
        if self.project.sketch_open() && self.pull_rows.is_empty() && p.how == How::Pull && self.doc().region_ids().is_empty() {
            return String::from("takes nothing: no outline is closed");
        }
        let rows = self.pull_places();
        let names = |v: &[usize]| match v.len() {
            1 => self.project.nodes[v[0]].name.clone(),
            n => format!("{n} parts"),
        };
        match (p.op, rows.is_empty()) {
            (Op::New, _) | (_, true) => String::from("makes a part of its own"),
            (Op::Cut, _) => format!("out of {}", names(&rows)),
            _ => format!("onto {}", names(&rows)),
        }
    }
}

impl crate::doc::Doc {
    /// the outlines a pull of the open sketch takes now, with what the mouse has chosen
    pub(crate) fn pulled_outlines(&self) -> Vec<Outline> {
        let mut d = self.clone();
        d.cancel_preview();
        d.taken_outlines()
    }
}

/// the outlines of a pull as pieces: one that lies in another is a hole in it, one in that hole a piece again
fn nested(s: &crate::model::Shape) -> Vec<crate::model::FacePiece> {
    let lines: Vec<Vec<[f64; 2]>> = s.outlines.iter().map(crate::stepin::polygon).collect();
    let holds = |k: usize, p: [f64; 2]| {
        let o = &lines[k];
        (0..o.len()).filter(|&i| {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
        }).count() % 2 == 1
    };
    let inside = |k: usize| points_in(&lines[k..=k]).first().copied().unwrap_or(lines[k][0]);
    // (a point of the inner one decides: outlines of a sketch do not cross where they bound a pull)
    let size = |k: usize| { let o = &lines[k]; (0..o.len()).map(|i| { let (a, b) = (o[i], o[(i + 1) % o.len()]); a[0] * b[1] - a[1] * b[0] }).sum::<f64>().abs() };
    let within = |i: usize, k: usize| i != k && size(i) < size(k) && holds(k, inside(i));
    let deep: Vec<usize> = (0..lines.len()).map(|i| (0..lines.len()).filter(|&k| within(i, k)).count()).collect();
    (0..lines.len()).filter(|&k| deep[k] % 2 == 0).map(|k| {
        let mut p = crate::model::whole_piece(s, k);
        p.holes = (0..lines.len()).filter(|&i| deep[i] == deep[k] + 1 && within(i, k)).map(|i| crate::model::whole_piece(s, i).outer).collect();
        p
    }).collect()
}

/// `extrude cut through`: the cut as deep as this body needs it, over what the cut takes. It is never less deep than its line says, and number for
/// number what the line says where that is enough; None of its words: the shape as it is
pub(crate) fn right_through<'a>(body: &cadaster_kernel::Body, frame: &Frame, s: &'a crate::model::Shape) -> std::borrow::Cow<'a, crate::model::Shape> {
    use std::borrow::Cow;
    let Some(both) = s.through.filter(|_| s.cut && s.how == How::Pull) else { return Cow::Borrowed(s) };
    let taken: Vec<&Outline> = if s.pieces.is_empty() { s.outlines.iter().collect() } else { s.pieces.iter().map(|p| &p.outer.0).collect() };
    let lines: Vec<Vec<[f64; 2]>> = taken.into_iter().map(crate::stepin::polygon).collect();
    let Some((low, high)) = crate::project::Skin::of(body).and_then(|m| m.reach(frame, &s.frame, spread(&lines))) else { return Cow::Borrowed(s) };
    // (the points of a mesh are the true ones but for the last digits)
    let tidy = |v: f64| (v * num!(output.rounding.model_closed_words)).round() / num!(output.rounding.model_closed_words);
    let (low, high, hair) = (tidy(low), tidy(high), num!(march.step.model_hair));
    let mut out = s.clone();
    match (s.anywhere, s.height < 0.0) {
        (true, _) if both => {
            let (from, to) = (if low < -hair { low } else { 0.0 }, if high > s.height + hair { high } else { s.height });
            out.frame.o = space::along(s.frame.o, s.frame.n, from);
            out.height = to - from;
        }
        (true, true) if low < s.height - hair => out.height = low,
        (true, false) if high > s.height + hair => out.height = high,
        (false, _) if -low > s.height + hair => out.height = -low,
        _ => return Cow::Borrowed(s),
    }
    Cow::Owned(out)
}

/// `anywhere`: one more step of a part whose piece stands where its sketch lies, up or down as the height says
pub(crate) fn free_step(body: &cadaster_kernel::Body, frame: &crate::model::Frame, s: &crate::model::Shape, checked: bool, quality: [f64; 2], notes: &mut crate::combining::Notes) -> Result<cadaster_kernel::Body, String> {
    use crate::model::{piece_noted, why, Shape};
    if s.outlines.is_empty() {
        return Err(String::from("nothing to extrude: draw a closed outline first"));
    }
    let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let base = |v: V3| [dot(v, frame.u), dot(v, frame.v), dot(v, frame.n)];
    let tidy = |v: V3| v.map(|x| if x.abs() < num!(iterate.integral.model_turned_step) { 0.0 } else if (x.abs() - 1.0).abs() < num!(iterate.integral.model_turned_step) { x.signum() } else { x });
    let (o, x, y, z) = (base([0, 1, 2].map(|i| s.frame.o[i] - frame.o[i])), tidy(base(s.frame.u)), tidy(base(s.frame.v)), tidy(base(s.frame.n)));
    let volume = |b: &cadaster_kernel::Body| b.volume_measured().map(|m| m.value).unwrap_or(f64::NAN);
    let down = s.height < 0.0;
    let way = if down { -1.0 } else { 1.0 };
    let pieces = if s.pieces.is_empty() { nested(s) } else { s.pieces.clone() };
    let how = if s.cut { 'c' } else { 'f' };
    let mut now = body.clone();
    // (an outline beside the material does nothing; only when none of them does anything the step is idle)
    let mut quiet = crate::combining::Notes::default();
    for p in &pieces {
        // `more`: so much farther than was said, `under`: begun so much before the plane
        let mut tool = |more: f64, under: f64| {
            let d = Shape { height: s.height.abs() + more + under, cut: down, ..s.clone() };
            let b = piece_noted(p, &d, &s.frame, &mut quiet)?;
            b.placed([0, 1, 2].map(|i| o[i] - z[i] * under * way), x, y, z).map_err(why)
        };
        let with = |t: &cadaster_kernel::Body| crate::once::combined_once(&now, t, how, checked, quality, true);
        let exact = tool(0.0, 0.0)?;
        let (made, general) = match with(&exact) {
            Ok(m) => m,
            // faces that lie on each other: a hair past them, where that changes nothing but the hair
            Err(first) if s.angle == 0.0 && s.cut && s.leans.is_empty() => {
                let mut found = None;
                for (a, b) in [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                    let two = [num!(march.step.model_tilted_step), num!(march.step.model_tilted_step_2)].map(|h| tool(a * h, b * h).and_then(|t| with(&t)));
                    if let [Ok(p), Ok(q)] = two {
                        if (volume(&p.0) - volume(&q.0)).abs() <= num!(relative.result_check.model_tilted_step) * volume(&p.0) {
                            found = Some(p);
                            break;
                        }
                    }
                }
                found.ok_or(format!("refused: {first}"))?
            }
            Err(e) => return Err(format!("refused: {e}")),
        };
        notes.met |= general;
        now = made;
    }
    notes.look(s.step, &s.outlines[0], s.cut, body, &now);
    Ok(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    // a box as triangles
    fn block(lo: V3, hi: V3) -> Vec<[V3; 3]> {
        let mut out = vec![];
        for k in 0..3 {
            for (side, at) in [(0, lo[k]), (1, hi[k])] {
                let (u, v) = ((k + 1) % 3, (k + 2) % 3);
                let p = |a: f64, b: f64| { let mut p = [0.0; 3]; (p[k], p[u], p[v]) = (at, a, b); p };
                let q = [p(lo[u], lo[v]), p(hi[u], lo[v]), p(hi[u], hi[v]), p(lo[u], hi[v])];
                let _ = side;
                out.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
            }
        }
        out
    }

    fn room(outline: Vec<Vec<[f64; 2]>>) -> Room {
        Room { key: String::new(), inside: points_in(&outline), outline, bodies: vec![] }
    }

    #[test]
    fn a_little_material_counts_and_touching_does_not() {
        let square = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let r = room(vec![square.clone()]);
        // on the plane, over it: only the side where the material is
        let on = block([-5.0, -5.0, -8.0], [15.0, 15.0, 0.0]);
        assert!(!r.meets(&on, 5.0) && r.meets(&on, -0.1) && r.meets(&on, -20.0));
        // wholly in the material, with no face in the way
        let deep = block([-50.0, -50.0, -80.0], [50.0, 50.0, 80.0]);
        assert!(r.meets(&deep, 5.0) && r.meets(&deep, -5.0));
        // a corner of a tenth of a millimetre, high up
        let corner = block([9.9, 9.9, 30.0], [40.0, 40.0, 50.0]);
        assert!(!r.meets(&corner, 30.0) && r.meets(&corner, 30.5));
        // beside it, wall on wall
        assert!(!r.meets(&block([10.0, 0.0, 0.0], [20.0, 10.0, 10.0]), 10.0));
        // a thin pin wholly inside the outline
        assert!(r.meets(&block([4.0, 4.0, 2.0], [4.2, 4.2, 3.0]), 10.0) && !r.meets(&block([4.0, 4.0, 2.0], [4.2, 4.2, 3.0]), 1.0));
        // a pin in a hole of the outline is not in the way
        let ring = room(vec![square, vec![[3.0, 3.0], [7.0, 3.0], [7.0, 7.0], [3.0, 7.0]]]);
        assert!(!ring.meets(&block([4.0, 4.0, 2.0], [5.0, 5.0, 3.0]), 10.0) && ring.meets(&block([4.0, 4.0, 2.0], [7.5, 5.0, 3.0]), 10.0));
        assert!(ring.inside.iter().all(|p| ring.holds(*p)));
    }
}

#[cfg(test)]
#[path = "pull_add_tests.rs"]
mod add_tests;
