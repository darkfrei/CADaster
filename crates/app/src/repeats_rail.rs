// where the members of an array along something stand: an edge of a part (Rail), or the wall line of a turned body (Wall). Both are
// pieces that run on into each other (Run), walked by their length.
use super::*;
use crate::doc::WallPiece;

// ---------------------------------------------------------------- edges as lengths

/// a piece of an edge: at(0..1) is the point and the way it runs there; `long` its length; `table`: the length from
/// the start to k / pieces when it is not walked evenly
pub(super) struct Run<'a> {
    at: Box<dyn Fn(f64) -> (V3, V3) + 'a>,
    table: Vec<f64>,
    long: f64,
    back: bool,
    edge: u32,
}

#[allow(dead_code)] const PIECES: usize = cadaster_kernel::numbers::DEFAULT.samples.along.model_pieces as usize;
/// Gauss, four points
const GAUSS: [(f64, f64); 4] = [(0.069_431_844_202_973_71, 0.173_927_422_568_726_93), (0.330_009_478_207_571_87, 0.326_072_577_431_273_07), (0.669_990_521_792_428_1, 0.326_072_577_431_273_07), (0.930_568_155_797_026_3, 0.173_927_422_568_726_93)];

impl<'a> Run<'a> {
    fn new(body: &'a Body, e: u32) -> Run<'a> {
        let (a, b) = body.edge_ends(EdgeId(e), false);
        let [p, q] = [a, b].map(|v| body.vertices[v.0 as usize]);
        let round = |c: V3, axis: V3, turn: f64| -> Box<dyn Fn(f64) -> (V3, V3) + 'a> {
            let (x, y) = (sub(p, c), cross(axis, sub(p, c)));
            Box::new(move |s| {
                let (sin, cos) = (turn * s).sin_cos();
                (on(on(c, x, cos), y, sin), on(x.map(|v| -v * sin * turn), y, cos * turn))
            })
        };
        let place = |c: V3, x: V3, y: V3, r: V3| (dot(sub(r, c), y) / dot(y, y)).atan2(dot(sub(r, c), x) / dot(x, x));
        let (at, even): (Box<dyn Fn(f64) -> (V3, V3) + 'a>, bool) = match &body.edges[e as usize] {
            Edge::Line { .. } => (Box::new(move |s| (on(p, sub(q, p), s), sub(q, p))), true),
            Edge::Circle { center, axis, .. } => (round(*center, *axis, TAU), true),
            Edge::Arc { center, axis, .. } => (round(*center, *axis, dot(cross(sub(p, *center), sub(q, *center)), *axis).atan2(dot(sub(p, *center), sub(q, *center))).rem_euclid(TAU)), true),
            Edge::Helix { angle, rise, .. } => {
                let (angle, rise) = (*angle, *rise);
                (Box::new(move |s| {
                    let (sin, cos) = (angle * s).sin_cos();
                    let r = [p[0] * cos - p[1] * sin, p[0] * sin + p[1] * cos];
                    ([r[0], r[1], p[2] + rise * s], [-r[1] * angle, r[0] * angle, rise])
                }), true)
            }
            Edge::Ellipse { center, major, minor, .. } | Edge::EllipseArc { center, major, minor, .. } => {
                let (c, x, y) = (*center, *major, *minor);
                let from = place(c, x, y, p);
                let turn = if a == b { TAU } else { (place(c, x, y, q) - from).rem_euclid(TAU) };
                (Box::new(move |s| {
                    let (sin, cos) = (from + turn * s).sin_cos();
                    (on(on(c, x, cos), y, sin), on(x.map(|v| -v * sin * turn), y, cos * turn))
                }), false)
            }
            Edge::Hyperbola { center, axis, refdir, a, b, .. } => {
                let (c, x, y, a, b) = (*center, *refdir, cross(*axis, *refdir), *a, *b);
                let [from, to] = [p, q].map(|r| (dot(sub(r, c), y) / b).asinh());
                (Box::new(move |s| {
                    let t = from + (to - from) * s;
                    (on(on(c, x, a * t.cosh()), y, b * t.sinh()), on(x.map(|v| v * a * t.sinh() * (to - from)), y, b * t.cosh() * (to - from)))
                }), false)
            }
            Edge::Parabola { apex, axis, refdir, focal, .. } => {
                let (c, x, y, f) = (*apex, *refdir, cross(*axis, *refdir), *focal);
                let [from, to] = [p, q].map(|r| dot(sub(r, c), y) / (2.0 * f));
                (Box::new(move |s| {
                    let t = from + (to - from) * s;
                    (on(on(c, x, f * t * t), y, 2.0 * f * t), on(x.map(|v| v * 2.0 * f * t * (to - from)), y, 2.0 * f * (to - from)))
                }), false)
            }
            Edge::Spline { curve, range, .. } => {
                let [from, to] = *range;
                (Box::new(move |s| {
                    let (r, d) = curve.with_slope(from + (to - from) * s);
                    (r, d.map(|v| v * (to - from)))
                }), false)
            }
        };
        Run::of(at, even, e)
    }

    /// `even`: equal steps of the parameter are equal lengths
    fn of(at: Box<dyn Fn(f64) -> (V3, V3) + 'a>, even: bool, e: u32) -> Run<'a> {
        let mut run = Run { at, table: vec![], long: 0.0, back: false, edge: e };
        if even {
            run.long = len((run.at)(0.0).1);
            return run;
        }
        let mut table = vec![0.0];
        for k in 0..int!(samples.along.model_pieces, usize) {
            table.push(table[k] + run.stretch(k as f64 / int!(samples.along.model_pieces, usize) as f64, (k + 1) as f64 / int!(samples.along.model_pieces, usize) as f64));
        }
        (run.long, run.table) = (table[int!(samples.along.model_pieces, usize)], table);
        run
    }

    fn stretch(&self, a: f64, b: f64) -> f64 {
        GAUSS.iter().map(|(x, w)| w * len((self.at)(a + (b - a) * x).1)).sum::<f64>() * (b - a)
    }

    /// the point `far` mm after the start of the piece, and the way it goes on there
    fn walk(&self, far: f64) -> (V3, V3) {
        let far = if self.back { self.long - far } else { far }.clamp(0.0, self.long);
        let s = match self.table.is_empty() {
            true => far / self.long.max(num!(guard.division.mesh)),
            false => {
                let k = self.table.partition_point(|l| *l <= far).clamp(1, int!(samples.along.model_pieces, usize)) - 1;
                let from = k as f64 / int!(samples.along.model_pieces, usize) as f64;
                let mut s = from;
                for _ in 0..int!(steps.newton.model_walk) {
                    let off = far - self.table[k] - self.stretch(from, s);
                    let step = off / len((self.at)(s).1).max(num!(guard.division.mesh));
                    s = (s + step).clamp(0.0, 1.0);
                    if step.abs() < num!(iterate.param_still.boolean) {
                        break;
                    }
                }
                s
            }
        };
        let (p, d) = (self.at)(s);
        (p, if self.back { d.map(|x| -x) } else { d })
    }
}

/// the edge and those it runs on into smoothly, in the order they follow each other in the direction of the named one;
/// and whether they close
fn runs(body: &Body, edge: u32) -> (Vec<Run<'_>>, bool) {
    let ids = kernel::tangent_chain(body, EdgeId(edge)).map(|v| v.iter().map(|e| e.0).collect::<Vec<_>>()).unwrap_or_default();
    let ids = if ids.contains(&edge) { ids } else { vec![edge] };
    let ends = |e: u32| body.edge_ends(EdgeId(e), false);
    let mut out: Vec<Run> = ids.iter().map(|e| Run::new(body, *e)).collect();
    let n = out.len();
    if n == 1 {
        let (a, b) = ends(edge);
        return (out, a == b);
    }
    // each goes from the end it shares with the one before to the one it shares with the next
    for k in 0..n {
        let (a, b) = ends(ids[k]);
        let has = |e: u32, v: kernel::VertexId| ends(e).0 == v || ends(e).1 == v;
        out[k].back = match k + 1 < n {
            true => !has(ids[k + 1], b) || (has(ids[k + 1], a) && k > 0 && has(ids[k - 1], b)),
            false => {
                let last = ends(ids[k - 1]);
                let came = if out[k - 1].back { last.0 } else { last.1 };
                a != came
            }
        };
    }
    let end = |r: &Run, last: bool| if r.back != last { ends(r.edge).1 } else { ends(r.edge).0 };
    let closed = end(&out[0], false) == end(&out[n - 1], true);
    // the named edge runs forward, and round a rim it is the first
    if out[ids.iter().position(|e| *e == edge).unwrap_or(0)].back {
        out.reverse();
        out.iter_mut().for_each(|r| r.back = !r.back);
    }
    if closed {
        let k = out.iter().position(|r| r.edge == edge).unwrap_or(0);
        out.rotate_left(k);
    }
    (out, closed)
}

/// the way out of the body on a screw face (the side of a twisted pull) at a point of it. The other faces: measure.rs
fn screw_normal(gen: &kernel::Generator, angle: f64, rise: f64, outward: bool, p: V3) -> Option<V3> {
    let turned = |a: f64, v: [f64; 2]| {
        let (s, c) = a.sin_cos();
        [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
    };
    if rise.abs() < num!(angle.parallel.solids) {
        return None;
    }
    // where on the generator, and how far along the screw: the point turned back lies on the generator
    let (s, along) = match gen {
        kernel::Generator::Line { from, to } => {
            let d = sub(*to, *from);
            let at = |u: f64| (p[2] - from[2] - u * d[2]) / rise;
            let off = |u: f64| {
                let q = turned(-angle * at(u), [p[0], p[1]]);
                (q[0] - from[0] - u * d[0]).hypot(q[1] - from[1] - u * d[1])
            };
            let s = match d[2].abs() < num!(angle.parallel.solids) {
                true => at(0.0),
                false => {
                    let k = (0..=int!(samples.along.model_screw_normal)).min_by(|a, b| off(*a as f64 / int!(samples.along.model_screw_normal, usize) as f64).total_cmp(&off(*b as f64 / int!(samples.along.model_screw_normal, usize) as f64))).unwrap_or(0) as f64 / int!(samples.along.model_screw_normal, usize) as f64;
                    let (mut a, mut b) = (k - num!(param.difference_step.model_screw_normal), k + num!(param.difference_step.model_screw_normal));
                    for _ in 0..int!(steps.bisection.model_screw_normal) {
                        let (x, y) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
                        if off(x) < off(y) { b = y } else { a = x }
                    }
                    at((a + b) / 2.0)
                }
            };
            (s, d)
        }
        kernel::Generator::Arc { center, z, sweep, .. } => {
            let s = (p[2] - z) / rise;
            let q = turned(-angle * s, [p[0], p[1]]);
            let r = [q[0] - center[0], q[1] - center[1]];
            (s, [-r[1] * sweep.signum(), r[0] * sweep.signum(), 0.0])
        }
    };
    let g = turned(angle * s, [along[0], along[1]]);
    let n = unit(cross([g[0], g[1], along[2]], [-p[1] * angle, p[0] * angle, rise]))?;
    Some(if outward { n } else { n.map(|x| -x) })
}

fn normal_of(face: &kernel::Face, p: V3) -> Option<V3> {
    match &face.surface {
        Surface::Screw { gen, angle, rise } => screw_normal(gen, *angle, *rise, face.outward, p),
        _ => crate::measure::normal_at(face, p),
    }
}

/// how far it is from one of `n` members to the next: the last one stands at `to`, but for a closed line that is taken whole
fn step_of(n: usize, long: f64, from: f64, to: f64, closed: bool) -> f64 {
    let around = closed && (to - from).abs() > num!(param.inside.model_places_2) - num!(param.inside.model_places);
    (to - from) * long / if around { n } else { n.max(2) - 1 } as f64
}

/// the point `far` mm along these pieces: the piece it lies on, the point, and the way the line goes on there
fn walked<'r, 'a>(runs: &'r [Run<'a>], long: f64, mut far: f64) -> (&'r Run<'a>, V3, V3) {
    let mut at = runs.len() - 1;
    for (i, r) in runs.iter().enumerate() {
        if far <= r.long + num!(param.inside.model_places) * long || i == at {
            at = i;
            break;
        }
        far -= r.long;
    }
    let (p, way) = runs[at].walk(far);
    (&runs[at], p, way)
}

/// the place at p with Z along z and X along `way`, as `put` shows both. None: they are no two directions
fn standing(put: &dyn Fn(V3) -> V3, p: V3, z: V3, way: V3) -> Option<Pose> {
    let o = put(p);
    let vector = |v: V3| unit(sub(put(on(p, v, 1.0)), o));
    let (z, t) = (vector(z)?, vector(unit(way)?)?);
    let x = unit(on(t, z, -dot(t, z)))?;
    let y = cross(z, x);
    Some(([[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]], o))
}

/// a part as its edges are numbered, for an array along one of them
pub(super) struct Rail<'a> {
    doc: &'a Doc,
    body: Body,
    frame: Frame,
}

impl<'a> Rail<'a> {
    pub(super) fn of(doc: &'a Doc) -> Result<Rail<'a>, String> {
        let (body, frame) = doc.bare_body()?;
        Ok(Rail { doc, body, frame })
    }

    /// `n` places along the edge, in the coordinates of the part; and the edge as it is kept
    #[allow(clippy::too_many_arguments)]
    pub(super) fn places(&self, edge: &Pick, edges: usize, n: usize, from: f64, to: f64, normal: bool, face: Option<&FaceWord>) -> Result<(Vec<Pose>, Pick), String> {
        // (an edge of a twisted wall has no mark to know it by: only its number)
        if matches!(edge, Pick::Edge(_, None)) && edges != 0 && edges != self.body.edges.len() {
            return Err(format!("{}: the part has {} edges now and had {edges}: name the edge anew (array row <array> edge <id>)", edge.text(), self.body.edges.len()));
        }
        let (e, kept) = crate::fillet::refind(&self.body, &self.frame, edge)?;
        let (runs, closed) = runs(&self.body, e);
        let uses = crate::fillet::uses(&self.body);
        let long: f64 = runs.iter().map(|r| r.long).sum();
        let step = step_of(n, long, from, to, closed);
        // the face of the first member; the others lie on the faces that go on from it
        let side = match face.filter(|_| normal) {
            None => 0,
            Some(w) => {
                let meant = self.doc.bare_faces(&self.body, &self.frame, w)?;
                uses[e as usize].iter().position(|f| f.is_some_and(|f| meant.contains(&f))).ok_or(format!("{} does not lie at edge {e} (the word edges says between which faces it lies)", w.text()))?
            }
        };
        let start = runs.iter().find(|r| r.edge == e).is_some_and(|r| r.back);
        let mut out = vec![];
        for k in 0..n {
            let (run, p, way) = walked(&runs, long, from * long + step * k as f64);
            let put = |q: V3| self.doc.shown_point(self.frame.at(q[0], q[1], q[2]));
            let o = put(p);
            if !normal {
                out.push((ID, o));
                continue;
            }
            // an edge that runs the other way has its faces the other way round
            let side = if run.back == start { side } else { 1 - side };
            let f = uses[run.edge as usize][side].or(uses[run.edge as usize][1 - side]).ok_or(format!("edge {} has no face", run.edge))?;
            let z = normal_of(&self.body.faces[f as usize], p).ok_or(format!("the face at edge {} has no direction in one place (a tip or a pole): orient keep places without it", run.edge))?;
            out.push(standing(&put, p, z, way).ok_or(format!("edge {} runs square to its face in one place", run.edge))?);
        }
        Ok((out, kept))
    }
}

// ---------------------------------------------------------------- the wall line of a turned body

/// lines of the outline that run on smoothly into each other, in their order
pub(super) struct Line {
    /// its pieces, and is each walked against the way it was drawn
    pieces: Vec<(WallPiece, bool)>,
    closed: bool,
}

/// the wall of a turned body: the outline it was turned from without what lies on the axis, cut where it has corners
pub(super) struct Wall<'a> {
    doc: &'a Doc,
    frame: Frame,
    lines: Vec<Line>,
}

impl<'a> Wall<'a> {
    pub(super) fn of(doc: &'a Doc) -> Result<Wall<'a>, String> {
        use cadaster_kernel::plane::{dist, dot, unit};
        let (frame, pieces) = doc.turned_outline()?;
        // each as it is walked with the material on its left: (where it begins, where it ends, the ways there)
        let seen = |w: &WallPiece| match w.left {
            true => (w.piece.start(), w.piece.end(), w.piece.way(false), w.piece.way(true)),
            false => (w.piece.end(), w.piece.start(), w.piece.way(true).map(|x| -x), w.piece.way(false).map(|x| -x)),
        };
        let ends: Vec<_> = pieces.iter().map(seen).collect();
        let goes_on = |a: usize, b: usize| {
            let (a, b) = (&ends[a], &ends[b]);
            dist(a.1, b.0) < num!(length.same_point.model) && dot(unit(a.3), unit(b.2)) > 1.0 - num!(angle.tangent.lean_smooth) * num!(angle.tangent.lean_smooth) / 2.0
        };
        let n = pieces.len();
        let mut left: Vec<Option<WallPiece>> = pieces.into_iter().map(Some).collect();
        let mut lines = vec![];
        for first in 0..n {
            if left[first].is_none() {
                continue;
            }
            // back to where the line begins (round a closed one: to this piece again)
            let (mut start, mut closed) = (first, false);
            for _ in 0..n {
                let Some(b) = (0..n).find(|&b| goes_on(b, start) && left[b].is_some()) else { break };
                start = b;
                closed = b == first;
                if closed {
                    break;
                }
            }
            let mut at = Some(start);
            let mut chain = vec![];
            while let Some(k) = at {
                if let Some(w) = left[k].take() {
                    let back = !w.left;
                    chain.push((w, back));
                }
                at = (0..n).find(|&b| left[b].is_some() && goes_on(k, b));
            }
            // it goes up the axis; a floor or a rim goes outwards
            let (p, q) = (ends[start].0, chain.last().map_or(ends[start].1, |c| seen(&c.0).1));
            let rise = q[1] - p[1];
            if !closed && (rise < -num!(length.lies_on.model) || rise.abs() <= num!(length.lies_on.model) && q[0].abs() < p[0].abs()) {
                chain.reverse();
                chain.iter_mut().for_each(|c| c.1 = !c.1);
            }
            lines.push(Line { pieces: chain, closed });
        }
        Ok(Wall { doc, frame, lines })
    }

    /// the lines in words: "line 1 (from 40 0 to 60 80), ..."
    fn words(&self) -> String {
        let at = |p: [f64; 2]| format!("{} {}", short(p[0]), short(p[1]));
        self.lines.iter().map(|l| {
            let numbers: Vec<String> = l.pieces.iter().map(|p| p.0.line.to_string()).collect();
            let end = |k: usize, last: bool| { let (w, back) = &l.pieces[k]; if *back != last { w.piece.end() } else { w.piece.start() } };
            format!("piece {} (from {} to {})", numbers.join(" or "), at(end(0, false)), at(end(l.pieces.len() - 1, true)))
        }).collect::<Vec<_>>().join(", ")
    }

    /// is it flat, square to the axis: a floor or a rim
    fn flat(l: &Line) -> bool {
        l.pieces.iter().all(|(w, _)| (w.piece.end()[1] - w.piece.start()[1]).abs() < num!(length.lies_on.model) && matches!(w.piece, crate::regions::Piece::Seg(..)))
    }

    /// the one line that is meant when none is named, as the number of its first piece: the only one, or the only one that is no floor and no rim
    pub(super) fn only(&self) -> Result<usize, String> {
        let up: Vec<&Line> = self.lines.iter().filter(|l| !Wall::flat(l)).collect();
        match (&self.lines[..], &up[..]) {
            ([one], _) | (_, &[one]) => Ok(one.pieces[0].0.line),
            _ => Err(format!("array: the outline of {} has corners: say which line of its wall is meant, piece <n>. It has {} (x is the radius, y the height in the sketch it was turned from)", self.doc.name, self.words())),
        }
    }

    /// `n` places along the line with this piece, in the coordinates of the part
    pub(super) fn places(&self, piece: usize, n: usize, from: f64, to: f64, normal: bool) -> Result<Vec<Pose>, String> {
        let line = self.lines.iter().find(|l| l.pieces.iter().any(|p| p.0.line == piece)).ok_or_else(|| format!("piece {piece} is no line of the wall of {}. It has {}", self.doc.name, self.words()))?;
        let f = &self.frame;
        let way = |d: [f64; 2]| [0, 1, 2].map(|k| f.u[k] * d[0] + f.v[k] * d[1]);
        let mut runs: Vec<Run> = line.pieces.iter().map(|(w, back)| {
            let piece = w.piece;
            let even = !matches!(piece, crate::regions::Piece::Curve(_));
            let at = move |s: f64| {
                let (p, d) = piece.walk(s);
                (f.at(p[0], p[1], 0.0), way(d))
            };
            Run { back: *back, ..Run::of(Box::new(at), even, w.line as u32) }
        }).collect();
        if line.closed {
            let k = line.pieces.iter().position(|p| p.0.line == piece).unwrap_or(0);
            runs.rotate_left(k);
        }
        let long: f64 = runs.iter().map(|r| r.long).sum();
        let step = step_of(n, long, from, to, line.closed);
        let put = |q: V3| self.doc.shown_point(q);
        (0..n).map(|k| {
            let (run, p, way) = walked(&runs, long, from * long + step * k as f64);
            if !normal {
                return Ok((ID, put(p)));
            }
            // out of the material: to the right of the way it was drawn when the material lies on the left of that
            let left = line.pieces.iter().find(|w| w.0.line as u32 == run.edge).is_some_and(|w| w.0.left);
            let out = cross(way, f.n).map(|x| if left != run.back { x } else { -x });
            standing(&put, p, unit(out).ok_or("the wall line stands still in one place")?, way).ok_or(String::from("the wall line has no direction in one place"))
        }).collect()
    }
}
