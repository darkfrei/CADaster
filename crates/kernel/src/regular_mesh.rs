// the mesh of ANY body with well shaped triangles, for STL files (0.0.82). Every curved face gets a regular net in its own numbers
// (rings and rows of a cylinder, rows along a thread), the edges between faces are one row of points for both faces, and the density
// is local: a field of wished lengths, small at small things, that grows slowly away from them.
//
// 1. `Caps`: what a face allows by itself (chord, edge). 2. `Field`: the lengths wished at the edges (bend of the edge, of the faces
// beside it, narrow places, short edges), carried on with a slope. 3. every edge is cut by the field. 4. every face: first
// triangles from the meshers that are there (any shape), the places of its net, then patch_mesh.rs. 5. closed? volume?

use crate::cdt::P2;
use crate::chart::{Chart, Laid};
use crate::geom::{cross3, dot3, sub3};
use crate::mesh::Mesh;
use crate::mesh_any::Fill;
use crate::model::*;
use crate::patch_mesh::{Grid, Skin, Wish, Work, BORDER, FREE, NET, V3};
use crate::refusal::Refusal;
use crate::sphere_torus::{frame, unit, EdgeCurve};
use crate::spline_face::Trimmed;
use crate::spline_surface::Patch;
use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::TAU;

/// what is asked of `mesh_regular`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegularAsk {
    /// the largest distance between the triangles and the surface, mm
    pub chord: f64,
    /// the longest side wished, mm; 0: a thirtieth of the size of the body, on flat faces a tenth
    pub edge: f64,
    /// how much longer a side may be than its neighbour (2: twice)
    pub grade: f64,
}

/// what `mesh_regular` made, in numbers
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RegularMade {
    /// the longest side wished
    pub edge: f64,
    /// the chord it was made with (finer than asked where the volume asked for it)
    pub chord: f64,
}

/// the finest net has cells 2^DEEP times smaller than its widest ones
#[allow(dead_code)] const DEEP: i64 = crate::numbers::DEFAULT.limit.most.mesh_deep as i64;

pub(crate) fn len(v: V3) -> f64 {
    dot3(v, v).sqrt()
}

pub(crate) fn far(a: V3, b: V3) -> f64 {
    len(sub3(a, b))
}

// ---------------------------------------------------------------- the surface of a face

pub(crate) enum Kind<'a> {
    Flat,
    // a flat face within a circle: angle and distance from the middle
    Disc,
    Cylinder(f64),
    // sine and cosine of the half angle; o is the tip
    Cone(f64, f64),
    Ball(f64),
    Ring(f64, f64),
    Spline(Patch<'a>),
    Screw(&'a Generator, f64, f64),
    // the triangles of a finer mesh; the first parameter is the number of one of them
    Given(&'a crate::regular_soup::Fine),
}

pub(crate) struct Under<'a> {
    kind: Kind<'a>,
    side: f64,
    o: V3,
    x: V3,
    y: V3,
    z: V3,
}

impl<'a> Under<'a> {
    /// a surface by itself: `side` 1 where its own normal points out of the body
    pub(crate) fn plain(kind: Kind<'a>, side: f64, o: V3, z: V3) -> Under<'a> {
        let z = unit(z);
        let (x, y) = frame(z);
        Under { kind, side, o, x, y, z }
    }

    fn new(b: &'a Body, f: &'a Face, at: &dyn Fn(EdgeId) -> Vec<V3>) -> Under<'a> {
        let side = if f.outward { 1.0 } else { -1.0 };
        let make = |kind, o: V3, z: V3| {
            let z = unit(z);
            let (x, y) = frame(z);
            Under { kind, side, o, x, y, z }
        };
        match &f.surface {
            Surface::Plane { origin, normal } => {
                // (the normal of a plane points out of the body)
                if let [(e, _)] = f.outer[..] {
                    if let Edge::Circle { center, .. } = &b.edges[e.0 as usize] {
                        return Under { side: 1.0, ..make(Kind::Disc, *center, *normal) };
                    }
                }
                let mut u = Under { side: 1.0, ..make(Kind::Flat, *origin, *normal) };
                // along the longest straight edge
                let mut best = 0.0;
                for &(e, _) in f.outer.iter().chain(f.inner.iter().flatten()) {
                    if let Edge::Line { .. } = &b.edges[e.0 as usize] {
                        let p = at(e);
                        let d = sub3(p[p.len() - 1], p[0]);
                        if len(d) > best * num!(relative.factor_on_tolerance.mesh_new) {
                            best = len(d);
                            u.o = p[0];
                            u.x = unit(d);
                            u.y = cross3(u.z, u.x);
                        }
                    }
                }
                u
            }
            Surface::Cylinder { origin, axis, radius } => make(Kind::Cylinder(*radius), *origin, *axis),
            Surface::Cone { origin, axis, radius, half_angle } => make(Kind::Cone(half_angle.sin(), half_angle.cos()), crate::measure::cone_apex(*origin, unit(*axis), *radius, *half_angle), *axis),
            Surface::Sphere { origin, axis, radius } => make(Kind::Ball(*radius), *origin, *axis),
            Surface::Torus { origin, axis, major, minor } => make(Kind::Ring(*major, *minor), *origin, *axis),
            Surface::Spline(s) => make(Kind::Spline(Patch::new(s)), [0.0; 3], [0.0, 0.0, 1.0]),
            Surface::Screw { gen, angle, rise } => make(Kind::Screw(gen, *angle, *rise), [0.0; 3], [0.0, 0.0, 1.0]),
        }
    }

    // cells of a screw or free-form wall need not run along its least bend: less long there
    fn longer(&self, caps: &Caps) -> f64 {
        if matches!(self.kind, Kind::Spline(_) | Kind::Screw(..)) { 1.35 } else { caps.long }
    }

    fn has_net(&self) -> bool {
        !matches!(self.kind, Kind::Given(_))
    }

    fn is_flat(&self) -> bool {
        matches!(self.kind, Kind::Flat | Kind::Disc)
    }

    // first and second derivatives of a screw surface
    fn screw(&self, q: [f64; 2]) -> Option<(V3, V3, V3, [V3; 3])> {
        let Kind::Screw(gen, angle, rise) = &self.kind else { return None };
        let at = |u: f64, s: f64| crate::screw::screw_at(gen, *angle, *rise, u, s);
        let (sn, c) = (angle * q[1]).sin_cos();
        let turn = |d: V3| [c * d[0] - sn * d[1], sn * d[0] + c * d[1], d[2]];
        let p = at(q[0], q[1]);
        let u = turn(gen.d(q[0]));
        let s = [-angle * p[1], angle * p[0], *rise];
        let h = num!(param.difference_step.mesh_screw);
        let (d1, d0) = (turn(gen.d(q[0] + h)), turn(gen.d(q[0] - h)));
        let uu = std::array::from_fn(|i| (d1[i] - d0[i]) / (2.0 * h));
        let us = [-angle * u[1], angle * u[0], 0.0];
        let ss = [-angle * angle * p[0], -angle * angle * p[1], 0.0];
        Some((p, u, s, [uu, us, ss]))
    }

    fn point(&self, q: [f64; 2]) -> V3 {
        let (s, c) = q[0].sin_cos();
        let e = |r: f64, h: f64| -> V3 { std::array::from_fn(|i| self.o[i] + r * (c * self.x[i] + s * self.y[i]) + h * self.z[i]) };
        match &self.kind {
            Kind::Flat => std::array::from_fn(|i| self.o[i] + q[0] * self.x[i] + q[1] * self.y[i]),
            Kind::Disc => e(q[1], 0.0),
            Kind::Cylinder(r) => e(*r, q[1]),
            Kind::Cone(sa, ca) => e(q[1] * sa, q[1] * ca),
            Kind::Ball(r) => e(r * q[1].cos(), r * q[1].sin()),
            Kind::Ring(a, b) => e(a + b * q[1].cos(), b * q[1].sin()),
            Kind::Spline(p) => p.spot(q),
            Kind::Screw(g, a, r) => crate::screw::screw_at(g, *a, *r, q[0], q[1]),
            Kind::Given(m) => m.middle(q[0] as usize),
        }
    }

    /// what one unit of each parameter is long
    fn speed(&self, q: [f64; 2]) -> [f64; 2] {
        match &self.kind {
            Kind::Flat => [1.0, 1.0],
            Kind::Disc => [q[1].abs(), 1.0],
            Kind::Cylinder(r) => [*r, 1.0],
            Kind::Cone(sa, _) => [(q[1] * sa).abs(), 1.0],
            Kind::Ball(r) => [r * q[1].cos().abs(), *r],
            Kind::Ring(a, b) => [(a + b * q[1].cos()).abs(), *b],
            Kind::Spline(p) => {
                let j = p.first(q);
                [len(j.u), len(j.v)]
            }
            Kind::Screw(..) => self.screw(q).map_or([1.0; 2], |s| [len(s.1), len(s.2)]),
            Kind::Given(_) => [1.0; 2],
        }
    }

    /// the larger and the smaller main curvature there (without sign), and the direction of the smaller one (0: none is better)
    fn bend(&self, q: [f64; 2]) -> (f64, f64, V3) {
        let from = |u: V3, v: V3, d: [V3; 3]| {
            let n = cross3(u, v);
            let l = len(n);
            let (lu, lv) = (len(u), len(v));
            if !(l > num!(area.zero.sheet_app) * lu * lv) || !(lu * lv > 0.0) {
                return (0.0, 0.0, [0.0; 3]);
            }
            // in the frame u, n x u
            let [a, b, c] = d.map(|x| dot3(x, n) / l);
            let (cs, sn) = (dot3(u, v) / (lu * lv), l / (lu * lv));
            let (a, b, c) = (a / (lu * lu), b / (lu * lv), c / (lv * lv));
            let (xx, xy) = (a, (b - cs * a) / sn);
            let yy = (c - 2.0 * cs * sn * xy - cs * cs * xx) / (sn * sn);
            let (h, r) = ((xx + yy) / 2.0, ((xx - yy) / 2.0).hypot(xy));
            let (k1, k2) = if h >= 0.0 { (h + r, h - r) } else { (h - r, h + r) };
            // the direction (c, s) of k2
            let t = if (xx - k2).abs() > (yy - k2).abs() { [-xy, xx - k2] } else { [yy - k2, -xy] };
            let m = t[0].hypot(t[1]);
            if !(m > num!(guard.direction.solids)) {
                return (k1.abs(), k2.abs(), [0.0; 3]);
            }
            let y = cross3(n, u);
            (k1.abs(), k2.abs(), std::array::from_fn(|i| t[0] / m * u[i] / lu + t[1] / m * y[i] / (l * lu)))
        };
        let (s, c) = q[0].sin_cos();
        let round = |p: f64, z: f64| -> V3 { std::array::from_fn(|i| p * (c * self.x[i] + s * self.y[i]) + z * self.z[i]) };
        match &self.kind {
            Kind::Flat | Kind::Disc => (0.0, 0.0, [0.0; 3]),
            Kind::Cylinder(r) => (1.0 / r, 0.0, self.z),
            Kind::Cone(sa, ca) => (ca / (q[1] * sa).abs().max(num!(guard.division.mesh_bend)), 0.0, round(*sa, *ca)),
            Kind::Ball(r) => (1.0 / r, 1.0 / r, [0.0; 3]),
            Kind::Ring(a, b) => {
                let (tube, about) = (1.0 / b, q[1].cos().abs() / (a + b * q[1].cos()).abs().max(num!(guard.division.mesh_bend)));
                if tube >= about {
                    (tube, about, std::array::from_fn(|i| c * self.y[i] - s * self.x[i]))
                } else {
                    (about, tube, round(-q[1].sin(), q[1].cos()))
                }
            }
            Kind::Spline(p) => {
                let j = p.jet(q);
                from(j.u, j.v, [j.uu, j.uv, j.vv])
            }
            Kind::Screw(..) => self.screw(q).map_or((0.0, 0.0, [0.0; 3]), |s| from(s.1, s.2, s.3)),
            Kind::Given(m) => (m.bend(q[0] as usize), 0.0, [0.0; 3]),
        }
    }

    // the directions of the parameters, with their lengths
    fn ways(&self, q: [f64; 2]) -> [V3; 2] {
        let (s, c) = q[0].sin_cos();
        let v = self.speed(q);
        let round = |p: f64, z: f64| -> V3 { std::array::from_fn(|i| p * (c * self.x[i] + s * self.y[i]) + z * self.z[i]) };
        let about: V3 = std::array::from_fn(|i| v[0] * (c * self.y[i] - s * self.x[i]));
        match &self.kind {
            Kind::Flat => [self.x, self.y],
            Kind::Disc => [about, round(1.0, 0.0)],
            Kind::Cylinder(_) => [about, self.z],
            Kind::Cone(sa, ca) => [about, round(*sa, *ca)],
            Kind::Ball(r) | Kind::Ring(_, r) => [about, round(-r * q[1].sin(), r * q[1].cos())],
            Kind::Spline(p) => {
                let j = p.first(q);
                [j.u, j.v]
            }
            Kind::Screw(..) => self.screw(q).map_or([[1.0, 0.0, 0.0]; 2], |s| [s.1, s.2]),
            Kind::Given(_) => [self.x, self.y],
        }
    }

    fn gap(&self, p: V3, near: [f64; 2]) -> f64 {
        if self.is_flat() { 0.0 } else { far(p, self.foot(p, near).0) }
    }
}

impl Skin for Under<'_> {
    fn foot(&self, p: V3, near: [f64; 2]) -> (V3, [f64; 2], V3) {
        let d = sub3(p, self.o);
        let (a, b, h) = (dot3(d, self.x), dot3(d, self.y), dot3(d, self.z));
        let rho = a.hypot(b);
        let t = b.atan2(a);
        let k = self.side;
        let e: V3 = if rho > 0.0 { std::array::from_fn(|i| (a * self.x[i] + b * self.y[i]) / rho) } else { [0.0; 3] };
        match &self.kind {
            Kind::Flat => ([0, 1, 2].map(|i| p[i] - h * self.z[i]), [a, b], self.z),
            Kind::Disc => ([0, 1, 2].map(|i| p[i] - h * self.z[i]), [t, rho], self.z),
            Kind::Cylinder(_) => (self.point([t, h]), [t, h], e.map(|x| k * x)),
            Kind::Cone(sa, ca) => {
                let s = (h * ca + rho * sa).max(0.0);
                let n = if s > num!(length.zero_edge.solids) { std::array::from_fn(|i| k * (ca * e[i] - sa * self.z[i])) } else { self.z.map(|x| -k * x) };
                (self.point([t, s]), [t, s], n)
            }
            Kind::Ball(r) => {
                let l = len(d).max(num!(guard.division.mesh));
                ([0, 1, 2].map(|i| self.o[i] + d[i] * r / l), [t, h.atan2(rho)], d.map(|x| k * x / l))
            }
            Kind::Ring(major, _) => {
                let v = h.atan2(rho - major);
                let (s, c) = v.sin_cos();
                (self.point([t, v]), [t, v], std::array::from_fn(|i| k * (c * e[i] + s * self.z[i])))
            }
            Kind::Spline(s) => {
                let (q, j, _) = s.foot(p, near, None);
                (j.p, q, s.normal(q).map(|x| k * x))
            }
            Kind::Given(m) => {
                let (q, t, n) = m.foot(p, near[0] as usize);
                (q, [t as f64, 0.0], n)
            }
            Kind::Screw(..) => {
                let mut q = near;
                for _ in 0..int!(steps.newton.mesh_foot) {
                    let Some((s, u, v, _)) = self.screw(q) else { break };
                    let r = sub3(p, s);
                    let (uu, uv, vv) = (dot3(u, u), dot3(u, v), dot3(v, v));
                    let w = (uu * vv - uv * uv).max(num!(guard.division.mesh));
                    let g = [dot3(r, u), dot3(r, v)];
                    let step = [(g[0] * vv - g[1] * uv) / w, (g[1] * uu - g[0] * uv) / w];
                    q = [q[0] + step[0], q[1] + step[1]];
                    if step[0].abs() < num!(iterate.param_still.boolean_through) && step[1].abs() < num!(iterate.param_still.boolean_through) {
                        break;
                    }
                }
                let (s, n) = self.screw(q).map_or((p, [0.0; 3]), |(s, u, v, _)| (s, cross3(u, v)));
                let l = len(n).max(num!(guard.division.mesh));
                (s, q, n.map(|x| k * x / l))
            }
        }
    }

    fn turns(&self) -> [f64; 2] {
        match self.kind {
            Kind::Flat | Kind::Spline(_) | Kind::Screw(..) | Kind::Given(_) => [0.0; 2],
            Kind::Ring(..) => [TAU; 2],
            _ => [TAU, 0.0],
        }
    }

    fn flat(&self) -> bool {
        self.is_flat()
    }
}

// a face laid flat in its parameters, each stretched to about its length; remembers where the points it was asked for lie
struct Sheet<'a> {
    under: &'a Under<'a>,
    k: [f64; 2],
    // the triangles are to lie within the chord
    near: bool,
    asked: RefCell<HashMap<[u64; 3], [f64; 2]>>,
}

impl Sheet<'_> {
    fn back(&self, f: P2) -> [f64; 2] {
        [f[0] / self.k[0], f[1] / self.k[1]]
    }
    fn at(&self, f: P2) -> V3 {
        self.under.point(self.back(f))
    }
}

fn bits(p: V3) -> [u64; 3] {
    p.map(|x| (x + 0.0).to_bits())
}

impl Laid for Sheet<'_> {
    fn point(&self, f: P2) -> V3 {
        let p = self.at(f);
        self.asked.borrow_mut().insert(bits(p), self.back(f));
        p
    }
    // (first triangles that a net is put into need not lie near the surface: patch_mesh.rs looks after that)
    fn gap(&self, p: V3, near: P2, _: f64) -> f64 {
        if self.near { self.under.gap(p, self.back(near)) } else { 0.0 }
    }
    fn turn(&self, _: P2, _: P2) -> f64 {
        0.0
    }
    fn view(&self, f: P2) -> Option<V3> {
        let q = self.back(f);
        Some(self.under.foot(self.at(f), q).2.map(|x| x * self.under.side))
    }
    fn normal(&self, _: V3) -> V3 {
        [0.0; 3]
    }
    fn is_plane(&self) -> bool {
        false
    }
    fn stretched(&self) -> bool {
        true
    }
    fn faces_up(&self) -> bool {
        true
    }
}

// ---------------------------------------------------------------- the field of lengths

/// lengths wished at points, carried on with a slope: the least of all (length + slope x distance)
pub(crate) struct Field {
    slope: f64,
    p: Vec<(V3, f64)>,
    // boxes over p: corner, corner, least length; the children of i are 2 i + 1 and 2 i + 2
    boxes: Vec<(V3, V3, f64)>,
}

#[allow(dead_code)] const LEAF: usize = crate::numbers::DEFAULT.limit.most.mesh_leaf as usize;

impl Field {
    pub(crate) fn new(mut p: Vec<(V3, f64)>, slope: f64) -> Field {
        fn build(p: &mut [(V3, f64)], i: usize, boxes: &mut Vec<(V3, V3, f64)>) {
            let mut b = ([f64::MAX; 3], [f64::MIN; 3], f64::MAX);
            for (q, h) in p.iter() {
                for k in 0..3 {
                    b.0[k] = b.0[k].min(q[k]);
                    b.1[k] = b.1[k].max(q[k]);
                }
                b.2 = b.2.min(*h);
            }
            if boxes.len() <= i {
                boxes.resize(i + 1, ([f64::MAX; 3], [f64::MIN; 3], f64::MAX));
            }
            boxes[i] = b;
            if p.len() > int!(limit.most.mesh_leaf, usize) {
                let k = (0..3).max_by(|&x, &y| (b.1[x] - b.0[x]).total_cmp(&(b.1[y] - b.0[y]))).unwrap_or(0);
                let m = p.len() / 2;
                p.select_nth_unstable_by(m, |x, y| x.0[k].total_cmp(&y.0[k]));
                let (l, r) = p.split_at_mut(m);
                build(l, 2 * i + 1, boxes);
                build(r, 2 * i + 2, boxes);
            }
        }
        let mut boxes = Vec::new();
        if !p.is_empty() {
            build(&mut p, 0, &mut boxes);
        }
        Field { slope, p, boxes }
    }

    pub(crate) fn at(&self, q: V3) -> f64 {
        let mut best = f64::MAX;
        if !self.p.is_empty() {
            self.look(q, 0, 0, self.p.len(), &mut best);
        }
        best
    }

    /// the point nearest to q (of a field whose lengths are all 0)
    fn nearest(&self, q: V3) -> Option<V3> {
        fn walk(f: &Field, q: V3, i: usize, from: usize, to: usize, best: &mut (f64, Option<V3>)) {
            if to - from <= int!(limit.most.mesh_leaf, usize) {
                for (p, _) in &f.p[from..to] {
                    let d = far(*p, q);
                    if d < best.0 {
                        *best = (d, Some(*p));
                    }
                }
                return;
            }
            let m = from + (to - from) / 2;
            let mut two = [(f.bound(q, 2 * i + 1), 2 * i + 1, from, m), (f.bound(q, 2 * i + 2), 2 * i + 2, m, to)];
            if two[1].0 < two[0].0 {
                two.swap(0, 1);
            }
            for (b, i, from, to) in two {
                if b < best.0 {
                    walk(f, q, i, from, to, best);
                }
            }
        }
        let mut best = (f64::MAX, None);
        if !self.p.is_empty() {
            walk(self, q, 0, 0, self.p.len(), &mut best);
        }
        best.1
    }

    fn bound(&self, q: V3, i: usize) -> f64 {
        let (lo, hi, h) = &self.boxes[i];
        let d: V3 = std::array::from_fn(|k| (lo[k] - q[k]).max(q[k] - hi[k]).max(0.0));
        h + self.slope * len(d)
    }

    fn look(&self, q: V3, i: usize, from: usize, to: usize, best: &mut f64) {
        if to - from <= int!(limit.most.mesh_leaf, usize) {
            for (p, h) in &self.p[from..to] {
                if *h < *best {
                    *best = best.min(h + self.slope * far(*p, q));
                }
            }
            return;
        }
        let m = from + (to - from) / 2;
        let mut two = [(self.bound(q, 2 * i + 1), 2 * i + 1, from, m), (self.bound(q, 2 * i + 2), 2 * i + 2, m, to)];
        if two[1].0 < two[0].0 {
            two.swap(0, 1);
        }
        for (b, i, from, to) in two {
            if b < *best {
                self.look(q, i, from, to, best);
            }
        }
    }
}

// what a surface allows by itself
#[derive(Clone, Copy)]
pub(crate) struct Caps {
    pub chord: f64,
    pub edge: f64,
    // the same for flat faces
    pub flat: f64,
    pub floor: f64,
    // how many times longer than wide the cells of a round strip may be
    pub long: f64,
}

/// how many times longer than wide the cells of a round strip may be: a fillet needs few sides across it and no more along
/// it than what lies beside it
#[allow(dead_code)] pub(crate) const LONG: f64 = crate::numbers::DEFAULT.mesh.heuristic.mesh_long;
/// a body with more triangles than this gets longer cells on its cylinders, cones and rings, up to three times longer than wide
#[allow(dead_code)] const HEAVY: f64 = crate::numbers::DEFAULT.mesh.segments.mesh_heavy;

impl Caps {
    // an edge of the body shorter than this becomes one point
    fn tiny(&self) -> f64 {
        num!(mesh.heuristic.mesh_net) * self.chord
    }

    // the largest side a line with this bend may have; `flat`: only flat faces lie beside it
    fn line(&self, k: f64, flat: bool) -> f64 {
        let h = if k > 0.0 { (num!(mesh.heuristic.mesh_line_2) * (8.0 * self.chord / k).sqrt()).min(num!(mesh.heuristic.mesh_line) / k) } else { f64::MAX };
        h.min(if flat { self.flat } else { self.edge }).max(self.floor)
    }

    // the middle of a cell of the sides h (across, where the surface bends most) and l is (k1 h^2 + k2 l^2) / 8 from the surface
    fn of(&self, (k1, k2, along): (f64, f64, V3), longer: f64) -> Wish {
        let side = |k: f64| if k1 > 0.0 { (num!(mesh.heuristic.mesh_line_2) * (8.0 * self.chord / (k1 + k * k * k2)).sqrt()).min(num!(mesh.heuristic.mesh_line) / k1) } else { f64::MAX };
        let even = side(1.0).min(self.edge).max(self.floor);
        let most = if k2 > 0.0 { (0.5 * k1 / k2).sqrt() } else { f64::MAX };
        let k = if dot3(along, along) > 0.0 { (self.edge / even).min(longer).min(most).max(1.0) } else { 1.0 };
        Wish { h: side(k).min(self.edge).max(self.floor), k, along }
    }
}

// the wish where no side may be longer than `most`: the length along gives way first
fn within(w: Wish, most: f64) -> Wish {
    let h = w.h.min(most);
    Wish { h, k: (w.h * w.k).min(most.max(h)) / h, along: w.along }
}

// how long a side in the direction d may be
fn toward(w: &Wish, d: V3) -> f64 {
    let l = len(d);
    if l > 0.0 { w.h * l / w.long(d) } else { w.h }
}

// ---------------------------------------------------------------- the edges

struct Way<'a> {
    curve: EdgeCurve<'a>,
    // parameters, the length up to them, the bend there
    t: Vec<f64>,
    s: Vec<f64>,
    k: Vec<f64>,
}

impl<'a> Way<'a> {
    fn new(b: &'a Body, e: EdgeId) -> Option<Way<'a>> {
        let curve = match &b.edges[e.0 as usize] {
            Edge::Helix { from, angle, rise, .. } => {
                let (p, a, r) = (b.pos(*from), *angle, *rise);
                let n = ((a.abs() / 1.5).ceil() as usize).max(1);
                EdgeCurve {
                    cuts: (0..=n).map(|i| i as f64 / n as f64).collect(),
                    at: Box::new(move |t| {
                        let q = crate::screw::helix_at(p, a, r, t);
                        (q, [-a * q[1], a * q[0], r])
                    }),
                }
            }
            _ => b.edge_curve(e)?,
        };
        let straight = matches!(b.edges[e.0 as usize], Edge::Line { .. });
        let n = if straight { 1 } else { (48 / (curve.cuts.len() - 1).max(1)).max(int!(mesh.segments.mesh_new)) };
        let mut t = vec![curve.cuts[0]];
        for w in curve.cuts.windows(2) {
            t.extend((1..=n).map(|i| w[0] + (w[1] - w[0]) * i as f64 / n as f64));
        }
        let at: Vec<(V3, V3)> = t.iter().map(|t| (curve.at)(*t)).collect();
        let mut s = vec![0.0];
        for w in at.windows(2) {
            s.push(s[s.len() - 1] + far(w[0].0, w[1].0));
        }
        let m = t.len();
        let k = (0..m)
            .map(|i| {
                let (a, b) = (i.saturating_sub(1), (i + 1).min(m - 1));
                let (u, v) = (at[a].1, at[b].1);
                let turn = len(cross3(u, v)).atan2(dot3(u, v));
                if s[b] > s[a] && turn > num!(guard.division.mesh_bend) { turn / (s[b] - s[a]) } else { 0.0 }
            })
            .collect();
        Some(Way { curve, t, s, k })
    }

    fn long(&self) -> f64 {
        self.s[self.s.len() - 1]
    }

    // the parameter and the bend at a length
    fn find(&self, s: f64) -> (f64, f64) {
        let i = self.s.partition_point(|x| *x < s).clamp(1, self.s.len() - 1);
        let w = ((s - self.s[i - 1]) / (self.s[i] - self.s[i - 1]).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
        (self.t[i - 1] + w * (self.t[i] - self.t[i - 1]), self.k[i - 1].max(self.k[i]))
    }

    fn point(&self, s: f64) -> V3 {
        (self.curve.at)(self.find(s).0).0
    }
}

// the numbers of pieces of a whole circle: neighbours of about the same size get the same one, so their nets fit
fn rounded(n: usize) -> usize {
    let mut k = 1;
    loop {
        for m in [8, 10, 12, 14] {
            if m * k >= n {
                return m * k;
            }
        }
        k *= 2;
    }
}

// ---------------------------------------------------------------- one body

struct Plan<'a> {
    b: &'a Body,
    under: Vec<Under<'a>>,
    trims: Vec<Option<Trimmed<'a>>>,
    ways: Vec<Way<'a>>,
    // the faces at each edge
    uses: Vec<Vec<usize>>,
    caps: Caps,
}

macro_rules! bad {
    () => {
        crate::refusal::trace(Refusal::Unsupported, file!(), line!())
    };
}

fn loops_of(f: &Face) -> impl Iterator<Item = &Loop> {
    std::iter::once(&f.outer).chain(f.inner.iter())
}

impl<'a> Plan<'a> {
    fn new(b: &'a Body, caps: Caps) -> Result<Plan<'a>, Refusal> {
        let ways: Vec<Way> = (0..b.edges.len()).map(|k| Way::new(b, EdgeId(k as u32)).ok_or_else(|| bad!())).collect::<Result<_, _>>()?;
        let mut uses = vec![Vec::new(); b.edges.len()];
        let (mut under, mut trims) = (Vec::new(), Vec::new());
        for (i, f) in b.faces.iter().enumerate() {
            for &(e, _) in loops_of(f).flatten() {
                uses[e.0 as usize].push(i);
            }
            let ends = |e: EdgeId| {
                let w: &Way = &ways[e.0 as usize];
                vec![w.point(0.0), w.point(w.long())]
            };
            under.push(Under::new(b, f, &ends));
            trims.push(match &f.surface {
                Surface::Spline(s) => Some(b.trimmed(f, s, num!(length.contact.spline_far)).map_err(|_| bad!())?),
                _ => None,
            });
        }
        Ok(Plan { b, under, trims, ways, uses, caps })
    }

    // the parameters of the points of each edge of each loop of a face, in walking order: `poly` gives the points of an edge forward
    fn walk(&self, f: usize, poly: &dyn Fn(EdgeId) -> Vec<V3>) -> Vec<Vec<Vec<[f64; 2]>>> {
        let (face, under) = (&self.b.faces[f], &self.under[f]);
        let mut last: Option<[f64; 2]> = None;
        let mut out = Vec::new();
        for (li, l) in loops_of(face).enumerate() {
            let mut sides = Vec::new();
            for (si, &(e, rev)) in l.iter().enumerate() {
                let mut p = poly(e);
                if let Some(t) = &self.trims[f] {
                    let side = &t.loops[li][si];
                    let mut q = side.follow(&t.patch, &p);
                    if side.rev {
                        q.reverse();
                    }
                    sides.push(q);
                    continue;
                }
                if rev {
                    p.reverse();
                }
                sides.push(p.iter().map(|p| {
                    let near = match (&under.kind, last) {
                        (Kind::Screw(..), None) => {
                            let ends = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
                            ends.into_iter().min_by(|a, b| far(under.point(*a), *p).total_cmp(&far(under.point(*b), *p))).unwrap_or([0.0; 2])
                        }
                        (_, l) => l.unwrap_or([0.0; 2]),
                    };
                    let q = under.foot(*p, near).1;
                    last = Some(q);
                    q
                }).collect());
            }
            out.push(sides);
        }
        out
    }

    // about how many triangles the round faces get
    fn guess(&self, coarse: &Mesh) -> f64 {
        coarse.triangles.iter().zip(&coarse.face_of).map(|(t, f)| {
            let u = &self.under[*f as usize];
            if matches!(u.kind, Kind::Flat | Kind::Disc | Kind::Spline(_) | Kind::Screw(..)) {
                return 0.0;
            }
            let p = t.map(|k| coarse.points[k as usize]);
            let w = self.caps.of(u.bend(u.foot(p[0], [0.0; 2]).1), u.longer(&self.caps));
            len(cross3(sub3(p[1], p[0]), sub3(p[2], p[0]))) / (w.h * w.h * w.k)
        }).sum()
    }

    // about the least side that a face asks for along an edge
    fn about(&self, f: usize, w: &Way) -> f64 {
        let u = &self.under[f];
        let wish = |q: [f64; 2]| self.caps.of(u.bend(q), u.longer(&self.caps));
        match &u.kind {
            Kind::Flat | Kind::Disc | Kind::Given(_) => f64::MAX,
            Kind::Spline(_) | Kind::Screw(..) => {
                let (lo, hi) = if let Kind::Spline(p) = &u.kind { (p.lo, p.hi) } else { ([0.0; 2], [1.0; 2]) };
                let mut l: Vec<f64> = (0..int!(samples.along.mesh_mesh_face_curved)).map(|i| { let w = wish([0, 1].map(|k| lo[k] + (hi[k] - lo[k]) * ([i % 5, i / 5][k] as f64 + 0.5) / 5.0)); w.h * w.k }).collect();
                l.sort_by(f64::total_cmp);
                l[6]
            }
            _ => (0..int!(samples.along.mesh_about)).map(|i| {
                let (p, d) = (w.curve.at)(w.find(w.long() * (i as f64 + 0.5) / 5.0).0);
                toward(&wish(u.foot(p, [0.0; 2]).1), d)
            }).fold(f64::MAX, f64::min),
        }
    }

    // only flat faces lie at this edge
    fn flat_at(&self, e: usize) -> bool {
        self.uses[e].iter().all(|f| self.under[*f].is_flat())
    }

    // the points at which lengths are wished
    fn field(&self, slope: f64) -> Field {
        let n = self.b.edges.len();
        let caps = &self.caps;
        // samples of every edge: length along it, point, wish
        let mut at: Vec<Vec<(f64, V3, f64)>> = Vec::with_capacity(n);
        for (e, w) in self.ways.iter().enumerate() {
            let long = w.long();
            let flat = self.flat_at(e);
            let mut bent = w.k.clone();
            bent.sort_by(f64::total_cmp);
            // (close enough for what the faces beside it ask for: the field grows between two samples)
            let near = self.uses[e].iter().map(|f| self.about(*f, w)).fold(caps.line(bent[bent.len() * 3 / 4], flat), f64::min);
            let m = ((long / (num!(mesh.segments.mesh_field) * near)).ceil() as usize).clamp(2, 6000);
            // (closer at both ends: two edges may leave a corner nearly side by side)
            let step = long / m as f64;
            let mut places: Vec<f64> = (0..=m).map(|i| step * i as f64).collect();
            for d in [0.5, num!(mesh.heuristic.mesh_heights), num!(mesh.heuristic.mesh_fill_flat_3), num!(mesh.heuristic.mesh_field)] {
                places.extend([step * d, long - step * d]);
            }
            places[m] = long;
            places.sort_by(f64::total_cmp);
            at.push(places.into_iter().map(|s| {
                let (t, k) = w.find(s);
                (s, (w.curve.at)(t).0, caps.line(k, flat).min(if long < caps.tiny() { f64::MAX } else { (2.6 * long).max(caps.floor) }))
            }).collect());
        }
        let mut more = Vec::new();
        for f in 0..self.b.faces.len() {
            let face = &self.b.faces[f];
            let u = &self.under[f];
            if !u.is_flat() {
                let prm = self.walk(f, &|e| at[e.0 as usize].iter().map(|x| x.1).collect());
                let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
                for (l, sides) in loops_of(face).zip(&prm) {
                    for (&(e, rev), side) in l.iter().zip(sides) {
                        let m = side.len();
                        let way = &self.ways[e.0 as usize];
                        for (i, q) in side.iter().enumerate() {
                            let x = &mut at[e.0 as usize][if rev { m - 1 - i } else { i }];
                            x.2 = x.2.min(toward(&caps.of(u.bend(*q), u.longer(&self.caps)), (way.curve.at)(way.find(x.0).0).1)).max(caps.floor);
                            for k in 0..2 {
                                (lo[k], hi[k]) = (lo[k].min(q[k]), hi[k].max(q[k]));
                            }
                        }
                    }
                }
                if matches!(u.kind, Kind::Spline(_)) {
                    for i in 0..int!(samples.grid.mesh_field) {
                        for j in 0..int!(samples.grid.mesh_field) {
                            let q = [0, 1].map(|k| lo[k] + (hi[k] - lo[k]) * ([i, j][k] as f64 + 0.5) / 24.0);
                            let w = caps.of(u.bend(q), u.longer(&self.caps));
                            let h = w.h * w.k;
                            if h < caps.edge {
                                more.push((u.point(q), h));
                            }
                        }
                    }
                }
            }
            self.narrow(f, &mut at);
        }
        let all = at.into_iter().flatten().map(|x| (x.1, x.2)).chain(more).collect();
        Field::new(all, slope)
    }

    // where two parts of the border of a face run close together, the sides are no longer than about the way between them
    fn narrow(&self, f: usize, at: &mut [Vec<(f64, V3, f64)>]) {
        let face = &self.b.faces[f];
        // pieces: loop, length along the loop, ends
        let mut list: Vec<(usize, f64, V3, V3)> = Vec::new();
        let mut round = Vec::new();
        for (li, l) in loops_of(face).enumerate() {
            let mut s = 0.0;
            for &(e, rev) in l {
                let k = e.0 as usize;
                let seam = self.uses[k].iter().filter(|x| **x == f).count() > 1;
                let mut p: Vec<V3> = at[k].iter().map(|x| x.1).collect();
                if rev {
                    p.reverse();
                }
                for w in p.windows(2) {
                    let d = far(w[0], w[1]);
                    if !seam {
                        list.push((li, s + d / 2.0, w[0], w[1]));
                    }
                    s += d;
                }
            }
            round.push(s);
        }
        let cell = self.caps.flat.max(num!(length.smallest_size.round));
        let key = |p: V3| p.map(|x| (x / cell).floor() as i64);
        let mut cells: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
        for (i, (_, _, a, b)) in list.iter().enumerate() {
            let (ka, kb) = (key(*a), key(*b));
            cells.entry(ka).or_default().push(i as u32);
            if kb != ka {
                cells.entry(kb).or_default().push(i as u32);
            }
        }
        for (li, l) in loops_of(face).enumerate() {
            let mut s0 = 0.0;
            for &(e, rev) in l {
                let k = e.0 as usize;
                let long = self.ways[k].long();
                let seam = self.uses[k].iter().filter(|x| **x == f).count() > 1;
                for x in at[k].iter_mut().filter(|_| !seam) {
                    let s = s0 + if rev { long - x.0 } else { x.0 };
                    let c = key(x.1);
                    let mut w = f64::MAX;
                    for i in 0..27 {
                        let d = [i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1];
                        for &j in cells.get(&[c[0] + d[0], c[1] + d[1], c[2] + d[2]]).into_iter().flatten() {
                            let (lj, sj, a, b) = &list[j as usize];
                            let ab = sub3(*b, *a);
                            let t = (dot3(sub3(x.1, *a), ab) / dot3(ab, ab).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
                            let q: V3 = std::array::from_fn(|i| a[i] + t * ab[i]);
                            let d = far(q, x.1);
                            if d >= w || d < num!(length.contact.solids) {
                                continue;
                            }
                            if *lj == li {
                                let way = (s - sj).abs();
                                let way = way.min(round[li] - way) - 0.5 * len(ab);
                                if way < num!(mesh.heuristic.mesh_narrow_2) * d {
                                    continue;
                                }
                            }
                            w = d;
                        }
                    }
                    if w < x.2 {
                        // (a strip has cells up to 2.6 times longer than wide: a crest of a small thread needs no more)
                        x.2 = x.2.min((2.6 * w).max(num!(mesh.heuristic.mesh_narrow) * self.caps.chord));
                    }
                }
                s0 += long;
            }
        }
    }

    // the points of every edge, both ends included, forward; numbers of points
    fn edges(&self, field: &Field, points: &mut Vec<V3>) -> Vec<Vec<u32>> {
        let mut out = Vec::with_capacity(self.ways.len());
        for (k, w) in self.ways.iter().enumerate() {
            let long = w.long();
            let edge = &self.b.edges[k];
            let flat = self.flat_at(k);
            let (from, to) = self.b.edge_ends(EdgeId(k as u32), false);
            // pieces up to a length: the sum of 1 / wish
            let mut h0 = field.at(w.point(0.0)).min(long);
            let mut list = vec![(0.0, 0.0)];
            let (mut least, mut most) = (h0, h0);
            let mut s = 0.0;
            while s < long && list.len() < int!(limit.most.mesh_edges) {
                let d = (0.5 * h0).min(long / 8.0).max(long * num!(length.smallest_size.mesh));
                let to = if s + num!(param.inside.mesh_edges) * d >= long { long } else { s + d };
                let (t, k) = w.find(to);
                let h1 = field.at((w.curve.at)(t).0).min(self.caps.line(k, flat));
                (least, most) = (least.min(h1), most.max(h1));
                let sum = list[list.len() - 1].1 + (to - s) * 2.0 / (h0 + h1);
                list.push((to, sum));
                (s, h0) = (to, h1);
            }
            let sum = list[list.len() - 1].1;
            let mut n = ((sum - num!(relative.factor_on_tolerance.mesh_edges)).ceil() as usize).max(1);
            let even = most < num!(mesh.heuristic.mesh_edges_3) * least;
            match edge {
                Edge::Circle { .. } | Edge::Ellipse { .. } => n = if even { rounded((num!(mesh.heuristic.mesh_edges_2) * n as f64).ceil() as usize) } else { n.max(int!(mesh.segments.mesh_circle_segments)) },
                Edge::Arc { .. } if even => {
                    let sweep = self.b.arc_sweep(EdgeId(k as u32));
                    if sweep > num!(angle.limit.mesh_edges) {
                        n = (rounded((num!(mesh.heuristic.mesh_edges_2) * n as f64 * TAU / sweep - num!(mesh.heuristic.mesh_edges)).ceil() as usize) as f64 * sweep / TAU - num!(mesh.heuristic.mesh_edges)).ceil() as usize;
                    }
                }
                _ if from == to => n = n.max(int!(mesh.segments.mesh_new)),
                _ => {}
            }
            let mut ids = vec![from.0];
            for i in 1..n {
                let part = i as f64 / n as f64;
                let s = if even {
                    long * part
                } else {
                    let want = part * list[list.len() - 1].1;
                    let j = list.partition_point(|x| x.1 < want).clamp(1, list.len() - 1);
                    let (a, b) = (list[j - 1], list[j]);
                    a.0 + (b.0 - a.0) * ((want - a.1) / (b.1 - a.1).max(num!(guard.division.mesh))).clamp(0.0, 1.0)
                };
                points.push(match (even, edge) {
                    // (exact places on what turns evenly)
                    (true, Edge::Circle { .. } | Edge::Arc { .. } | Edge::Line { .. } | Edge::Helix { .. }) => {
                        let (a, b) = (w.t[0], w.t[w.t.len() - 1]);
                        (w.curve.at)(a + (b - a) * part).0
                    }
                    _ => w.point(s),
                });
                ids.push(points.len() as u32 - 1);
            }
            ids.push(to.0);
            out.push(ids);
        }
        out
    }

}

// the net of a face: where columns and rows lie
pub(crate) struct Net {
    at: [f64; 2],
    step: [f64; 2],
    round: [i64; 2],
}

impl Net {
    fn of(u: &Under, sides: &[Vec<Vec<[f64; 2]>>], wish: &dyn Fn(V3, [f64; 2]) -> Wish) -> Option<Net> {
        let turns = u.turns();
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        let mut top = [0.0f64; 2];
        let mut wishes: [Vec<f64>; 2] = [vec![], vec![]];
        let mut hear = |q: [f64; 2]| {
            let (w, d) = (wish(u.point(q), q), u.ways(q));
            (0..2).for_each(|k| wishes[k].push(toward(&w, d[k])));
        };
        // the longest evenly divided side along each parameter: extent, start, step, whole turn
        let mut best: [Option<(f64, f64, f64)>; 2] = [None; 2];
        let mut whole = [false; 2];
        for l in sides {
            let mut at = l[0][0];
            let start = at;
            let mut lifted = Vec::new();
            for side in l {
                let mut way = Vec::new();
                for q in side {
                    at = [0, 1].map(|k| if turns[k] > 0.0 { at[k] + crate::sphere_torus::wrap(q[k] - at[k]) } else { q[k] });
                    way.push(at);
                    let v = u.speed(at);
                    top = [top[0].max(v[0]), top[1].max(v[1])];
                    hear(at);
                    for k in 0..2 {
                        (lo[k], hi[k]) = (lo[k].min(at[k]), hi[k].max(at[k]));
                    }
                }
                lifted.push(way);
            }
            for k in 0..2 {
                whole[k] |= turns[k] > 0.0 && (at[k] - start[k]).abs() > num!(param.inside.mesh_of) * turns[k];
            }
            for way in &lifted {
                let n = way.len() - 1;
                for k in 0..2 {
                    let o = 1 - k;
                    let d = way[n][k] - way[0][k];
                    let v = u.speed(way[0]);
                    let across = way.iter().map(|q| (q[o] - way[0][o]).abs()).fold(0.0, f64::max) * v[o];
                    let step = d / n as f64;
                    let even = way.windows(2).all(|w| (w[1][k] - w[0][k] - step).abs() < num!(param.inside.mesh_of_2) * step.abs());
                    let long = d.abs() * v[k];
                    if even && long > 0.0 && across < num!(relative.result_check.mesh_of_2) * long / n as f64 && best[k].is_none_or(|b| b.0 < long) {
                        best[k] = Some((long, way[0][k], step.abs()));
                    }
                }
            }
        }
        if matches!(u.kind, Kind::Disc) {
            lo[1] = 0.0;
        }
        // a loop that goes round once a ball or a tip: everything up to there
        for i in 0..int!(samples.grid.mesh_of) {
            for j in 0..int!(samples.grid.mesh_of) {
                let q = [0, 1].map(|k| lo[k] + (hi[k] - lo[k]) * ([i, j][k] as f64 + 0.5) / 10.0);
                hear(q);
            }
        }
        wishes.iter_mut().for_each(|l| l.sort_by(f64::total_cmp));
        let mut net = Net { at: lo, step: [0.0; 2], round: [0; 2] };
        for k in 0..2 {
            let h = *wishes[k].get(wishes[k].len() * 3 / 4)?;
            let v = top[k].max(num!(guard.division.window));
            let all = turns[k] > 0.0 && (whole[k] || hi[k] - lo[k] > num!(param.inside.mesh_of) * turns[k]);
            net.step[k] = match best[k] {
                Some((_, at, step)) => {
                    net.at[k] = at;
                    // the row itself, or every second, fourth ... of it
                    let mut m = (h / (v * step)).log2().round() as i32;
                    let n = (turns[k] / step).round() as i64;
                    let even = all && (n as f64 * step - turns[k]).abs() < num!(relative.result_check.mesh_of) * turns[k];
                    while even && m > 0 && n % (1 << m) != 0 {
                        m -= 1;
                    }
                    let s = step * 2f64.powi(m);
                    if all && !(even && m >= 0) { turns[k] / (turns[k] / s).round().max(num!(mesh.segments.mesh_of)) } else { s }
                }
                None if all => turns[k] / rounded((turns[k] * v / h).ceil() as usize) as f64,
                None => {
                    let wide = hi[k] - lo[k];
                    wide / ((wide * v / h - num!(mesh.heuristic.mesh_of)).ceil()).max(num!(mesh.heuristic.mesh_of_2))
                }
            };
            if !(net.step[k] > 0.0) || !net.step[k].is_finite() {
                return None;
            }
            if all {
                net.round[k] = (turns[k] / net.step[k]).round() as i64;
            }
        }
        Some(net)
    }

}

impl<'a> Plan<'a> {
    fn fill(&self, f: usize, field: &Field, edges: &[Vec<u32>], scale: f64, points: &mut Vec<V3>, tris: &mut Vec<[u32; 3]>) -> Result<(), Refusal> {
        let sides = {
            let pts: &Vec<V3> = points;
            self.walk(f, &|e| edges[e.0 as usize].iter().map(|k| pts[*k as usize]).collect())
        };
        // a face that does not go round its axis lies flat in its parameters
        let (sides, open) = match unrolled(&self.under[f], &sides) {
            Some(l) => (l, true),
            None => (sides, false),
        };
        let rims: Vec<Vec<Vec<u32>>> = loops_of(&self.b.faces[f]).map(|l| l.iter().map(|&(e, rev)| {
            let mut ids = edges[e.0 as usize].clone();
            if rev {
                ids.reverse();
            }
            ids
        }).collect()).collect();
        let first = |points: &mut Vec<V3>, net: Option<&Net>, fine: Fine, takes: Takes| self.first(f, edges, &sides, open, scale, points, net, fine, takes);
        tris.extend(shaped(&self.under[f], self.caps, field, &rims, &sides, points, &first)?);
        Ok(())
    }

    // the first triangles alone
    fn any(&self, f: usize, edges: &[Vec<u32>], scale: f64, points: &mut Vec<V3>) -> Result<Vec<[u32; 3]>, Refusal> {
        let sides = {
            let pts: &Vec<V3> = points;
            self.walk(f, &|e| edges[e.0 as usize].iter().map(|k| pts[*k as usize]).collect())
        };
        Ok(self.first(f, edges, &sides, false, scale, points, None, &|_, _, _| 1, &|_, _, _| false)?.triangles)
    }

    // first triangles of a face between its border points, of any shape; where the parameters are flat numbers with the places of the net
    #[allow(clippy::too_many_arguments)]
    fn first(&self, f: usize, edges: &[Vec<u32>], sides: &[Vec<Vec<[f64; 2]>>], open: bool, scale: f64, points: &mut Vec<V3>, net: Option<&Net>, fine: Fine, takes: Takes) -> Result<First, Refusal> {
        let (b, face, u, caps) = (self.b, &self.b.faces[f], &self.under[f], self.caps);
        let mut tris = Vec::new();
        let mut known: HashMap<u32, ([f64; 2], u8)> = HashMap::new();
        let laid = open || !matches!(u.kind, Kind::Cylinder(_) | Kind::Cone(..) | Kind::Ball(_) | Kind::Ring(..));
        if laid {
            // the parameters are flat numbers here: the places of the net are corners from the start
            let (k, plane) = match u.kind {
                Kind::Flat | Kind::Disc => ([1.0; 2], true),
                _ => {
                    let mid = sides[0][0][sides[0][0].len() / 2];
                    let v = u.speed(mid);
                    let k = v.map(|v| (v / caps.edge).max(num!(guard.division.mesh_bend)));
                    (k, false)
                }
            };
            // a disc is laid flat as it is, its net is round
            let lay = |q: [f64; 2]| if matches!(u.kind, Kind::Disc) { [q[1] * q[0].cos(), q[1] * q[0].sin()] } else { [q[0] * k[0], q[1] * k[1]] };
            let (mut ids, mut flat): (Vec<Vec<u32>>, Vec<Vec<P2>>) = (vec![], vec![]);
            for (li, (l, s)) in loops_of(face).zip(sides).enumerate() {
                let (mut a, mut b) = (vec![], vec![]);
                let m = l.len();
                for (i, (&(e, rev), q)) in l.iter().zip(s).enumerate() {
                    let mut id = edges[e.0 as usize].clone();
                    if rev {
                        id.reverse();
                    }
                    let last = q.len() - 1;
                    // (one corner, one place, unless the next edge starts at another place of the surface)
                    let next = s[(i + 1) % m][0];
                    let shared = plane || self.trims[f].as_ref().is_none_or(|t| (0..2).all(|k| (q[last][k] - next[k]).abs() <= num!(param.inside.mesh_same_place) * (t.patch.hi[k] - t.patch.lo[k])));
                    let mut way: Vec<P2> = q.iter().map(|q| lay(*q)).collect();
                    if self.trims[f].as_ref().is_some_and(|t| t.loops[li][i].fix.is_none()) {
                        // (a hair's breadth out of the face, as mesh_spline.rs does)
                        let was = way.clone();
                        for j in 1..last {
                            let d = [was[j + 1][0] - was[j - 1][0], was[j + 1][1] - was[j - 1][1]];
                            let l = d[0].hypot(d[1]);
                            if l > 0.0 {
                                let hair = -num!(march.nudge.mesh_mesh_face_spline) * u.side / l;
                                way[j] = [was[j][0] - hair * d[1], was[j][1] + hair * d[0]];
                            }
                        }
                    }
                    let upto = if shared { last } else { last + 1 };
                    a.extend_from_slice(&id[..upto]);
                    b.extend_from_slice(&way[..upto]);
                }
                ids.push(a);
                flat.push(b);
            }
            let mut free = Vec::new();
            if let Some(net) = net {
                let seeds = places(net, sides, u, fine, takes);
                let rows = Rows::new(&flat);
                for (p, q) in seeds {
                    let at = lay(q);
                    if rows.inside(at) {
                        points.push(p);
                        let id = points.len() as u32 - 1;
                        known.insert(id, (q, NET));
                        free.push((id, at));
                    }
                }
            }
            if plane {
                let chart = Chart::Plane { o: u.o, u: u.x, v: u.y };
                b.fill_flat(face, &chart, &ids, &flat, &free, caps.chord, scale, points, &mut tris, Fill::Fine)?;
            } else {
                let sheet = Sheet { under: u, k, near: net.is_none(), asked: RefCell::new(HashMap::new()) };
                let start = points.len();
                b.fill_flat(face, &sheet, &ids, &flat, &free, caps.chord, scale, points, &mut tris, Fill::Fine)?;
                let asked = sheet.asked.borrow();
                for (i, p) in points.iter().enumerate().skip(start) {
                    let q = asked.get(&bits(*p)).copied().unwrap_or(sides[0][0][0]);
                    known.insert(i as u32, (q, FREE));
                }
            }
        } else if matches!(u.kind, Kind::Cylinder(_) | Kind::Cone(..)) {
            b.mesh_face_any(face, caps.chord, scale, edges, points, &mut tris, Fill::Fine)?;
        } else {
            b.mesh_face_curved(face, caps.chord, scale, edges, points, &mut tris, Fill::Fine)?;
        }
        Ok(First { triangles: tris, known, sown: laid })
    }
}

pub(crate) type Fine<'a> = &'a dyn Fn(V3, [f64; 2], f64) -> i64;
pub(crate) type Takes<'a> = &'a dyn Fn(V3, [f64; 2], [i64; 2]) -> bool;

// the first triangles of a face
pub(crate) struct First {
    pub triangles: Vec<[u32; 3]>,
    // parameters and kind of inner points, where they are known
    pub known: HashMap<u32, ([f64; 2], u8)>,
    // the places of the net are in them
    pub sown: bool,
}

// the triangles of a face between the border points `rims` (their parameters: `sides`), out of any first ones
#[allow(clippy::type_complexity)]
pub(crate) fn shaped(u: &Under, caps: Caps, field: &Field, rims: &[Vec<Vec<u32>>], sides: &[Vec<Vec<[f64; 2]>>], points: &mut Vec<V3>, first: &dyn Fn(&mut Vec<V3>, Option<&Net>, Fine, Takes) -> Result<First, Refusal>) -> Result<Vec<[u32; 3]>, Refusal> {
    let wish = |p: V3, q: [f64; 2]| {
        let most = field.at(p).min(if u.is_flat() { caps.flat } else { caps.edge });
        if u.is_flat() { Wish { h: most, k: 1.0, along: [0.0; 3] } } else { within(caps.of(u.bend(q), u.longer(&caps)), most) }
    };
    let net = if u.has_net() { Net::of(u, sides, &wish) } else { None };
    // the border: numbers, parameters; the points nothing of the net may come near
    let mut border: HashMap<u32, [f64; 2]> = HashMap::new();
    for (ids, q) in rims.iter().flatten().zip(sides.iter().flatten()) {
        for (k, q) in ids.iter().zip(q) {
            border.entry(*k).or_insert(*q);
        }
    }
    let mut list: Vec<(&u32, &[f64; 2])> = border.iter().collect();
    list.sort_by_key(|x| x.0);
    let rim = Field::new(list.iter().map(|x| (points[*x.0 as usize], 0.0)).collect(), 1.0);
    let whole = 1i64 << int!(limit.most.mesh_deep, i64);
    let level = |x: f64| x.log2().ceil().clamp(-int!(limit.most.mesh_deep, i64) as f64, int!(limit.most.mesh_deep, i64) as f64) as i64;
    let takes = |p: V3, q: [f64; 2], ij: [i64; 2]| -> bool {
        let Some(net) = &net else { return false };
        let h = wish(p, q);
        let d = u.ways(q);
        for k in 0..2 {
            let l = level(net.step[k] * len(d[k]) / (num!(mesh.heuristic.mesh_shaped_3) * toward(&h, d[k])));
            let own = if ij[k] == 0 { 2 * int!(limit.most.mesh_deep, i64) } else { ij[k].trailing_zeros() as i64 };
            if own < int!(limit.most.mesh_deep, i64) - l {
                return false;
            }
        }
        if len(d[0]) * TAU < num!(mesh.heuristic.mesh_shaped_4) * h.h && u.turns()[0] > 0.0 {
            return false;
        }
        rim.nearest(p).is_none_or(|b| h.long(sub3(b, p)) > num!(mesh.heuristic.mesh_shaped_2) * h.h)
    };
    let fine = |p: V3, q: [f64; 2], wide: f64| -> i64 {
        let Some(net) = &net else { return whole };
        let h = wish(p, q).h;
        let h = (h - field.slope * wide).max(num!(mesh.heuristic.mesh_shaped) * h);
        let v = u.speed(q);
        let l = (0..2).map(|k| level(net.step[k] * (v[k] + wide * f64::from(u8::from(k == 0 && matches!(u.kind, Kind::Disc)))) / h)).max().unwrap_or(0);
        1 << (int!(limit.most.mesh_deep, i64) - l).clamp(0, 2 * int!(limit.most.mesh_deep, i64))
    };
    let First { triangles: given, known, sown: laid } = first(points, net.as_ref(), &fine, &takes)?;
    // the face alone
    let mut own: HashMap<u32, u32> = HashMap::new();
    let mut ids: Vec<u32> = Vec::new();
    let local: Vec<[u32; 3]> = given.iter().map(|t| t.map(|k| *own.entry(k).or_insert_with(|| { ids.push(k); ids.len() as u32 - 1 }))).collect();
    let p: Vec<V3> = ids.iter().map(|k| points[*k as usize]).collect();
    let (mut prm, mut kind) = (Vec::new(), Vec::new());
    for (k, p) in ids.iter().zip(&p) {
        let (q, how) = match (border.get(k), known.get(k)) {
            (Some(q), _) => (*q, BORDER),
            (_, Some(x)) => *x,
            _ => (u.foot(*p, [0.0; 2]).1, FREE),
        };
        prm.push(q);
        kind.push(how);
    }
    let mut w = Work::new(p, prm, kind, local, u, &wish);
    if let (false, Some(net)) = (laid, &net) {
        w.prepare();
        let k = 1.0 / whole as f64;
        w.sow(&Grid { at: net.at, step: net.step.map(|s| s * k), round: net.round.map(|n| n * whole), takes: &takes, point: &|q| u.point(q), fine: &fine });
    }
    w.run(caps.chord, &|p, q| u.gap(p, q));
    let mut number: Vec<u32> = ids.clone();
    for i in 0..w.p.len() {
        if i < ids.len() {
            // (a point of the net may have taken the place of a first one)
            if w.kind[i] != BORDER {
                points[ids[i] as usize] = w.p[i];
            }
        } else {
            points.push(w.p[i]);
            number.push(points.len() as u32 - 1);
        }
    }
    Ok(w.made().into_iter().map(|t| t.map(|k| number[k as usize])).collect())
}

// the loops of a face on a surface with an axis carried on without jumps, holes moved into the outline; None: it goes round, holds a tip or
// a pole, or has no axis
fn unrolled(u: &Under, sides: &[Vec<Vec<[f64; 2]>>]) -> Option<Vec<Vec<Vec<[f64; 2]>>>> {
    let least = match u.kind {
        Kind::Cylinder(_) => f64::MIN,
        Kind::Cone(..) => num!(mesh.heuristic.mesh_unrolled),
        Kind::Ring(a, b) if a > num!(relative.result_check.mesh_unrolled) * b => f64::MIN,
        _ => return None,
    };
    let turns = u.turns();
    let mut out = Vec::new();
    for l in sides {
        let start = *l.first()?.first()?;
        let mut at = start;
        let mut way = Vec::new();
        for side in l {
            way.push(side.iter().map(|q| {
                at = [0, 1].map(|k| if turns[k] > 0.0 { at[k] + crate::sphere_torus::wrap(q[k] - at[k]) } else { q[k] });
                at
            }).collect::<Vec<_>>());
        }
        if (0..2).any(|k| (at[k] - start[k]).abs() * turns[k] > num!(angle.limit.mesh_unrolled)) || way.iter().flatten().any(|q| q[1] < least && matches!(u.kind, Kind::Cone(..))) {
            return None;
        }
        out.push(way);
    }
    let poly = |l: &Vec<Vec<[f64; 2]>>| l.iter().flat_map(|s| s[..s.len() - 1].to_vec()).collect::<Vec<P2>>();
    let outline = poly(&out[0]);
    if u.side * crate::spline_face::shoelace(&outline) <= 0.0 && matches!(u.kind, Kind::Ring(..)) {
        // (a ring less a piece)
        return None;
    }
    let rows = Rows::new(&[outline]);
    for l in out.iter_mut().skip(1) {
        let q = *l.first()?.first()?;
        let moves = [0.0, 1.0, -1.0, 2.0, -2.0].into_iter().flat_map(|a| [0.0, 1.0, -1.0].map(|b| [a * turns[0], b * turns[1]]));
        let to = moves.into_iter().find(|t| rows.inside([q[0] + t[0], q[1] + t[1]]))?;
        l.iter_mut().flatten().for_each(|q| *q = [q[0] + to[0], q[1] + to[1]]);
    }
    Some(out)
}

// all places of a net in the box of the border, coarse where the field is
fn places(net: &Net, sides: &[Vec<Vec<[f64; 2]>>], u: &Under, fine: &dyn Fn(V3, [f64; 2], f64) -> i64, takes: &dyn Fn(V3, [f64; 2], [i64; 2]) -> bool) -> Vec<(V3, [f64; 2])> {
    let whole = 1i64 << int!(limit.most.mesh_deep, i64);
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for q in sides.iter().flatten().flatten() {
        for k in 0..2 {
            (lo[k], hi[k]) = (lo[k].min(q[k]), hi[k].max(q[k]));
        }
    }
    if matches!(u.kind, Kind::Disc) {
        (lo, hi) = ([net.at[0], 0.0], [net.at[0] + TAU, hi[1]]);
    }
    let count = |k: usize| (((lo[k] - net.at[k]) / net.step[k] - num!(param.inside.mesh_places)).floor() as i64, ((hi[k] - net.at[k]) / net.step[k] + num!(param.inside.mesh_places)).ceil() as i64);
    let ((i0, mut i1), (j0, j1)) = (count(0), count(1));
    if net.round[0] > 0 {
        i1 = i0 + net.round[0];
    }
    let mut out = Vec::new();
    if (i1 - i0) as f64 * (j1 - j0 + 1) as f64 > num!(samples.grid.mesh_places) {
        return out;
    }
    let mut todo: Vec<[i64; 3]> = (i0..i1.max(i0 + 1) + i64::from(net.round[0] == 0)).flat_map(|i| (j0..=j1).map(move |j| [i * whole, j * whole, whole])).collect();
    todo.reverse();
    let at = |i: f64, j: f64| [net.at[0] + net.step[0] * i / whole as f64, net.at[1] + net.step[1] * j / whole as f64];
    let clear = matches!(u.kind, Kind::Spline(_) | Kind::Screw(..));
    while let Some([i, j, n]) = todo.pop() {
        let (c, h) = ([i as f64, j as f64], n as f64);
        if n > 1 {
            let inner = |q: [f64; 2]| if clear { [0, 1].map(|k| q[k].clamp(lo[k], hi[k])) } else { q };
            let q = inner(at(c[0] + h / 2.0, c[1] + h / 2.0));
            let mid = u.point(q);
            let wide = [[0.0, 0.0], [h, 0.0], [0.0, h], [h, h]].iter().map(|d| far(mid, u.point(inner(at(c[0] + d[0], c[1] + d[1]))))).fold(0.0, f64::max);
            let every = fine(mid, q, wide);
            if every < n {
                let m = n / 2;
                todo.extend([[i + m, j + m, m], [i, j + m, m], [i + m, j, m], [i, j, m]]);
                continue;
            }
        }
        let q = at(c[0], c[1]);
        if (0..2).any(|k| (k == 1 || net.round[0] == 0) && (q[k] < lo[k] || q[k] > hi[k])) {
            continue;
        }
        let p = u.point(q);
        if takes(p, q, [i, j]) {
            out.push((p, q));
        }
    }
    out
}

// polygons sorted into rows, to ask quickly whether a point lies inside
struct Rows {
    lo: f64,
    step: f64,
    rows: Vec<Vec<[P2; 2]>>,
}

impl Rows {
    fn new(l: &[Vec<P2>]) -> Rows {
        let (lo, hi) = l.iter().flatten().fold((f64::MAX, f64::MIN), |m, p| (m.0.min(p[1]), m.1.max(p[1])));
        let n = l.iter().map(Vec::len).sum::<usize>().clamp(1, 4096);
        let step = ((hi - lo) / n as f64).max(num!(guard.division.mesh));
        let mut rows = vec![Vec::new(); n + 1];
        for p in l {
            for i in 0..p.len() {
                let s = [p[i], p[(i + 1) % p.len()]];
                let of = |y: f64| (((y - lo) / step) as usize).min(n);
                for r in of(s[0][1].min(s[1][1]))..=of(s[0][1].max(s[1][1])) {
                    rows[r].push(s);
                }
            }
        }
        Rows { lo, step, rows }
    }

    fn inside(&self, q: P2) -> bool {
        if q[1] < self.lo {
            return false;
        }
        let r = ((q[1] - self.lo) / self.step) as usize;
        self.rows.get(r).is_some_and(|l| l.iter().filter(|s| crate::geom::crosses_ray(s[0], s[1], q)).count() % 2 == 1)
    }
}

// ---------------------------------------------------------------- the whole

// the triangles inside the way u, v, w when they are few and lie in its plane but for `least`: one triangle takes their place. The
// points that go; None: nothing was done
fn pocket(m: &mut Mesh, at: &mut [Vec<u32>], ring: [u32; 3], least: f64) -> Option<Vec<u32>> {
    let edge = |a: u32, b: u32| (ring.contains(&a) && ring.contains(&b)) as usize;
    let [u, v, w] = ring;
    let starts: Vec<u32> = at[u as usize].iter().copied().filter(|t| m.triangles[*t as usize].contains(&v)).collect();
    for s in starts {
        let mut inside = vec![s];
        let mut k = 0;
        while k < inside.len() && inside.len() <= int!(limit.most.mesh_pocket) {
            let t = m.triangles[inside[k] as usize];
            for i in 0..3 {
                let (a, b) = (t[i], t[(i + 1) % 3]);
                if edge(a, b) == 0 {
                    for n in &at[a as usize] {
                        if m.triangles[*n as usize].contains(&b) && !inside.contains(n) {
                            inside.push(*n);
                        }
                    }
                }
            }
            k += 1;
        }
        if inside.len() > int!(limit.most.mesh_pocket) || inside.len() < 2 {
            continue;
        }
        let mut points: Vec<u32> = inside.iter().flat_map(|t| m.triangles[*t as usize]).filter(|k| !ring.contains(k)).collect();
        points.sort_unstable();
        points.dedup();
        // the three sides of the ring, once each, as the inside walks them
        let mut walk = Vec::new();
        for t in &inside {
            let t = m.triangles[*t as usize];
            walk.extend((0..3).map(|i| (t[i], t[(i + 1) % 3])).filter(|(a, b)| edge(*a, *b) == 1));
        }
        let new = if walk.contains(&(u, v)) { [u, v, w] } else { [v, u, w] };
        if walk.len() != 3 || !(0..3).all(|i| walk.contains(&(new[i], new[(i + 1) % 3]))) {
            continue;
        }
        let [p, q, r] = new.map(|k| m.points[k as usize]);
        let off = |x: V3| {
            // from the triangle itself, near enough: from its plane where that is known, and not out of its reach
            let n = cross3(sub3(q, p), sub3(r, p));
            let l = len(n);
            let long = far(p, q).max(far(q, r)).max(far(r, p));
            if l > num!(relative.degenerate.mesh) * long * long { (dot3(sub3(x, p), n) / l).abs() } else { [(p, q), (q, r), (r, p)].iter().map(|(a, b)| beside(x, *a, *b)).fold(f64::MAX, f64::min) }
        };
        if points.iter().any(|x| off(m.points[*x as usize]) > least) {
            continue;
        }
        for t in &inside {
            for k in m.triangles[*t as usize] {
                at[k as usize].retain(|x| x != t);
            }
            m.triangles[*t as usize] = [u32::MAX; 3];
        }
        m.triangles[s as usize] = new;
        new.iter().for_each(|k| at[*k as usize].push(s));
        return Some(points);
    }
    None
}

// the distance of x from the line piece a-b
fn beside(x: V3, a: V3, b: V3) -> f64 {
    let d = sub3(b, a);
    let t = (dot3(sub3(x, a), d) / dot3(d, d).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
    far(x, std::array::from_fn(|i| a[i] + t * d[i]))
}

// sides shorter than `least` become one point, where nothing turns over by it
fn drawn_together(m: &mut Mesh, least: f64) -> usize {
    let mut at: Vec<Vec<u32>> = vec![Vec::new(); m.points.len()];
    for (i, t) in m.triangles.iter().enumerate() {
        t.iter().for_each(|k| at[*k as usize].push(i as u32));
    }
    let gone = [u32::MAX; 3];
    let mut todo: Vec<(f64, u32, u32)> = Vec::new();
    for t in &m.triangles {
        // (of a very slender triangle the short side may be a little longer: it goes to its middle then)
        let slender = crate::even_fill::aspect(t.map(|k| m.points[k as usize])) > num!(angle.limit.mesh_drawn_together_2);
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let d = far(m.points[a as usize], m.points[b as usize]);
            if (a < b && d < least) || (slender && d >= least && d < num!(mesh.heuristic.mesh_drawn_together) * least) {
                todo.push((d, a.min(b), a.max(b)));
            }
        }
    }
    todo.sort_by(|x, y| x.0.total_cmp(&y.0).then((x.1, x.2).cmp(&(y.1, y.2))));
    let mut to: HashMap<u32, u32> = HashMap::new();
    todo.dedup();
    for (d, a, b) in todo {
        for (u, v) in [(a, b), (b, a)] {
            if to.contains_key(&u) || to.contains_key(&v) {
                break;
            }
            let both: Vec<u32> = at[u as usize].iter().copied().filter(|t| m.triangles[*t as usize].contains(&v)).collect();
            if both.len() != 2 {
                continue;
            }
            let round = |k: u32, m: &Mesh| -> std::collections::HashSet<u32> { at[k as usize].iter().flat_map(|t| m.triangles[*t as usize]).filter(|x| *x != u && *x != v).collect() };
            let mut common: Vec<u32> = round(u, m).intersection(&round(v, m)).copied().collect();
            if common.len() > 2 {
                // a few flat triangles stand within u, v and a third point: one triangle in their place, the next round goes on here
                common.sort_unstable();
                for w in common {
                    if let Some(inner) = pocket(m, &mut at, [u, v, w], least) {
                        for x in inner {
                            let near = [u, v, w].into_iter().min_by(|a, b| far(m.points[*a as usize], m.points[x as usize]).total_cmp(&far(m.points[*b as usize], m.points[x as usize]))).unwrap_or(u);
                            to.insert(x, near);
                        }
                        break;
                    }
                }
                break;
            }
            if common.len() != 2 {
                continue;
            }
            let n = |t: [u32; 3], m: &Mesh| {
                let p = t.map(|k| m.points[k as usize]);
                cross3(sub3(p[1], p[0]), sub3(p[2], p[0]))
            };
            let short = |t: [u32; 3], m: &Mesh| (0..3).any(|k| far(m.points[t[k] as usize], m.points[t[(k + 1) % 3] as usize]) < least);
            let turns = at[u as usize].iter().filter(|t| !both.contains(t)).any(|t| {
                let old = m.triangles[*t as usize];
                let new = old.map(|k| if k == u { v } else { k });
                let (x, y) = (n(old, m), n(new, m));
                let bad = 1.0 / crate::even_fill::aspect(new.map(|k| m.points[k as usize]));
                (bad < num!(angle.limit.mesh_drawn_together) && !new.iter().any(|k| *k != v && far(m.points[*k as usize], m.points[v as usize]) < least) && !short(new, m)) || (dot3(x, y) < num!(angle.limit.mesh_better) * len(x) * len(y) && crate::even_fill::aspect(old.map(|k| m.points[k as usize])) < num!(angle.limit.mesh_drawn_together_3))
            });
            if turns {
                continue;
            }
            for t in std::mem::take(&mut at[u as usize]) {
                if both.contains(&t) {
                    for k in m.triangles[t as usize] {
                        at[k as usize].retain(|x| *x != t);
                    }
                    m.triangles[t as usize] = gone;
                } else {
                    let x = &mut m.triangles[t as usize];
                    *x = x.map(|k| if k == u { v } else { k });
                    at[v as usize].push(t);
                }
            }
            if d >= least {
                let (p, q) = (m.points[u as usize], m.points[v as usize]);
                m.points[v as usize] = std::array::from_fn(|i| (p[i] + q[i]) / 2.0);
            }
            to.insert(u, v);
            break;
        }
    }
    let end = |mut k: u32| {
        while let Some(x) = to.get(&k) {
            k = *x;
        }
        k
    };
    m.edges.iter_mut().flatten().for_each(|k| *k = end(*k));
    let keep: Vec<bool> = m.triangles.iter().map(|t| *t != gone).collect();
    let mut i = 0;
    m.triangles.retain(|t| *t != gone);
    m.face_of.retain(|_| { i += 1; keep[i - 1] });
    to.len()
}

// a point with three triangles, one of them slender, that lies in the triangle round it but for `least`: the three become one
fn threes_out(m: &mut Mesh, least: f64) -> usize {
    let mut at: Vec<Vec<u32>> = vec![Vec::new(); m.points.len()];
    for (i, t) in m.triangles.iter().enumerate() {
        t.iter().for_each(|k| at[*k as usize].push(i as u32));
    }
    let gone = [u32::MAX; 3];
    let ends: std::collections::HashSet<u32> = m.edges.iter().flat_map(|e| [e[0], e[e.len() - 1]]).collect();
    let mut done = 0;
    for x in 0..at.len() as u32 {
        let [a, b, c] = at[x as usize][..] else { continue };
        let old = [a, b, c].map(|t| m.triangles[t as usize]);
        if ends.contains(&x) || old.contains(&gone) || old.iter().any(|t| !t.contains(&x)) {
            continue;
        }
        let shape = |t: [u32; 3]| crate::even_fill::aspect(t.map(|k| m.points[k as usize]));
        let was = old.iter().map(|t| shape(*t)).fold(0.0, f64::max);
        // the way round: the side opposite x in the first, then on from its end
        let side = |t: [u32; 3]| { let k = t.iter().position(|k| *k == x).unwrap_or(0); (t[(k + 1) % 3], t[(k + 2) % 3]) };
        let (p, q) = side(old[0]);
        let Some((_, r)) = [side(old[1]), side(old[2])].into_iter().find(|s| s.0 == q) else { continue };
        let new = [p, q, r];
        if p == q || q == r || r == p || was < num!(angle.limit.mesh_threes_out) || shape(new) > num!(angle.limit.mesh_columns_free) * was {
            continue;
        }
        let [u, v, w] = new.map(|k| m.points[k as usize]);
        let n = cross3(sub3(v, u), sub3(w, u));
        if (dot3(sub3(m.points[x as usize], u), n) / len(n).max(num!(guard.division.mesh))).abs() > least || at[p as usize].iter().any(|t| { let t = m.triangles[*t as usize]; t.contains(&q) && t.contains(&r) }) {
            continue;
        }
        m.triangles[a as usize] = new;
        (m.triangles[b as usize], m.triangles[c as usize]) = (gone, gone);
        for k in new {
            at[k as usize].retain(|t| *t != a && *t != b && *t != c);
            at[k as usize].push(a);
        }
        m.edges.iter_mut().for_each(|e| e.retain(|k| *k != x));
        done += 1;
    }
    let keep: Vec<bool> = m.triangles.iter().map(|t| *t != gone).collect();
    let mut i = 0;
    m.triangles.retain(|t| *t != gone);
    m.face_of.retain(|_| { i += 1; keep[i - 1] });
    done
}

// a triangle flatter than `least` whose three corners lie nearly on one line: its long side is turned over, also between two faces
// (the surface moves by less than `least`)
fn caps_turned(m: &mut Mesh, least: f64) -> usize {
    let mut all = 0;
    for _ in 0..int!(steps.retries.mesh_run) {
        let mut side: HashMap<(u32, u32), usize> = HashMap::new();
        for (i, t) in m.triangles.iter().enumerate() {
            (0..3).for_each(|k| { side.insert((t[k], t[(k + 1) % 3]), i); });
        }
        let at = |t: [u32; 3], m: &Mesh| t.map(|k| m.points[k as usize]);
        let shape = |t: [u32; 3], m: &Mesh| crate::even_fill::aspect(at(t, m));
        let normal = |t: [u32; 3], m: &Mesh| {
            let p = at(t, m);
            let n = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
            n.map(|x| x / len(n).max(num!(guard.division.mesh)))
        };
        let mut done = 0;
        let mut touched = std::collections::HashSet::new();
        for i in 0..m.triangles.len() {
            let t = m.triangles[i];
            let was = shape(t, m);
            if was < num!(angle.limit.mesh_threes_out) || touched.contains(&i) {
                continue;
            }
            let long = |k: usize| far(m.points[t[k] as usize], m.points[t[(k + 1) % 3] as usize]);
            let k = (0..3).max_by(|a, b| long(*a).total_cmp(&long(*b))).unwrap_or(0);
            let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
            // (its height: longest side by the aspect)
            if long(k) * num!(angle.limit.mesh_caps_turned_2) / was > if was > num!(angle.limit.mesh_caps_turned) { 1.8 * least } else { least } {
                continue;
            }
            let Some(&j) = side.get(&(b, a)) else { continue };
            let Some(&d) = m.triangles[j].iter().find(|x| **x != a && **x != b) else { continue };
            if touched.contains(&j) || c == d || side.contains_key(&(c, d)) || side.contains_key(&(d, c)) {
                continue;
            }
            let n = normal(m.triangles[j], m);
            let new = [[c, a, d], [d, b, c]];
            if new.iter().any(|x| shape(*x, m) > if was > num!(angle.limit.mesh_caps_turned) { num!(angle.limit.mesh_caps_turned_3) } else { num!(angle.limit.mesh_settle) } * was || dot3(normal(*x, m), n) < if was > num!(angle.limit.mesh_caps_turned) { num!(angle.limit.mesh_mend) } else { num!(angle.limit.mesh_columns_free) }) {
                continue;
            }
            m.triangles[i] = new[0];
            m.triangles[j] = new[1];
            m.face_of[i] = m.face_of[j];
            touched.extend([i, j]);
            for x in new {
                (0..3).for_each(|k| { side.insert((x[k], x[(k + 1) % 3]), i); });
            }
            done += 1;
        }
        all += done;
        if done == 0 {
            break;
        }
    }
    all
}

// at a point with more than ten triangles sides are turned over (inside a face) as long as the shapes stay good
fn spread_out(m: &mut Mesh) {
    let mut at: Vec<Vec<u32>> = vec![Vec::new(); m.points.len()];
    for (i, t) in m.triangles.iter().enumerate() {
        t.iter().for_each(|k| at[*k as usize].push(i as u32));
    }
    for x in 0..at.len() as u32 {
        while at[x as usize].len() > int!(limit.most.mesh_spread_out) {
            let mut best: Option<(f64, u32, u32, [[u32; 3]; 2])> = None;
            for &i in &at[x as usize] {
                let t = m.triangles[i as usize];
                let k = t.iter().position(|k| *k == x).unwrap_or(0);
                // the side from x to b, the triangle on its other side
                let (b, c) = (t[(k + 1) % 3], t[(k + 2) % 3]);
                let Some(&j) = at[x as usize].iter().find(|j| **j != i && m.triangles[**j as usize].contains(&b)) else { continue };
                let Some(&d) = m.triangles[j as usize].iter().find(|k| **k != x && **k != b) else { continue };
                if m.face_of[i as usize] != m.face_of[j as usize] || c == d || at[c as usize].len() > int!(angle.limit.mesh_caps_turned) || at[d as usize].len() > int!(angle.limit.mesh_caps_turned) || at[b as usize].len() < int!(angle.limit.mesh_spread_out) || at[c as usize].iter().any(|t| m.triangles[*t as usize].contains(&d)) {
                    continue;
                }
                let new = [[c, x, d], [d, b, c]];
                let normal = |t: [u32; 3]| {
                    let p = t.map(|k| m.points[k as usize]);
                    let n = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
                    n.map(|v| v / len(n).max(num!(guard.division.mesh)))
                };
                let n = normal(t);
                if new.iter().any(|t| dot3(normal(*t), n) < num!(angle.limit.mesh_flip)) {
                    continue;
                }
                let worst = new.iter().map(|t| crate::even_fill::aspect(t.map(|k| m.points[k as usize]))).fold(0.0, f64::max);
                if worst < num!(angle.limit.mesh_spread_out) && best.is_none_or(|b| b.0 > worst) {
                    best = Some((worst, i, j, new));
                }
            }
            let Some((_, i, j, new)) = best else { break };
            for (t, v) in [(i, new[0]), (j, new[1])] {
                for k in m.triangles[t as usize] {
                    at[k as usize].retain(|x| *x != t);
                }
                m.triangles[t as usize] = v;
            }
            for (t, v) in [(i, new[0]), (j, new[1])] {
                v.iter().for_each(|k| at[*k as usize].push(t));
            }
        }
    }
}

/// what is thinner than `least` goes: sides, points, flat triangles; then no point has more than ten triangles where that can be
pub(crate) fn tidy(m: &mut Mesh, least: f64) {
    for _ in 0..int!(steps.retries.mesh_tidy) {
        if drawn_together(m, least) + threes_out(m, least) + caps_turned(m, num!(mesh.heuristic.mesh_edges_3) * least) == 0 {
            break;
        }
    }
    spread_out(m);
}

/// a closed mesh without its few very slender triangles: what is thinner than about `least` (mm) goes. Unchanged where there is none
/// (longer than eight times its height) or where the result does not close
pub fn mesh_tidied(m: Mesh, least: f64) -> Mesh {
    if m.triangles.iter().all(|t| crate::even_fill::aspect(t.map(|k| m.points[k as usize])) < num!(angle.limit.mesh_caps_turned)) {
        return m;
    }
    let mut now = m.clone();
    now.face_of.resize(now.triangles.len(), 0);
    tidy(&mut now, least);
    let now = packed(now);
    if crate::clear::closed(&now) { now } else { m }
}

// two faces may both join the same two border points inside: the side of one of them gets a point of its own
fn part_doubles(m: &mut Mesh, foot: &dyn Fn(usize, V3) -> V3) {
    for _ in 0..int!(steps.retries.mesh_run) {
        let mut at: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        for (i, t) in m.triangles.iter().enumerate() {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                at.entry((a.min(b), a.max(b))).or_default().push(i);
            }
        }
        let mut list: Vec<((u32, u32), Vec<usize>)> = at.into_iter().filter(|x| x.1.len() > 2).collect();
        if list.is_empty() {
            return;
        }
        list.sort();
        let mut touched = std::collections::HashSet::new();
        for ((a, b), l) in list {
            let Some((i, j)) = l.iter().enumerate().find_map(|(x, i)| l[x + 1..].iter().find(|j| m.face_of[**j] == m.face_of[*i]).map(|j| (*i, *j))) else { continue };
            if !touched.insert(i) || !touched.insert(j) {
                continue;
            }
            let f = m.face_of[i];
            let mid: V3 = std::array::from_fn(|k| (m.points[a as usize][k] + m.points[b as usize][k]) / 2.0);
            m.points.push(foot(f as usize, mid));
            let c = m.points.len() as u32 - 1;
            for t in [i, j] {
                let v = m.triangles[t];
                m.triangles[t] = v.map(|k| if k == a { c } else { k });
                m.triangles.push(v.map(|k| if k == b { c } else { k }));
                m.face_of.push(f);
            }
        }
    }
}

impl Body {
    /// A closed mesh with well shaped triangles: regular nets on the curved faces, one row of points on every edge, fine only
    /// where something is small. Refused (Unsupported) where a face cannot be laid out: `mesh_checked` may still do it.
    pub fn mesh_regular(&self, ask: &RegularAsk) -> Result<(Mesh, RegularMade), Refusal> {
        let chord = if ask.chord.is_finite() && ask.chord > 0.0 { ask.chord } else { num!(mesh.chord.mesh_mesh_regular) };
        let once = |chord: f64| self.regular_once(chord, ask, &[]).or_else(|_| self.regular_once(chord / 2.5, ask, &[]));
        let mut made = once(chord)?;
        // the triangles of round walls lie inside or outside them: where that counts for the volume, finer
        let exact = if self.has_screw() { Some(self.volume()) } else { self.volume_measured().ok().filter(|v| v.error <= num!(relative.result_check.mesh_mesh_noted) * v.value.abs()).map(|v| v.value) };
        if let Some(v) = exact.filter(|v| *v > 0.0) {
            for _ in 0..3 {
                let off = (crate::clear::mesh_volume(&made.0) / v - 1.0).abs();
                if off <= num!(relative.result_check.mesh_mesh_regular_3) || off > num!(relative.result_check.mesh_mesh_noted_2) {
                    break;
                }
                match once(made.1.chord * (num!(relative.result_check.mesh_mesh_regular_2) / off).max(num!(relative.result_check.mesh_mesh_regular))) {
                    Ok(finer) => made = finer,
                    Err(_) => break,
                }
            }
        }
        Ok(made)
    }

    /// `mesh_regular` where the faces marked in `rough` get any triangles between their border points: something else is put in their
    /// place later. The volume is not looked at
    pub fn mesh_regular_but(&self, ask: &RegularAsk, rough: &[bool]) -> Result<Mesh, Refusal> {
        Ok(self.regular_once(if ask.chord > 0.0 { ask.chord } else { num!(mesh.chord.mesh_mesh_regular) }, ask, rough)?.0)
    }

    fn regular_once(&self, chord: f64, ask: &RegularAsk, rough: &[bool]) -> Result<(Mesh, RegularMade), Refusal> {
        let trace = std::env::var_os("CADASTER_TRACE").is_some();
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        let mut wider = |p: V3| {
            for k in 0..3 {
                (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]));
            }
        };
        self.vertices.iter().for_each(|p| wider(*p));
        for k in 0..self.edges.len() {
            if let Some(w) = Way::new(self, EdgeId(k as u32)) {
                w.t.iter().for_each(|t| wider((w.curve.at)(*t).0));
            }
        }
        for f in &self.faces {
            // (whole balls and rings have hardly an edge)
            if let Surface::Sphere { origin, radius: r, .. } | Surface::Torus { origin, minor: r, .. } = &f.surface {
                if self.only_seams(f) {
                    wider(std::array::from_fn(|i| origin[i] - r));
                    wider(std::array::from_fn(|i| origin[i] + r));
                }
            }
        }
        let size = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
        if !(size > 0.0) || !size.is_finite() {
            return Err(bad!());
        }
        let edge = if ask.edge > 0.0 { ask.edge } else { size / 30.0 };
        let flat = if ask.edge > 0.0 { edge } else { size / 10.0 };
        let mut caps = Caps { chord, edge, flat, floor: (num!(mesh.heuristic.mesh_regular_once_3) * chord).min(edge), long: num!(mesh.heuristic.mesh_long) };
        let slope = (num!(mesh.heuristic.mesh_regular_once) * (if ask.grade.is_finite() { ask.grade } else { 2.0 } - 1.0)).clamp(num!(mesh.heuristic.mesh_of), 1.0);
        let clock = std::time::Instant::now();
        let mut plan = Plan::new(self, caps)?;
        if size > num!(mesh.heuristic.mesh_regular_once_4) * (8.0 * chord * size).sqrt() || size > num!(mesh.heuristic.mesh_regular_once_5) {
            let n = plan.guess(&self.mesh_checked(size * num!(mesh.heuristic.mesh_regular_once_2)).unwrap_or_default());
            if n > num!(mesh.segments.mesh_heavy) {
                caps.long = (num!(mesh.heuristic.mesh_long) * n / num!(mesh.segments.mesh_heavy)).min(num!(mesh.segments.mesh_of));
                plan.caps = caps;
            }
        }
        let said = clock.elapsed().as_secs_f64();
        let field = plan.field(slope);
        if trace {
            eprintln!("face: surfaces {said:.2} s, field of {} places {:.2} s", field.p.len(), clock.elapsed().as_secs_f64() - said);
        }
        let mut m = Mesh { points: self.vertices.clone(), ..Mesh::default() };
        let edges = plan.edges(&field, &mut m.points);
        let scale = self.vertices.iter().flatten().fold(1.0f64, |m, x| m.max(x.abs()));
        for f in 0..self.faces.len() {
            let start = std::time::Instant::now();
            let was = m.triangles.len();
            if rough.get(f) == Some(&true) {
                m.triangles.extend(plan.any(f, &edges, scale, &mut m.points)?);
                m.face_of.resize(m.triangles.len(), f as u32);
                continue;
            }
            let done = plan.fill(f, &field, &edges, scale, &mut m.points, &mut m.triangles);
            if trace {
                let s = crate::even_fill::shape_of(&m.points, &m.triangles, &|t| t >= was);
                eprintln!("face {f} {:.40}: {} triangles, aspect {:.2} {:.2} {:.1}, at a point {}, {:.3} s {:?}", format!("{:?}", self.faces[f].surface), m.triangles.len() - was, s.aspect_median, s.aspect_p99, s.aspect_max, s.most_at_a_point, start.elapsed().as_secs_f64(), done);
            }
            done?;
            m.face_of.resize(m.triangles.len(), f as u32);
        }
        part_doubles(&mut m, &|f, p| plan.under[f].foot(p, plan.under[f].foot(p, [0.0; 2]).1).0);
        m.edges = edges;
        tidy(&mut m, num!(relative.factor_on_tolerance.mesh_divide) * caps.tiny());
        let m = packed(m);
        if !crate::clear::closed(&m) {
            return Err(bad!());
        }
        Ok((m, RegularMade { edge, chord }))
    }

    /// how far the middles of the triangles of a mesh lie from the faces they belong to, at most, mm
    pub fn middles_off(&self, m: &Mesh) -> f64 {
        let none = |_: EdgeId| vec![[0.0; 3]; 2];
        let mut list: Vec<Option<Under>> = self.faces.iter().map(|f| (!matches!(f.surface, Surface::Plane { .. })).then(|| Under::new(self, f, &none))).collect();
        let seeded: Vec<Option<Patch>> = self.faces.iter().map(|f| match &f.surface { Surface::Spline(s) => Some(Patch::seeded(s)), _ => None }).collect();
        let mut most = 0.0f64;
        for (t, f) in m.triangles.iter().zip(&m.face_of) {
            let Some(u) = list.get_mut(*f as usize).and_then(Option::as_mut) else { continue };
            let p = t.map(|k| m.points[k as usize]);
            let mid: V3 = std::array::from_fn(|i| (p[0][i] + p[1][i] + p[2][i]) / 3.0);
            most = most.max(match (&seeded[*f as usize], &u.kind) {
                (Some(s), _) => s.feet_soon(mid, 0.0).first().map_or(f64::MAX, |x| x.1),
                (_, Kind::Screw(_, a, r)) => {
                    // the place on the generator and the turn: from the height and the angle, tried from many starts
                    let _ = (a, r);
                    (0..=int!(samples.along.mesh_locate)).flat_map(|i| [num!(samples.along.mesh_middles_off), 0.5, num!(samples.along.mesh_middles_off_2)].map(|x| [x, i as f64 / int!(samples.along.mesh_locate, usize) as f64])).min_by(|x, y| far(u.point(*x), mid).total_cmp(&far(u.point(*y), mid))).map_or(0.0, |q| u.gap(mid, q))
                }
                _ => u.gap(mid, [0.0; 2]),
            });
        }
        most
    }
}

// the points that no triangle and no edge uses go
pub(crate) fn packed(mut m: Mesh) -> Mesh {
    let mut put = vec![u32::MAX; m.points.len()];
    let mut points = Vec::new();
    for k in m.edges.iter_mut().flatten().chain(m.triangles.iter_mut().flatten()) {
        let i = *k as usize;
        if put[i] == u32::MAX {
            put[i] = points.len() as u32;
            points.push(m.points[i]);
        }
        *k = put[i];
    }
    m.points = points;
    m
}
