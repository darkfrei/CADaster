// the triangles of a vase for printing, made from its numbers and not from the faces of its body: rings at heights and columns
// around. All rings have the same number of points, one above the other along the section (a ridge of the section is a column), so
// the wall is a net without a break; every point lies on the true wall. The flat ends are filled from their rim inwards
// (even_fill.rs). A vase that was cut later keeps the net: it is opened round the cuts and joined to their borders.
//
// The way to a good net: `Section` (the sides, and where a place on them stands at a height), `columns` (spacing by the chord and the
// edge wished), `heights` (rings where the triangles become most even), then `off` measures every triangle against the law and the
// whole is made again finer when one is too far from it.

use crate::even_fill::{aspect, even_flats, fill, lattice, shape_of, Region};
use crate::geom::*;
use crate::mesh::Mesh;
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::twist::{corner, laws, moved_in, reach, rings, runs, Bow, Law, Run, Vase, VaseRefusal};
use crate::validate::validate;
use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;

/// the net of a vase, and what it came to. `mesh.face_of`: 0 wall outside, 1 wall inside, 2 foot, 3 top or rim, 4 floor inside;
/// of a cut vase 5 + the number of the face for what the cuts made
#[derive(Clone, Debug, Default)]
pub struct VaseNet {
    pub mesh: Mesh,
    /// points in every ring, and how many rings the outside has
    pub columns: usize,
    pub rings: usize,
    /// the edge asked for (or chosen), and the widest spacing that was laid
    pub edge: f64,
    pub spacing: f64,
    /// largest distance (mm) of a middle of a triangle or of an edge from the true surface
    pub off: f64,
    /// openings in the walls and flat ends that were joined in
    pub openings: usize,
}

const OUTER: u32 = 0;
const INNER: u32 = 1;
const BOTTOM: u32 = 2;
const TOP: u32 = 3;
const FLOOR: u32 = 4;
const OWN: u32 = 5;

/// the sides of the section with the inner wall, and the two laws
struct Section {
    g: Vec<Run>,
    // the inner outline: its sides, and the part of the way from g to it that is the wall (NaN: it is scaled itself)
    h: Option<(Vec<Run>, f64)>,
    // the length along g at the start of every side, and all of it at the end
    start: Vec<f64>,
    k: Law,
    t: Law,
    height: f64,
    floor: f64,
}

fn length(r: &Run) -> f64 {
    r.arc.map_or_else(|| (r.q[0] - r.p[0]).hypot(r.q[1] - r.p[1]), |a| a.r * a.sweep.abs())
}

// the nearest place of a side: distance and part of the way
fn nearest(r: &Run, p: [f64; 2]) -> (f64, f64) {
    let far = |x: f64| { let q = r.at(x); (q[0] - p[0]).hypot(q[1] - p[1]) };
    match r.arc {
        None => {
            let d = [r.q[0] - r.p[0], r.q[1] - r.p[1]];
            let x = (((p[0] - r.p[0]) * d[0] + (p[1] - r.p[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
            (far(x), x)
        }
        Some(a) => {
            let on = (p[1] - a.c[1]).atan2(p[0] - a.c[0]);
            let gone = if a.sweep > 0.0 { (on - a.from).rem_euclid(TAU) } else { (a.from - on).rem_euclid(TAU) };
            let x = gone / a.sweep.abs();
            if x <= 1.0 {
                return (((p[0] - a.c[0]).hypot(p[1] - a.c[1]) - a.r).abs(), x);
            }
            let (d0, d1) = (far(0.0), far(1.0));
            if d0 <= d1 { (d0, 0.0) } else { (d1, 1.0) }
        }
    }
}

impl Section {
    fn new(outline: &Outline, v: &Vase) -> Result<Section, VaseRefusal> {
        let no = |why: Refusal, text: &str| VaseRefusal { why, z: None, text: text.into() };
        let (k, mut t) = laws(v)?;
        validate(outline, &[], v.height).map_err(|why| no(why, "the section is not a closed outline that can be pulled"))?;
        let g = runs(outline);
        if g[0].is_full() && g[0].arc.is_some_and(|a| a.c[0].hypot(a.c[1]) <= 1e-12) {
            t = Law::still(v.height, 0.0);
        }
        let mut start = vec![0.0];
        for r in &g {
            start.push(start[start.len() - 1] + length(r));
        }
        let (mut h, mut floor) = (None, 0.0);
        if let Some(w) = v.wall {
            floor = if w.floor <= TOL { 0.0 } else { w.floor };
            let narrow = k.range_from(floor)[0][1];
            let scale = k.range();
            let inner = moved_in(&g, w.thickness / narrow).ok_or_else(|| no(Refusal::WallTooThick, "the wall does not fit"))?;
            h = Some((inner, if scale[1][1] - scale[0][1] <= 1e-13 { f64::NAN } else { narrow }));
        }
        Ok(Section { g, h, start, k, t, height: v.height, floor })
    }

    fn around(&self) -> f64 {
        self.start[self.g.len()]
    }

    // the side i of the section at the scale k, not turned
    fn side(&self, i: usize, inner: bool, k: f64) -> Run {
        let g = &self.g[i];
        let by = |r: &Run| Run { p: r.p.map(|x| x * k), q: r.q.map(|x| x * k), arc: r.arc.map(|a| Bow { c: a.c.map(|x| x * k), r: a.r * k, ..a }) };
        match &self.h {
            Some((h, part)) if inner => {
                let h = &h[i];
                if part.is_nan() {
                    return by(h);
                }
                // scaled, and moved by a fixed vector
                let on = |a: f64, b: f64| k * a + part * (b - a);
                let point = |a: [f64; 2], b: [f64; 2]| [on(a[0], b[0]), on(a[1], b[1])];
                let arc = g.arc.zip(h.arc).map(|(a, b)| Bow { c: point(a.c, b.c), r: on(a.r, b.r), ..a });
                Run { p: point(g.p, h.p), q: point(g.q, h.q), arc }
            }
            _ => by(g),
        }
    }

    // the side and the part of it at a length along the section (counted round and round)
    fn place(&self, l: f64) -> (usize, f64) {
        let l = l.rem_euclid(self.around());
        let i = self.start.partition_point(|s| *s <= l).clamp(1, self.g.len()) - 1;
        (i, ((l - self.start[i]) / (self.start[i + 1] - self.start[i])).clamp(0.0, 1.0))
    }

    fn point(&self, (i, x): (usize, f64), inner: bool, z: f64) -> Vec3 {
        let p = self.side(i, inner, self.k.at(z)[0]).at(x);
        let (s, c) = self.t.at(z)[0].to_radians().sin_cos();
        [c * p[0] - s * p[1], s * p[0] + c * p[1], z]
    }

    fn back(&self, q: Vec3) -> [f64; 2] {
        let (s, c) = self.t.at(q[2])[0].to_radians().sin_cos();
        [c * q[0] + s * q[1], c * q[1] - s * q[0]]
    }

    // distance from the wall at the height of q, measured level (the true distance is never larger), among these sides
    fn off(&self, q: Vec3, inner: bool, sides: impl Iterator<Item = usize>) -> f64 {
        let (p, k) = (self.back(q), self.k.at(q[2])[0]);
        sides.map(|i| nearest(&self.side(i, inner, k), p).0).fold(f64::INFINITY, f64::min)
    }

    // the length along the section of the place nearest to q, and how far it is
    fn length_at(&self, q: Vec3, inner: bool) -> (f64, f64) {
        let (p, k) = (self.back(q), self.k.at(q[2])[0]);
        let (mut best, mut l) = (f64::INFINITY, 0.0);
        for i in 0..self.g.len() {
            let (d, x) = nearest(&self.side(i, inner, k), p);
            if d < best {
                (best, l) = (d, self.start[i] + x * (self.start[i + 1] - self.start[i]));
            }
        }
        (l, best)
    }
}

/// a column of the net: its length along the section, the place, and whether the section has a sharp corner there
#[derive(Clone, Copy)]
struct Column {
    l: f64,
    at: (usize, f64),
    sharp: bool,
}

// the columns: at the sharp corners, the middles of the arcs (tips and valleys of round lobes stay exact and all lobes alike)
// and between them by a spacing that follows the chord on the arcs, is nowhere over `edge` at the widest height, and changes slowly
fn columns(s: &Section, edge: f64, chord: f64) -> Vec<Column> {
    let (n, wide, all) = (s.g.len(), s.k.range()[1][1], s.around());
    let on_arc = |r: f64| {
        let r = r * wide;
        // the polygon of an arc stays within the chord
        (2.0 * r * (1.0 - (1.0 - (chord / r).min(0.5)).powi(2)).sqrt()).min(edge)
    };
    let own: Vec<f64> = s.g.iter().map(|r| r.arc.map_or(edge, |a| on_arc(a.r))).collect();
    let least = own.iter().copied().fold(edge, f64::min);
    // beside a fine arc the rest is not left coarse: all columns share their rings
    let most = edge.min((2.5 * least).max(edge / 3.0));
    // the spacing in small steps along the section (lengths at the widest height)
    let steps = ((all * wide / least * 3.0) as usize).clamp(64 * n.min(64), 60_000);
    let step = all / steps as f64;
    let mut size: Vec<f64> = (0..steps).map(|i| own[s.place((i as f64 + 0.5) * step).0].min(most)).collect();
    for r in 0..n {
        // an arc shorter than a step is not missed
        let i = ((0.5 * (s.start[r] + s.start[r + 1]) / step) as usize).min(steps - 1);
        size[i] = size[i].min(own[r]);
    }
    let climb = 0.3 * step * wide;
    for i in 0..2 * steps {
        size[(i + 1) % steps] = size[(i + 1) % steps].min(size[i % steps] + climb);
    }
    for i in (0..2 * steps).rev() {
        size[i % steps] = size[i % steps].min(size[(i + 1) % steps] + climb);
    }
    let mut sum = vec![0.0];
    for x in &size {
        sum.push(sum[sum.len() - 1] + step * wide / x);
    }
    let count = |l: f64| { let x = (l / step).clamp(0.0, steps as f64); let i = (x as usize).min(steps - 1); sum[i] + (sum[i + 1] - sum[i]) * (x - i as f64) };
    let place = |c: f64| { let i = sum.partition_point(|x| *x <= c).clamp(1, steps) - 1; (i as f64 + (c - sum[i]) / (sum[i + 1] - sum[i])) * step };
    // places that must be columns
    let mut fixed: Vec<Column> = Vec::new();
    for i in 0..n {
        if n > 1 && !corner(&s.g[(i + n - 1) % n], &s.g[i]).0 {
            fixed.push(Column { l: s.start[i], at: (i, 0.0), sharp: true });
        }
    }
    let total = sum[steps];
    for i in (0..n).filter(|&i| s.g[i].arc.is_some() && !s.g[i].is_full()) {
        let l = 0.5 * (s.start[i] + s.start[i + 1]);
        let near = |f: &Column| { let d = (count(f.l) - count(l)).abs(); d.min(total - d) < 0.7 };
        if !fixed.iter().any(near) {
            fixed.push(Column { l, at: (i, 0.5), sharp: false });
        }
    }
    if fixed.is_empty() {
        fixed.push(Column { l: 0.0, at: (0, 0.0), sharp: false });
    }
    fixed.sort_by(|a, b| a.l.total_cmp(&b.l));
    let mut out = Vec::new();
    for (i, f) in fixed.iter().enumerate() {
        let (from, to) = (count(f.l), fixed.get(i + 1).map_or_else(|| total + count(fixed[0].l), |g| count(g.l)));
        let m = ((to - from - 1e-3).ceil().max(1.0) as usize).max(if fixed.len() < 3 { 6 } else { 1 });
        out.push(*f);
        for j in 1..m {
            let l = place((from + (to - from) * j as f64 / m as f64).rem_euclid(total));
            out.push(Column { l, at: s.place(l), sharp: false });
        }
    }
    out.sort_by(|a, b| a.l.total_cmp(&b.l));
    out
}

// the sides that a piece of the net from column a to column b touches
fn sides_of(s: &Section, a: &Column, b: &Column) -> impl Iterator<Item = usize> + Clone {
    let n = s.g.len();
    // a column at the start of a side belongs to the one before it too
    let last = if b.at.1 <= 0.0 { (b.at.0 + n - 1) % n } else { b.at.0 };
    let first = a.at.0;
    let count = if first == last && b.l >= a.l { 1 } else { (last + n - first) % n + 1 };
    (0..count).map(move |k| (first + k) % n)
}

fn between3(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| 0.5 * (a[i] + b[i]))
}

fn away(a: Vec3, b: Vec3) -> f64 {
    let d = sub3(a, b);
    dot3(d, d).sqrt()
}

// the shorter diagonal of a square of the net a b (below) c d (above, d over a): true a-c. Where both are alike they alternate
fn first_diagonal(p: [Vec3; 4], odd: bool) -> bool {
    let (x, y) = (away(p[0], p[2]), away(p[1], p[3]));
    if (x - y).abs() < 0.02 * x.max(y) { odd } else { x < y }
}

// the rings from `low` to the top: at every height the step that makes the most even triangles and holds the chord. Err: no step
// holds it with these columns
fn heights(s: &Section, c: &[Column], inner: bool, kinks: &[f64], chord: f64) -> Result<Vec<f64>, ()> {
    let n = c.len();
    let stride = (n / 160).max(1);
    let mut out = vec![kinks[0]];
    for w in kinks.windows(2) {
        let (low, high) = (w[0], w[1]);
        let spacing = |z: f64| s.around() * s.k.at(z)[0] / n as f64;
        let mean = (0..=32).map(|i| spacing(low + (high - low) * f64::from(i) / 32.0)).fold(f64::INFINITY, f64::min);
        let looks = (((high - low) / mean * 0.5).ceil() as usize).clamp(8, 1500);
        let grid = (high - low) / looks as f64;
        let mut best: Vec<f64> = Vec::with_capacity(looks + 1);
        for m in 0..=looks {
            let z = low + grid * m as f64;
            let mut found: Option<(f64, f64)> = None;
            for f in [1.5, 1.25, 1.05, 0.9, 0.78, 0.67, 0.57, 0.48, 0.4] {
                let step = (f * spacing(z)).min(high - low);
                let a = (z - 0.5 * step).clamp(low, high - step);
                let b = a + step;
                let (mut cost, mut count, mut worst) = (0.0, 0.0, 0.0f64);
                for j in (0..n).step_by(stride) {
                    let (l, r) = (&c[j], &c[(j + 1) % n]);
                    let p = [s.point(l.at, inner, a), s.point(r.at, inner, a), s.point(r.at, inner, b), s.point(l.at, inner, b)];
                    let first = first_diagonal(p, true);
                    let (t, u) = if first { ([p[0], p[1], p[2]], [p[0], p[2], p[3]]) } else { ([p[0], p[1], p[3]], [p[1], p[2], p[3]]) };
                    // the worst ones count more
                    cost += aspect(t).powi(3) + aspect(u).powi(3);
                    count += 2.0;
                    let middle = if first { between3(p[0], p[2]) } else { between3(p[1], p[3]) };
                    worst = worst.max(s.off(middle, inner, sides_of(s, l, r))).max(s.off(between3(p[0], p[3]), inner, sides_of(s, l, l)));
                }
                if worst <= 0.9 * chord && found.is_none_or(|g| cost / count < g.0) {
                    found = Some((cost / count, step));
                }
            }
            best.push(found.ok_or(())?.1);
        }
        // the step changes slowly
        for i in 0..looks {
            best[i + 1] = best[i + 1].min(best[i] + 0.25 * grid);
        }
        for i in (0..looks).rev() {
            best[i] = best[i].min(best[i + 1] + 0.25 * grid);
        }
        let mut sum = vec![0.0];
        for i in 0..looks {
            sum.push(sum[i] + 0.5 * grid * (1.0 / best[i] + 1.0 / best[i + 1]));
        }
        let m = ((sum[looks] - 1e-6).ceil() as usize).max(1);
        for r in 1..m {
            let x = sum[looks] * r as f64 / m as f64;
            let i = sum.partition_point(|v| *v <= x).clamp(1, looks) - 1;
            out.push(low + grid * (i as f64 + (x - sum[i]) / (sum[i + 1] - sum[i])));
        }
        out.push(high);
    }
    Ok(out)
}

/// The edge length for a vase that names none: a hundredth of its height or of its largest width, whichever is more; with a wall at
/// most three times its thickness, so that the rim gets even triangles
pub fn vase_edge(outline: &Outline, v: &Vase) -> f64 {
    let wide = laws(v).map_or(1.0, |l| l.0.range()[1][1]);
    let e = 0.01 * v.height.max(2.0 * reach(outline) * wide);
    v.wall.map_or(e, |w| e.min(3.0 * w.thickness)).max(1e-3)
}

/// distance of a point from the wall of a vase (outside, or `inner`), measured level at its height: the true distance is never
/// larger. For checks
pub fn vase_surface_distance(outline: &Outline, v: &Vase, inner: bool, points: &[Vec3]) -> Result<Vec<f64>, VaseRefusal> {
    let s = Section::new(outline, v)?;
    Ok(points.iter().map(|p| s.off([p[0], p[1], p[2].clamp(0.0, v.height)], inner && s.h.is_some(), 0..s.g.len())).collect())
}

/// the net of one wall: points ring by ring
struct Skin {
    inner: bool,
    z: Vec<f64>,
    // the number of its first point
    first: u32,
}

impl Skin {
    fn id(&self, n: usize, r: usize, j: usize) -> u32 {
        self.first + (r * n + j % n) as u32
    }
}

/// The triangles of a vase as a regular net. `chord`: the largest distance from the true surface, `edge`: the side of the triangles
/// wished at the widest place (0: `vase_edge`). Closed, every point on the true surface. Refused as `vase`; Unsupported when the
/// chord cannot be held.
pub fn vase_mesh(outline: &Outline, v: &Vase, chord: f64, edge: f64) -> Result<VaseNet, VaseRefusal> {
    net(outline, v, chord, edge, None).map_err(|e| match e {
        Stop::Vase(e) => e,
        Stop::Other(text) => VaseRefusal { why: Refusal::Unsupported, z: None, text },
    })
}

/// The same for a vase that was cut or built on later: `made` is the body of the vase alone, `now` the body it became, `mesh` any
/// closed mesh of `now` within `chord`. What the cuts made is taken from `mesh`; the walls and the flat ends are the
/// regular net, opened round the cuts and joined to their borders point by point. Err: why that is not possible (a cut that reaches a rim,
/// a ring of cuts all around); then `mesh` itself is what there is.
#[allow(clippy::too_many_arguments)]
pub fn vase_mesh_cut(outline: &Outline, v: &Vase, made: &Body, now: &Body, mesh: &Mesh, chord: f64, edge: f64) -> Result<VaseNet, String> {
    let mut out = net(outline, v, chord, edge, Some(&(made, now, mesh))).map_err(|e| match e {
        Stop::Vase(e) => e.to_string(),
        Stop::Other(text) => text,
    })?;
    // both are within the chord of the body, so their volumes differ by its skin times that at most
    let all = |_: usize| true;
    let (a, b) = (shape_of(&mesh.points, &mesh.triangles, &all), shape_of(&out.mesh.points, &out.mesh.triangles, &all));
    let skin: f64 = out.mesh.triangles.iter().map(|t| { let p = t.map(|k| out.mesh.points[k as usize]); let n = cross3(sub3(p[1], p[0]), sub3(p[2], p[0])); 0.5 * dot3(n, n).sqrt() }).sum();
    if !((a.volume - b.volume).abs() <= 2.0 * chord * skin) || !(b.area_min > 0.0) {
        return Err(format!("the net does not hold the volume of the body ({:.1} for {:.1})", b.volume, a.volume));
    }
    // the flat faces the cuts made
    let flat: Vec<Option<Vec3>> = (0..OWN).map(|_| None).chain(now.faces.iter().map(|f| match &f.surface {
        Surface::Plane { normal, .. } => Some(*normal),
        _ => None,
    })).collect();
    even_flats(&mut out.mesh, &flat);
    Ok(out)
}

enum Stop {
    Vase(VaseRefusal),
    Other(String),
}

type Cut<'a> = (&'a Body, &'a Body, &'a Mesh);

fn net(outline: &Outline, v: &Vase, chord: f64, edge: f64, cut: Option<&Cut>) -> Result<VaseNet, Stop> {
    let other = |t: &str| Stop::Other(t.into());
    if !(chord > 0.0 && chord.is_finite() && edge.is_finite()) {
        return Err(other("the chord must be over 0"));
    }
    let s = Section::new(outline, v).map_err(Stop::Vase)?;
    let wished = if edge > 0.0 { edge } else { vase_edge(outline, v) };
    let rest = cut.map(|c| Rest::new(&s, v, c)).transpose().map_err(Stop::Other)?;
    let mut finer = 1.0;
    // (every try is finer by the part it was off)
    for _ in 0..12 {
        let c = columns(&s, wished * finer, chord * 0.9 * finer * finer);
        if c.len() > 100_000 {
            break;
        }
        let up = |inner: bool| heights(&s, &c, inner, &rings(&s.k, &s.t, v.between, if inner { s.floor } else { 0.0 }, s.height), chord);
        let Ok(z) = up(false) else { finer *= 0.8; continue };
        let inside = match &s.h {
            Some(_) => match up(true) { Ok(z) => Some(z), Err(()) => { finer *= 0.8; continue } },
            None => None,
        };
        if c.len() * (z.len() + inside.as_ref().map_or(0, Vec::len)) > 20_000_000 {
            break;
        }
        let mut out = laid(&s, &c, z, inside, wished, rest.as_ref()).map_err(Stop::Other)?;
        out.off = off(&s, &c, &out.mesh);
        if out.off <= chord {
            (out.edge, out.openings) = (wished, rest.as_ref().map_or(0, |r| r.openings));
            return Ok(out);
        }
        finer *= ((chord / out.off).sqrt() * 0.97).clamp(0.6, 0.95);
    }
    Err(other("the walls cannot be held within this chord: a larger stl.chord_mm"))
}

// the largest distance of the middles of the triangles and of their edges from the walls they belong to
fn off(s: &Section, c: &[Column], m: &Mesh) -> f64 {
    let mut worst = 0.0f64;
    let n = c.len();
    let net_sides: Vec<Vec<usize>> = (0..n).map(|j| sides_of(s, &c[j], &c[(j + 1) % n]).collect()).collect();
    for (t, f) in m.triangles.iter().zip(&m.face_of).filter(|x| *x.1 <= INNER) {
        let p = t.map(|k| m.points[k as usize]);
        let middle = std::array::from_fn(|i| (p[0][i] + p[1][i] + p[2][i]) / 3.0);
        let q = [middle, between3(p[0], p[1]), between3(p[1], p[2]), between3(p[2], p[0])];
        let inner = *f == INNER;
        // where the triangle lies along the section, by its middle; what the sides there do not explain is looked for on all
        let (l, _) = s.length_at(middle, inner);
        let j = (c.partition_point(|x| x.l <= l) + n - 1) % n;
        for q in q {
            let mut d = s.off(q, inner, net_sides[j].iter().copied());
            if d > worst {
                d = s.off(q, inner, 0..s.g.len());
            }
            worst = worst.max(d);
        }
    }
    worst
}

fn laid(s: &Section, c: &[Column], z: Vec<f64>, inside: Option<Vec<f64>>, edge: f64, rest: Option<&Rest>) -> Result<VaseNet, String> {
    let n = c.len();
    let mut m = Mesh::default();
    let count = z.len();
    let mut skins = Vec::new();
    for (inner, z) in std::iter::once((false, z)).chain(inside.map(|z| (true, z))) {
        let first = m.points.len() as u32;
        for &h in &z {
            m.points.extend(c.iter().map(|c| s.point(c.at, inner, h)));
        }
        skins.push(Skin { inner, z, first });
    }
    // what the cuts made comes along as it is
    let shift = m.points.len() as u32;
    if let Some(r) = rest {
        m.points.extend(&r.points);
        for (t, f) in &r.triangles {
            m.triangles.push(t.map(|k| k + shift));
            m.face_of.push(OWN + f);
        }
    }
    for k in &skins {
        wall(s, c, k, rest.map(|r| (r, shift)), &mut m)?;
    }
    let spacing = (0..n).map(|j| away(s.point(c[j].at, false, s.k.range()[1][0]), s.point(c[(j + 1) % n].at, false, s.k.range()[1][0]))).fold(0.0, f64::max);
    // the flat ends
    let ring = |k: &Skin, r: usize| -> Vec<u32> { (0..n).map(|j| k.id(n, r, j)).collect() };
    let last = |k: &Skin| ring(k, k.z.len() - 1);
    let none: Vec<[u32; 2]> = Vec::new();
    let borders = |class: u32| rest.map_or(&none, |r| r.borders.get(&class).unwrap_or(&none));
    let out = &skins[0];
    match skins.get(1) {
        None => {
            end(&mut m, &ring(out, 0), &[], borders(BOTTOM), shift, false, BOTTOM, edge)?;
            end(&mut m, &last(out), &[], borders(TOP), shift, true, TOP, edge)?;
        }
        Some(inner) => {
            end(&mut m, &last(out), &last(inner), borders(TOP), shift, true, TOP, edge)?;
            if s.floor > 0.0 {
                end(&mut m, &ring(out, 0), &[], borders(BOTTOM), shift, false, BOTTOM, edge)?;
                end(&mut m, &ring(inner, 0), &[], borders(FLOOR), shift, true, FLOOR, edge)?;
            } else {
                end(&mut m, &ring(out, 0), &ring(inner, 0), borders(BOTTOM), shift, false, BOTTOM, edge)?;
            }
        }
    }
    drop_unused(&mut m);
    if !m.is_closed() {
        return Err("the net did not close".into());
    }
    Ok(VaseNet { mesh: m, columns: n, rings: count, edge, spacing, off: 0.0, openings: 0 })
}

// points inside an opening of the net belong to no triangle
fn drop_unused(m: &mut Mesh) {
    let mut to = vec![u32::MAX; m.points.len()];
    m.triangles.iter().flatten().for_each(|&k| to[k as usize] = 0);
    let mut n = 0;
    for x in &mut to {
        if *x == 0 {
            *x = n;
            n += 1;
        }
    }
    let mut i = 0;
    m.points.retain(|_| { i += 1; to[i - 1] != u32::MAX });
    m.triangles.iter_mut().flatten().for_each(|k| *k = to[*k as usize]);
}

// a flat end: a ring filled inwards, or the strip between two rings with the same columns, and openings in it. `up`: it looks up
#[allow(clippy::too_many_arguments)]
fn end(m: &mut Mesh, ring: &[u32], hollow: &[u32], borders: &[[u32; 2]], shift: u32, up: bool, class: u32, edge: f64) -> Result<(), String> {
    let n = ring.len();
    let z = m.points[ring[0] as usize][2];
    let put = |m: &mut Mesh, t: [u32; 3]| {
        m.triangles.push(if up { t } else { [t[0], t[2], t[1]] });
        m.face_of.push(class);
    };
    if !hollow.is_empty() && borders.is_empty() {
        // rows from the outer to the inner rim, as many as make even squares
        let p = |m: &Mesh, k: u32| m.points[k as usize];
        let (mut wide, mut long) = (0.0, 0.0);
        for j in 0..n {
            wide += away(p(m, ring[j]), p(m, hollow[j]));
            long += away(p(m, ring[j]), p(m, ring[(j + 1) % n]));
        }
        let rows = ((wide / long).round() as usize).clamp(1, 1000);
        let mut from = ring.to_vec();
        for r in 1..=rows {
            let to: Vec<u32> = if r == rows { hollow.to_vec() } else {
                let x = r as f64 / rows as f64;
                (0..n).map(|j| {
                    let (a, b) = (p(m, ring[j]), p(m, hollow[j]));
                    m.points.push(std::array::from_fn(|i| a[i] + x * (b[i] - a[i])));
                    m.points.len() as u32 - 1
                }).collect()
            };
            for j in 0..n {
                let q = [from[j], from[(j + 1) % n], to[(j + 1) % n], to[j]];
                if first_diagonal(q.map(|k| p(m, k)), (r + j) % 2 == 0) {
                    put(m, [q[0], q[1], q[2]]);
                    put(m, [q[0], q[2], q[3]]);
                } else {
                    put(m, [q[0], q[1], q[3]]);
                    put(m, [q[1], q[2], q[3]]);
                }
            }
            from = to;
        }
        return Ok(());
    }
    // the border as numbers of its own; seen from above the region is on its left
    let mut ids: Vec<u32> = Vec::new();
    let mut own: HashMap<u32, u32> = HashMap::new();
    let mut border: Vec<[u32; 2]> = Vec::new();
    let mut add = |a: u32, b: u32| {
        let e = [a, b].map(|k| *own.entry(k).or_insert_with(|| { ids.push(k); ids.len() as u32 - 1 }));
        border.push(e);
    };
    for j in 0..n {
        add(ring[j], ring[(j + 1) % n]);
        if !hollow.is_empty() {
            add(hollow[(j + 1) % n], hollow[j]);
        }
    }
    for e in borders {
        let e = e.map(|k| k + shift);
        if up { add(e[0], e[1]) } else { add(e[1], e[0]) }
    }
    let points: Vec<[f64; 2]> = ids.iter().map(|&k| [m.points[k as usize][0], m.points[k as usize][1]]).collect();
    // not longer than the sides of the ring call for
    let long = (0..n).map(|j| away(m.points[ring[j] as usize], m.points[ring[(j + 1) % n] as usize])).fold(0.0, f64::max);
    let most = edge.min(1.6 * long).max(long);
    let middle = [0, 1].map(|i| points.iter().map(|p| p[i]).sum::<f64>() / points.len() as f64);
    let seeds = lattice(&points, middle, most);
    let made = fill(&Region { points: &points, border: &border, ridges: &[], seeds: &seeds, most, grow: 0.3 }).ok_or("a flat end could not be filled")?;
    let at = m.points.len() as u32;
    m.points.extend(made.added.iter().map(|q| [q[0], q[1], z]));
    for t in made.triangles {
        let t = t.map(|k| ids.get(k as usize).copied().unwrap_or_else(|| at + k - ids.len() as u32));
        put(m, t);
    }
    Ok(())
}

// ---------------------------------------------------------------- what later cuts left

/// the triangles of a cut vase that are not its walls and flat ends, and their borders with these
struct Rest {
    points: Vec<Vec3>,
    triangles: Vec<([u32; 3], u32)>,
    /// for every class the lines of its border with the cuts, the class on their left (seen from outside)
    borders: HashMap<u32, Vec<[u32; 2]>>,
    openings: usize,
}

impl Rest {
    fn new(s: &Section, v: &Vase, (made, now, mesh): &Cut) -> Result<Rest, String> {
        // the faces of the vase alone, in the order `vase` lays them: top, foot, walls outside, walls inside, floor
        let of_ring = |low: f64| s.g.len() * (rings(&s.k, &s.t, v.between, low, s.height).len() - 1);
        let outside = of_ring(0.0);
        let inside = if s.h.is_some() { of_ring(s.floor) } else { 0 };
        let whole = |i: usize| match i {
            0 => TOP,
            1 => BOTTOM,
            i if i < 2 + outside => OUTER,
            i if i < 2 + outside + inside => INNER,
            _ => FLOOR,
        };
        if made.faces.len() != 2 + outside + inside + usize::from(s.h.is_some() && s.floor > 0.0) {
            return Err("the faces of the vase are not known".into());
        }
        // a cut leaves the surfaces as they were
        let class: Vec<Option<u32>> = now.faces.iter().map(|f| made.faces.iter().position(|g| g.surface == f.surface && g.outward == f.outward).map(whole)).collect();
        let classes: HashSet<u32> = class.iter().flatten().copied().collect();
        if (0..made.faces.len()).any(|i| !classes.contains(&whole(i))) {
            return Err("a wall or a flat end of the vase is gone".into());
        }
        let class_of = |t: usize| class.get(mesh.face_of[t] as usize).copied().flatten();
        let mut side: HashMap<(u32, u32), usize> = HashMap::new();
        for (i, t) in mesh.triangles.iter().enumerate() {
            for k in 0..3 {
                side.insert((t[k], t[(k + 1) % 3]), i);
            }
        }
        let mut out = Rest { points: Vec::new(), triangles: Vec::new(), borders: HashMap::new(), openings: 0 };
        let mut own: HashMap<u32, u32> = HashMap::new();
        for (i, t) in mesh.triangles.iter().enumerate() {
            if class_of(i).is_some() {
                continue;
            }
            let t2 = t.map(|k| *own.entry(k).or_insert_with(|| { out.points.push(mesh.points[k as usize]); out.points.len() as u32 - 1 }));
            out.triangles.push((t2, mesh.face_of[i]));
            for k in 0..3 {
                let beside = side.get(&(t[(k + 1) % 3], t[k])).ok_or("the mesh of the cut body is open")?;
                if let Some(c) = class_of(*beside) {
                    out.borders.entry(c).or_default().push([t2[(k + 1) % 3], t2[k]]);
                }
            }
        }
        // no cut may reach a rim: the rings there must stay whole
        for (class, e) in &out.borders {
            for &k in e.iter().flatten() {
                let p = out.points[k as usize];
                let level = |z: f64| (p[2] - z).abs() < 1e-5;
                let near = |inner: bool| s.off([p[0], p[1], p[2].clamp(0.0, s.height)], inner, 0..s.g.len()) < 1e-5;
                let bad = match *class {
                    OUTER => level(0.0) || level(s.height),
                    INNER => level(s.floor) || level(s.height),
                    FLOOR => near(true),
                    _ => near(false) || s.h.is_some() && (*class == TOP || s.floor == 0.0) && near(true),
                };
                if bad {
                    return Err(format!("a cut reaches a rim of the vase at {:.2} {:.2} {:.2}", p[0], p[1], p[2]));
                }
            }
            out.openings += closed_lines(e)?.len();
        }
        Ok(out)
    }
}

// the lines of a border as closed walks
fn closed_lines(e: &[[u32; 2]]) -> Result<Vec<Vec<u32>>, String> {
    let mut next: HashMap<u32, u32> = HashMap::new();
    for [a, b] in e {
        if next.insert(*a, *b).is_some() {
            return Err("two cuts touch in one point".into());
        }
    }
    let mut out = Vec::new();
    for [a, _] in e {
        let mut walk = Vec::new();
        let mut at = *a;
        while let Some(b) = next.remove(&at) {
            walk.push(at);
            at = b;
        }
        if !walk.is_empty() {
            if at != *a {
                return Err("the border of a cut is open".into());
            }
            out.push(walk);
        }
    }
    Ok(out)
}

// is q inside these closed lines (odd number of crossings)
fn within(lines: &[Vec<[f64; 2]>], q: [f64; 2]) -> bool {
    let mut odd = false;
    for l in lines {
        for i in 0..l.len() {
            let (a, b) = (l[i], l[(i + 1) % l.len()]);
            if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                odd = !odd;
            }
        }
    }
    odd
}

// the triangles of one wall. Round the cuts the squares of the net are left out, and the room between them and the cuts is filled in
// the plane that touches the wall there; new points go back onto the wall
fn wall(s: &Section, c: &[Column], k: &Skin, rest: Option<(&Rest, u32)>, m: &mut Mesh) -> Result<(), String> {
    let (n, rows) = (c.len(), k.z.len() - 1);
    let class = if k.inner { INNER } else { OUTER };
    let mut patches: Vec<(HashMap<(i64, usize), ()>, Vec<usize>)> = Vec::new();
    let mut open: HashSet<(usize, usize)> = HashSet::new();
    // the lines of the cuts as places of the net: columns (counted on over the start) and heights
    let mut lines: Vec<Vec<(u32, [f64; 2], f64)>> = Vec::new();
    if let Some((r, shift)) = rest {
        for walk in closed_lines(r.borders.get(&class).map_or(&[][..], |b| b))? {
            let mut line: Vec<(u32, [f64; 2], f64)> = Vec::new();
            let mut before: Option<f64> = None;
            for id in walk {
                let p = r.points[id as usize];
                let (l, far) = s.length_at(p, k.inner);
                if far > 1e-3 {
                    return Err("the border of a cut does not lie on the wall".into());
                }
                let j = c.partition_point(|x| x.l <= l);
                // from which column to which, over the start of the section
                let (a, b) = (if j == 0 { c[n - 1].l - s.around() } else { c[j - 1].l }, if j == n { c[0].l + s.around() } else { c[j].l });
                let mut u = j as f64 - 1.0 + (l - a) / (b - a);
                if let Some(w) = before {
                    u += ((w - u) / n as f64).round() * n as f64;
                }
                before = Some(u);
                // the length, counted on in the same way
                let on = l + ((u - (j as f64 - 1.0 + (l - a) / (b - a))) / n as f64).round() * s.around();
                line.push((id + shift, [u, p[2]], on));
            }
            let (first, last) = (line[0].1[0], line[line.len() - 1].1[0]);
            if (first - last).abs() > 0.5 * n as f64 {
                return Err("a cut runs all around the vase".into());
            }
            lines.push(line);
        }
        // the squares within one step of a line, and those inside it
        for (i, line) in lines.iter().enumerate() {
            let mut near: HashMap<(i64, usize), ()> = HashMap::new();
            let flat: Vec<[f64; 2]> = line.iter().map(|p| p.1).collect();
            let row = |z: f64| k.z.partition_point(|x| *x <= z).clamp(1, rows) - 1;
            for a in 0..flat.len() {
                let (p, q) = (flat[a], flat[(a + 1) % flat.len()]);
                let least = (0..rows).map(|r| k.z[r + 1] - k.z[r]).fold(f64::INFINITY, f64::min);
                let steps = (2.0 * ((q[0] - p[0]).abs() + (q[1] - p[1]).abs() / least)).ceil().max(1.0) as usize;
                for x in 0..=steps {
                    let x = x as f64 / steps as f64;
                    let (u, z) = (p[0] + x * (q[0] - p[0]), p[1] + x * (q[1] - p[1]));
                    let r = row(z);
                    let part = (z - k.z[r]) / (k.z[r + 1] - k.z[r]);
                    // half a square of room at least on every side
                    for j in (u - 0.6).floor() as i64..=(u + 0.6).floor() as i64 {
                        for dr in [-1i64, 0, 1] {
                            if dr == -1 && part >= 0.6 || dr == 1 && part <= 0.4 {
                                continue;
                            }
                            let r = r as i64 + dr;
                            if (0..rows as i64).contains(&r) {
                                near.insert((j, r as usize), ());
                            }
                        }
                    }
                }
            }
            let (lo, hi) = (near.keys().map(|x| x.0).min().unwrap_or(0), near.keys().map(|x| x.0).max().unwrap_or(0));
            let (rl, rh) = (near.keys().map(|x| x.1).min().unwrap_or(0), near.keys().map(|x| x.1).max().unwrap_or(0));
            let one = [flat];
            for j in lo..=hi {
                for r in rl..=rh {
                    if within(&one, [j as f64 + 0.5, 0.5 * (k.z[r] + k.z[r + 1])]) {
                        near.insert((j, r), ());
                    }
                }
            }
            patches.push((near, vec![i]));
        }
        // openings that share squares, or touch, become one
        let mut i = 0;
        while i < patches.len() {
            let mut joined = false;
            for j in i + 1..patches.len() {
                let mut by = None;
                for &(a, r) in patches[j].0.keys() {
                    for t in [-1i64, 0, 1] {
                        let a = a + t * n as i64;
                        if (-1..=1).any(|x| (-1..=1i64).any(|y| r as i64 + y >= 0 && patches[i].0.contains_key(&(a + x, (r as i64 + y) as usize)))) {
                            if by.is_some_and(|b| b != t) {
                                return Err("the cuts form a ring around the vase".into());
                            }
                            by = Some(t);
                        }
                    }
                }
                if let Some(t) = by {
                    let (cells, own) = patches.remove(j);
                    for (a, r) in cells.into_keys() {
                        patches[i].0.insert((a + t * n as i64, r), ());
                    }
                    for l in own {
                        for p in &mut lines[l] {
                            p.1[0] += (t * n as i64) as f64;
                            p.2 += t as f64 * s.around();
                        }
                        patches[i].1.push(l);
                    }
                    joined = true;
                    break;
                }
            }
            if !joined {
                i += 1;
            }
        }
        for (cells, _) in &patches {
            for &(a, r) in cells.keys() {
                if !open.insert((a.rem_euclid(n as i64) as usize, r)) {
                    return Err("the cuts form a ring around the vase".into());
                }
            }
        }
    }
    let mut put = |m: &mut Mesh, t: [u32; 3]| {
        m.triangles.push(if k.inner { [t[0], t[2], t[1]] } else { t });
        m.face_of.push(class);
    };
    for r in 0..rows {
        for j in (0..n).filter(|&j| open.is_empty() || !open.contains(&(j, r))) {
            let q = [k.id(n, r, j), k.id(n, r, j + 1), k.id(n, r + 1, j + 1), k.id(n, r + 1, j)];
            if first_diagonal(q.map(|k| m.points[k as usize]), (r + j) % 2 == 0) {
                put(m, [q[0], q[1], q[2]]);
                put(m, [q[0], q[2], q[3]]);
            } else {
                put(m, [q[0], q[1], q[3]]);
                put(m, [q[1], q[2], q[3]]);
            }
        }
    }
    for (cells, own) in &patches {
        let own: Vec<&Vec<(u32, [f64; 2], f64)>> = own.iter().map(|&l| &lines[l]).collect();
        patch(s, c, k, cells, &own, m, &mut put)?;
    }
    Ok(())
}

// the squares of an opening filled between their outline and the lines of the cuts
fn patch(s: &Section, c: &[Column], k: &Skin, cells: &HashMap<(i64, usize), ()>, lines: &[&Vec<(u32, [f64; 2], f64)>], m: &mut Mesh, put: &mut dyn FnMut(&mut Mesh, [u32; 3])) -> Result<(), String> {
    let n = c.len() as i64;
    let length = |j: i64| c[j.rem_euclid(n) as usize].l + j.div_euclid(n) as f64 * s.around();
    // the plane that touches the wall in the middle of the opening
    let (mut l0, mut z0) = (0.0, 0.0);
    for p in lines.iter().flat_map(|l| l.iter()) {
        (l0, z0) = (l0 + p.2, z0 + p.1[1]);
    }
    let count = lines.iter().map(|l| l.len()).sum::<usize>() as f64;
    let (l0, z0) = (l0 / count, z0 / count);
    let on = |l: f64, z: f64| s.point(s.place(l), k.inner, z);
    let dz = 1e-3 * (s.height - z0).min(z0).min(1.0);
    let dl = 1e-4 * s.around() / n as f64;
    let along = sub3(on(l0 + dl, z0), on(l0 - dl, z0)).map(|x| x / (2.0 * dl));
    let up = sub3(on(l0, z0 + dz), on(l0, z0 - dz)).map(|x| x / (2.0 * dz));
    let a = dot3(along, along).sqrt();
    let lean = dot3(up, along) / a;
    let b = (dot3(up, up) - lean * lean).max(1e-6).sqrt();
    let flat = |l: f64, z: f64| [a * (l - l0) + lean * (z - z0), b * (z - z0)];
    let lift = |q: [f64; 2]| { let z = z0 + q[1] / b; (l0 + (q[0] - lean * (z - z0)) / a, z) };

    let mut ids: Vec<u32> = Vec::new();
    let mut points: Vec<[f64; 2]> = Vec::new();
    let mut own: HashMap<u32, u32> = HashMap::new();
    let mut number = |id: u32, l: f64, z: f64| *own.entry(id).or_insert_with(|| { ids.push(id); points.push(flat(l, z)); ids.len() as u32 - 1 });
    let mut border: Vec<[u32; 2]> = Vec::new();
    let mut squares: Vec<(i64, usize)> = cells.keys().copied().collect();
    squares.sort();
    let has = |j: i64, r: i64| r >= 0 && cells.contains_key(&(j, r as usize));
    for &(j, r) in &squares {
        let q = [(j, r), (j + 1, r), (j + 1, r + 1), (j, r + 1)];
        let beside = [has(j, r as i64 - 1), has(j + 1, r as i64), has(j, r as i64 + 1), has(j - 1, r as i64)];
        for i in (0..4).filter(|&i| !beside[i]) {
            let e = [q[i], q[(i + 1) % 4]].map(|(j, r)| number(k.id(c.len(), r, j.rem_euclid(n) as usize), length(j), k.z[r]));
            border.push(e);
        }
    }
    let rim = border.len();
    for l in lines {
        for i in 0..l.len() {
            let e = [&l[i], &l[(i + 1) % l.len()]].map(|p| number(p.0, p.2, p.1[1]));
            // on the inner wall the lines run the other way in the plane
            border.push(if k.inner { [e[1], e[0]] } else { e });
        }
    }
    let shapes: Vec<Vec<[f64; 2]>> = lines.iter().map(|l| l.iter().map(|p| flat(p.2, p.1[1])).collect()).collect();
    let near_a_line = |q: [f64; 2], room: f64| shapes.iter().any(|l| (0..l.len()).any(|i| seg_point_dist(l[i], l[(i + 1) % l.len()], q) < room));
    // a sharp ridge of the wall stays an edge, up to the cut and behind it
    let mut nodes: Vec<(i64, usize)> = squares.iter().flat_map(|&(j, r)| [(j, r), (j + 1, r), (j + 1, r + 1), (j, r + 1)]).collect();
    nodes.sort();
    nodes.dedup();
    let edges: HashSet<(u32, u32)> = border[..rim].iter().map(|e| (e[0].min(e[1]), e[0].max(e[1]))).collect();
    let mut ridges: Vec<[u32; 2]> = Vec::new();
    let mut seeds: Vec<[f64; 2]> = Vec::new();
    let step = a * s.around() / n as f64;
    for part in nodes.chunk_by(|x, y| x.0 == y.0) {
        let j = part[0].0;
        let l = length(j);
        if !c[j.rem_euclid(n) as usize].sharp {
            seeds.extend(part.iter().map(|x| flat(l, k.z[x.1])).filter(|q| !within(&shapes, *q)));
            continue;
        }
        let mut at: Vec<(f64, u32)> = Vec::new();
        for x in part {
            let (z, id) = (k.z[x.1], k.id(c.len(), x.1, j.rem_euclid(n) as usize));
            let q = flat(l, z);
            let inside = (0..4).all(|i| has(j - i % 2, x.1 as i64 - i / 2));
            if !inside || !within(&shapes, q) && !near_a_line(q, 0.4 * step) {
                at.push((z, number(id, l, z)));
            }
        }
        for p in lines.iter().flat_map(|l| l.iter()).filter(|p| (p.2 - l).abs() * a < 1e-5) {
            at.push((p.1[1], number(p.0, p.2, p.1[1])));
        }
        at.sort_by(|x, y| x.0.total_cmp(&y.0));
        for w in at.windows(2) {
            let q = flat(l, 0.5 * (w[0].0 + w[1].0));
            let r = k.z.partition_point(|x| *x <= 0.5 * (w[0].0 + w[1].0)) as i64 - 1;
            let here = has(j, r) && has(j - 1, r);
            if here && !within(&shapes, q) && !edges.contains(&(w[0].1.min(w[1].1), w[0].1.max(w[1].1))) {
                ridges.push([w[0].1, w[1].1]);
            }
        }
    }
    // lines of the border run along the ridge itself where a cut ends in it
    let cut: HashSet<(u32, u32)> = border.iter().map(|e| (e[0].min(e[1]), e[0].max(e[1]))).collect();
    ridges.retain(|e| !cut.contains(&(e[0].min(e[1]), e[0].max(e[1]))));
    let long = border[..rim].iter().map(|e| { let (p, q) = (points[e[0] as usize], points[e[1] as usize]); (p[0] - q[0]).hypot(p[1] - q[1]) }).fold(0.0, f64::max);
    let made = fill(&Region { points: &points, border: &border, ridges: &ridges, seeds: &seeds, most: long, grow: 0.35 }).ok_or("the wall round a cut could not be filled")?;
    let first = m.points.len() as u32;
    for q in &made.added {
        let (l, z) = lift(*q);
        m.points.push(on(l, z.clamp(k.z[0], s.height)));
    }
    for t in made.triangles {
        let t = t.map(|k| ids.get(k as usize).copied().unwrap_or_else(|| first + k - ids.len() as u32));
        put(m, t);
    }
    Ok(())
}
