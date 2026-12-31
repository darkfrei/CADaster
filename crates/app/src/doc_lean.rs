// a lean of its own for every side of a pull: `extrude height 12 reach_line 0 20 lean_line 3 -18.1`. The words, the numbers a
// step keeps, and the body made of them (the mathematics is in the kernel, lean.rs). A child module of doc.rs so that it can
// read the sketch of a step; the window has its part in app_lean.rs
use super::*;
use crate::model::{FacePiece, Shape, Wall};
use crate::regions::Piece;
use cadaster_kernel::{self as kernel, Lean};

/// the lean of one line or circle of the sketch of a step
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SideLean {
    /// the number is that of a circle (else of a line)
    pub circle: bool,
    pub n: usize,
    /// degrees, + inwards like `angle`; or, with `reach`, how many mm the side has gone inwards at the full height
    pub value: f64,
    pub reach: bool,
}

impl SideLean {
    /// line 3, circle 0
    pub fn side(&self) -> String {
        format!("{} {}", if self.circle { "circle" } else { "line" }, self.n)
    }

    /// for a person: line 3 leans 18.1 deg outwards
    pub fn words(&self) -> String {
        match self.reach {
            true => format!("{} reaches {} mm", self.side(), short(self.value)),
            false => format!("{} leans {} deg", self.side(), short(self.value)),
        }
    }

    /// the same lean in degrees (a reach goes that far in this height)
    pub fn degrees(&self, height: f64) -> f64 {
        if self.reach { (self.value / height.abs()).atan().to_degrees() } else { self.value }
    }

    fn lean(&self) -> Lean {
        if self.reach { Lean::Reach(self.value) } else { Lean::Degrees(self.value) }
    }
}

/// the names of the command: each is followed by pairs of a number of the drawing and a value
pub(crate) const LEANS: [&str; 4] = ["lean_line", "reach_line", "lean_circle", "reach_circle"];

/// the words after one of these names: `0 59.04 3 -18.1`; and how many of them belong to it
fn read_pairs(name: &str, w: &[&str]) -> Result<(Vec<SideLean>, usize), String> {
    let number = |s: &str| s.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite());
    let n = w.iter().take_while(|x| number(x).is_some()).count();
    let what = if name.starts_with("lean") { "degrees" } else { "mm at the full height" };
    let kind = name.split_once('_').map_or("line", |x| x.1);
    if n == 0 || n % 2 == 1 {
        return Err(format!("{name} takes pairs: the number of a {kind}, then its {what} ({name} 0 20 3 -5)"));
    }
    let list = w[..n].chunks(2).map(|p| {
        let k = p[0].parse::<usize>().map_err(|_| format!("{name}: {} is no number of a {kind} (they count from 0); the pairs are the {kind}, then its {what}", p[0]))?;
        Ok(SideLean { circle: kind == "circle", n: k, value: number(p[1]).unwrap_or(0.0), reach: name.starts_with("reach") })
    });
    Ok((list.collect::<Result<_, String>>()?, n))
}

/// all of these words as they stand in a line, from the first of them on; and how many words that took
pub(crate) fn read_leans(w: &[&str]) -> Result<(Vec<SideLean>, usize), String> {
    let (mut out, mut i): (Vec<SideLean>, usize) = (vec![], 0);
    while let Some(name) = w.get(i).filter(|x| LEANS.contains(x)) {
        let (list, n) = read_pairs(name, &w[i + 1..])?;
        for l in list {
            if out.iter().any(|o| (o.circle, o.n) == (l.circle, l.n)) {
                return Err(format!("{} is given two leans", l.side()));
            }
            out.push(l);
        }
        i += 1 + n;
    }
    Ok((out, i))
}

/// the leans of a step as the words of the command, "" when it has none
pub(crate) fn lean_words(leans: &[SideLean]) -> String {
    LEANS.iter().map(|name| {
        let of: Vec<&SideLean> = leans.iter().filter(|l| name.ends_with(if l.circle { "circle" } else { "line" }) && name.starts_with(if l.reach { "reach" } else { "lean" })).collect();
        match of.is_empty() {
            true => String::new(),
            false => format!(" {name}{}", of.iter().map(|l| format!(" {} {}", l.n, l.value)).collect::<String>()),
        }
    }).collect()
}

/// a side as the body needs it: where it runs in the sketch, its name, and its lean when it has one of its own
#[derive(Clone, Debug)]
pub struct SideOn {
    pub piece: Piece,
    pub name: String,
    pub lean: Option<Lean>,
}

/// something of this pull widens on its way from the sketch
pub(crate) fn widens(s: &Shape) -> bool {
    s.angle < 0.0 || s.leans.iter().filter_map(|l| l.lean).any(|l| matches!(l, Lean::Degrees(v) | Lean::Reach(v) if v < 0.0))
}

fn walk(o: &Outline) -> Vec<Piece> {
    match o {
        Outline::Circle(c, r) => {
            let p = [c[0] + r, c[1]];
            vec![Piece::Arc { from: p, to: p, c: *c, r: *r, ccw: true, sweep: std::f64::consts::TAU }]
        }
        Outline::Path(p) => (0..p.len()).map(|i| Piece::Seg(p[i], p[(i + 1) % p.len()])).collect(),
        Outline::Bent(w) => w.clone(),
    }
}

// the side of the drawing that a side of an outline lies on: the one with a lean of its own first
fn under<'a>(p: &Piece, s: &'a Shape) -> Option<&'a SideOn> {
    let on = |l: &&SideOn| matches!((p, &l.piece), (Piece::Seg(..), Piece::Seg(..)) | (Piece::Arc { .. }, Piece::Arc { .. }) | (Piece::Curve(_), Piece::Curve(_))) && [p.start(), p.middle(), p.end()].iter().all(|q| l.piece.dist(*q) <= num!(length.lies_on.model_under));
    s.leans.iter().filter(on).find(|l| l.lean.is_some()).or_else(|| s.leans.iter().find(on))
}

/// every side that was given a lean must be a side of what is pulled
fn all_there(s: &Shape) -> Result<(), String> {
    let taken: Vec<&Outline> = match s.pieces.is_empty() {
        true => s.outlines.iter().collect(),
        false => s.pieces.iter().flat_map(|p| std::iter::once(&p.outer).chain(&p.holes)).map(|w| &w.0).collect(),
    };
    let sides: Vec<Piece> = taken.iter().flat_map(|o| walk(o)).collect();
    match s.leans.iter().filter(|l| l.lean.is_some()).find(|l| !sides.iter().any(|p| under(p, s).is_some_and(|u| u.name == l.name))) {
        Some(l) => Err(format!("refused: {} has a lean of its own, but it is no side of what this pull takes (`regions` lists the outlines with their lines)", l.name)),
        None => Ok(()),
    }
}

// the round corners that run smoothly into two sides which both lean, and whether each leans too (a cone) or stands. Only there do
// `angle` and sides named one by one differ: `angle` leans the corners with the sides, a name leans its own side alone
fn corners_between(sides: &[Piece], leans: &[Lean]) -> Vec<(usize, bool)> {
    let n = sides.len();
    let slanted = |i: usize| !matches!(leans[i], Lean::Degrees(v) | Lean::Reach(v) if v == 0.0);
    (0..n).filter_map(|i| {
        let Piece::Arc { c, r, sweep, .. } = &sides[i] else { return None };
        let smooth = |j: usize, p: [f64; 2]| match &sides[j] {
            Piece::Seg(a, b) => {
                let d = [b[0] - a[0], b[1] - a[1]];
                ((p[0] - c[0]) * d[0] + (p[1] - c[1]) * d[1]).abs() < num!(angle.tangent.lean_smooth) * r * d[0].hypot(d[1])
            }
            _ => false,
        };
        let (a, b) = ((i + n - 1) % n, (i + 1) % n);
        (sweep.abs() < std::f64::consts::PI && slanted(a) && slanted(b) && smooth(a, sides[i].start()) && smooth(b, sides[i].end())).then(|| (i, slanted(i)))
    }).collect()
}

// the body over one outline, standing on z = 0: `o` as it is drawn, `k` the same for the kernel with its sides in the same
// order, `back` a place of `k` in the drawing. `hole`: it is the inside of a hole, which gets wider where the material gets narrower.
// `past`: beyond the height where the radius of a round corner is used up, and a line may lean otherwise than a round corner it touches
fn over(o: &Outline, k: &kernel::Outline, (wall, hole, past): (Wall, bool, bool), s: &Shape, back: &dyn Fn([f64; 2]) -> [f64; 2], notes: &mut crate::combining::Notes) -> Result<kernel::Body, String> {
    if wall == Wall::Both && s.angle != 0.0 {
        return Err(String::from("refused: a wall of this region runs partly along the border of the face and partly along the drawing; with `angle` only one of them could lean. Leave `angle` out and name the lines that lean (lean_line)"));
    }
    let sides = walk(o);
    let on: Vec<Option<&SideOn>> = sides.iter().map(|p| under(p, s)).collect();
    let all = if wall == Wall::Border { 0.0 } else { s.angle };
    let leans: Vec<Lean> = on.iter().map(|l| match (l.and_then(|l| l.lean).unwrap_or(Lean::Degrees(all)), hole) {
        (Lean::Degrees(v), true) => Lean::Degrees(-v),
        (Lean::Reach(v), true) => Lean::Reach(-v),
        (l, false) => l,
    }).collect();
    let name = |i: usize| on.get(i).copied().flatten().map_or_else(|| format!("side {i} (the border of the face)"), |l| l.name.clone());
    let why = |mut e: kernel::LeanRefusal| {
        e.at = e.at.map(back);
        format!("refused: {}", e.text(&name))
    };
    let mut to: Vec<Lean> = leans.clone();
    let made = if past {
        // (a corner that no lean was said of may take that of the line beside it)
        let free: Vec<bool> = on.iter().map(|l| wall != Wall::Border && l.is_none_or(|l| l.lean.is_none())).collect();
        let m = kernel::leaning_on(k, s.height.abs(), &leans, &free).map_err(why)?;
        notes.followed.extend(m.taken.iter().map(|&(i, v)| (s.step, name(i), if hole && v != 0.0 { -v } else { v })));
        m.taken.iter().for_each(|&(i, v)| to[i] = Lean::Degrees(v));
        m.made
    } else {
        kernel::leaning(k, s.height.abs(), &leans).map_err(why)?
    };
    if wall != Wall::Border {
        let unsaid = |i: usize| on[i].is_none_or(|l| l.lean.is_none());
        notes.corners.extend(corners_between(&sides, &to).into_iter().filter(|c| unsaid(c.0)).map(|(i, leans)| (s.step, name(i), leans)));
    }
    if made.top.is_none() && !hole {
        notes.closed.push((s.step, made.height));
    }
    Ok(made.body)
}

// strokes whose walls meet over their middle lines below the height (or at it): they end there in a ridge (kernel ridge.rs)
fn ridge(outer: &kernel::Outline, holes: &[kernel::Outline], s: &Shape, notes: &mut crate::combining::Notes) -> Option<kernel::Body> {
    if s.angle <= 0.0 || s.leans.iter().any(|l| l.lean.is_some()) {
        return None;
    }
    let r = crate::times::of("ridge", || kernel::to_ridge(outer, holes, s.height.abs(), s.angle))?;
    // (over strokes the same body, its corners set from the walls themselves: it lies on a face more exactly)
    let r = crate::times::of("roof", || kernel::to_roof(outer, holes, s.height.abs(), s.angle)).unwrap_or(r);
    notes.closed.push((s.step, r.height));
    Some(r.body)
}

// the same where a piece of a wall comes out only on the way up, which the outline alone does not tell of (kernel stroke_roof.rs): letters
fn roof(outer: &kernel::Outline, holes: &[kernel::Outline], s: &Shape, notes: &mut crate::combining::Notes) -> Option<kernel::Body> {
    if s.angle <= 0.0 || s.leans.iter().any(|l| l.lean.is_some()) {
        return None;
    }
    let r = crate::times::of("roof", || kernel::to_roof(outer, holes, s.height.abs(), s.angle))?;
    if r.height < s.height.abs() - num!(length.smallest_size.round) {
        notes.closed.push((s.step, r.height));
    }
    Some(r.body)
}

/// the first body of a part whose sides have leans of their own: the largest outline is the outside, the others are holes.
/// `outlines`, `convert`: the outlines as the kernel sees them (from the other side of the plane when `turned`)
pub(crate) fn first_body(s: &Shape, turned: bool, notes: &mut crate::combining::Notes) -> Result<kernel::Body, String> {
    all_there(s)?;
    let seen = |o: &Outline| model::convert(&if turned { model::mirrored(o) } else { o.clone() });
    let back = |p: [f64; 2]| if turned { [p[0], -p[1]] } else { p };
    let mut order: Vec<&Outline> = s.outlines.iter().collect();
    order.sort_by(|a, b| model::area(b).total_cmp(&model::area(a)));
    let Some((outer, holes)) = order.split_first() else { return Err(String::from("nothing to extrude: draw a closed outline first")) };
    if !holes.is_empty() {
        // do they lie in it, apart from each other
        kernel::prism(&seen(outer), &holes.iter().map(|h| seen(h)).collect::<Vec<_>>(), 1.0).map_err(|e| format!("{} (several outlines: take one whole, extrude ... outline 1, or cells, extrude ... regions 1; regions lists both)", model::why(e)))?;
    }
    let all: Vec<kernel::Outline> = holes.iter().map(|h| seen(h)).collect();
    if let Some(b) = ridge(&seen(outer), &all, s, notes) {
        return Ok(b);
    }
    let each = |past: bool, notes: &mut crate::combining::Notes| -> Result<kernel::Body, String> {
        let mut b = over(outer, &seen(outer), (Wall::Drawn, false, past), s, &back, notes)?;
        for h in holes {
            b = crate::once::pulled_once(&b, &over(h, &seen(h), (Wall::Drawn, true, past), s, &back, notes)?, true)?;
        }
        Ok(b)
    };
    // (as it always went, where it goes; past the ends of the round corners only where it does not)
    let made = each(false, notes);
    made.or_else(|e| roof(&seen(outer), &all, s, notes).ok_or(e)).or_else(|_| each(true, notes))
}

/// `model::piece_body` for a pull whose sides have leans of their own: a region of a sketch on a face as a body of its own in
/// the coordinates of `frame`. Every wall leans on its way from the sketch; one that nothing is said of leans by `angle`, on
/// the border of the face it stands upright
pub(crate) fn piece(p: &FacePiece, s: &Shape, frame: &Frame, notes: &mut crate::combining::Notes) -> Result<kernel::Body, String> {
    all_there(s)?;
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let back = |q: [f64; 2]| {
        let w = frame.at(q[0], q[1], 0.0);
        let d = [0, 1, 2].map(|i| w[i] - s.frame.o[i]);
        [dot(d, s.frame.u), dot(d, s.frame.v)]
    };
    let (outer, on) = model::into_base(&p.outer.0, &s.frame, frame);
    let drawn = std::iter::once(&p.outer).chain(&p.holes).all(|w| w.1 == Wall::Drawn);
    let mut b = match if drawn { ridge(&outer, &p.holes.iter().map(|h| model::into_base(&h.0, &s.frame, frame).0).collect::<Vec<_>>(), s, notes) } else { None } {
        Some(b) => b,
        None => {
            let each = |past: bool, notes: &mut crate::combining::Notes| -> Result<kernel::Body, String> {
                let mut b = over(&p.outer.0, &outer, (p.outer.1, false, past), s, &back, notes)?;
                for h in &p.holes {
                    b = crate::once::pulled_once(&b, &over(&h.0, &model::into_base(&h.0, &s.frame, frame).0, (h.1, true, past), s, &back, notes)?, true)?;
                }
                Ok(b)
            };
            let made = each(false, notes);
            let made = if drawn { made.or_else(|e| roof(&outer, &p.holes.iter().map(|h| model::into_base(&h.0, &s.frame, frame).0).collect::<Vec<_>>(), s, notes).ok_or(e)) } else { made };
            made.or_else(|_| each(true, notes))?
        }
    };
    // built upward from 0; a cut goes into the face, added material out of it
    if (dot(s.frame.n, frame.n) > 0.0) == s.cut {
        b = b.mirrored([0.0; 3], [0.0, 0.0, 1.0]).map_err(model::why)?;
    }
    b.placed([0.0, 0.0, on[2]], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).map_err(model::why)
}

/// a body whose own leans gave round walls: their edges are curves that only the newer measure and mesh of the kernel know
pub(crate) fn curved(shapes: &[Shape], body: &kernel::Body) -> bool {
    shapes.iter().any(|s| !s.leans.is_empty()) && body.faces.iter().any(|f| matches!(f.surface, kernel::Surface::Cone { .. } | kernel::Surface::Cylinder { .. }))
}

impl Step {
    /// every line and circle of the sketch with its lean, for the body; nothing when no side has one of its own
    /// (with the one word `angle` too, where the older way for lines and single circles does not go: arcs, holes in a new body)
    pub(super) fn sides_on(&self) -> Vec<SideOn> {
        if !self.by_sides() || self.how != How::Pull {
            return vec![];
        }
        let lean = |circle: bool, n: usize| self.leans.iter().find(|l| (l.circle, l.n) == (circle, n)).map(|l| l.lean());
        let lines = (0..self.lines.len()).map(|i| SideOn { piece: self.side(i), name: format!("line {i}"), lean: lean(false, i) });
        let circles = (0..self.circles.len()).map(|i| {
            let (c, r) = self.circle(i);
            SideOn { piece: walk(&Outline::Circle(c, r))[0], name: format!("circle {i}"), lean: lean(true, i) }
        });
        lines.chain(circles).collect()
    }

    /// what a pull with leans of their own takes from a sketch on a face: always as pieces, each outline is one
    pub(super) fn lean_pieces(&self) -> Vec<FacePiece> {
        let pieces = self.face_pieces();
        if !pieces.is_empty() || !self.by_sides() || self.op == Op::New || self.how != How::Pull {
            return pieces;
        }
        let walls = self.outline_walls();
        self.outlines().into_iter().enumerate().map(|(k, o)| FacePiece { outer: (o, walls.get(k).copied().unwrap_or(Wall::Drawn)), holes: vec![] }).collect()
    }

    /// a pull with leans of their own whose outline touches the border of the face
    pub(super) fn lean_over(&self) -> bool {
        self.by_sides() && self.outline_walls().iter().any(|w| *w != Wall::Drawn)
    }

    // is the body made side by side (`first_body`, `piece`)
    fn by_sides(&self) -> bool {
        !self.leans.is_empty() || (self.how == How::Pull && self.angle != 0.0 && ((0..self.lines.len()).any(|i| self.aux_lines[i] == 0 && self.bulge[i] != 0.0) || { let o = self.outlines(); o.iter().any(|o| matches!(o, Outline::Bent(w) if !w.iter().any(|p| matches!(p, Piece::Curve(_))))) || (self.op == Op::New && o.len() > 1) || o.iter().any(|o| matches!(o, Outline::Circle(_, r) if self.angle > 0.0 && self.span().is_some_and(|h| h.abs() * self.angle.to_radians().tan() >= *r))) } || self.ends_early()))
    }

    // a sharp outline with `angle` alone that loses a side below the height: the older way (`tapered`) has no body for it, side by
    // side it ends in a ridge or a point, or goes on without the side
    fn ends_early(&self) -> bool {
        let Some(h) = self.span().map(f64::abs) else { return false };
        let ends = |o: &Outline, angle: f64| matches!(o, Outline::Path(_)) && matches!(kernel::tapered(&model::convert(o), h, angle), Err(kernel::Refusal::TooSteep));
        match self.face_pieces() {
            p if p.is_empty() => self.outlines().iter().any(|o| ends(o, self.angle)),
            p => p.iter().any(|p| ends(&p.outer.0, self.angle) || p.holes.iter().any(|h| ends(&h.0, -self.angle))),
        }
    }

    /// for the history: ", line 0 reaches 20 mm, line 3 leans -18.1 deg"
    pub(super) fn lean_line(&self) -> String {
        self.leans.iter().map(|l| format!(", {}", l.words())).collect()
    }

    // the sides that are named must be there
    fn check_leans(&self, leans: &[SideLean]) -> Result<(), String> {
        for l in leans {
            let (n, what) = if l.circle { (self.circles.len(), "circle") } else { (self.lines.len(), "line") };
            if l.n < n {
                self.known_piece(l.circle, l.n)?;
            }
            if l.n >= n {
                return Err(match n {
                    0 => format!("there is no {} in this sketch: it has no {what}s", l.side()),
                    n => format!("there is no {} in this sketch: its {what}s are 0 to {} (`regions` lists the outlines with their lines)", l.side(), n - 1),
                });
            }
        }
        Ok(())
    }
}

impl Doc {
    /// the open step is pulled with these leans from now on. Answers what the person must know: leans the step had that
    /// this line does not say any more
    pub(super) fn take_leans(&mut self, mut leans: Vec<SideLean>) -> Result<Option<String>, String> {
        self.step().check_leans(&leans)?;
        let lost: Vec<String> = self.step().leans.iter().filter(|l| self.step().height.is_some() && !leans.iter().any(|k| (k.circle, k.n) == (l.circle, l.n))).map(|l| l.words()).collect();
        leans.sort_by_key(|l| (l.circle, l.n));
        self.step_mut().leans = leans;
        Ok((!lost.is_empty()).then(|| format!("no longer said, so gone: {}", lost.join(", "))))
    }

    /// the leans of the sides of the open sketch: of the step, or those an open panel tries
    pub(crate) fn leans(&self) -> Vec<SideLean> {
        self.step().leans.clone()
    }

    /// an open panel tries these leans: every preview shows them, `cancel_preview` takes them back (None: the panel is closed)
    pub(crate) fn choose_leans(&mut self, leans: Option<Vec<SideLean>>) {
        self.step_mut().leans_tried = leans;
    }

    /// the same for the part a preview is shown on (Project::preview)
    pub(crate) fn lean_choice(&self) -> Option<Vec<SideLean>> {
        self.step().leans_tried.clone()
    }

    /// a preview takes the leans of the panel; answers those before it
    pub(super) fn apply_tried_leans(&mut self, how: How) -> Vec<SideLean> {
        let s = self.step_mut();
        let was = s.leans.clone();
        if let Some(l) = s.leans_tried.clone().filter(|_| how == How::Pull) {
            s.leans_was.get_or_insert(was.clone());
            s.leans = l;
        }
        was
    }

    pub(super) fn restore_leans(&mut self) {
        for s in &mut self.steps {
            if let Some(l) = s.leans_was.take() {
                s.leans = l;
            }
        }
    }

    /// the height where the sides of step k (from 0) meet in a ridge or a point, when they do
    pub(crate) fn closed_at(&self, k: usize) -> Option<f64> {
        let p = self.part.as_ref().filter(|_| self.steps.get(k).is_some_and(|s| s.by_sides()))?;
        p.notes.closed.iter().filter(|c| c.0 == k).map(|c| c.1).reduce(f64::max)
    }

    /// after a pull: the round corners that lean as the side beside them and not as `angle` says; that the pull ends in a ridge
    /// or a point, and where
    pub(crate) fn closed_words(&self) -> String {
        format!("{}{}{}", self.followed_words(), self.corner_words(), self.end_words())
    }

    // round corners between two leaning sides: how many lean with them, how many stand
    fn corner_words(&self) -> String {
        let mut of: Vec<(&str, bool)> = self.part.iter().flat_map(|p| &p.notes.corners).filter(|c| c.0 == self.at).map(|c| (c.1.as_str(), c.2)).collect();
        of.sort_unstable();
        of.dedup();
        let lean = of.iter().filter(|c| c.1).count();
        let many = |n: usize, one: &str, more: &str| match n {
            0 => String::new(),
            1 => format!("; 1 round corner between leaning sides {one}"),
            n => format!("; {n} round corners between leaning sides {more}"),
        };
        many(lean, "leans with them (a cone)", "lean with them (cones)") + &many(of.len() - lean, "stands upright (`angle` would lean it too)", "stand upright (`angle` would lean them too)")
    }

    fn followed_words(&self) -> String {
        let mut of: Vec<(&str, f64)> = self.part.iter().flat_map(|p| &p.notes.followed).filter(|f| f.0 == self.at).map(|f| (f.1.as_str(), f.2)).collect();
        of.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then(a.0.cmp(b.0)));
        of.dedup();
        match of.is_empty() {
            true => String::new(),
            false => format!("; round corners that lean as the side beside them, or the outline would open: {}", of.iter().map(|(n, v)| format!("{n} by {} deg", short(*v))).collect::<Vec<_>>().join(", ")),
        }
    }

    fn end_words(&self) -> String {
        let (Some(z), Some(h)) = (self.closed_at(self.at), self.step().span()) else { return String::new() };
        match z < h.abs() - num!(length.smallest_size.round) {
            true => format!("; the sides meet at height {}, below the {} asked for: the pull ends there in a ridge or a point", crate::pairs::num_text((z * num!(output.rounding.model_closed_words)).round() / num!(output.rounding.model_closed_words)), short(h.abs())),
            false => String::from("; the sides meet at the full height: a ridge or a point instead of a flat top"),
        }
    }

    /// is the open sketch one closed outline of lines (and arcs), and nothing else: then a line can only mean its side
    pub(crate) fn one_outline(&self) -> bool {
        matches!(&self.step().closed[..], [Closed::Path(_)])
    }

    /// the line or circle of the open sketch over which this face of the body stands: an edge of the face runs along it
    pub(crate) fn side_of_face(&self, face: u32) -> Option<(bool, usize)> {
        let (p, f) = (self.part.as_ref()?, self.pull_frame(self.at));
        let face = p.solid.faces.get(face as usize)?;
        if let kernel::Surface::Plane { normal, .. } = &face.surface {
            // (the top and the face the sketch lies on have edges there too)
            let n = [0, 1, 2].map(|i| p.base.u[i] * normal[0] + p.base.v[i] * normal[1] + p.base.n[i] * normal[2]);
            if (n[0] * f.n[0] + n[1] * f.n[1] + n[2] * f.n[2]).abs() > 1.0 - num!(angle.parallel.model) {
                return None;
            }
        }
        std::iter::once(&face.outer).chain(&face.inner).flatten().find_map(|(e, _)| {
            let on: Option<Vec<[f64; 2]>> = crate::fillet::curve(&p.solid, e.0).2.iter().map(|q| {
                let w = p.base.at(q[0], q[1], q[2]);
                let d = [0, 1, 2].map(|i| w[i] - f.o[i]);
                let by = |a: [f64; 3]| d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
                (by(f.n).abs() < num!(angle.parallel.model_side_of_face)).then(|| [by(f.u), by(f.v)])
            }).collect();
            on.and_then(|q| self.side_along(&q))
        })
    }

    // the line or circle of the open sketch on which all these points lie
    fn side_along(&self, points: &[[f64; 2]]) -> Option<(bool, usize)> {
        let s = self.step();
        let on = |p: &Piece| points.iter().all(|q| p.dist(*q) <= num!(length.lies_on.model_side_along));
        (0..s.lines.len()).find(|&i| s.aux_lines.get(i).is_none_or(|a| *a == 0) && on(&s.side(i))).map(|i| (false, i)).or_else(|| {
            (0..s.circles.len()).find(|&i| {
                let (c, r) = s.circle(i);
                s.aux_circles.get(i).is_none_or(|a| *a == 0) && on(&walk(&Outline::Circle(c, r))[0])
            }).map(|i| (true, i))
        })
    }
}

inner_fields!(SideLean { circle, n, value, reach });
