// One thing standing in many places: ARRAYS, and bodies that take material away (NEGATIVE bodies).
//
// An ARRAY is ONE row of the tree (Kind::Array). It holds its SOURCE (a row of the project: a part, an
// instance, an assembly, another array) and its MEMBERS, and says how they stand:
//   array row <source> line dx <mm> dy <mm> dz <mm> count <n> [line2 dx .. dy .. dz .. count2 <m>]
//   array row <source> line to <x> <y> <z> count <n>          (the last one stands this far from the first)
//   array row <source> around axis x|y|z [at <x> <y> <z>] count <n> [angle <deg> | step <deg>]
//   array row <source> helix axis x|y|z [at ..] count <n> step <deg> rise <mm>
//   array row <source> along edge <id> of <part> count <n> [from <0..1>] [to <0..1>] [orient normal|keep] [face <face>]
//   array row <array> count 12 | step 20 | dx 5 | skip 3 5 | skip off ...       (other numbers, the same row)
//   array row <array> apart                                                     (ordinary copies)
//   negative row <tool> [<tool> ..] of <part> | negative row <tool> off
//   negative hole diameter <mm> depth <mm> [mouth fillet|chamfer <mm>] [bottom flat | bottom cone <deg>] [at ..] [normal ..] [of <part>]
//
// How it is kept. The log has these lines and nothing about single members: a replay makes them again with
// the same names. The source is member 1 and lies in the row of the array; every other member is an INSTANCE
// row (of an assembly: an assembly with instances) that `sync_arrays` makes and takes away and `place_members`
// puts in place. A member is known by its two numbers in the array (along the first and the second way) and
// the label of the row it repeats: `Array::labels`. A member that goes and comes back has its old label.
//
// How members cut. A part that is cut by another one keeps the NAME of the tool (Doc::combined, `cut`).
// (`negative` does the same with the letter n in place of c: such a tool is not drilled by bolts.)
// Project::hand_tools hands over the body of that row, and with `twins` the bodies of all rows that
// repeat it: so an array of a tool cuts n times with no word about it anywhere. `together` makes one tool of members
// that stand clear of each other: one boolean and not n. Bolts and the word `hole` need nothing: their hidden cylinder
// goes with every instance (cut_negatives).
use super::*;
use crate::fillet::{FaceWord, Pick};
use crate::pairs::{self, Ctx, Form, Norm, Out, Pairs, REST};
use cadaster_kernel::{self as kernel, Body, Edge, EdgeId, Surface};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::f64::consts::TAU;

type V3 = [f64; 3];
/// a member: its place along the first and the second way, from 0. (0, 0) is the source
pub type Key = (usize, usize);

/// how the members of an array stand
#[derive(Clone, Debug, PartialEq)]
pub enum Way {
    /// `whole`: `by` is the way from the first to the last one, else the step from one to the next
    Line { by: V3, whole: bool, second: Option<(V3, usize)> },
    /// `step`: the angle from one to the next, else `angle` is that of all together (360: a full circle)
    Around { axis: usize, at: V3, angle: f64, step: bool },
    Helix { axis: usize, at: V3, step: f64, rise: f64 },
    /// at equal distances along an edge of a part. `edges`: how many edges the part had
    Along { part: String, edge: Pick, edges: usize, from: f64, to: f64, normal: bool, face: Option<FaceWord> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Array {
    /// the label of the row that is repeated
    pub source: String,
    pub way: Way,
    pub count: usize,
    /// the members that are switched off
    pub skip: BTreeSet<Key>,
    /// the label of the row that repeats this row (its label) in this member; also of members that are not there now
    pub(super) labels: BTreeMap<(Key, String), String>,
    /// the place the first member has by the array itself (along an edge): the source stands there, moved by what
    /// the person moved it
    first: Pose,
}

/// the most members of one array
const MOST: usize = 2000;

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn on(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: V3) -> Option<V3> {
    let l = len(a);
    (l > num!(guard.direction.solids)).then(|| a.map(|x| x / l))
}

/// first `b`, then `a`
pub(super) fn after(a: &Pose, b: &Pose) -> Pose {
    if *a == (ID, [0.0; 3]) {
        return *b;
    }
    let p = apply(&a.0, b.1);
    (mul(&a.0, &b.0), on(p, a.1, 1.0))
}

pub(super) fn inverse(a: &Pose) -> Pose {
    let m = back(&a.0);
    let p = apply(&m, a.1);
    (m, p.map(|x| -x))
}

fn nums(v: V3) -> String {
    format!("{} {} {}", short(v[0]), short(v[1]), short(v[2]))
}

use crate::doc::short;

impl Array {
    fn second(&self) -> usize {
        match &self.way {
            Way::Line { second: Some((_, m)), .. } => *m,
            _ => 1,
        }
    }

    /// how many places it has, skipped ones too
    pub fn places(&self) -> usize {
        self.count * self.second()
    }

    /// how many members there are (the source is one)
    pub fn members(&self) -> usize {
        self.places() - self.skip.iter().filter(|k| k.0 < self.count && k.1 < self.second()).count()
    }

    /// the number of a member as the person says it: from 1, the second way after the first
    pub fn number(&self, k: Key) -> usize {
        k.0 + k.1 * self.count + 1
    }

    fn key(&self, number: usize) -> Option<Key> {
        (1..=self.places()).contains(&number).then(|| ((number - 1) % self.count, (number - 1) / self.count))
    }

    fn keys(&self) -> impl Iterator<Item = Key> + '_ {
        (0..self.second()).flat_map(|j| (0..self.count).map(move |i| (i, j)))
    }

    /// the angle from one to the next (around)
    fn turn_step(&self, angle: f64, step: bool) -> f64 {
        match step {
            true => angle,
            // a full circle: the last one does not lie on the first
            false if (angle.abs() - 360.0).abs() < num!(angle.full_turn.solids) => angle / self.count as f64,
            false => angle / (self.count.max(2) - 1) as f64,
        }
    }

    /// how it stands, in words
    pub fn words(&self) -> String {
        let n = self.count;
        let axis = |a: &usize| ["x", "y", "z"][*a];
        match &self.way {
            Way::Line { by, whole, second } => {
                let one = if *whole { format!("in a line over {}", nums(*by)) } else { format!("in a line, step {}", nums(*by)) };
                match second {
                    Some((by, m)) => format!("{n} x {m}, {one} and step {}", nums(*by)),
                    None => format!("{n} {one}"),
                }
            }
            Way::Around { axis: a, at, angle, step } => format!("{n} around {} through {}, {} deg apart", axis(a), nums(*at), short(self.turn_step(*angle, *step))),
            Way::Helix { axis: a, at, step, rise } => format!("{n} on a helix around {} through {}, step {} deg and {} mm", axis(a), nums(*at), short(*step), short(*rise)),
            Way::Along { part, edge, normal, .. } => format!("{n} along {} of {part}{}", edge.text(), if *normal { ", square to its face" } else { "" }),
        }
    }

    /// the same array without rows of its own (a copy)
    fn bare(&self) -> Array {
        Array { labels: BTreeMap::new(), ..self.clone() }
    }
}

// ---------------------------------------------------------------- edges as lengths

/// a piece of an edge: at(0..1) is the point and the way it runs there; `long` its length; `table`: the length from
/// the start to k / pieces when it is not walked evenly
struct Run<'a> {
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

/// a part as its edges are numbered, for an array along one of them
struct Rail<'a> {
    doc: &'a Doc,
    body: Body,
    frame: Frame,
}

impl<'a> Rail<'a> {
    fn of(doc: &'a Doc) -> Result<Rail<'a>, String> {
        let (body, frame) = doc.bare_body()?;
        Ok(Rail { doc, body, frame })
    }

    /// `n` places along the edge, in the coordinates of the part; and the edge as it is kept
    #[allow(clippy::too_many_arguments)]
    fn places(&self, edge: &Pick, edges: usize, n: usize, from: f64, to: f64, normal: bool, face: Option<&FaceWord>) -> Result<(Vec<Pose>, Pick), String> {
        // (an edge of a twisted wall has no mark to know it by: only its number)
        if matches!(edge, Pick::Edge(_, None)) && edges != 0 && edges != self.body.edges.len() {
            return Err(format!("{}: the part has {} edges now and had {edges}: name the edge anew (array row <array> edge <id>)", edge.text(), self.body.edges.len()));
        }
        let (e, kept) = crate::fillet::refind(&self.body, &self.frame, edge)?;
        let (runs, closed) = runs(&self.body, e);
        let uses = crate::fillet::uses(&self.body);
        let long: f64 = runs.iter().map(|r| r.long).sum();
        let around = closed && (to - from).abs() > num!(param.inside.model_places_2) - num!(param.inside.model_places);
        let step = (to - from) * long / if around { n } else { n.max(2) - 1 } as f64;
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
            let mut far = from * long + step * k as f64;
            let mut at = runs.len() - 1;
            for (i, r) in runs.iter().enumerate() {
                if far <= r.long + num!(param.inside.model_places) * long || i == at {
                    at = i;
                    break;
                }
                far -= r.long;
            }
            let run = &runs[at];
            let (p, way) = run.walk(far);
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
            let vector = |v: V3| unit(sub(put(on(p, v, 1.0)), o));
            let z = vector(z).ok_or("no direction")?;
            let t = vector(unit(way).ok_or("the edge stands still in one place")?).ok_or("no direction")?;
            let x = unit(on(t, z, -dot(t, z))).ok_or(format!("edge {} runs square to its face in one place", run.edge))?;
            let y = cross(z, x);
            out.push(([[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]], o));
        }
        Ok((out, kept))
    }
}

// ---------------------------------------------------------------- the rows of an array

fn node(name: String, parent: Option<usize>, kind: Kind, pose: Pose) -> Node {
    Node { name, parent, kind, shown: true, shift: pose.1, turn: pose.0, fixed: None, joined: vec![], folder: true, item: 0 }
}

/// everything a refused line has to put back
pub(super) type Was = (Vec<Node>, usize, usize, Option<usize>, usize, HashMap<String, (String, Vec<u32>)>, HashMap<String, u32>, Vec<Item>);

/// the part is cut by it: `cut` (c) or `negative` (n)
fn takes(how: char) -> bool {
    matches!(how, 'c' | 'n')
}

impl Project {
    /// the rows of the bodies that only stand for the material they take away (negative): bolts do not drill them
    pub(crate) fn negatives(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self.nodes.iter().filter_map(|n| match &n.kind {
            Kind::Part(d) => Some(d.combined.iter().filter(|c| c.0 == 'n').filter_map(|c| self.at_label(&c.1)).map(|i| self.owner(i)).collect::<Vec<_>>()),
            _ => None,
        }).flatten().collect();
        v.sort_unstable();
        v
    }

    /// the rows of the bodies that are the tool of a `cut` or a `negative`: fasteners never drill them (the owner's rule,
    /// 0.0.71); the part they cut gets the holes
    pub(super) fn cutters(&self) -> Vec<usize> {
        let mut v = self.negatives();
        v.extend(self.nodes.iter().filter_map(|n| match &n.kind {
            Kind::Part(d) => Some(&d.combined),
            _ => None,
        }).flatten().filter(|c| c.0 == 'c').filter_map(|c| self.at_label(&c.1)).map(|i| self.owner(i)));
        v.sort_unstable();
        v.dedup();
        v
    }

    /// do cuts hang on where these rows stand: they, or what lies in them, cut other parts by their shape or their holes,
    /// or are cut themselves by something (the tool Move says that what is cut follows the drop)
    pub(crate) fn cuts_hang_on(&self, rows: &[usize]) -> bool {
        let cutters = self.cutters();
        let moved = |i: usize| rows.iter().any(|&r| r == i || self.lies_in(i, r));
        (0..self.nodes.len()).filter(|&i| moved(i)).any(|i| cutters.contains(&i) || matches!(&self.nodes[self.owner(i)].kind, Kind::Part(d) if d.negative.is_some() || !d.combined.is_empty()))
    }

    pub fn array_of(&self, i: usize) -> Option<&Array> {
        match &self.nodes.get(i)?.kind {
            Kind::Array(a) => Some(a),
            _ => None,
        }
    }

    fn array_mut(&mut self, i: usize) -> Option<&mut Array> {
        match &mut self.nodes.get_mut(i)?.kind {
            Kind::Array(a) => Some(a),
            _ => None,
        }
    }

    pub(crate) fn at_label(&self, label: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name == label)
    }

    /// the arrays, those that lie deepest first
    fn arrays(&self) -> Vec<usize> {
        let deep = |mut i: usize| {
            let mut n = 0;
            while let Some(p) = self.nodes[i].parent {
                (i, n) = (p, n + 1);
            }
            n
        };
        let mut v: Vec<usize> = (0..self.nodes.len()).filter(|i| matches!(self.nodes[*i].kind, Kind::Array(_))).collect();
        v.sort_by_key(|&i| std::cmp::Reverse(deep(i)));
        v
    }

    /// the array this row is a member of (or lies in a member of), and the number of the member. The source is none
    pub(crate) fn member_of(&self, i: usize) -> Option<(usize, usize)> {
        let mut up = self.nodes.get(i)?.parent;
        while let Some(p) = up {
            if let Kind::Array(a) = &self.nodes[p].kind {
                if let Some(k) = a.labels.iter().find(|l| *l.1 == self.nodes[i].name) {
                    return Some((p, a.number(k.0 .0)));
                }
            }
            up = self.nodes[p].parent;
        }
        None
    }

    /// the array that has this row as its source
    pub(crate) fn source_of(&self, i: usize) -> Option<usize> {
        let p = self.nodes[i].parent?;
        self.array_of(p).filter(|a| a.source == self.nodes[i].name).map(|_| p)
    }

    /// the row and all that lies in it, what holds a row before that row
    fn rows_from(&self, top: usize) -> Vec<usize> {
        let mut out = vec![top];
        let mut k = 0;
        while k < out.len() {
            let holds = out[k];
            out.extend((0..self.nodes.len()).filter(|&c| self.nodes[c].parent == Some(holds)));
            k += 1;
        }
        out
    }

    /// makes the rows of all members and takes away those that are none any more; called after every line
    pub(super) fn sync_arrays(&mut self) {
        let order: Vec<String> = self.arrays().into_iter().map(|i| self.nodes[i].name.clone()).collect();
        for label in order {
            let Some(i) = self.at_label(&label) else { continue };
            let Some(mut a) = self.array_of(i).cloned() else { continue };
            // what was made beside the source (a copy, an instance of it) stands beside the array
            for c in 0..self.nodes.len() {
                if self.nodes[c].parent == Some(i) && self.nodes[c].name != a.source && !a.labels.values().any(|l| *l == self.nodes[c].name) {
                    self.put_out(c);
                }
            }
            let Some(src) = self.at_label(&a.source).filter(|s| self.nodes[*s].parent == Some(i)) else { continue };
            let rows: Vec<usize> = self.rows_from(src).into_iter().filter(|&r| !self.is_sketch(r)).collect();
            let mut stay = BTreeSet::new();
            let keys: Vec<Key> = a.keys().filter(|k| *k != (0, 0) && !a.skip.contains(k)).collect();
            for k in keys {
                // the row of this member for a row of the source
                let mut twin: HashMap<usize, usize> = HashMap::new();
                for &r in &rows {
                    let parent = if r == src { i } else { twin[&self.nodes[r].parent.unwrap_or(i)] };
                    let of = self.leader(r);
                    let kind = match self.nodes[r].kind {
                        Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_) => Kind::Instance(of),
                        _ => Kind::Assembly,
                    };
                    let key = (k, self.nodes[r].name.clone());
                    let there = a.labels.get(&key).and_then(|l| self.at_label(l));
                    let at = match there.filter(|&t| self.nodes[t].parent == Some(parent)) {
                        Some(t) => {
                            self.nodes[t].kind = kind;
                            t
                        }
                        None => {
                            // its old name, when it is free
                            let old = a.labels.get(&key).filter(|_| there.is_none()).cloned();
                            let name = old.unwrap_or_else(|| {
                                let (plain, under) = self.split(of);
                                self.numbered(&plain, &under)
                            });
                            let mut n = node(name, Some(parent), kind, (self.nodes[r].turn, self.nodes[r].shift));
                            n.shown = self.nodes[r].shown;
                            self.nodes.push(n);
                            self.nodes.len() - 1
                        }
                    };
                    a.labels.insert(key, self.nodes[at].name.clone());
                    stay.insert(self.nodes[at].name.clone());
                    twin.insert(r, at);
                }
            }
            let gone: Vec<String> = a.labels.values().filter(|l| !stay.contains(*l)).cloned().collect();
            if let Some(now) = self.array_mut(i) {
                *now = a;
            }
            for l in gone {
                // (its rows went with it)
                if let Some(r) = self.at_label(&l).filter(|&r| self.at_label(&label).is_some_and(|i| self.lies_in(r, i))) {
                    self.take_out(&[r]);
                }
            }
        }
    }

    // rows go, with what lies in them; the active part and the open sketch stay what they are
    fn take_out(&mut self, rows: &[usize]) {
        for &r in rows {
            let _ = self.delete(r);
        }
    }

    // a row leaves the array it lies in and stands beside it, where it stands
    fn put_out(&mut self, c: usize) {
        let Some(i) = self.nodes[c].parent else { return };
        let world = self.pose_of(c);
        self.nodes[c].parent = self.nodes[i].parent;
        let (above, was) = (self.above(c), self.pose_of(i));
        if above != was {
            (self.nodes[c].turn, self.nodes[c].shift) = seen_from(&above, &world);
        }
    }

    /// how each member stands beside the first one, in the coordinates of the array; and the place of the first by
    /// the array itself
    fn members_at(&self, a: &Array, above: &Pose) -> Result<(Vec<(Key, Pose)>, Pose, Option<Pick>), String> {
        let zero = (ID, [0.0; 3]);
        let turned = |axis: usize, deg: f64, at: V3| {
            let r = around(axis, deg);
            (r, sub(at, apply(&r, at)))
        };
        let shifted = |v: V3| (ID, v);
        Ok(match &a.way {
            Way::Line { by, whole, second } => {
                let part = |k: usize| if *whole { k as f64 / (a.count.max(2) - 1) as f64 } else { k as f64 };
                (a.keys().map(|k| (k, shifted(on(by.map(|x| x * part(k.0)), second.map_or([0.0; 3], |s| s.0), k.1 as f64)))).collect(), zero, None)
            }
            Way::Around { axis, at, angle, step } => {
                let d = a.turn_step(*angle, *step);
                (a.keys().map(|k| (k, if k.0 == 0 { zero } else { turned(*axis, d * k.0 as f64, *at) })).collect(), zero, None)
            }
            Way::Helix { axis, at, step, rise } => {
                let put = |k: usize| {
                    let (t, mut s) = turned(*axis, step * k as f64, *at);
                    s[*axis] += rise * k as f64;
                    (t, s)
                };
                (a.keys().map(|k| (k, if k.0 == 0 { zero } else { put(k.0) })).collect(), zero, None)
            }
            Way::Along { part, edge, edges, from, to, normal, face } => {
                let j = self.at_label(part).ok_or(format!("the part {part} is not there any more"))?;
                let Kind::Part(d) = &self.nodes[self.owner(j)].kind else { return Err(format!("{part} is not a part")) };
                let (places, kept) = Rail::of(d)?.places(edge, *edges, a.count, *from, *to, *normal, face.as_ref())?;
                let way = seen_from(above, &self.pose_of(j));
                let places: Vec<Pose> = places.iter().map(|p| after(&way, p)).collect();
                let first = inverse(&places[0]);
                (a.keys().zip(&places).map(|(k, p)| (k, if k.0 == 0 { zero } else { after(p, &first) })).collect(), places[0], Some(kept))
            }
        })
    }

    /// puts the members where the array and its source say. What cannot be done is said (tie_trouble) and the
    /// members stay where they are
    pub(super) fn place_members(&mut self) {
        let order = self.arrays();
        // (twice: an array along an edge of a part that is itself a member of an array)
        for round in 0..if order.len() > 1 { 2 } else { 1 } {
            for &i in &order {
                let label = self.nodes[i].name.clone();
                let Some(a) = self.array_of(i) else { continue };
                let (members, first, kept) = match self.members_at(a, &self.pose_of(i)) {
                    Ok(m) => m,
                    Err(e) => {
                        if round == 0 {
                            self.tie_trouble.push(format!("{label}: {e}"));
                        }
                        continue;
                    }
                };
                let Some(a) = self.array_mut(i) else { continue };
                let was = std::mem::replace(&mut a.first, first);
                if let (Way::Along { edge, .. }, Some(k)) = (&mut a.way, kept) {
                    *edge = k;
                }
                let a = a.clone();
                let Some(src) = self.at_label(&a.source) else { continue };
                if was != first {
                    let own = after(&inverse(&was), &(self.nodes[src].turn, self.nodes[src].shift));
                    (self.nodes[src].turn, self.nodes[src].shift) = after(&first, &own);
                }
                let place = (self.nodes[src].turn, self.nodes[src].shift);
                let rows = self.rows_from(src);
                let index: HashMap<String, usize> = self.nodes.iter().enumerate().map(|(k, n)| (n.name.clone(), k)).collect();
                for (k, way) in members.iter().filter(|m| m.0 != (0, 0)) {
                    for &r in &rows {
                        let Some(&t) = a.labels.get(&(*k, self.nodes[r].name.clone())).and_then(|l| index.get(l)) else { continue };
                        let pose = if r == src { after(way, &place) } else { (self.nodes[r].turn, self.nodes[r].shift) };
                        (self.nodes[t].turn, self.nodes[t].shift) = pose;
                    }
                }
            }
        }
    }

    /// the row itself and every row that repeats it in an array, for the part it cuts (or is fused with). A part
    /// that lies in the source of the array is repeated with its tool: only the tool beside it counts then
    pub(super) fn twins(&self, tool: usize, part: usize) -> Vec<usize> {
        let mut out = vec![tool];
        let order = self.arrays();
        if order.is_empty() {
            return out;
        }
        let index: HashMap<&str, usize> = self.nodes.iter().enumerate().map(|(k, n)| (n.name.as_str(), k)).collect();
        for i in order {
            let Some(a) = self.array_of(i) else { continue };
            let Some(src) = self.at_label(&a.source) else { continue };
            if part == src || self.lies_in(part, src) {
                continue;
            }
            let names: BTreeSet<&str> = out.iter().map(|&r| self.nodes[r].name.as_str()).collect();
            let more: Vec<usize> = a.labels.iter().filter(|((_, of), _)| names.contains(of.as_str())).filter_map(|(_, l)| index.get(l.as_str()).copied()).collect();
            out.extend(more);
        }
        out
    }

    /// a row has another label now
    pub(super) fn arrays_renamed(&mut self, old: &str, new: &str) {
        for n in &mut self.nodes {
            let Kind::Array(a) = &mut n.kind else { continue };
            if a.source == old {
                a.source = new.to_string();
            }
            if let Way::Along { part, .. } = &mut a.way {
                if part == old {
                    *part = new.to_string();
                }
            }
            a.labels = std::mem::take(&mut a.labels).into_iter().map(|((k, of), l)| ((k, if of == old { new.to_string() } else { of }), if l == old { new.to_string() } else { l })).collect();
        }
    }

    /// the copy of an array (Project::copy): it repeats the copy of the source, `names` says how that is called
    pub(super) fn array_copied(&mut self, k: usize, names: &HashMap<String, (String, bool)>) {
        let Some(a) = self.array_mut(k) else { return };
        *a = a.bare();
        if let Some((n, _)) = names.get(&a.source) {
            a.source = n.clone();
        }
        if let Way::Along { part, .. } = &mut a.way {
            if let Some((n, _)) = names.get(part) {
                *part = n.clone();
            }
        }
    }

    /// refuses to move, delete or tie what the array places
    pub(super) fn member_words(&self, w: &[&str]) -> Result<(), String> {
        let from = match w.first() {
            Some(&"place") => 4,
            Some(&"turn") => 6,
            Some(&("move" | "delete" | "fix" | "join")) => 1,
            Some(&"pick") => 1,
            _ => return Ok(()),
        };
        for (k, word) in w.iter().enumerate().skip(from) {
            let Ok(i) = self.find(word) else { continue };
            // (`fix <row> on <part>`, `join <row> .. to <part>`: only the first is moved)
            if matches!(w[0], "fix" | "join" | "delete" | "pick") && k > from {
                break;
            }
            if let Some((a, n)) = self.member_of(i) {
                let (row, array) = (&self.nodes[i].name, &self.nodes[a].name);
                let src = &self.array_of(a).map_or("", |a| a.source.as_str());
                match w[0] {
                    "pick" if !matches!(self.nodes[i].kind, Kind::Assembly) => {}
                    "delete" => return Err(format!("{row} is member {n} of {array}: switch it off (array row \"{array}\" skip {n}), or take the array apart (array row \"{array}\" apart)")),
                    _ => return Err(format!("{row} is member {n} of {array}, which says where it stands: move or change the first one (\"{src}\") and all follow, move \"{array}\" itself, or take it apart (array row \"{array}\" apart)")),
                }
            }
            if let (Some(a), "move") = (self.source_of(i).filter(|_| k == from), w[0]) {
                return Err(format!("{} is what {} repeats: it stays in it (array row \"{1}\" apart gives ordinary rows)", self.nodes[i].name, self.nodes[a].name));
            }
            if let (Some(Way::Along { part, .. }), true) = (self.array_of(i).map(|a| &a.way), matches!(w[0], "place" | "turn" | "fix" | "join")) {
                return Err(format!("{} hangs on an edge of {part}: move {part}, or the first one (\"{}\"): all members move by the same", self.nodes[i].name, self.array_of(i).map_or("", |a| a.source.as_str())));
            }
        }
        Ok(())
    }

    /// writes down where the parts with negative bodies, and these bodies, stand now
    pub(super) fn note_stood(&mut self) {
        let mut at = HashMap::new();
        for i in 0..self.nodes.len() {
            let Kind::Part(d) = &self.nodes[i].kind else { continue };
            for t in d.combined.iter().filter(|c| c.0 == 'n').filter_map(|c| self.at_label(&c.1)) {
                at.insert(self.nodes[i].name.clone(), self.pose_of(i));
                at.insert(self.nodes[t].name.clone(), self.pose_of(t));
            }
        }
        self.stood = at;
    }

    /// the negative bodies go where their part went, by whatever it was moved (place, turn, the mouse, a mark it is tied to).
    /// One that was moved itself stays where it was put, and so does one that cuts another part too, which did not
    /// move the same way: that is said (`left`). An array goes as a whole. Answers whether something was carried
    pub(super) fn carry(&mut self) -> bool {
        let close = |a: &Pose, b: &Pose, d: f64| a.1.iter().zip(&b.1).chain(a.0.iter().flatten().zip(b.0.iter().flatten())).all(|(x, y)| (x - y).abs() < d);
        let mut any = false;
        // a negative body may have negative bodies itself
        for _ in 0..int!(steps.retries.model_hold_ties) {
            // every body with the parts it is taken from
            let mut of: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for i in 0..self.nodes.len() {
                let Kind::Part(d) = &self.nodes[i].kind else { continue };
                for t in d.combined.iter().filter(|c| c.0 == 'n').filter_map(|c| self.at_label(&c.1)) {
                    of.entry(t).or_default().push(i);
                }
            }
            let mut goes = vec![];
            for (t, parts) in of {
                let still = |p: &Project, r: usize| p.stood.get(&p.nodes[r].name).map(|was| close(was, &p.pose_of(r), num!(length.same_point.model)));
                if still(self, t) != Some(true) || !parts.iter().any(|&i| still(self, i) == Some(false)) {
                    continue;
                }
                let ways: Vec<Pose> = parts.iter().filter_map(|&i| {
                    let (was, now) = (self.stood.get(&self.nodes[i].name)?, self.pose_of(i));
                    Some(if was.0 == now.0 { (ID, sub(now.1, was.1)) } else { after(&now, &inverse(was)) })
                }).collect();
                let mut top = t;
                while let Some(a) = self.source_of(top) {
                    top = a;
                }
                let tied = self.nodes[top].fixed.is_some() || !self.nodes[top].joined.is_empty() || matches!(self.array_of(top).map(|a| &a.way), Some(Way::Along { .. }));
                if tied || !ways.iter().all(|w| close(w, &ways[0], num!(length.same_point.model_find))) {
                    let others: Vec<String> = parts.iter().map(|&i| self.nodes[i].name.clone()).collect();
                    let text = format!("the negative body {} stays where it is: {}", self.nodes[t].name, if tied { String::from("it is tied to another row") } else { format!("it cuts {}, and they did not move together (a copy of it for each part would follow)", others.join(" and ")) });
                    if !self.left.contains(&text) {
                        self.left.push(text);
                    }
                    continue;
                }
                goes.push((top, ways[0]));
            }
            goes.dedup_by_key(|g| g.0);
            if goes.is_empty() {
                break;
            }
            for (r, way) in goes {
                let above = self.above(r);
                if way.0 == ID {
                    let step = apply(&back(&above.0), way.1);
                    self.nodes[r].shift = on(self.nodes[r].shift, step, 1.0);
                } else {
                    let now = after(&way, &self.pose_of(r));
                    (self.nodes[r].turn, self.nodes[r].shift) = seen_from(&above, &now);
                }
                let name = self.nodes[r].name.clone();
                if !self.carried.contains(&name) {
                    self.carried.push(name);
                }
                any = true;
            }
        }
        any
    }

    pub(super) fn was(&self) -> Was {
        (self.nodes.clone(), self.part, self.open, self.home, self.tints, self.names.clone(), self.counts.clone(), self.items.clone())
    }

    pub(super) fn put_back(&mut self, was: Was) {
        (self.nodes, self.part, self.open, self.home, self.tints, self.names, self.counts, self.items) = was;
        // (everything is put back at once: nothing is carried along)
        self.note_stood();
        self.settle();
    }

    // the holes and cuts of every part that could not be made, before a line
    fn problems(&self) -> HashMap<String, String> {
        self.nodes.iter().filter_map(|n| match &n.kind {
            Kind::Part(d) => Some((n.name.clone(), d.drill_problem.clone()?)),
            _ => None,
        }).collect()
    }

    /// a line about an array or a negative body was carried out: the bodies are made, and when a cut cannot be made,
    /// a member cuts nothing or has no place, everything is put back and the line refused. `rows`: whose cuts are looked at
    fn proved(&mut self, was: Was, before: &HashMap<String, String>, label: &str) -> Result<(), String> {
        self.number_parts();
        self.sync_arrays();
        self.sync_items();
        self.settle();
        match self.fault(before, label) {
            Some(e) => {
                self.put_back(was);
                Err(e)
            }
            None => Ok(()),
        }
    }

    fn fault(&self, before: &HashMap<String, String>, label: &str) -> Option<String> {
        if let Some(t) = self.tie_trouble.iter().find(|t| t.starts_with(&format!("{label}: "))) {
            return Some(t.clone());
        }
        for i in 0..self.nodes.len() {
            let Kind::Part(d) = &self.nodes[i].kind else { continue };
            let new = crate::combining::new_problems(&before.get(&self.nodes[i].name).cloned(), &d.drill_problem);
            // (a tool that does not reach the part is looked for below, by its number, once the row is known)
            let new = if label.is_empty() || self.replaying { crate::combining::but_idle(new) } else { new };
            // the tools of this part that lie in the row, and their members
            let top = self.at_label(label);
            let inside = |r: usize| top == Some(r) || top.is_some_and(|t| self.lies_in(r, t));
            let tools: Vec<usize> = d.combined.iter().filter(|c| takes(c.0)).filter_map(|c| self.at_label(&c.1)).flat_map(|j| self.twins(j, i)).filter(|&r| inside(r)).collect();
            // (a line that is run again went through once: which member it was is not looked for)
            if new.is_none() && (tools.is_empty() || self.replaying) {
                continue;
            }
            // (one tool alone, and nothing is said of it: that it reaches the part was looked at when it was cut, by its number)
            if new.is_none() && tools.len() == 1 && self.member_of(tools[0]).is_none() {
                continue;
            }
            // each by itself: which one cuts nothing, which one is refused
            let mut refused = vec![];
            // (every one that reaches nothing is named, not the first alone)
            let mut missed: Vec<(Option<usize>, String)> = vec![];
            if let (Ok((bare, frame)), None) = (d.bare_body(), &d.mirror) {
                for r in tools {
                    let Some((tool, _)) = self.tool_body(r, i, &frame) else { continue };
                    let core = core_of(&tool).map_or(tool.clone(), |c| c.body);
                    let who = self.member_of(r).map_or(self.name_of(r), |m| format!("member {} ({})", m.1, self.nodes[r].name));
                    let older = match crate::combining::free_form(&bare) || crate::combining::free_form(&core) {
                        true => Err(kernel::Refusal::Unsupported),
                        false => kernel::combine(&bare, &core, kernel::Combine::Common),
                    };
                    let nothing = match older {
                        Err(kernel::Refusal::Empty) => true,
                        Ok(_) => false,
                        // (walls the older boolean does not know: do the two share room at all?)
                        Err(_) => {
                            let apart = crate::combining::meet(&bare, &core) == Some(false);
                            if !apart {
                                refused.push(who.clone());
                            }
                            apart
                        }
                    };
                    if nothing {
                        missed.push((self.member_of(r).map(|m| m.1), who.clone()));
                    }
                }
            }
            if !missed.is_empty() {
                return Some(missed_said(&mut missed, &self.nodes[i].name));
            }
            if let Some(e) = new {
                let who = if refused.is_empty() { String::new() } else { format!("{}: ", refused.iter().take(4).cloned().collect::<Vec<_>>().join(", ")) };
                return Some(format!("{who}the cut of {} is refused: {e}. Nothing is changed", self.nodes[i].name));
            }
        }
        None
    }

    // `proved` for a line `array ...`: members that reach nothing are all named, and the line that is taken is written out
    fn proved_array(&mut self, was: Was, before: &HashMap<String, String>, label: &str, canon: &str) -> Result<(), String> {
        self.proved(was, before, label).map_err(|e| line_that_works(e, canon))
    }

    /// the body of a row in the coordinates the body of part `i` is built in (`frame`), and how exact a file says it is
    fn tool_body(&self, r: usize, i: usize, frame: &Frame) -> Option<(Body, Option<f64>)> {
        let Kind::Part(d) = &self.nodes[self.owner(r)].kind else { return None };
        let part = d.part.as_ref()?;
        let of = |f: &Frame| -> Pose { ([[f.u[0], f.v[0], f.n[0]], [f.u[1], f.v[1], f.n[1]], [f.u[2], f.v[2], f.n[2]]], f.o) };
        let here = after(&self.pose_of(i), &of(frame));
        let (m, t) = after(&inverse(&here), &after(&self.pose_of(r), &of(&part.base)));
        Some((kernel::placed_any(&part.solid, t, [m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]).ok()?, part.read.as_ref().map(|r| r.uncertainty)))
    }
}

const LEAVE_OUT: &str = "or leave them out: skip";

// the refusal for the tools that reach nothing: (the number of a member, how it is called)
fn missed_said(missed: &mut [(Option<usize>, String)], part: &str) -> String {
    missed.sort();
    let one = missed.len() == 1;
    let who = missed.iter().take(8).map(|m| m.1.as_str()).collect::<Vec<_>>().join(", ");
    let more = if missed.len() > 8 { format!(" and {} more", missed.len() - 8) } else { String::new() };
    let numbers: Vec<String> = missed.iter().filter_map(|m| m.0).map(|n| n.to_string()).collect();
    let out = if numbers.is_empty() { String::new() } else { format!(", {LEAVE_OUT} {}", numbers.join(" ")) };
    format!("{who}{more} would cut nothing out of {part}: {} not reach it. Nothing is changed; other numbers{out}", if one { "it does" } else { "they do" })
}

// such a refusal of an array gets the whole line that is taken: the line that was given, with the members left out
fn line_that_works(refusal: String, canon: &str) -> String {
    let Some((_, numbers)) = refusal.split_once(LEAVE_OUT) else { return refusal };
    let mut words = vec![];
    let mut skipped: BTreeSet<usize> = numbers.split_whitespace().filter_map(|n| n.parse().ok()).collect();
    let mut skipping = false;
    for w in pairs::tokens(canon) {
        match (w.as_str(), w.parse::<usize>()) {
            ("skip", _) => skipping = true,
            (_, Ok(n)) if skipping => {
                skipped.insert(n);
            }
            _ => {
                skipping = false;
                words.push(w);
            }
        }
    }
    format!("{refusal}. This line is taken: {} skip {}", words.join(" "), skipped.iter().map(usize::to_string).collect::<Vec<_>>().join(" "))
}

// a refusal of `negative row ... of P` for tools that reach nothing gets the line with the others alone
fn negative_that_works(refusal: String, given: &[String], part: &str) -> String {
    if !refusal.contains(" cuts nothing") && !refusal.contains(" would cut nothing") {
        return refusal;
    }
    let named = |g: &str| [format!("{g} cuts nothing"), format!("\"{g}\" would cut"), format!("{g} would cut")].iter().any(|w| refusal.contains(w.as_str()));
    let others: Vec<String> = given.iter().filter(|g| !named(g)).map(|g| format!("\"{g}\"")).collect();
    if others.is_empty() || others.len() == given.len() {
        return refusal;
    }
    format!("{refusal}. This line is taken: negative row {} of \"{part}\"", others.join(" "))
}

// ---------------------------------------------------------------- many tools as one, and holes with a rounded mouth

/// tools of one kind that stand clear of each other become ONE body of several shells: the part is cut once and not n
/// times (200 round holes in a plate: 1.5 s instead of a minute). Tools that come near each other stay apart
pub(super) fn together(how: char, tools: Vec<crate::model::Tool>) -> Vec<crate::model::Tool> {
    if how != 'c' || tools.len() < 2 || tools.iter().any(|t| t.2.is_some()) {
        return tools;
    }
    // (the triangles lie inside a round body by up to their chord: so much room is left)
    #[allow(dead_code)] const CHORD: f64 = cadaster_kernel::numbers::DEFAULT.mesh.chord.model_chord;
    let boxed = |b: &Body| {
        b.mesh(num!(mesh.chord.model_chord)).points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |m, p| ([0, 1, 2].map(|k| m.0[k].min(p[k])), [0, 1, 2].map(|k| m.1[k].max(p[k]))))
    };
    let clear = |a: &(V3, V3), b: &(V3, V3)| (0..3).any(|k| a.1[k] + 3.0 * num!(mesh.chord.model_chord) < b.0[k] || b.1[k] + 3.0 * num!(mesh.chord.model_chord) < a.0[k]);
    let mut groups: Vec<(Vec<(V3, V3)>, Body)> = vec![];
    for (_, body, _) in tools {
        let own = boxed(&body);
        match groups.iter_mut().find(|g| g.0.iter().all(|b| clear(b, &own))) {
            Some(g) => {
                g.0.push(own);
                crate::model::put_beside(&mut g.1, &body);
            }
            None => groups.push((vec![own], body)),
        }
    }
    groups.into_iter().map(|g| (how, g.1, None)).collect()
}

/// a tool with rounded mouths as what the kernel can cut today: the same holes without the collar, and the edges that
/// are rounded after that
struct Core {
    body: Body,
    /// the middle of the mouth, the way out of the hole, the radius of the hole, the radius of the rounding
    mouths: Vec<(V3, V3, f64, f64)>,
}

/// takes a tool apart that is made of bodies of revolution with a quarter ring as their mouth (`negative hole .. mouth
/// fillet`, or a revolve of the same shape). None: it is another kind of body
fn core_of(tool: &Body) -> Option<Core> {
    let rings: Vec<(V3, V3, f64, f64)> = tool.faces.iter().filter_map(|f| match f.surface {
        Surface::Torus { origin, axis, major, minor } if !f.outward => Some((origin, axis, major, minor)),
        _ => None,
    }).collect();
    let round = |f: &kernel::Face, r: &(V3, V3, f64, f64)| -> Option<(f64, f64)> {
        // a face of the same hole: around the same line; its radius
        let (origin, axis) = match f.surface {
            Surface::Cylinder { origin, axis, .. } | Surface::Cone { origin, axis, .. } => (origin, axis),
            _ => return None,
        };
        let d = sub(origin, r.0);
        (len(cross(d, r.1)) < num!(angle.parallel.fillet) && len(cross(axis, r.1)) < num!(angle.parallel.model)).then_some(())?;
        match f.surface {
            Surface::Cylinder { radius, .. } => Some((radius, 0.0)),
            Surface::Cone { half_angle, .. } => Some((0.0, half_angle)),
            _ => None,
        }
    };
    if rings.is_empty() {
        return None;
    }
    let mut out: Option<Core> = None;
    let mut used = 0;
    for r in &rings {
        let (hole, wide) = (r.2 - r.3, r.2);
        // how far the points of a face reach along the line
        let reach = |f: &kernel::Face| f.inner.iter().chain([&f.outer]).flatten().flat_map(|(e, _)| {
            let (a, b) = tool.edge_ends(*e, false);
            [a, b].map(|v| dot(sub(tool.vertices[v.0 as usize], r.0), r.1))
        }).fold((f64::MAX, f64::MIN), |m, x| (m.0.min(x), m.1.max(x)));
        let mine: Vec<(&kernel::Face, (f64, f64))> = tool.faces.iter().filter_map(|f| Some((f, round(f, r)?))).collect();
        let shank = mine.iter().find(|m| (m.1 .0 - hole).abs() < num!(length.same_geometry.solids))?;
        let collar = mine.iter().find(|m| (m.1 .0 - wide).abs() < num!(length.same_geometry.solids))?;
        let cone = mine.iter().find(|m| m.1 .1 > 0.0);
        used += 1 + mine.len();
        let (low, high) = (reach(shank.0), reach(collar.0));
        // looking out of the mouth
        let up = if high.0 + high.1 > low.0 + low.1 { 1.0 } else { -1.0 };
        let out_way = r.1.map(|x| x * up);
        let (foot, top) = if up > 0.0 { (low.0, high.1) } else { (-low.1, -high.0) };
        let mouth = r.3;
        let tip = cone.map(|c| foot - hole / c.1 .1.tan());
        // the profile [radius, height] around the line, the height from the middle of the ring
        let mut profile = vec![];
        match tip {
            Some(t) => profile.extend([[0.0, t], [hole, foot]]),
            None => profile.extend([[0.0, foot], [hole, foot]]),
        }
        profile.extend([[hole, top], [0.0, top]]);
        let side = if out_way[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let x = unit(cross(side, out_way))?;
        let one = kernel::revolve(&profile).ok()?.placed(r.0, x, cross(out_way, x), out_way).ok()?;
        let core = out.get_or_insert_with(|| Core { body: Body::empty(), mouths: vec![] });
        match core.mouths.is_empty() {
            true => core.body = one,
            false => crate::model::put_beside(&mut core.body, &one),
        }
        core.mouths.push((on(r.0, out_way, mouth), out_way, hole, r.3));
    }
    // every other face is a flat end; a tool with more to it is not taken
    let flat = tool.faces.iter().filter(|f| matches!(f.surface, Surface::Plane { .. })).count();
    (used + flat == tool.faces.len()).then_some(out).flatten()
}

/// the holes of `cut` with their mouths rounded, made face by face: the circle of the mouth grows in the flat face, the
/// wall ends lower, a quarter ring lies between them. Only where nothing can stand in the way: the disc around
/// each mouth, as deep as the rounding, was solid in `body` (its volume says so) and no two discs meet. The result is
/// checked and its volume is that of the formula. None: the fillet of the kernel tries (it proves much more, and
/// needs seconds for some holes)
fn mouths_rounded(body: &Body, cut: &Body, core: &Core) -> Option<Body> {
    let mut discs: Option<Body> = None;
    let (mut room, mut ring) = (0.0, 0.0);
    for (k, (at, out, r, f)) in core.mouths.iter().enumerate() {
        let wide = r + f;
        if core.mouths[..k].iter().any(|m| len(sub(m.0, *at)) < wide + m.2 + m.3 + num!(march.step.model_tilted_step)) {
            return None;
        }
        let side = if out[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let x = unit(cross(side, *out))?;
        let one = kernel::revolve(&[[0.0, -f], [wide, -f], [wide, *f], [0.0, *f]]).ok()?.placed(*at, x, cross(*out, x), *out).ok()?;
        match &mut discs {
            Some(d) => crate::model::put_beside(d, &one),
            None => discs = Some(one),
        }
        room += TAU / 2.0 * wide * wide * f;
        // the square corner less the quarter circle, turned
        ring += TAU * (f * f * (r + f / 2.0) - (TAU / 8.0 * f * f * wide - f * f * f / 3.0));
    }
    let whole = body.volume();
    let left = kernel::combine(body, &discs?, kernel::Combine::Cut).ok()?.volume();
    if (whole - left - room).abs() > num!(relative.result_check.model_tilted_step) * whole.abs().max(num!(relative.result_check.model_mouths_rounded)) {
        return None;
    }
    let mut b = cut.clone();
    for (at, out, r, f) in &core.mouths {
        let e = b.edges.iter().position(|e| matches!(e, Edge::Circle { center, radius, .. } if len(sub(*center, *at)) < num!(length.same_geometry.model) && (radius - r).abs() < num!(length.same_geometry.model)))?;
        let Edge::Circle { center, axis, radius, vertex } = b.edges[e].clone() else { return None };
        let [Some(p), Some(q)] = crate::fillet::uses(&b)[e] else { return None };
        // the flat face and the wall
        let flat = [p, q].into_iter().find(|i| matches!(b.faces[*i as usize].surface, Surface::Plane { .. }))? as usize;
        let wall = if p as usize == flat { q } else { p } as usize;
        if !matches!(b.faces[wall].surface, Surface::Cylinder { .. }) {
            return None;
        }
        let start = b.vertices[vertex.0 as usize];
        let way = unit(sub(start, center))?;
        let down = on([0.0; 3], *out, -f);
        // the edge of the wall goes down; a new one lies in the flat face
        b.vertices[vertex.0 as usize] = on(on(center, way, radius), down, 1.0);
        b.edges[e] = Edge::Circle { center: on(center, down, 1.0), axis, radius, vertex };
        b.vertices.push(on(center, way, radius + f));
        let big = EdgeId(b.edges.len() as u32);
        b.edges.push(Edge::Circle { center, axis, radius: radius + f, vertex: kernel::VertexId(b.vertices.len() as u32 - 1) });
        let face = &mut b.faces[flat];
        let used = std::iter::once(&mut face.outer).chain(face.inner.iter_mut()).flatten().find(|u| u.0 .0 as usize == e)?;
        let back = used.1;
        used.0 = big;
        // each edge is walked the other way by the face beside it
        let surface = Surface::Torus { origin: on(center, down, 1.0), axis: *out, major: radius + f, minor: *f };
        b.faces.push(kernel::Face { surface, outward: true, outer: vec![(big, !back)], inner: vec![vec![(EdgeId(e as u32), back)]] });
    }
    b.check().ok()?;
    let made = b.volume_checked().ok()?;
    ((cut.volume() - ring - made).abs() < num!(relative.result_check.model_tilted_step) * whole.abs().max(num!(relative.result_check.model_mouths_rounded))).then_some(b)
}

/// cuts a tool with rounded mouths, which the booleans refuse (its round lies flat on the face it leaves): the holes,
/// then a fillet on their mouths. That is the same body, or it is refused: the mouth must lie on a flat face
/// square to the hole. None: the tool is of another kind
pub(crate) fn cut_rounded(body: &Body, tool: &Body, tolerance: f64) -> Option<Result<Body, String>> {
    let core = core_of(tool)?;
    let cut = match kernel::combine(body, &core.body, kernel::Combine::Cut) {
        Ok(b) => b,
        Err(e) => return Some(Err(format!("the hole without its rounded mouth cannot be cut here ({e:?})"))),
    };
    if let Some(b) = mouths_rounded(body, &cut, &core) {
        return Some(Ok(b));
    }
    let mut b = cut;
    let mut sizes: Vec<f64> = core.mouths.iter().map(|m| m.3).collect();
    sizes.sort_by(f64::total_cmp);
    sizes.dedup();
    for size in sizes {
        let mut edges = vec![];
        for (at, _, r, _) in core.mouths.iter().filter(|m| m.3 == size) {
            let found = b.edges.iter().position(|e| matches!(e, Edge::Circle { center, radius, .. } if len(sub(*center, *at)) < num!(length.same_geometry.model) && (radius - r).abs() < num!(length.same_geometry.model)));
            match found {
                Some(e) => edges.push(EdgeId(e as u32)),
                None => return Some(Err(String::from("a hole with a rounded mouth must start on a flat face, square to it, with its mouth in that face"))),
            }
        }
        b = match kernel::fillet_with(&b, &edges, size, tolerance, false) {
            Ok(m) => m.filleted.body,
            Err(e) => return Some(Err(format!("the mouth of a hole cannot be rounded here with {} mm ({:?}): it needs that much flat face around it", short(size), e.why))),
        };
    }
    Some(Ok(b))
}

// ---------------------------------------------------------------- the commands

const FORM_ARRAY: Form = Form {
    cmd: "array",
    example: "array row Pin around axis z at 0 0 0 count 6   or   array row Pin line dx 20 dy 0 dz 0 count 4   or   array row Pin helix axis z count 24 step 20 rise 3   or   array row Pin along edge 12 of Vase count 20   or, for an array that is there,   array row Array.1 count 12   array row Array.1 skip 3 5   array row Array.1 apart   (the selected row when row is left out)",
    names: &[("row", REST), ("line", 0), ("around", 0), ("helix", 0), ("along", 0), ("dx", 1), ("dy", 1), ("dz", 1), ("to", REST), ("line2", 0), ("count", 1), ("count2", 1), ("axis", 1), ("at", 3), ("angle", 1), ("step", 1), ("rise", 1), ("edge", 1), ("of", REST), ("from", 1), ("orient", 1), ("face", REST), ("skip", REST), ("apart", 0)],
    repeat: &["dx", "dy", "dz"],
    text: &["row", "axis", "of", "orient", "face", "skip"],
};

const FORM_NEGATIVE: Form = Form {
    cmd: "negative",
    example: "negative row Pin of Plate   or   negative row Pin off   or   negative hole diameter 6 depth 12 mouth fillet 2 at 10 0 8   or   negative hole diameter 6 through countersink_diameter 12 countersink_angle 90 at 10 0 8   (row: the selected rows, of: the active part when left out)",
    names: &[("row", REST), ("of", REST), ("off", 0), ("hole", 0), ("diameter", 1), ("depth", 1), ("through", 0), ("countersink_diameter", 1), ("countersink_angle", 1), ("counterbore_diameter", 1), ("counterbore_depth", 1), ("mouth", 2), ("bottom", REST), ("at", 3), ("normal", 3)],
    repeat: &["row"],
    text: &["row", "of", "mouth", "bottom"],
};

const KINDS: [&str; 4] = ["line", "around", "helix", "along"];
/// the numbers that belong to each kind
const OF_KIND: [&[&str]; 4] = [&["dx", "dy", "dz", "to", "line2", "count2"], &["axis", "at", "angle", "step"], &["axis", "at", "step", "rise"], &["edge", "of", "from", "to", "orient", "face"]];

fn is_kind(p: &Pairs) -> Option<usize> {
    KINDS.iter().position(|k| p.has(k))
}

fn quoted(v: &[String]) -> String {
    format!("\"{}\"", v.iter().map(|w| w.trim_matches('"')).collect::<Vec<_>>().join(" "))
}

/// `array ...` and `negative ...` as the log keeps them (pairs.rs asks)
pub(crate) fn line(cmd: &str, args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = if cmd == "array" { &FORM_ARRAY } else { &FORM_NEGATIVE };
    let known = |a: &String| f.names.iter().any(|n| n.0 == a.split('=').next().unwrap_or(""));
    if let Some(a) = args.first().filter(|a| !known(a)) {
        return Err(format!("{cmd}: write name value pairs. It is: {cmd} row {a} {}", args[1..].join(" ")));
    }
    let p = pairs::parse(f, args)?;
    let mut o = Out::new();
    if cmd == "negative" {
        return negative_line(f, &p, o, c);
    }
    let row = pairs::rows_sel(f, &p, c, &mut o, false, true)?;
    let _ = row;
    let more: Vec<&'static str> = p.items.iter().map(|i| i.0).filter(|n| *n != "row").collect();
    if more.is_empty() {
        return Err(pairs::refuse(f, "say how: line, around, helix or along; or what changes: count, skip, apart ..."));
    }
    let kinds = KINDS.iter().filter(|k| p.has(k)).count();
    if kinds > 1 {
        return Err(pairs::refuse(f, "line, around, helix and along: give one of them"));
    }
    if let Some(k) = is_kind(&p) {
        if p.has("apart") {
            return Err(pairs::refuse(f, "apart is for an array that is there"));
        }
        if let Some(n) = more.iter().find(|n| !matches!(**n, "count" | "skip") && !KINDS.contains(n) && !OF_KIND[k].contains(n)) {
            return Err(pairs::refuse(f, &format!("{n} does not go with {}", KINDS[k])));
        }
        if !p.has("count") {
            return Err(pairs::refuse(f, "count is missing: how many, the first one counted"));
        }
        for n in match k { 2 => &["step", "rise"][..], 3 => &["edge"][..], _ => &[] } {
            if !p.has(n) {
                return Err(pairs::refuse(f, &format!("{n} is missing")));
            }
        }
        if p.has("line2") != p.has("count2") {
            return Err(pairs::refuse(f, "line2 dx .. dy .. dz .. and count2 go together"));
        }
        pairs::only_one(f, &p, "angle", "step")?;
    } else if p.has("apart") && more.len() > 1 {
        return Err(pairs::refuse(f, "apart stands alone"));
    }
    for (n, v) in p.items.iter().filter(|i| i.0 != "row") {
        o.put(n, if *n == "of" { vec![quoted(v)] } else { v.clone() });
    }
    let zero = |n: usize| vec![String::from("0"); n];
    match is_kind(&p) {
        Some(1 | 2) => {
            if !p.has("axis") {
                o.fill("axis", vec![String::from("z")]);
            }
            if !p.has("at") {
                o.fill("at", zero(3));
            }
            if p.has("around") && !p.has("angle") && !p.has("step") {
                o.fill("angle", vec![String::from("360")]);
            }
        }
        Some(3) => {
            if !p.has("of") {
                let part = c.part.clone().ok_or_else(|| pairs::refuse(f, "of is missing: the part that has the edge (no part is active)"))?;
                o.fill("of", vec![part]);
            }
            for (n, v) in [("from", "0"), ("to", "1"), ("orient", "normal")] {
                if !p.has(n) {
                    o.fill(n, vec![v.to_string()]);
                }
            }
        }
        _ => {}
    }
    let n = o.finish(cmd, String::new());
    Ok(Norm { pos: n.canon.clone(), ..n })
}

fn negative_line(f: &'static Form, p: &Pairs, mut o: Out, c: &Ctx) -> Result<Norm, String> {
    let hole = p.has("hole");
    let shape = ["diameter", "depth", "through", "countersink_diameter", "countersink_angle", "counterbore_diameter", "counterbore_depth", "mouth", "bottom", "at", "normal"];
    if hole {
        if p.has("row") || p.has("off") {
            return Err(pairs::refuse(f, "hole makes a new body: row and off do not go with it"));
        }
        if !p.has("diameter") {
            return Err(pairs::refuse(f, "diameter is missing"));
        }
        if p.has("depth") == p.has("through") {
            return Err(pairs::refuse(f, if p.has("depth") { "depth and through together: give one of them" } else { "depth is missing (or through: right through the part)" }));
        }
        if p.has("through") && p.has("bottom") && p.one("bottom") != Some("flat") {
            return Err(pairs::refuse(f, "a hole right through has no bottom"));
        }
        // one mouth, whole
        let pairs_of = [("countersink_diameter", "countersink_angle"), ("counterbore_diameter", "counterbore_depth")];
        for (a, b) in pairs_of {
            if p.has(a) != p.has(b) {
                return Err(pairs::refuse(f, &format!("{} is missing: {a} and {b} go together", if p.has(a) { b } else { a })));
            }
        }
        if [p.has("mouth"), p.has("countersink_diameter"), p.has("counterbore_diameter")].iter().filter(|x| **x).count() > 1 {
            return Err(pairs::refuse(f, "mouth, countersink and counterbore: give one of them"));
        }
        o.put("hole", vec![]);
        for (n, v) in p.items.iter().filter(|i| shape.contains(&i.0)) {
            o.put(n, v.clone());
        }
        if !p.has("bottom") {
            o.fill("bottom", vec![String::from("flat")]);
        }
    } else {
        if let Some(n) = shape.iter().find(|n| p.has(n)) {
            return Err(pairs::refuse(f, &format!("{n} goes with hole")));
        }
        pairs::only_one(f, p, "of", "off")?;
        pairs::rows_sel(f, p, c, &mut o, false, false)?;
        if p.has("off") {
            o.put("off", vec![]);
        }
    }
    if !p.has("off") {
        match p.get("of") {
            Some(v) => o.put("of", vec![quoted(v)]),
            None => o.fill("of", vec![c.part.clone().ok_or_else(|| pairs::refuse(f, "of is missing: the part that is cut (no part is active)"))?]),
        }
    }
    let n = o.finish("negative", String::new());
    Ok(Norm { pos: n.canon.clone(), ..n })
}

fn asked(f: &'static Form, canon: &str) -> Result<Pairs, String> {
    pairs::parse(f, &pairs::tokens(canon)[1..])
}

fn number(p: &Pairs, name: &str) -> Option<f64> {
    p.one(name).map(pairs::value)
}

fn point(p: &Pairs, name: &str) -> Option<V3> {
    p.get(name).filter(|v| v.len() == 3).map(|v| [0, 1, 2].map(|k| pairs::value(&v[k])))
}

fn whole_count(p: &Pairs, name: &'static str) -> Result<Option<usize>, String> {
    let Some(v) = p.one(name) else { return Ok(None) };
    let n = pairs::value(v);
    if n.fract() != 0.0 || !(1.0..=MOST as f64).contains(&n) {
        return Err(format!("array: {name} is a whole number from 1 to {MOST} (the first one is counted), not {v}"));
    }
    Ok(Some(n as usize))
}

/// the ways dx dy dz before and after line2 (None: not said)
fn steps(p: &Pairs) -> [[Option<f64>; 3]; 2] {
    let (mut out, mut k) = ([[None; 3]; 2], 0);
    for (n, v) in &p.items {
        match *n {
            "line2" => k = 1,
            "dx" => out[k][0] = Some(pairs::value(&v[0])),
            "dy" => out[k][1] = Some(pairs::value(&v[0])),
            "dz" => out[k][2] = Some(pairs::value(&v[0])),
            _ => {}
        }
    }
    out
}

impl Project {
    /// the numbers of the line put into `a` (a new one has starting numbers already)
    fn array_numbers(&self, a: &mut Array, p: &Pairs) -> Result<(), String> {
        let kind = match a.way {
            Way::Line { .. } => 0,
            Way::Around { .. } => 1,
            Way::Helix { .. } => 2,
            Way::Along { .. } => 3,
        };
        if let Some(n) = p.items.iter().map(|i| i.0).find(|n| !matches!(*n, "row" | "count" | "skip") && !KINDS.contains(n) && !OF_KIND[kind].contains(n)) {
            return Err(format!("array: {n} does not go with an array of the kind {} (it takes count, skip, {})", KINDS[kind], OF_KIND[kind].join(", ")));
        }
        if let Some(n) = whole_count(p, "count")? {
            a.count = n;
        }
        let axis_word = |v: &str| ["x", "y", "z"].iter().position(|a| *a == v).ok_or(format!("array: axis is x, y or z, not {v}"));
        match &mut a.way {
            Way::Line { by, whole, second } => {
                let [one, two] = steps(p);
                if let Some(v) = p.get("to") {
                    if v.len() != 3 || one.iter().any(|x| x.is_some()) {
                        return Err(String::from("array: to takes the way <x> <y> <z> from the first to the last one, without dx, dy, dz"));
                    }
                    (*by, *whole) = ([0, 1, 2].map(|k| pairs::value(&v[k])), true);
                } else if one.iter().any(|x| x.is_some()) {
                    let old = if *whole { [0.0; 3] } else { *by };
                    (*by, *whole) = ([0, 1, 2].map(|k| one[k].unwrap_or(old[k])), false);
                }
                let count2 = whole_count(p, "count2")?;
                if p.has("line2") || count2.is_some() {
                    let old = second.unwrap_or(([0.0; 3], 1));
                    if second.is_none() && !p.has("line2") {
                        return Err(String::from("array: count2 needs the second way: line2 dx <mm> dy <mm> dz <mm> count2 <n>"));
                    }
                    *second = Some(([0, 1, 2].map(|k| two[k].unwrap_or(old.0[k])), count2.unwrap_or(old.1)));
                }
                if (a.count > 1 && len(*by) < num!(length.smallest_size.solids)) || second.is_some_and(|s| s.1 > 1 && len(s.0) < num!(length.smallest_size.solids)) {
                    return Err(String::from("array: the members would all stand in one place: give a step (dx, dy, dz) or the whole way (to <x> <y> <z>)"));
                }
            }
            Way::Around { axis, at, angle, step } => {
                if let Some(v) = p.one("axis") {
                    *axis = axis_word(v)?;
                }
                *at = point(p, "at").unwrap_or(*at);
                if p.has("angle") && p.has("step") {
                    return Err(String::from("array: angle (all together) and step (from one to the next): give one of them"));
                }
                if let Some(v) = number(p, "angle") {
                    (*angle, *step) = (v, false);
                }
                if let Some(v) = number(p, "step") {
                    (*angle, *step) = (v, true);
                }
                if a.count > 1 && (*angle % 360.0 == 0.0 && (*step || *angle == 0.0) || !*step && angle.abs() > 360.0 + num!(angle.full_turn.solids)) {
                    return Err(String::from("array: angle is all together, up to 360 deg; step goes from one to the next and is not 0 or a full turn"));
                }
            }
            Way::Helix { axis, at, step, rise } => {
                if let Some(v) = p.one("axis") {
                    *axis = axis_word(v)?;
                }
                *at = point(p, "at").unwrap_or(*at);
                *step = number(p, "step").unwrap_or(*step);
                *rise = number(p, "rise").unwrap_or(*rise);
                if a.count > 1 && *step % 360.0 == 0.0 && *rise == 0.0 {
                    return Err(String::from("array: the members would all stand in one place: step (deg) and rise (mm) are both nothing"));
                }
            }
            Way::Along { part, edge, edges, from, to, normal, face } => {
                if let Some(v) = p.get("of") {
                    let j = self.find(v[0].trim_matches('"'))?;
                    if !matches!(self.nodes[self.owner(j)].kind, Kind::Part(_)) || self.is_sketch(j) {
                        return Err(format!("array: {} is not a part: an edge belongs to a part", self.nodes[j].name));
                    }
                    *part = self.nodes[j].name.clone();
                }
                if let Some(v) = p.one("edge") {
                    let e = v.parse::<u32>().map_err(|_| format!("array: edge takes the number of an edge (the word edges lists them), not {v}"))?;
                    *edge = Pick::Edge(e, None);
                }
                *from = number(p, "from").unwrap_or(*from);
                if let Some(v) = p.get("to") {
                    if v.len() != 1 {
                        return Err(String::from("array: along an edge, to is one number from 0 to 1"));
                    }
                    *to = pairs::value(&v[0]);
                }
                if !(0.0..=1.0).contains(from) || !(0.0..=1.0).contains(to) || (a.count > 1 && from == to) {
                    return Err(String::from("array: from and to are two different places on the edge, 0 its start and 1 its end"));
                }
                match p.one("orient") {
                    Some("normal") => *normal = true,
                    Some("keep") => *normal = false,
                    Some(v) => return Err(format!("array: orient is normal or keep, not {v}")),
                    None => {}
                }
                if let Some(v) = p.get("face") {
                    let words = if v.len() == 1 { vec![String::from("face"), v[0].clone()] } else { v.clone() };
                    // (the reader takes two faces)
                    *face = Some(FaceWord::two(&[&words[..], &words[..]].concat()).map_err(|_| String::from("array: face takes the name the word edges gives it: face 1 top, face 1 side 0, or a number: face 5"))?[0].clone());
                }
                if p.has("of") || p.has("edge") {
                    let j = self.at_label(part).ok_or(format!("the part {part} is not there"))?;
                    let Kind::Part(d) = &self.nodes[self.owner(j)].kind else { return Err(format!("{part} is not a part")) };
                    *edges = d.bare_body()?.0.edges.len();
                }
            }
        }
        if a.places() > MOST {
            return Err(format!("array: {} members: {MOST} at most", a.places()));
        }
        if let Some(v) = p.get("skip") {
            let mut skip = BTreeSet::new();
            if v.len() != 1 || v[0] != "off" {
                for w in v {
                    let n = w.parse::<usize>().ok().and_then(|n| a.key(n)).ok_or(format!("array: skip takes the numbers of members, 1 to {} (or off), not {w}", a.places()))?;
                    if n == (0, 0) {
                        return Err(format!("array: member 1 is \"{}\" itself, which the others repeat: it is not skipped (hide it, or begin the array elsewhere)", a.source));
                    }
                    skip.insert(n);
                }
            }
            a.skip = skip;
        }
        Ok(())
    }

    /// the word `array`
    pub(super) fn array_run(&mut self, canon: &str) -> Result<String, String> {
        let p = asked(&FORM_ARRAY, canon)?;
        let i = self.find(p.get("row").map_or("", |v| v[0].trim_matches('"')))?;
        if self.replaying {
            // (undo runs the lines without making the bodies between them)
            self.settle();
        }
        let was = self.was();
        let before = self.problems();
        let kind = is_kind(&p);
        if let Some((a, n)) = self.member_of(i) {
            return Err(format!("{} is member {n} of {}: name the array or its first one (\"{}\")", self.nodes[i].name, self.nodes[a].name, self.array_of(a).map_or("", |a| a.source.as_str())));
        }
        let Some(kind) = kind else {
            let label = self.nodes[i].name.clone();
            let Some(mut a) = self.array_of(i).cloned() else {
                return Err(format!("{label} is no array yet: say how it is repeated: line, around, helix or along (array row \"{label}\" around axis z count 6)"));
            };
            if p.has("apart") {
                return self.array_apart(i);
            }
            self.array_numbers(&mut a, &p)?;
            self.nodes[i].kind = Kind::Array(Box::new(a));
            self.proved_array(was, &before, &label, canon)?;
            return Ok(self.array_said(&label));
        };
        if matches!(self.nodes[i].kind, Kind::Mesh(_)) {
            return Err(format!("{} is a mesh for reference, no part: it is not repeated", self.nodes[i].name));
        }
        if self.is_sketch(i) {
            return Err(format!("{} is a sketch: a part, an assembly or an array is repeated (pull it first)", self.nodes[i].name));
        }
        if let Some(a) = self.source_of(i) {
            let a = &self.nodes[a].name;
            return Err(format!("{} is repeated by {a} already: change that (array row \"{a}\" count 12), or repeat {a} itself for a second way", self.nodes[i].name));
        }
        let zero = [0.0; 3];
        let a = self.array_begun(i, kind, &p)?;
        let along = match &a.way {
            Way::Along { part, normal, .. } => {
                let j = self.at_label(part).unwrap_or(i);
                if j == i || self.lies_in(j, i) || self.owner(j) == self.owner(i) {
                    return Err(format!("array: {part} is the thing that is repeated: the edge belongs to another part"));
                }
                Some(*normal)
            }
            _ => None,
        };
        // the row of the array stands on the origin of space, so that its numbers are those of space; the
        // source goes into it and stays where it is
        let world = self.pose_of(i);
        let name = self.numbered("Array", &[]);
        let parent = self.nodes[i].parent;
        let above = parent.map_or((ID, zero), |p| self.pose_of(p));
        self.nodes.push(node(name.clone(), parent, Kind::Array(Box::new(a)), seen_from(&above, &(ID, zero))));
        let at = self.nodes.len() - 1;
        self.nodes[i].parent = Some(at);
        // (it stood in what holds the array: nothing is computed when that is the origin)
        if parent.is_some() {
            (self.nodes[i].turn, self.nodes[i].shift) = seen_from(&self.pose_of(at), &world);
        }
        if let Some(normal) = along {
            // it goes to the edge with its own zero point: its Z out of the face, or turned as it is
            self.nodes[i].shift = zero;
            if normal {
                self.nodes[i].turn = ID;
            }
        }
        self.proved_array(was, &before, &name, canon)?;
        let hidden = self.array_of_a_hidden_tool(i, at);
        Ok(self.array_said(&name) + &hidden)
    }

    // a tool that cuts and is out of sight is repeated: the array is what is hidden then (one `show` brings all of it back)
    fn array_of_a_hidden_tool(&mut self, source: usize, array: usize) -> String {
        let tool = self.nodes[source].name.clone();
        let cuts = self.nodes.iter().any(|n| matches!(&n.kind, Kind::Part(d) if d.combined.iter().any(|c| matches!(c.0, 'n' | 'c') && c.1 == tool)));
        if self.nodes[source].shown || !cuts {
            return String::new();
        }
        (self.nodes[source].shown, self.nodes[array].shown) = (true, false);
        format!("; the tools are out of sight, they cut (show row \"{}\" shows them)", self.nodes[array].name)
    }

    // a new array of the row i with the numbers of the line
    fn array_begun(&self, i: usize, kind: usize, p: &Pairs) -> Result<Array, String> {
        let zero = [0.0; 3];
        let way = match kind {
            0 => Way::Line { by: zero, whole: false, second: None },
            1 => Way::Around { axis: 2, at: zero, angle: 360.0, step: false },
            2 => Way::Helix { axis: 2, at: zero, step: 0.0, rise: 0.0 },
            _ => Way::Along { part: String::new(), edge: Pick::Edge(0, None), edges: 0, from: 0.0, to: 1.0, normal: true, face: None },
        };
        let mut a = Array { source: self.nodes[i].name.clone(), way, count: 1, skip: BTreeSet::new(), labels: BTreeMap::new(), first: (ID, zero) };
        self.array_numbers(&mut a, p)?;
        Ok(a)
    }

    /// where the members of a line `array ...` would stand, before it is given (the panel shows them): the row that is
    /// repeated, and for every member its number, whether it is skipped, and how it stands in space beside the first
    pub(crate) fn array_would(&self, cmd: &str) -> Result<(usize, Vec<(usize, bool, Pose)>), String> {
        let norm = pairs::normalize(cmd, &self.pair_ctx())?.ok_or("array")?;
        let p = asked(&FORM_ARRAY, &norm.canon)?;
        let i = self.find(p.get("row").map_or("", |v| v[0].trim_matches('"')))?;
        let (a, src, above) = match is_kind(&p) {
            Some(kind) => (self.array_begun(i, kind, &p)?, i, (ID, [0.0; 3])),
            None => {
                let mut a = self.array_of(i).cloned().ok_or("not an array")?;
                self.array_numbers(&mut a, &p)?;
                let src = self.at_label(&a.source).ok_or("the array has no first one")?;
                (a, src, self.pose_of(i))
            }
        };
        let (members, _, _) = self.members_at(&a, &above)?;
        let under = inverse(&above);
        Ok((src, members.iter().map(|(k, m)| (a.number(*k), a.skip.contains(k), after(&above, &after(m, &under)))).collect()))
    }

    fn array_said(&self, label: &str) -> String {
        let Some((i, a)) = self.at_label(label).and_then(|i| Some((i, self.array_of(i)?))) else { return String::new() };
        let mut said = format!("{label}: \"{}\", {}", a.source, a.words());
        if !a.skip.is_empty() {
            said += &format!("; {} stand (without {})", a.members(), a.skip.iter().filter(|k| k.0 < a.count && k.1 < a.second()).map(|k| a.number(*k).to_string()).collect::<Vec<_>>().join(", "));
        }
        for c in self.cuts_of(i) {
            if let Some(Kind::Part(d)) = self.at_label(&c).map(|c| &self.nodes[c].kind) {
                said += &format!("; {c}, which it cuts: {:.3} mm3", d.part.as_ref().map_or(0.0, |p| p.volume));
            }
        }
        said
    }

    /// the parts that this row, or something in it, takes material away from by its own shape (cut, negative)
    pub(crate) fn cuts_of(&self, i: usize) -> Vec<String> {
        let rows: BTreeSet<&str> = self.rows_from(i).iter().map(|&r| self.nodes[r].name.as_str()).collect();
        self.nodes.iter().filter(|n| matches!(&n.kind, Kind::Part(d) if d.combined.iter().any(|c| takes(c.0) && rows.contains(c.1.as_str())))).map(|n| n.name.clone()).collect()
    }

    // a row gets another label, and whatever names it says the new one
    pub(super) fn relabel(&mut self, i: usize, new: String) {
        let old = std::mem::replace(&mut self.nodes[i].name, new.clone());
        if let Kind::Part(d) = &mut self.nodes[i].kind {
            d.name = new.clone();
        }
        for n in &mut self.nodes {
            n.fixed.iter_mut().filter(|f| f.0 == old).for_each(|f| f.0 = new.clone());
            n.joined.iter_mut().filter(|j| j.1 == old).for_each(|j| j.1 = new.clone());
            if let Kind::Part(d) = &mut n.kind {
                d.combined.iter_mut().filter(|c| c.1 == old).for_each(|c| c.1 = new.clone());
            }
        }
        self.arrays_renamed(&old, &new);
        self.hands.relabelled(&old, &new);
    }

    /// the array becomes ordinary rows: the source as it is, every member a copy of its own that cuts what it cut. A
    /// protected standard part (a bolt) stays an instance: a copy of it would be no bolt any more
    fn array_apart(&mut self, i: usize) -> Result<String, String> {
        self.settle();
        let Some(a) = self.array_of(i).cloned() else { return Err(String::from("not an array")) };
        let label = self.nodes[i].name.clone();
        // what cuts (or is fused to) each part, with the rows in the source that repeat it there
        let inside: BTreeSet<String> = self.at_label(&a.source).map(|s| self.rows_from(s)).unwrap_or_default().into_iter().map(|r| self.nodes[r].name.clone()).collect();
        let tools: HashMap<usize, Vec<(char, String, Vec<String>)>> = self.nodes.iter().enumerate().filter_map(|(c, n)| match &n.kind {
            Kind::Part(d) if !d.combined.is_empty() => Some((c, d.combined.iter().map(|(how, t)| {
                let twins = if *how == 'm' { vec![] } else { self.at_label(t).map(|j| self.twins(j, c)).unwrap_or_default() };
                let names = twins.into_iter().map(|r| self.nodes[r].name.clone()).filter(|n| inside.contains(n)).collect();
                (*how, t.clone(), names)
            }).collect())),
            _ => None,
        }).collect();
        let mut count = 0;
        for k in a.keys().filter(|k| *k != (0, 0)).collect::<Vec<_>>() {
            // the rows of this member, and what they repeat
            let rows: Vec<(usize, usize)> = a.labels.iter().filter(|l| l.0 .0 == k).filter_map(|((_, of), l)| Some((self.at_label(l)?, self.at_label(of)?))).filter(|r| self.lies_in(r.0, i)).collect();
            count += usize::from(!rows.is_empty());
            // the copy of each part of the source, in this member
            let mut own: HashMap<usize, (usize, String)> = HashMap::new();
            for &(r, of) in &rows {
                if !matches!(self.nodes[of].kind, Kind::Part(_) | Kind::Sharer(_)) {
                    continue;
                }
                let Some(d) = self.doc_at(of).filter(|d| !crate::addons::library::protected(d)) else { continue };
                let (mut d, words) = (d.clone(), self.words_of(of));
                let (plain, _) = self.split(of);
                let name = self.numbered(&plain, &[]);
                (d.name, d.tint, d.body) = (name.clone(), None, None);
                self.nodes[r].kind = Kind::Part(Box::new(d));
                self.give_words(r, words);
                self.relabel(r, name.clone());
                own.insert(of, (r, name));
            }
            let named: HashMap<String, String> = rows.iter().map(|&(r, of)| (self.nodes[of].name.clone(), self.nodes[r].name.clone())).collect();
            let copies: BTreeSet<usize> = own.values().map(|o| o.0).collect();
            // the rows of this member that do what these rows of the source do
            let here = |names: &[String]| names.iter().filter_map(|n| named.get(n).cloned()).collect::<Vec<_>>();
            for (c, n) in self.nodes.iter_mut().enumerate() {
                let Kind::Part(d) = &mut n.kind else { continue };
                if copies.contains(&c) {
                    // a part of the member and its tool: both are copies
                    let of = own.iter().find(|o| o.1 .0 == c).and_then(|o| tools.get(o.0));
                    d.combined = of.into_iter().flatten().flat_map(|(how, t, more)| match (here(more), named.get(t)) {
                        (more, _) if !more.is_empty() => more.into_iter().map(|l| (*how, l)).collect(),
                        (_, Some(l)) => vec![(*how, l.clone())],
                        _ => vec![(*how, t.clone())],
                    }).collect();
                } else if let Some(all) = tools.get(&c).filter(|_| !own.contains_key(&c)) {
                    // a part beside the array: the copy of its tool cuts it too, after the tool and its other copies
                    for (how, t, more) in all {
                        let Some(at) = d.combined.iter().position(|x| x.0 == *how && x.1 == *t) else { continue };
                        let next = all.iter().skip_while(|x| x.1 != *t).nth(1).and_then(|x| d.combined.iter().position(|y| y.1 == x.1)).filter(|n| *n > at).unwrap_or(d.combined.len());
                        d.combined.splice(next..next, here(more).into_iter().map(|l| (*how, l)));
                    }
                }
            }
            for &(r, of) in &rows {
                if let Kind::Instance(s) = self.nodes[of].kind {
                    if let Some(o) = own.get(&s) {
                        self.nodes[r].kind = Kind::Instance(o.0);
                    }
                }
            }
        }
        let kids: Vec<usize> = (0..self.nodes.len()).filter(|&c| self.nodes[c].parent == Some(i)).collect();
        for c in kids {
            self.put_out(c);
        }
        if let Some(at) = self.at_label(&label) {
            self.delete(at)?;
        }
        Ok(format!("{label} is taken apart: \"{}\" and {count} more of its kind, each a row of its own that follows nothing", a.source))
    }

    /// the arrays that would lose their source, or the part whose edge they hang on, with this row
    fn arrays_losing(&self, i: usize) -> Vec<usize> {
        let mut gone = vec![false; self.nodes.len()];
        self.rows_from(i).into_iter().for_each(|r| gone[r] = true);
        for c in 0..self.nodes.len() {
            if matches!(self.nodes[c].kind, Kind::Instance(s) if gone[s]) {
                gone[c] = true;
            }
        }
        self.arrays().into_iter().filter(|&a| !gone[a]).filter(|&a| {
            let Some(it) = self.array_of(a) else { return false };
            let lost = |l: &String| self.at_label(l).is_some_and(|r| gone[r]);
            lost(&it.source) || matches!(&it.way, Way::Along { part, .. } if lost(part))
        }).collect()
    }

    /// `delete` with arrays in mind. The row of an array: its members go, and with them their cuts; the source stays,
    /// it was there before. The source, or the part an array hangs on: refused, or with the word `apart` (the
    /// setting model.delete_repeated) the array is taken apart first
    pub(super) fn delete_row(&mut self, i: usize, apart: bool) -> Result<String, String> {
        let name = self.nodes[i].name.clone();
        if let Some(a) = self.array_of(i) {
            let (src, n) = (a.source.clone(), a.members() - 1);
            if let Some(s) = self.at_label(&src) {
                self.put_out(s);
            }
            self.delete(i)?;
            return Ok(format!("{name} deleted with {n} member{}; \"{src}\", the first one, stays", if n == 1 { "" } else { "s" }));
        }
        let hurt = self.arrays_losing(i);
        if hurt.is_empty() {
            return self.delete(i);
        }
        let labels: Vec<String> = hurt.iter().map(|&a| self.nodes[a].name.clone()).collect();
        if !apart {
            return Err(format!("{name} is what {} repeats or stands on: nothing is deleted. Delete the array first (delete row \"{}\"), or take it apart with it (delete row \"{name}\" apart; the setting model.delete_repeated does it always)", labels.join(", "), labels[0]));
        }
        for l in &labels {
            if let Some(a) = self.at_label(l) {
                self.array_apart(a)?;
            }
        }
        let at = self.at_label(&name).ok_or("the row is gone")?;
        let said = self.delete(at)?;
        Ok(format!("{said}; {} taken apart first: the other members are rows of their own", labels.join(", ")))
    }

    /// a line as the log keeps it: `apart` after `delete` when the setting says so, the place of `negative hole` written out
    pub(super) fn repeats_form(&self, canon: &str) -> Result<(String, Option<String>), String> {
        if canon.starts_with("delete ") && self.take_apart && !self.replaying && !pairs::has_word(canon, "apart") {
            let rows: Vec<usize> = pairs::split_rows(canon).iter().filter_map(|l| self.find(pairs::word_value(l, "row")?.trim_matches('"')).ok()).collect();
            if rows.iter().any(|&r| self.array_of(r).is_none() && !self.arrays_losing(r).is_empty()) {
                return Ok((format!("{canon} apart"), None));
            }
        }
        if !canon.starts_with("negative hole ") || pairs::has_word(canon, "at") && pairs::has_word(canon, "normal") {
            return Ok((canon.to_string(), None));
        }
        let p = asked(&FORM_NEGATIVE, canon)?;
        let (at, normal) = match (p.has("at"), self.sketch_open()) {
            (true, _) => (String::new(), String::from("0 0 1")),
            (false, false) => return Err(String::from("negative hole: where? Give the middle of its mouth: at <x> <y> <z> (and normal <x> <y> <z>, the way out of the hole), or open a sketch with a mark or a circle in that place")),
            (false, true) => {
                let d = self.sketch_doc();
                let mark = d.marks().last().map(|m| m.1);
                let q = mark.or(d.last_circle()).ok_or("negative hole: the open sketch has no mark and no circle: mark name A at <x> <y> says where, or give at <x> <y> <z>")?;
                let (f, pose) = (d.frame(), self.pose_of(self.open));
                let o = apply(&pose.0, f.at(q[0], q[1], 0.0));
                let n = apply(&pose.0, f.n);
                let text = |v: V3| format!("{} {} {}", v[0], v[1], v[2]);
                (format!(" at {}", text(on(o, pose.1, 1.0))), text(n))
            }
        };
        let said = format!("{at} normal {normal}");
        let normal = if p.has("normal") { String::new() } else { format!(" normal {normal}") };
        Ok((format!("{canon}{at}{normal}"), Some(said.trim().to_string())))
    }

    /// the word `negative`
    pub(super) fn negative_run(&mut self, canon: &str) -> Result<String, String> {
        let p = asked(&FORM_NEGATIVE, canon)?;
        if self.replaying {
            self.settle();
        }
        let was = self.was();
        let before = self.problems();
        if p.has("hole") {
            return self.negative_hole(&p, was, &before);
        }
        let words: Vec<String> = p.items.iter().filter(|i| i.0 == "row").flat_map(|i| i.1.iter().map(|w| w.trim_matches('"').to_string())).collect();
        let mut tools = vec![];
        for w in &words {
            tools.push(self.find(w)?);
        }
        if p.has("off") {
            let rows: BTreeSet<String> = tools.iter().flat_map(|&t| self.rows_from(t)).map(|r| self.nodes[r].name.clone()).collect();
            let mut free = vec![];
            for n in &mut self.nodes {
                let Kind::Part(d) = &mut n.kind else { continue };
                let had = d.combined.len();
                d.combined.retain(|c| !takes(c.0) || !rows.contains(&c.1));
                if d.combined.len() < had {
                    free.push(n.name.clone());
                }
            }
            if free.is_empty() {
                return Err(format!("{} cuts no part by its own shape (the hole of a bolt goes with hole off, or detail holes off)", words.join(", ")));
            }
            self.settle();
            return Ok(format!("{} cuts nothing any more and stays a part; whole again there: {}", words.join(", "), free.join(", ")));
        }
        let part = self.find(p.get("of").map_or("", |v| v[0].trim_matches('"')))?;
        self.negative_of(&tools, part, was, &before)
    }

    fn negative_of(&mut self, tools: &[usize], part: usize, was: Was, before: &HashMap<String, String>) -> Result<String, String> {
        let part = self.owner(part);
        let name = self.nodes[part].name.clone();
        if !matches!(self.nodes[part].kind, Kind::Part(_)) || self.is_sketch(part) {
            return Err(format!("negative: {name} is not a part"));
        }
        // an array: what it repeats (the members come along); an assembly: every part in it
        let mut rows: Vec<usize> = vec![];
        for &t in tools {
            let mut open = vec![t];
            while let Some(r) = open.pop() {
                if let Some((a, n)) = self.member_of(r) {
                    return Err(format!("negative: {} is member {n} of {}: name the array, all its members cut then", self.nodes[r].name, self.nodes[a].name));
                }
                match &self.nodes[r].kind {
                    Kind::Array(a) => open.extend(self.at_label(&a.source)),
                    Kind::Assembly => open.extend((0..self.nodes.len()).rev().filter(|&c| self.nodes[c].parent == Some(r) && !self.is_sketch(c))),
                    _ if self.is_sketch(r) => return Err(format!("negative: {} is a sketch: pull it first", self.nodes[r].name)),
                    _ => rows.push(r),
                }
            }
        }
        if rows.is_empty() {
            return Err(String::from("negative: there is no part in it"));
        }
        for &r in &rows {
            let tool = self.nodes[r].name.clone();
            if self.owner(r) == part {
                return Err(String::from("negative: a part cannot take material away from itself"));
            }
            let Kind::Part(t) = &self.nodes[self.owner(r)].kind else { return Err(format!("negative: {tool} is not a part")) };
            if t.combined.iter().any(|c| c.1 == name) {
                return Err(format!("{tool} is itself combined with {name}: that would go round in a circle"));
            }
            if t.body_count() > 1 {
                return Err(format!("{tool} has {} bodies: such a part cannot be a negative body yet", t.body_count()));
            }
            let Kind::Part(d) = &mut self.nodes[part].kind else { return Err(String::from("not a part")) };
            if d.combined.iter().any(|c| takes(c.0) && c.1 == tool) {
                self.put_back(was);
                return Err(format!("{tool} cuts {name} already"));
            }
            d.take_script();
            d.combined.push(('n', tool));
        }
        let labels: Vec<String> = rows.iter().map(|&r| self.nodes[r].name.clone()).collect();
        let given: Vec<String> = tools.iter().map(|&t| self.nodes[t].name.clone()).collect();
        self.proved(was.clone(), before, "").map_err(|e| negative_that_works(e, &given, &name))?;
        for l in &labels {
            // each tool by itself: one that cuts nothing
            if let (false, Some(e)) = (self.replaying, self.fault(before, l)) {
                // (the others are asked too, so that all of them are named)
                let later = labels.iter().skip_while(|x| *x != l).skip(1).filter_map(|x| self.fault(before, x));
                let all = std::iter::once(e).chain(later).collect::<Vec<_>>().join(" | ");
                self.put_back(was);
                return Err(negative_that_works(all, &given, &name));
            }
        }
        let volume = self.at_label(&name).map_or(0.0, |i| match &self.nodes[i].kind {
            Kind::Part(d) => d.part.as_ref().map_or(0.0, |p| p.volume),
            _ => 0.0,
        });
        let one = given.len() == 1;
        let hidden = match self.hiding {
            true => {
                for &t in tools {
                    self.nodes[t].shown = false;
                }
                format!("; out of sight (show row \"{}\" shows {})", given[0], if one { "it" } else { "it, and so on for each" })
            }
            false => String::new(),
        };
        Ok(format!("{} take{} material away from {name} now: {volume:.3} mm3 are left of it; {} still {}: move, change or repeat {}, and {name} follows (negative row \"{}\" off ends it){hidden}", given.join(", "), if one { "s" } else { "" }, if one { "it is" } else { "they are" }, if one { "a row of its own" } else { "rows of their own" }, if one { "it" } else { "them" }, given[0]))
    }

    /// how far a hole goes that leaves the part on its other side: past the last point of the body along its way
    fn way_through(&self, part: usize, p: &Pairs) -> Result<f64, String> {
        let at = point(p, "at").ok_or("negative hole: at is missing")?;
        let v = point(p, "normal").and_then(unit).ok_or("negative hole: normal is the way out of the hole and has a length")?;
        let part = self.owner(part);
        // (the pose and the body of the part itself: the placed ones are old while a file is read)
        let (t, s) = self.pose_of(part);
        let body = self.nodes[part].kind.part().and_then(|d| d.part.as_ref()).ok_or(format!("negative hole: {} has no body", self.nodes[part].name))?;
        let far = body.points.iter().map(|q| {
            let q = apply(&t, *q);
            -dot(sub([0, 1, 2].map(|k| q[k] + s[k]), at), v)
        }).fold(0.0, f64::max);
        match far > num!(length.contact.sheet_app) {
            true => Ok((far * num!(output.rounding.model_edge_line)).ceil() / num!(output.rounding.model_edge_line) + 1.0),
            false => Err(format!("negative hole: there is no material of {} behind its mouth: is the normal the way OUT of the hole?", self.nodes[part].name)),
        }
    }

    /// `negative hole ...`: a part of revolution with the shape of the hole, and the hole it cuts
    fn negative_hole(&mut self, p: &Pairs, was: Was, before: &HashMap<String, String>) -> Result<String, String> {
        let part = self.find(p.get("of").map_or("", |v| v[0].trim_matches('"')))?;
        let above = |name: &str| number(p, name).filter(|v| *v > 0.0).ok_or(format!("negative hole: {name} is a length in mm above 0"));
        let r = above("diameter")? / 2.0;
        let depth = if p.has("through") { self.way_through(part, p)? } else { above("depth")? };
        let mouth = match p.get("mouth").map(|v| (v[0].as_str(), pairs::value(&v[1]))) {
            None => None,
            Some((w @ ("fillet" | "chamfer"), s)) if s > 0.0 && s < depth => Some((w == "fillet", s)),
            Some((w, _)) => return Err(format!("negative hole: mouth {w}: it is mouth fillet <mm> or mouth chamfer <mm>, above 0 and less than the depth")),
        };
        let sunk = sunk_mouth(p, r, depth)?;
        let bottom = p.get("bottom").map(|v| v.iter().map(String::as_str).collect::<Vec<_>>()).unwrap_or(vec!["flat"]);
        let tip = match bottom[..] {
            ["flat"] => 0.0,
            ["cone", deg] if (1.0..180.0).contains(&pairs::value(deg)) => r / (pairs::value(deg).to_radians() / 2.0).tan(),
            _ => return Err(String::from("negative hole: bottom is flat, or cone <deg> (the angle of the tip of the drill: cone 118)")),
        };
        let at = point(p, "at").ok_or("negative hole: at is missing")?;
        let v = point(p, "normal").and_then(unit).ok_or("negative hole: normal is the way out of the hole and has a length")?;
        // a sketch through the axis: its vertical line is the axis, zero is the mouth. Above the mouth the body goes on
        // a little, so that it cuts through the face and does not end on it
        let over = 1.0;
        let n = |x: f64| format!("{x}");
        let mut line = String::from("poly points");
        if tip > 0.0 {
            line += &format!(" 0 {}", n(-depth - tip));
        } else {
            line += &format!(" 0 {}", n(-depth));
        }
        line += &format!(" {} {}", n(r), n(-depth));
        line += &match mouth {
            None if sunk.is_some() => sunk.unwrap_or_default(),
            None => format!(" {} {over}", n(r)),
            Some((true, s)) => format!(" {} {} arc {} 0 around {} {} right points {} {over}", n(r), n(-s), n(r + s), n(r + s), n(-s), n(r + s)),
            Some((false, s)) => format!(" {} {} {} 0 {} {over}", n(r), n(-s), n(r + s), n(r + s)),
        };
        line += &format!(" 0 {over}");
        let seed = if v[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let u = unit(on(seed, v, -dot(seed, v))).ok_or("negative hole: normal")?;
        let frame = Frame { o: at, u, v, n: cross(u, v) };
        let name = self.numbered(&format!("Hole D{}", short(2.0 * r)), &[]);
        let mut doc = Doc::new(&name, frame, "a plane of its own");
        (doc.default_height, doc.quality) = (self.height, self.quality);
        doc.run(&line)?;
        doc.run("revolve")?;
        // it lies beside the part it cuts
        let (active, open) = (self.part, self.open);
        let parent = self.nodes[self.owner(part)].parent.filter(|&h| matches!(self.nodes[h].kind, Kind::Assembly) && self.member_of(h).is_none());
        let above = parent.map_or((ID, [0.0; 3]), |h| self.pose_of(h));
        self.nodes.push(node(name.clone(), parent, Kind::Part(Box::new(doc)), seen_from(&above, &(ID, [0.0; 3]))));
        (self.part, self.open) = (active, open);
        let tool = self.nodes.len() - 1;
        match self.negative_of(&[tool], part, was.clone(), before) {
            Ok(said) => Ok(format!("new part {name}: {said}")),
            Err(e) => {
                self.put_back(was);
                Err(e)
            }
        }
    }
}

/// the mouth of a hole with a countersink or a counterbore, as the points of its outline from the wall of the hole up through the
/// face; None: it has neither
fn sunk_mouth(p: &Pairs, r: f64, depth: f64) -> Result<Option<String>, String> {
    let over = 1.0;
    let wide = |name: &str| number(p, name).filter(|d| d / 2.0 > r).map(|d| d / 2.0).ok_or(format!("negative hole: {name} is larger than the diameter of the hole ({} mm)", short(2.0 * r)));
    if p.has("countersink_diameter") {
        let big = wide("countersink_diameter")?;
        let deg = number(p, "countersink_angle").filter(|a| *a >= 1.0 && *a < 180.0).ok_or("negative hole: countersink_angle is the whole angle of the cone in degrees, 1 to below 180 (a countersunk screw: 90)")?;
        let s = (big - r) / (deg.to_radians() / 2.0).tan();
        if s >= depth {
            return Err(format!("negative hole: the countersink would be {} mm deep and the hole is {} mm: a larger angle, a smaller diameter or a deeper hole", short((s * num!(output.rounding.model_edge_line)).round() / num!(output.rounding.model_edge_line)), short(depth)));
        }
        return Ok(Some(format!(" {r} {} {big} 0 {big} {over}", -s)));
    }
    if p.has("counterbore_diameter") {
        let big = wide("counterbore_diameter")?;
        let deep = number(p, "counterbore_depth").filter(|d| *d > 0.0 && *d < depth).ok_or(format!("negative hole: counterbore_depth is above 0 and less than the hole ({} mm)", short(depth)))?;
        return Ok(Some(format!(" {r} {} {big} {} {big} {over}", -deep, -deep)));
    }
    Ok(None)
}

inner_fields!(Array { source, way, count, skip, labels, first });
