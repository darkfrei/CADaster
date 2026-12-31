// `roundcorner line <a> <b> radius <r>`: the corner where two straight lines of the open sketch meet is rounded.
//
//   WHAT IS MADE   both lines end where the circle of the radius touches them, and between these two places stands a true arc of the outline
//                  with a new number (the last one). The two lines keep their numbers; a set size of one takes its new length
//   WHERE          the arc goes into the chain the two lines belong to, so the outline stays one outline. Two lines that were drawn apart
//                  and only end in one place: the arc is a chain of its own between them
//   REFUSED        not two straight lines that end in one place; a third line there; a radius that leaves nothing of a side
use super::*;
use cadaster_kernel::plane::{add, cross, dot, len, scale, sub};

type P = [f64; 2];

/// the words behind `roundcorner`: the two lines and the radius
fn read(args: &[&str]) -> Result<([usize; 2], f64), String> {
    let bad = || String::from("roundcorner: roundcorner line 0 1 radius 2   (the two lines that meet in the corner)");
    let ["line", a, b, "radius", r] = args else { return Err(bad()) };
    let n = |w: &str| w.parse::<usize>().map_err(|_| bad());
    Ok(([n(a)?, n(b)?], r.replace(',', ".").parse::<f64>().ok().filter(|r| r.is_finite()).ok_or_else(bad)?))
}

/// the rounding of one corner, as it would be
pub(crate) struct Rounded {
    /// line a, line b; which of their ends is the corner (0: start, 1: end)
    lines: [usize; 2],
    end: [usize; 2],
    /// where line a and line b end after it
    pub(crate) touch: [P; 2],
    /// the bulge of the arc that goes from the first of these places to the second
    pub(crate) bulge: f64,
}

impl Step {
    pub(crate) fn rounding_of(&self, [a, b]: [usize; 2], radius: f64) -> Result<Rounded, String> {
        for i in [a, b] {
            self.known_piece(false, i)?;
            if !self.straight(i) {
                return Err(format!("line {i} is an arc or a curve: a corner is rounded between two straight lines"));
            }
        }
        if a == b {
            return Err(String::from("a corner has two lines: name both"));
        }
        if radius <= 0.0 {
            return Err(String::from("the radius is a size in mm above 0"));
        }
        let near = |p: P, q: P| len(sub(p, q)) <= num!(length.same_point.model);
        let ends = |i: usize| [self.line(i).0, self.line(i).1];
        let (pa, pb) = (ends(a), ends(b));
        let Some((i, j)) = [(1, 0), (0, 1), (1, 1), (0, 0)].into_iter().find(|&(i, j)| near(pa[i], pb[j])) else {
            return Err(format!("lines {a} and {b} do not meet: there is no corner between them"));
        };
        let corner = pa[i];
        if self.aux_lines[a] != self.aux_lines[b] {
            return Err(format!("one of the lines {a} and {b} is auxiliary and the other is not: they make no corner of an outline"));
        }
        if let Some(c) = self.lines_there().find(|&c| c != a && c != b && self.aux_lines[c] == self.aux_lines[a] && ends(c).iter().any(|&p| near(p, corner))) {
            return Err(format!("line {c} ends in this corner too: a corner to round has two lines"));
        }
        let (u, v) = (sub(pa[1 - i], corner), sub(pb[1 - j], corner));
        let long = [len(u), len(v)];
        let (u, v) = (scale(u, 1.0 / long[0]), scale(v, 1.0 / long[1]));
        // (the angle inside the corner, between 0 and a half turn)
        let inside = cross(u, v).abs().atan2(dot(u, v));
        if inside < num!(angle.mesh_step.model_arc_step) / 100.0 || std::f64::consts::PI - inside < num!(angle.mesh_step.model_arc_step) / 100.0 {
            return Err(format!("lines {a} and {b} run in one line: there is no corner to round"));
        }
        let half = (inside / 2.0).tan();
        let cut = radius / half;
        let short_side = if long[0] <= long[1] { 0 } else { 1 };
        if cut > long[short_side] - num!(length.smallest_size.solids) {
            let most = (long[short_side] * half * 100.0).floor() / 100.0;
            return Err(format!("radius {} mm is too large for the shorter side (line {}, {} mm): here the radius stays below {} mm", short(radius), [a, b][short_side], short(long[short_side]), short(most)));
        }
        let touch = [add(corner, scale(u, cut)), add(corner, scale(v, cut))].map(|p| p.map(crate::drawing::clean));
        // (along line a into the corner and out along line b: a left turn is an arc counter-clockwise)
        let turn = if cross(v, u) > 0.0 { 1.0 } else { -1.0 };
        Ok(Rounded { lines: [a, b], end: [i, j], touch, bulge: turn * ((std::f64::consts::PI - inside) / 4.0).tan() })
    }

    fn round_corner(&mut self, lines: [usize; 2], radius: f64) -> Result<String, String> {
        let Rounded { lines, mut end, mut touch, mut bulge } = self.rounding_of(lines, radius)?;
        let mut lines = lines;
        let point = |s: &Step, k: usize, lines: [usize; 2], end: [usize; 2]| s.lines[lines[k]][end[k]];
        // the line that comes into the corner is the first one, when one does and the other goes out of it
        if end == [0, 1] {
            (lines, end, touch, bulge) = ([lines[1], lines[0]], [1, 0], [touch[1], touch[0]], -bulge);
        }
        let old = [point(self, 0, lines, end), point(self, 1, lines, end)];
        let new = touch.map(|p| self.sk.point(p[0], p[1]));
        let together = old[0] == old[1] && end == [1, 0];
        for chain in &mut self.closed {
            let (Closed::Path(ids) | Closed::Open(ids)) = chain else { continue };
            if together {
                if let Some(k) = ids.iter().position(|&q| q == old[0]) {
                    ids.splice(k..=k, new);
                }
            } else {
                for k in 0..2 {
                    ids.iter_mut().filter(|q| **q == old[k]).for_each(|q| *q = new[k]);
                }
            }
        }
        if !together {
            self.closed.push(Closed::Open(new.to_vec()));
        }
        // level, upright and a set size of a line go on to its new end
        let rules = self.sk.numbers().2.to_vec();
        for k in 0..2 {
            let line = lines[k];
            let was = self.lines[line];
            let mut now = was;
            now[end[k]] = new[k];
            let on = |x: usize, y: usize| (x == was[0] && y == was[1]) || (x == was[1] && y == was[0]);
            let put = |x: usize| if x == old[k] { new[k] } else { x };
            let long = len(sub(self.line(line).0, self.line(line).1)) - len(sub(touch[k], [self.sk.at(old[k]).0, self.sk.at(old[k]).1]));
            for (n, r) in rules.iter().enumerate() {
                match *r {
                    Rule::Level(x, y) if on(x, y) => self.sk.set_rule(n, Rule::Level(put(x), put(y))),
                    Rule::Plumb(x, y) if on(x, y) => self.sk.set_rule(n, Rule::Plumb(put(x), put(y))),
                    Rule::Dist(x, y, _) if on(x, y) && self.len_rule[line] == Some(n) => self.sk.set_rule(n, Rule::Dist(put(x), put(y), long)),
                    _ => {}
                }
            }
            self.lines[line] = now;
        }
        // (the old corner stands where it was: a point on which nothing stands counts as no free move)
        for (k, &p) in old.iter().enumerate() {
            if k == 0 || p != old[0] {
                let at = self.sk.at(p);
                self.sk.rule(Rule::Fix(p, at.0, at.1));
            }
        }
        self.lines.push(new);
        self.bulge.push(bulge);
        self.aux_lines.push(self.aux_lines[lines[0]]);
        self.len_rule.push(None);
        let r = self.sk.solve();
        if !matches!(r.status, Status::Solved) {
            return Err(String::from("refused: the sizes of this sketch do not allow it"));
        }
        self.freedom = r.freedom;
        self.curves_kept()?;
        self.refresh_regions()?;
        Ok(format!("corner of lines {} and {} rounded with radius {}: arc {}", lines[0], lines[1], short(radius), self.lines.len() - 1))
    }
}

impl Doc {
    /// the word `roundcorner` on the open sketch. A refused line changes nothing
    pub(super) fn round_corner(&mut self, args: &[&str]) -> Result<String, String> {
        let (lines, radius) = read(args)?;
        let before = self.clone();
        let done = self.step_mut().round_corner(lines, radius).and_then(|said| match self.steps.iter().any(|s| s.height.is_some()) {
            true => self.sketch_changed(self.step().height.is_some()).map(|()| format!("{said}; {}", self.about())).map_err(|e| format!("the body made of this sketch cannot be made with the round corner: {e}. Nothing is changed")),
            false => Ok(said),
        });
        done.map_err(|e| {
            *self = before;
            format!("roundcorner: {e}")
        })
    }

    /// the two places and the bulge of the arc a rounding would make, for drawing; else why it cannot be
    pub(crate) fn corner_shown(&self, lines: [usize; 2], radius: f64) -> Result<Rounded, String> {
        self.step().rounding_of(lines, radius)
    }
}
