// screw shapes: an outline pulled along Z while it turns (twisted), and a small profile
// carried round the Z axis while it climbs (helix); a section pulled up while it turns and grows or
// shrinks by laws of the height (vase), its wall and floor, and the sections made for it (star, lobes)

use crate::section_curve::{Bend, Way};
use crate::arcs::{ang, Arc2, Prim};
use crate::bent::{self, Seg};
use crate::geom::*;
use crate::model::*;
use crate::outline::{Outline, Side};
use crate::prism::prism;
use crate::refusal::{trace, Refusal};
use crate::screw::helix_at;
use crate::spline::SplineCurve;
use crate::spline_surface::SplineSurface;
use crate::validate::{check_path, finite, validate};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

// loops a wall contributes to the top and bottom plane
struct Rim {
    top: Loop,
    bottom: Loop,
}

/// the outline in z = 0 pulled to z = `height` while it turns evenly by `twist_deg` around
/// the Z axis (positive: counter-clockwise seen from +Z). Bottom and top are flat; the walls
/// are screw surfaces, the vertical edges of the prism become helices. A twist of 0 is
/// `prism`. Refused: as `prism`, a twist above 3600 degrees (NotPositive).
pub fn twisted(outer: &Outline, holes: &[Outline], height: f64, twist_deg: f64) -> Result<Body, Refusal> {
    if !twist_deg.is_finite() {
        return Err(Refusal::NotFinite);
    }
    validate(outer, holes, height)?;
    if twist_deg.abs() > num!(angle.limit.solids_with_teeth) {
        return Err(Refusal::NotPositive);
    }
    if twist_deg.abs() < num!(angle.full_turn.solids) {
        return prism(outer, holes, height);
    }
    let theta = twist_deg.to_radians();
    let mut b = Body::empty();
    let top = b.push_face(plane_face([0.0, 0.0, height], [0.0, 0.0, 1.0]));
    let bot = b.push_face(plane_face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]));
    let rim = add_wall(&mut b, outer, height, theta, false);
    b.faces[top.0 as usize].outer = rim.top;
    b.faces[bot.0 as usize].outer = rim.bottom;
    for h in holes {
        let rim = add_wall(&mut b, h, height, theta, true);
        b.faces[top.0 as usize].inner.push(rim.top);
        b.faces[bot.0 as usize].inner.push(rim.bottom);
    }
    Ok(b)
}

fn plane_face(origin: Vec3, normal: Vec3) -> Face {
    Face { surface: Surface::Plane { origin, normal }, outward: true, outer: Vec::new(), inner: Vec::new() }
}

// outer outlines run counter-clockwise, holes clockwise, seen from above
fn add_wall(b: &mut Body, o: &Outline, h: f64, theta: f64, hole: bool) -> Rim {
    match o {
        Outline::Circle { center, radius } => {
            if center[0].hypot(center[1]) <= num!(length.same_geometry.solids_screw_mesh) {
                // a circle round the axis turns into itself: a plain cylinder
                let (et, eb, _) = b.add_circle_wall(*center, *radius, 0.0, h, hole);
                Rim { top: vec![(et, hole)], bottom: vec![(eb, !hole)] }
            } else {
                add_circle(b, *center, *radius, h, theta, hole)
            }
        }
        Outline::Path(p) => {
            let mut pts = p.to_vec();
            if (signed_area(&pts) > 0.0) == hole {
                pts.reverse();
            }
            let n = pts.len();
            let g: Vec<Seg> = (0..n).map(|i| Seg { from: pts[i], to: pts[(i + 1) % n], arc: None }).collect();
            add_ring(b, &g, h, theta)
        }
        Outline::Bent { start, sides } => {
            let mut g = bent::segs(*start, sides);
            if (bent::area(&g) > 0.0) == hole {
                g = bent::reverse(&g);
            }
            add_ring(b, &g, h, theta)
        }
    }
}

// a closed ring of lines and arcs (outer counter-clockwise, holes clockwise): the bottom and
// top rims, one helix per corner, one screw face per side
fn add_ring(b: &mut Body, g: &[Seg], h: f64, theta: f64) -> Rim {
    let n = g.len();
    let vb: Vec<VertexId> = g.iter().map(|s| b.push_vertex([s.from[0], s.from[1], 0.0])).collect();
    let vt: Vec<VertexId> = vb.iter().map(|&v| {
        let p = helix_at(b.pos(v), theta, h, 1.0);
        b.push_vertex(p)
    }).collect();
    let rim = |b: &mut Body, v: &[VertexId], top: bool| -> Vec<EdgeId> {
        (0..n)
            .map(|i| {
                let e = match g[i].arc {
                    None => Edge::Line { from: v[i], to: v[(i + 1) % n] },
                    Some((c, ccw)) => {
                        // the top rim is the bottom rim turned
                        let center = if top { helix_at([c[0], c[1], 0.0], theta, h, 1.0) } else { [c[0], c[1], 0.0] };
                        Edge::Arc {
                            from: v[i],
                            to: v[(i + 1) % n],
                            center,
                            axis: [0.0, 0.0, if ccw { 1.0 } else { -1.0 }],
                            radius: g[i].radius(),
                        }
                    }
                };
                b.push_edge(e)
            })
            .collect()
    };
    let eb = rim(b, &vb, false);
    let et = rim(b, &vt, true);
    let eh: Vec<EdgeId> = (0..n).map(|i| b.push_edge(Edge::Helix { from: vb[i], to: vt[i], angle: theta, rise: h })).collect();
    for i in 0..n {
        let j = (i + 1) % n;
        let s = &g[i];
        let gen = match s.arc {
            None => Generator::Line { from: [s.from[0], s.from[1], 0.0], to: [s.to[0], s.to[1], 0.0] },
            Some((c, _)) => Generator::Arc { center: c, z: 0.0, radius: s.radius(), start: ang(c, s.from), sweep: s.sweep() },
        };
        let outer = vec![(eb[i], false), (eh[j], false), (et[i], true), (eh[i], true)];
        b.push_face(Face { surface: Surface::Screw { gen, angle: theta, rise: h }, outward: true, outer, inner: Vec::new() });
    }
    Rim { top: et.iter().map(|&e| (e, false)).collect(), bottom: eb.iter().rev().map(|&e| (e, true)).collect() }
}

// a full circle off the axis: one screw face with a seam (the helix of the circle's start)
fn add_circle(b: &mut Body, c: [f64; 2], r: f64, h: f64, theta: f64, hole: bool) -> Rim {
    let vb = b.push_vertex([c[0] + r, c[1], 0.0]);
    let pt = helix_at(b.pos(vb), theta, h, 1.0);
    let vt = b.push_vertex(pt);
    let ct = helix_at([c[0], c[1], 0.0], theta, h, 1.0);
    let axis = [0.0, 0.0, 1.0];
    let eb = b.push_edge(Edge::Circle { center: [c[0], c[1], 0.0], axis, radius: r, vertex: vb });
    let et = b.push_edge(Edge::Circle { center: ct, axis, radius: r, vertex: vt });
    let eh = b.push_edge(Edge::Helix { from: vb, to: vt, angle: theta, rise: h });
    let sweep = if hole { -TAU } else { TAU };
    let gen = Generator::Arc { center: c, z: 0.0, radius: r, start: 0.0, sweep };
    let outer = if hole {
        vec![(eb, true), (eh, false), (et, false), (eh, true)]
    } else {
        vec![(eb, false), (eh, false), (et, true), (eh, true)]
    };
    b.push_face(Face { surface: Surface::Screw { gen, angle: theta, rise: h }, outward: true, outer, inner: Vec::new() });
    Rim { top: vec![(et, hole)], bottom: vec![(eb, !hole)] }
}

/// The closed outline `profile`, points [r, z] with r > 0, lying in the half plane through
/// the Z axis at angle 0, carried round the axis for `turns` turns (a fraction is allowed)
/// while it climbs `pitch` per turn (a negative pitch goes down). The two ends are flat: the
/// profile at the start and at the end. Refused: NotFinite; NotPositive (turns, pitch = 0, a
/// radius <= 0); TooFewPoints, ZeroLengthSide, SelfCrossing of the profile; SelfOverlap when
/// the profile is as high as the pitch and the sweep has a full turn or more; Unsupported
/// above 10000 turns.
pub fn helix(profile: &[[f64; 2]], pitch: f64, turns: f64) -> Result<Body, Refusal> {
    if !(pitch.is_finite() && turns.is_finite() && profile.iter().all(|p| p[0].is_finite() && p[1].is_finite())) {
        return Err(Refusal::NotFinite);
    }
    if turns <= 0.0 || pitch == 0.0 || profile.iter().any(|p| p[0] <= num!(length.lies_on.geom_tol)) {
        return Err(Refusal::NotPositive);
    }
    check_path(&Outline::Path(profile.to_vec()))?;
    let zs = profile.iter().map(|p| p[1]);
    let height = zs.clone().fold(f64::MIN, f64::max) - zs.fold(f64::MAX, f64::min);
    if turns >= 1.0 && height >= pitch.abs() - num!(length.smallest_size.solids_point_dist) {
        return Err(Refusal::SelfOverlap);
    }
    if turns > num!(angle.limit.solids_helix) {
        return Err(Refusal::Unsupported);
    }
    // clockwise in the (r, z) plane: then the normal S_u x S_s of every side points out
    let mut pts = profile.to_vec();
    if signed_area(&pts) > 0.0 {
        pts.reverse();
    }
    let n = pts.len();
    let (angle, rise) = (TAU * turns, pitch * turns);
    let mut b = Body::empty();
    let vs: Vec<VertexId> = pts.iter().map(|p| b.push_vertex([p[0], 0.0, p[1]])).collect();
    let ve: Vec<VertexId> = vs.iter().map(|&v| {
        let p = helix_at(b.pos(v), angle, rise, 1.0);
        b.push_vertex(p)
    }).collect();
    let es: Vec<EdgeId> = (0..n).map(|i| b.push_edge(Edge::Line { from: vs[i], to: vs[(i + 1) % n] })).collect();
    let ee: Vec<EdgeId> = (0..n).map(|i| b.push_edge(Edge::Line { from: ve[i], to: ve[(i + 1) % n] })).collect();
    let eh: Vec<EdgeId> = (0..n).map(|i| b.push_edge(Edge::Helix { from: vs[i], to: ve[i], angle, rise })).collect();
    let (sn, cs) = angle.sin_cos();
    let start = b.push_face(plane_face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]));
    let end = b.push_face(plane_face([0.0, 0.0, 0.0], [-sn, cs, 0.0]));
    b.faces[start.0 as usize].outer = es.iter().rev().map(|&e| (e, true)).collect();
    b.faces[end.0 as usize].outer = ee.iter().map(|&e| (e, false)).collect();
    for i in 0..n {
        let j = (i + 1) % n;
        let (p, q) = (pts[i], pts[j]);
        let gen = Generator::Line { from: [p[0], 0.0, p[1]], to: [q[0], 0.0, q[1]] };
        let outer = vec![(es[i], false), (eh[j], false), (ee[i], true), (eh[i], true)];
        b.push_face(Face { surface: Surface::Screw { gen, angle, rise }, outward: true, outer, inner: Vec::new() });
    }
    Ok(b)
}

// ---------------------------------------------------------------------------------------------
// vase: docs/research-spiral-vase.md. A point p of the section stands at the height z at
//     S(p, z) = k(z) R(t(z)) p + R(t(z)) q
// k: the scale, R(t): the turn, q: the shift of an inner wall (a fixed vector in mm, 0 outside).
// Only the four functions k cos t, k sin t, cos t, sin t depend on z. They are fitted once, all faces
// are made of them, so neighbours share their control points and no gap can open between them.

/// how a law goes from point to point
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Between {
    /// one curve without a kink and without a jump of curvature: the natural cubic spline. It passes through
    /// every point and may swing a little beyond the highest and the lowest one (`Law::range` tells how far)
    #[default]
    Smooth,
    /// straight from point to point, a visible ring in the wall at every point where the slope changes
    Straight,
}

/// a number as a function of the height, given by points
#[derive(Clone, Debug, PartialEq)]
pub struct Law {
    points: Vec<[f64; 2]>,
    // the second derivative at every point
    bend: Vec<f64>,
}

impl Law {
    /// through the points [z, value], z rising (at least two points); else NotFinite or LawPoints
    pub fn new(points: &[[f64; 2]], between: Between) -> Result<Law, Refusal> {
        if points.iter().flatten().any(|x| !x.is_finite()) {
            return Err(Refusal::NotFinite);
        }
        if points.len() < 2 || points.windows(2).any(|w| w[1][0] - w[0][0] <= num!(length.zero_edge.geom_tol)) {
            return Err(Refusal::LawPoints);
        }
        let n = points.len();
        let mut bend = vec![0.0; n];
        if between == Between::Smooth && n > 2 {
            // equal slopes at the inner points, no curvature at both ends: a system of three diagonals
            let h: Vec<f64> = points.windows(2).map(|w| w[1][0] - w[0][0]).collect();
            let rise: Vec<f64> = (0..n - 1).map(|i| (points[i + 1][1] - points[i][1]) / h[i]).collect();
            let (mut c, mut d) = (vec![0.0; n], vec![0.0; n]);
            for i in 1..n - 1 {
                let m = 2.0 * (h[i - 1] + h[i]) - h[i - 1] * c[i - 1];
                c[i] = h[i] / m;
                d[i] = (6.0 * (rise[i] - rise[i - 1]) - h[i - 1] * d[i - 1]) / m;
            }
            for i in (1..n - 1).rev() {
                bend[i] = d[i] - c[i] * bend[i + 1];
            }
        }
        Ok(Law { points: points.to_vec(), bend })
    }

    // the same value at every height
    pub(crate) fn still(height: f64, value: f64) -> Law {
        Law { points: vec![[0.0, value], [height, value]], bend: vec![0.0; 2] }
    }

    // the piece that holds z
    fn piece(&self, z: f64) -> usize {
        self.points.partition_point(|p| p[0] <= z).clamp(1, self.points.len() - 1) - 1
    }

    // value, slope and second derivative at z by the formula of the piece i
    fn on(&self, i: usize, z: f64) -> [f64; 3] {
        let ([z0, v0], [z1, v1]) = (self.points[i], self.points[i + 1]);
        let (m0, m1, h) = (self.bend[i], self.bend[i + 1], z1 - z0);
        let (a, b) = (z1 - z, z - z0);
        [
            (m0 * a * a * a + m1 * b * b * b) / (6.0 * h) + (v0 / h - m0 * h / 6.0) * a + (v1 / h - m1 * h / 6.0) * b,
            (m1 * b * b - m0 * a * a) / (2.0 * h) + (v1 - v0) / h - (m1 - m0) * h / 6.0,
            (m0 * a + m1 * b) / h,
        ]
    }

    /// value, slope and second derivative at z (at a kink: those above it)
    pub fn at(&self, z: f64) -> [f64; 3] {
        self.on(self.piece(z), z)
    }

    /// the places [z, value] of the smallest and of the largest value, also between the points
    pub fn range(&self) -> [[f64; 2]; 2] {
        self.range_from(self.points[0][0])
    }

    // the same above the height `low`
    pub(crate) fn range_from(&self, low: f64) -> [[f64; 2]; 2] {
        let mut all = vec![[low, self.at(low)[0]]];
        for i in 0..self.points.len() - 1 {
            let (z0, h) = (self.points[i][0], self.points[i + 1][0] - self.points[i][0]);
            all.push(self.points[i + 1]);
            // where the slope is 0: a t^2 + b t + c
            let (a, b, c) = ((self.bend[i + 1] - self.bend[i]) / (2.0 * h), self.bend[i], self.on(i, z0)[1]);
            let root = (b * b - 4.0 * a * c).max(0.0).sqrt();
            let q = -0.5 * (b + if b < 0.0 { -root } else { root });
            for t in [q / a, c / q] {
                if t > 0.0 && t < h {
                    all.push([z0 + t, self.on(i, z0 + t)[0]]);
                }
            }
        }
        all.retain(|p| p[0] >= low);
        let (mut least, mut most) = (all[0], all[0]);
        for p in all {
            least = if p[1] < least[1] { p } else { least };
            most = if p[1] > most[1] { p } else { most };
        }
        [least, most]
    }

    // the integral of f(value) from z = a to b; exact for polynomials f of the value up to degree 5
    fn integral(&self, a: f64, b: f64, f: &dyn Fn(f64) -> f64) -> f64 {
        let mut sum = 0.0;
        for i in 0..self.points.len() - 1 {
            let (z0, z1) = (self.points[i][0].max(a), self.points[i + 1][0].min(b));
            if z1 > z0 {
                let half = 0.5 * (z1 - z0);
                sum += crate::spline::gauss(8).iter().map(|(x, w)| w * f(self.on(i, z0 + half * (1.0 + x))[0])).sum::<f64>() * half;
            }
        }
        sum
    }

    // on a straight line from a to b, within `least`
    fn straight(&self, a: f64, b: f64, least: f64) -> bool {
        let (va, vb) = (self.on(self.piece(a), a)[0], self.at(b)[0]);
        (1..int!(samples.along.solids_rotation_error)).all(|i| {
            let x = f64::from(i) / 64.0;
            (self.at(a + (b - a) * x)[0] - (va + (vb - va) * x)).abs() <= least
        })
    }
}

/// what `vase` makes of a section
#[derive(Clone, Debug, PartialEq)]
pub struct Vase {
    pub height: f64,
    /// points [z, r]: the section at the height z is the drawn one scaled about the Z axis by r(z) / r(0). So the
    /// drawn section is the foot, and r may be a radius in mm or a plain factor. Empty: the same size everywhere
    pub radius: Vec<[f64; 2]>,
    /// points [z, degrees]: how far the section is turned there, counter-clockwise seen from +Z. Empty: no twist.
    /// An even twist is `[[0, 0], [height, degrees]]`
    pub twist: Vec<[f64; 2]>,
    /// for both laws
    pub between: Between,
    /// None: a solid body
    pub wall: Option<VaseWall>,
    /// largest distance (mm) of a spline wall from the true one (`GENERAL_TOLERANCE` is a good value)
    pub tolerance: f64,
}

/// an open vase
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VaseWall {
    /// measured horizontally and square to the outline, as a printer lays it; the same at every height. Square to the leaning
    /// wall itself it is `thickness * cos(lean)`
    pub thickness: f64,
    /// thickness of the solid bottom; 0: a tube, open below
    pub floor: f64,
}

/// a vase and what was measured on it
#[derive(Clone, Debug, PartialEq)]
pub struct VaseMade {
    pub body: Body,
    /// the wall faces outside, ring by ring from below, in the order of the sides of the section (counter-clockwise)
    pub outside: Vec<FaceId>,
    /// the wall faces inside, in the same order
    pub inside: Vec<FaceId>,
    pub bottom: FaceId,
    /// the flat top, or the rim of an open vase
    pub top: FaceId,
    /// the floor inside
    pub floor: Option<FaceId>,
    /// the places [z, scale] of the smallest and of the largest section; scale 1 is the drawn one
    pub scale: [[f64; 2]; 2],
    /// distance (mm) of the walls from the true ones, 0 when all of them are exact
    pub error: f64,
    /// polynomial pieces along the height, all rings outside together (0: no spline)
    pub pieces: usize,
    /// the volume by the closed formula, and that measured on the body minus it
    pub volume: f64,
    pub volume_gap: f64,
}

/// why there is no vase, and at which height
#[derive(Clone, Debug, PartialEq)]
pub struct VaseRefusal {
    pub why: Refusal,
    pub z: Option<f64>,
    pub text: String,
}

impl std::fmt::Display for VaseRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.why, self.text)
    }
}

impl std::error::Error for VaseRefusal {}

/// most polynomial pieces along one ring of walls
#[allow(dead_code)] const PIECES: usize = crate::numbers::DEFAULT.samples.along.solids_pieces as usize;

/// one side of a section, counter-clockwise round it: from p to q, straight, on an arc, or along a curve (section_curve.rs)
#[derive(Clone, Debug)]
pub(crate) struct Run {
    pub(crate) p: [f64; 2],
    pub(crate) q: [f64; 2],
    pub(crate) arc: Option<Bow>,
    pub(crate) bend: Option<Bend>,
}

/// centre, radius, angle at the start, signed sweep (a full circle: 2 pi, p = q)
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bow {
    pub(crate) c: [f64; 2],
    pub(crate) r: f64,
    pub(crate) from: f64,
    pub(crate) sweep: f64,
}

impl Run {
    fn full(c: [f64; 2], r: f64) -> Run {
        let p = [c[0] + r, c[1]];
        Run { p, q: p, arc: Some(Bow { c, r, from: 0.0, sweep: TAU }), bend: None }
    }

    // unit direction of travel at the part x of the way
    pub(crate) fn way(&self, x: f64) -> [f64; 2] {
        if let Some(b) = &self.bend {
            return b.way(x);
        }
        match self.arc {
            None => {
                let l = dist(self.p, self.q);
                [(self.q[0] - self.p[0]) / l, (self.q[1] - self.p[1]) / l]
            }
            Some(a) => {
                let (s, c) = (a.from + a.sweep * x).sin_cos();
                [-s * a.sweep.signum(), c * a.sweep.signum()]
            }
        }
    }

    pub(crate) fn at(&self, x: f64) -> [f64; 2] {
        if let Some(b) = &self.bend {
            return if x <= 0.0 { self.p } else if x >= 1.0 { self.q } else { b.at(x) };
        }
        match self.arc {
            None => [self.p[0] + (self.q[0] - self.p[0]) * x, self.p[1] + (self.q[1] - self.p[1]) * x],
            Some(a) => {
                let (s, c) = (a.from + a.sweep * x).sin_cos();
                [a.c[0] + a.r * c, a.c[1] + a.r * s]
            }
        }
    }

    pub(crate) fn is_full(&self) -> bool {
        self.arc.is_some_and(|a| a.sweep >= TAU)
    }

    fn distance(&self, p: [f64; 2]) -> f64 {
        if let Some(b) = &self.bend {
            return b.nearest(p).0;
        }
        match self.arc {
            None => seg_point_dist(self.p, self.q, p),
            Some(a) if self.is_full() => (dist(a.c, p) - a.r).abs(),
            Some(a) => match (Seg { from: self.p, to: self.q, arc: Some((a.c, a.sweep > 0.0)) }).prim() {
                Prim::Arc(x) => x.point_dist(p),
                Prim::Seg(..) => f64::INFINITY,
            },
        }
    }
}

/// `validate` of a section, also of one with curves
pub(crate) fn valid(o: &Outline, height: f64) -> Result<(), Refusal> {
    if !crate::curved::has_curve(o) {
        return validate(o, &[], height);
    }
    if !height.is_finite() {
        return Err(Refusal::NotFinite);
    }
    if height <= 0.0 {
        return Err(Refusal::NotPositive);
    }
    crate::section_curve::ways(o).map(|_| ())
}

// the sides of a valid outline, counter-clockwise
pub(crate) fn runs(o: &Outline) -> Vec<Run> {
    if crate::curved::has_curve(o) {
        return crate::section_curve::ways(o).unwrap_or_default().into_iter().map(|w| match w {
            Way::Line(p, q) => Run { p, q, arc: None, bend: None },
            Way::Arc { p, q, c, r, from, sweep } => Run { p, q, arc: Some(Bow { c, r, from, sweep }), bend: None },
            Way::Curve { p, q, bend } => Run { p, q, arc: None, bend: Some(bend) },
        }).collect();
    }
    let mut g: Vec<Seg> = match o {
        Outline::Circle { center, radius } => return vec![Run::full(*center, *radius)],
        Outline::Path(p) => (0..p.len()).map(|i| Seg { from: p[i], to: p[(i + 1) % p.len()], arc: None }).collect(),
        Outline::Bent { start, sides } => bent::segs(*start, sides),
    };
    if bent::area(&g) < 0.0 {
        g = bent::reverse(&g);
    }
    let bow = |s: &Seg| s.arc.map(|(c, _)| Bow { c, r: s.radius(), from: ang(c, s.from), sweep: s.sweep() });
    g.iter().map(|s| Run { p: s.from, q: s.to, arc: bow(s), bend: None }).collect()
}

fn outline_of(g: &[Run]) -> Outline {
    if g.len() == 1 {
        if let Some(a) = g[0].arc {
            return Outline::Circle { center: a.c, radius: a.r };
        }
    }
    if g.iter().all(|r| r.arc.is_none()) {
        return Outline::Path(g.iter().map(|r| r.p).collect());
    }
    let side = |r: &Run| match r.arc {
        None => Side::Line(r.q),
        Some(a) => Side::Arc { to: r.q, center: a.c, ccw: a.sweep > 0.0 },
    };
    Outline::Bent { start: g[0].p, sides: g.iter().map(side).collect() }
}

// area, length, and the number C with which the area of the outline moved inwards by d is A - P d + C d^2: half the
// angle of every arc, the tangent of half the angle of every corner (left turns +)
fn sums(g: &[Run]) -> [f64; 3] {
    let n = g.len();
    let (mut a, mut p, mut c) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (r, next) = (&g[i], &g[(i + 1) % n]);
        a += 0.5 * (r.p[0] * r.q[1] - r.q[0] * r.p[1]);
        match r.arc {
            None if r.bend.is_some() => {
                let [x, y, z] = r.bend.as_ref().map_or([0.0; 3], Bend::sums);
                (a, p, c) = (a + x, p + y, c + 0.5 * z);
            }
            None => p += dist(r.p, r.q),
            Some(b) => {
                a += 0.5 * b.r * b.r * (b.sweep - b.sweep.sin());
                p += b.r * b.sweep.abs();
                c += 0.5 * b.sweep;
            }
        }
        if !r.is_full() {
            let (s, t) = (r.way(1.0), next.way(0.0));
            let turn = (s[0] * t[1] - s[1] * t[0]).atan2(s[0] * t[0] + s[1] * t[1]);
            c += (0.5 * turn).tan();
        }
    }
    [a, p, c]
}

// the corner between two sides: does the outline go on smoothly there, and is an arc or a curve beside it
pub(crate) fn corner(a: &Run, b: &Run) -> (bool, bool) {
    let (s, t) = (a.way(1.0), b.way(0.0));
    ((s[0] * t[1] - s[1] * t[0]).abs() < num!(angle.parallel.boolean), [a, b].iter().any(|r| r.arc.is_some() || r.bend.is_some()))
}

// where the lines or circles of two moved sides cross, nearest to a guess
fn crossing(a: &Run, b: &Run, guess: [f64; 2]) -> Option<[f64; 2]> {
    let near = |x: [f64; 2], y: [f64; 2]| if dist(x, guess) <= dist(y, guess) { x } else { y };
    let line_circle = |l: &Run, k: Bow| {
        let u = l.way(0.0);
        let f = (k.c[0] - l.p[0]) * u[0] + (k.c[1] - l.p[1]) * u[1];
        let foot = [l.p[0] + f * u[0], l.p[1] + f * u[1]];
        let h = (k.r * k.r - dist(foot, k.c).powi(2)).max(-num!(guard.clamp.solids_crossing));
        let h = if h < 0.0 { return None } else { h.sqrt() };
        Some(near([foot[0] + h * u[0], foot[1] + h * u[1]], [foot[0] - h * u[0], foot[1] - h * u[1]]))
    };
    match (a.arc, b.arc) {
        (None, None) => None,
        (None, Some(k)) => line_circle(a, k),
        (Some(k), None) => line_circle(b, k),
        (Some(j), Some(k)) => {
            let d = dist(j.c, k.c);
            let x = (d * d + j.r * j.r - k.r * k.r) / (2.0 * d);
            let h = j.r * j.r - x * x;
            if !(h >= 0.0) {
                return None;
            }
            let (h, u) = (h.sqrt(), [(k.c[0] - j.c[0]) / d, (k.c[1] - j.c[1]) / d]);
            let foot = [j.c[0] + x * u[0], j.c[1] + x * u[1]];
            Some(near([foot[0] - h * u[1], foot[1] + h * u[0]], [foot[0] + h * u[1], foot[1] - h * u[0]]))
        }
    }
}

// the same where a curve is beside the corner: the outline must turn outwards there (moved inwards the sides are cut shorter; a curve
// cannot be drawn on). The point, and for a curve the parameter where it ends (of a) and starts (of b)
fn crossing_curves(a: &Run, b: &Run) -> Option<([f64; 2], [f64; 2])> {
    let (s, t) = (a.way(1.0), b.way(0.0));
    if s[0] * t[1] - s[1] * t[0] <= 0.0 {
        return None;
    }
    // a point of a side and its derivative: along a line by the length, round an arc by the angle, on a curve by its parameter
    let walk = |r: &Run, x: f64| -> ([f64; 2], [f64; 2]) {
        match (&r.bend, r.arc) {
            (Some(b), _) => b.walk(x),
            (_, Some(k)) => ([k.c[0] + k.r * x.cos(), k.c[1] + k.r * x.sin()], [-k.r * x.sin(), k.r * x.cos()]),
            _ => {
                let w = r.way(0.0);
                ([r.p[0] + x * w[0], r.p[1] + x * w[1]], w)
            }
        }
    };
    let mut x = match (&a.bend, a.arc) { (Some(b), _) => b.r[1], (_, Some(k)) => k.from + k.sweep, _ => dist(a.p, a.q) };
    let mut y = match (&b.bend, b.arc) { (Some(b), _) => b.r[0], (_, Some(k)) => k.from, _ => 0.0 };
    for _ in 0..int!(steps.bisection.solids_back) {
        let ((p, u), (q, v)) = (walk(a, x), walk(b, y));
        let (e, det) = ([q[0] - p[0], q[1] - p[1]], u[0] * v[1] - u[1] * v[0]);
        if e[0].hypot(e[1]) <= num!(iterate.residual.defeature_meets) {
            let whole = |r: &Run, x: f64| r.bend.as_ref().is_none_or(|b| x > b.r[0] && x < b.r[1]);
            return (whole(a, x) && whole(b, y)).then_some((p, [x, y]));
        }
        if det.abs() < num!(relative.degenerate.solids) {
            return None;
        }
        // (e = x' u - y' v)
        let (mut dx, mut dy) = ((e[0] * v[1] - e[1] * v[0]) / det, (e[0] * u[1] - e[1] * u[0]) / det);
        // a curve is left by a fifth of itself at most
        for (r, z, d) in [(a, x, &mut dx), (b, y, &mut dy)] {
            if let Some(b) = &r.bend {
                let most = num!(march.step.solids_fit) * (b.r[1] - b.r[0]);
                *d = (z + d.clamp(-most, most)).clamp(b.r[0], b.r[1]) - z;
            }
        }
        (x, y) = (x + dx, y + dy);
    }
    None
}

// the sides moved inwards by d > 0, one for each; None: one folds or vanishes, or two of them meet
pub(crate) fn moved_in(g: &[Run], d: f64) -> Option<Vec<Run>> {
    let n = g.len();
    if g[0].is_full() {
        let a = g[0].arc?;
        return (a.r - d > num!(length.smallest_size.geom_tol)).then(|| vec![Run::full(a.c, a.r - d)]);
    }
    // the lines and circles
    let mut out = Vec::with_capacity(n);
    for r in g {
        let mut m = r.clone();
        if let Some(b) = &mut m.bend {
            if !b.holds(d) {
                return None;
            }
            b.d += d;
            (m.p, m.q) = (b.walk(b.r[0]).0, b.walk(b.r[1]).0);
        } else if let Some(a) = &mut m.arc {
            a.r -= d * a.sweep.signum();
            if a.r <= num!(length.smallest_size.geom_tol) {
                return None;
            }
        } else {
            let w = r.way(0.0);
            m.p = [r.p[0] - d * w[1], r.p[1] + d * w[0]];
            m.q = [r.q[0] - d * w[1], r.q[1] + d * w[0]];
        }
        out.push(m);
    }
    // the corners
    let mut at = Vec::with_capacity(n);
    for i in 0..n {
        let j = (i + n - 1) % n;
        let (s, t, p) = (g[j].way(1.0), g[i].way(0.0), g[i].p);
        let k = d / (1.0 + s[0] * t[0] + s[1] * t[1]);
        let plain = [p[0] - k * (s[1] + t[1]), p[1] + k * (s[0] + t[0])];
        let (smooth, round) = corner(&g[j], &g[i]);
        if !smooth && (g[j].bend.is_some() || g[i].bend.is_some()) {
            let (p, [x, y]) = crossing_curves(&out[j], &out[i])?;
            if let Some(b) = &mut out[j].bend {
                b.r[1] = x;
            }
            if let Some(b) = &mut out[i].bend {
                b.r[0] = y;
            }
            at.push(p);
            continue;
        }
        at.push(if smooth || !round { plain } else { crossing(&out[j], &out[i], plain)? });
    }
    for i in 0..n {
        let (p, q) = (at[i], at[(i + 1) % n]);
        let m = &mut out[i];
        (m.p, m.q) = (p, q);
        if let Some(b) = &m.bend {
            if !(b.r[1] - b.r[0] > 0.0 && dist(p, q) > num!(length.same_point.geom_tol)) {
                return None;
            }
        } else if let Some(a) = &mut m.arc {
            // how far the two ends moved round the centre
            let gone = |new: f64, old: f64| (new - old + PI).rem_euclid(TAU) - PI;
            let (x, y) = (ang(a.c, p), ang(a.c, q));
            let from = gone(x, a.from);
            let sweep = a.sweep + gone(y, a.from + a.sweep) - from;
            if sweep * a.sweep.signum() * a.r <= num!(length.zero_edge.geom_tol) {
                return None;
            }
            (a.from, a.sweep) = (a.from + from, sweep);
        } else {
            let w = g[i].way(0.0);
            if (q[0] - p[0]) * w[0] + (q[1] - p[1]) * w[1] <= num!(length.zero_edge.geom_tol) {
                return None;
            }
        }
    }
    if out.iter().all(|r| r.bend.is_none()) {
        check_path(&outline_of(&out)).ok()?;
    }
    // nowhere nearer to the old outline than d
    let near = |p: [f64; 2]| g.iter().map(|r| r.distance(p)).fold(f64::INFINITY, f64::min);
    (sums(&out)[0] > 0.0 && out.iter().all(|r| {
        let m = if r.bend.is_some() { 64 } else { 8 };
        (0..m).all(|k| near(r.at(f64::from(k) / f64::from(m))) >= d - num!(length.contact.spline))
    })).then_some(out)
}

/// The outline moved inwards by `d` mm (parallel to itself): lines stay lines, an arc keeps its centre, sharp corners stay
/// sharp. The result runs counter-clockwise, side by side like the given one. Refused: as the outline of `prism`;
/// NotPositive (d); WallTooThick when a side vanishes or two parts of the outline meet.
///
/// Unsupported: an outline with a curve (moved, it is no curve of the kinds an outline has).
pub fn inset(outline: &Outline, d: f64) -> Result<Outline, Refusal> {
    validate(outline, &[], d)?;
    if crate::curved::has_curve(outline) {
        return Err(Refusal::Unsupported);
    }
    moved_in(&runs(outline), d).map(|g| outline_of(&g)).ok_or(Refusal::WallTooThick)
}

/// the largest distance of the outline from the Z axis: the radius a designer calls its size
pub fn reach(outline: &Outline) -> f64 {
    let mut far = 0.0f64;
    for r in runs(outline) {
        far = far.max(r.p[0].hypot(r.p[1])).max(r.q[0].hypot(r.q[1]));
        if let Some(b) = &r.bend {
            // the farthest of many places, then between its neighbours
            let at = |x: f64| { let p = b.at(x.clamp(0.0, 1.0)); p[0].hypot(p[1]) };
            let best = b.places().max_by(|x, y| at(*x).total_cmp(&at(*y))).unwrap_or(0.0);
            let h = 1.0 / b.places().count().max(2) as f64;
            let (mut lo, mut hi) = (best - 2.0 * h, best + 2.0 * h);
            for _ in 0..int!(steps.bisection.solids_back) {
                let (x, y) = (lo + 0.382 * (hi - lo), lo + 0.618 * (hi - lo));
                if at(x) >= at(y) { hi = y } else { lo = x }
            }
            far = far.max(at(best)).max(at(0.5 * (lo + hi)));
        }
        if let Some(a) = r.arc {
            let top = a.c[1].atan2(a.c[0]);
            if a.sweep >= TAU || Arc2::new(if a.sweep > 0.0 { r.p } else { r.q }, if a.sweep > 0.0 { r.q } else { r.p }, a.c, true).on(top) {
                far = far.max(a.c[0].hypot(a.c[1]) + a.r);
            }
        }
    }
    far
}

/// the outline made `factor` (> 0) times as large about the origin
pub fn scaled(outline: &Outline, factor: f64) -> Outline {
    let f = |p: &[f64; 2]| [p[0] * factor, p[1] * factor];
    match outline {
        Outline::Path(p) => Outline::Path(p.iter().map(f).collect()),
        Outline::Circle { center, radius } => Outline::Circle { center: f(center), radius: radius * factor },
        Outline::Bent { start, sides } => {
            let side = |s: &Side| match s {
                Side::Line(t) => Side::Line(f(t)),
                Side::Arc { to, center, ccw } => Side::Arc { to: f(to), center: f(center), ccw: *ccw },
                Side::Curve(c) => Side::Curve(c.mapped(|p| f(&p))),
            };
            Outline::Bent { start: f(start), sides: sides.iter().map(side).collect() }
        }
    }
}

/// a closed path of points with every corner rounded by an arc of the radius `round` (0: left sharp). Refused: as
/// `prism`; NotPositive (round < 0); RoundTooLarge when two round corners do not fit on the side between them.
pub fn rounded(points: &[[f64; 2]], round: f64) -> Result<Outline, Refusal> {
    let path = Outline::Path(points.to_vec());
    if !finite(&path) || !round.is_finite() {
        return Err(Refusal::NotFinite);
    }
    if round < 0.0 {
        return Err(Refusal::NotPositive);
    }
    check_path(&path)?;
    if round <= num!(length.smallest_size.geom_tol) {
        return Ok(path);
    }
    let n = points.len();
    let g: Vec<Run> = (0..n).map(|i| Run { p: points[i], q: points[(i + 1) % n], arc: None, bend: None }).collect();
    // at every corner: how much of both sides the arc takes, and the turn
    let cut: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let (s, t) = (g[(i + n - 1) % n].way(0.0), g[i].way(0.0));
            let turn = (s[0] * t[1] - s[1] * t[0]).atan2(s[0] * t[0] + s[1] * t[1]);
            (round * (0.5 * turn.abs()).tan(), turn)
        })
        .collect();
    let on = |r: &Run, l: f64| { let w = r.way(0.0); [r.p[0] + l * w[0], r.p[1] + l * w[1]] };
    let mut start = None;
    let mut sides: Vec<Side> = Vec::new();
    for i in 0..n {
        let (before, here) = (&g[(i + n - 1) % n], &g[i]);
        let (l, turn) = cut[i];
        let left = dist(here.p, here.q) - l - cut[(i + 1) % n].0;
        if left < -num!(length.zero_edge.geom_tol) {
            return Err(Refusal::RoundTooLarge);
        }
        let a = on(before, dist(before.p, before.q) - l);
        let first = *start.get_or_insert(a);
        if turn.abs() > num!(angle.full_turn.solids) {
            let (w, s) = (before.way(0.0), round * turn.signum());
            sides.push(Side::Arc { to: on(here, l), center: [a[0] - s * w[1], a[1] + s * w[0]], ccw: turn > 0.0 });
        }
        if left > num!(length.zero_edge.geom_tol) {
            let end = if i + 1 == n { first } else { on(here, l + left) };
            sides.push(Side::Line(end));
        }
    }
    let out = Outline::Bent { start: start.ok_or(Refusal::TooFewPoints)?, sides };
    check_path(&out)?;
    Ok(out)
}

/// A star with `points` tips on the circle of the radius `outer`, the first on the X axis, and as many inner corners
/// half way between them on the circle `inner` (<= outer). `round` > 0 rounds all corners, tips and inner ones, with this radius;
/// the round tips then end a little inside `outer` (`reach` tells where). Refused: TooFewPoints (< 3), NotPositive (a
/// radius, inner > outer), and as `rounded`.
pub fn star(points: usize, outer: f64, inner: f64, round: f64) -> Result<Outline, Refusal> {
    if !(outer.is_finite() && inner.is_finite() && round.is_finite()) {
        return Err(Refusal::NotFinite);
    }
    if points < 3 {
        return Err(Refusal::TooFewPoints);
    }
    if inner <= 0.0 || inner > outer {
        return Err(Refusal::NotPositive);
    }
    let at = |i: usize| {
        let (s, c) = (PI * i as f64 / points as f64).sin_cos();
        let r = if i % 2 == 0 { outer } else { inner };
        [r * c, r * s]
    };
    rounded(&(0..2 * points).map(at).collect::<Vec<_>>(), round)
}

/// A smooth wavy circle: `n` waves outwards to the radius `radius` and as many inwards to `radius - depth`, the first
/// outward one on the X axis. It is made of 2 n arcs, all of ONE radius x, turned outwards and inwards by turns and tangent
/// where they meet. The outward circles stand on the circle R = radius - x, the inward ones half way between on D = radius -
/// depth + x, and two circles of the radius x touch when their centres are 2 x apart:
/// `R^2 + D^2 - 2 R D cos(pi/n) = (2 x)^2`, a quadratic equation for x with one positive solution. Shallow waves are therefore long
/// round tops with short dents. Refused: TooFewPoints (n < 2), NotPositive (depth not between 0 and radius), SelfCrossing (waves
/// so deep that they run into each other).
pub fn lobes(n: usize, radius: f64, depth: f64) -> Result<Outline, Refusal> {
    if !(radius.is_finite() && depth.is_finite()) {
        return Err(Refusal::NotFinite);
    }
    if n < 2 {
        return Err(Refusal::TooFewPoints);
    }
    if depth <= 0.0 || radius <= depth {
        return Err(Refusal::NotPositive);
    }
    let half = PI / n as f64;
    let (c, low) = (half.cos(), radius - depth);
    // (1 - c) x^2 + (1 + c) depth x - m = 0
    let m = 0.5 * (radius * radius + low * low - 2.0 * radius * low * c);
    let b = (1.0 + c) * depth;
    let x = 2.0 * m / (b + (b * b + 4.0 * (1.0 - c) * m).sqrt());
    let center = |i: usize| {
        let (s, c) = (half * i as f64).sin_cos();
        let r = if i % 2 == 0 { radius - x } else { low + x };
        [r * c, r * s]
    };
    // they touch in the middle between the centres
    let joint = |i: usize| {
        let (a, b) = (center(i), center((i + 1) % (2 * n)));
        [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]
    };
    let sides = (0..2 * n).map(|i| Side::Arc { to: joint(i), center: center(i), ccw: i % 2 == 0 }).collect();
    let out = Outline::Bent { start: joint(2 * n - 1), sides };
    check_path(&out)?;
    Ok(out)
}

/// the four functions k cos t, k sin t, cos t, sin t on one stretch of the height, as splines
struct Rail {
    degree: usize,
    knots: Vec<f64>,
    mults: Vec<usize>,
    coef: Vec<[f64; 4]>,
    /// the height of every control point
    z: Vec<f64>,
    /// how far a wall point is off at most (mm)
    error: f64,
}

// values, slopes and second derivatives of the four functions
fn four(k: [f64; 3], t: [f64; 3]) -> [[f64; 4]; 3] {
    let [t, w, v] = t.map(f64::to_radians);
    let (s, c) = t.sin_cos();
    let (c1, s1) = (-w * s, w * c);
    let (c2, s2) = (-v * s - w * w * c, v * c - w * w * s);
    [
        [k[0] * c, k[0] * s, c, s],
        [k[1] * c + k[0] * c1, k[1] * s + k[0] * s1, c1, s1],
        [k[2] * c + 2.0 * k[1] * c1 + k[0] * c2, k[2] * s + 2.0 * k[1] * s1 + k[0] * s2, c2, s2],
    ]
}

// k: scale, t: degrees; from the height a to b; `far`: largest distance of the section from the axis, largest shift.
// Pieces of degree 5 that take values, slopes and second derivatives of both ends (so the wall has no jump of
// curvature), with joints at the points of the laws. Err: the height where it stays too coarse
fn rail(k: &Law, t: &Law, a: f64, b: f64, far: [f64; 2], tol: f64) -> Result<Rail, f64> {
    let size = far[0].max(far[1]).max(num!(length.smallest_size.sheet_app));
    let still = |z: f64| (t.at(z)[0] - t.at(a)[0]).to_radians().abs() * size <= num!(iterate.residual.boolean_edge_through);
    if (1..=int!(samples.along.solids_rotation_error)).all(|i| still(a + (b - a) * f64::from(i) / int!(samples.along.solids_rotation_error, usize) as f64)) && k.straight(a, b, num!(length.lies_on.solids)) {
        // no turn, a straight profile: exact
        let ends = [a, b].map(|z| four([k.at(z)[0], 0.0, 0.0], [t.at(a)[0], 0.0, 0.0])[0]);
        return Ok(Rail { degree: 1, knots: vec![a, b], mults: vec![2, 2], coef: ends.to_vec(), z: vec![a, b], error: 0.0 });
    }
    let mut joints: Vec<f64> = k.points.iter().chain(&t.points).map(|p| p[0]).filter(|z| *z > a + num!(length.same_point.geom_tol) && *z < b - num!(length.same_point.geom_tol)).collect();
    joints.extend([a, b]);
    joints.sort_by(f64::total_cmp);
    joints.dedup_by(|x, y| (*x - *y).abs() <= num!(length.same_point.geom_tol));
    // the six control values of every piece
    let mut knots = vec![a];
    let mut nets: Vec<[[f64; 4]; 6]> = Vec::new();
    let mut error = 0.0f64;
    for w in joints.windows(2) {
        let (i, j) = (k.piece(0.5 * (w[0] + w[1])), t.piece(0.5 * (w[0] + w[1])));
        let truth = |z: f64| four(k.on(i, z), t.on(j, z));
        let mut n = 1usize;
        loop {
            let at = |m: usize| w[0] + (w[1] - w[0]) * m as f64 / n as f64;
            let mut worst = 0.0f64;
            let mut made = Vec::with_capacity(n);
            for m in 0..n {
                let (z0, z1) = (at(m), at(m + 1));
                let (l, f, g) = (z1 - z0, truth(z0), truth(z1));
                let net: [[f64; 4]; 6] = std::array::from_fn(|q| std::array::from_fn(|x| {
                    let (p1, p4) = (f[0][x] + f[1][x] * l / 5.0, g[0][x] - g[1][x] * l / 5.0);
                    match q {
                        0 => f[0][x],
                        1 => p1,
                        2 => f[2][x] * l * l / 20.0 + 2.0 * p1 - f[0][x],
                        3 => g[2][x] * l * l / 20.0 + 2.0 * p4 - g[0][x],
                        4 => p4,
                        _ => g[0][x],
                    }
                }));
                for y in 1..int!(samples.along.solids_fits) {
                    let y = f64::from(y) / 16.0;
                    let b = [1.0, 5.0, 10.0, 10.0, 5.0, 1.0];
                    let v = truth(z0 + l * y)[0];
                    let off: [f64; 4] = std::array::from_fn(|x| (0..6).map(|q| b[q] * y.powi(q as i32) * (1.0 - y).powi(5 - q as i32) * net[q][x]).sum::<f64>() - v[x]);
                    worst = worst.max(off[0].hypot(off[1]) * far[0] + off[2].hypot(off[3]) * far[1]);
                }
                made.push(net);
            }
            // (a little below: the largest error may stand between the places looked at)
            if worst <= num!(relative.factor_on_tolerance.solids_rail) * tol {
                error = error.max(worst / num!(relative.factor_on_tolerance.solids_rail));
                knots.extend((1..=n).map(at));
                nets.extend(made);
                break;
            }
            // the error falls with the sixth power of the length
            n = ((n as f64 * (worst / (num!(relative.factor_on_tolerance.solids_rail) * tol)).powf(1.0 / 6.0)).ceil() as usize).max(n + 1);
            if !(worst.is_finite() && n + nets.len() <= int!(samples.along.solids_pieces, usize)) {
                return Err(w[0]);
            }
        }
    }
    // knots taken three times are enough for a curve of degree 5 without a jump of curvature. Its control values are the
    // polar forms of the pieces: of a piece from a to b after one from x to a, f(x a a a b), f(a a a b b), f(a a b b b)
    let n = nets.len();
    let mix = |p: [f64; 4], q: [f64; 4], s: f64| -> [f64; 4] { std::array::from_fn(|x| p[x] + s * (q[x] - p[x])) };
    let mut coef = vec![nets[0][0], nets[0][1]];
    for (i, net) in nets.iter().enumerate() {
        if i > 0 {
            coef.push(mix(net[1], net[2], (knots[i - 1] - knots[i]) / (knots[i + 1] - knots[i])));
        }
        coef.extend([net[2], net[3]]);
    }
    coef.extend([nets[n - 1][4], nets[n - 1][5]]);
    let mut mults = vec![3; n + 1];
    (mults[0], mults[n]) = (6, 6);
    let flat: Vec<f64> = knots.iter().zip(&mults).flat_map(|(z, &m)| std::iter::repeat(*z).take(m)).collect();
    // z runs evenly with the parameter: the mean of five knots
    let z = (0..coef.len()).map(|i| flat[i + 1..i + 6].iter().sum::<f64>() / 5.0).collect();
    Ok(Rail { degree: 5, knots, mults, coef, z, error })
}

/// a place of the section: p is scaled and turned, q only turned; w: the weight of the control point
#[derive(Clone, Copy)]
struct Place {
    p: [f64; 2],
    q: [f64; 2],
    w: f64,
}

impl Place {
    fn at(&self, f: &[f64; 4], z: f64) -> Vec3 {
        let (p, q) = (self.p, self.q);
        [f[0] * p[0] - f[1] * p[1] + f[2] * q[0] - f[3] * q[1], f[1] * p[0] + f[0] * p[1] + f[3] * q[0] + f[2] * q[1], z]
    }
}

/// what one side of the section becomes: its control points; for an arc its centre, its radius as r[0] k + r[1], its sweep; for a
/// curve degree, knots and multiplicities along it, and the curve itself where the wall holds it exactly
struct Strip {
    row: Vec<Place>,
    arc: Option<([f64; 2], [f64; 2], f64)>,
    along: Option<(usize, Vec<f64>, Vec<usize>)>,
    exact: Option<Bend>,
}

impl Strip {
    fn is_full(&self) -> bool {
        self.arc.is_some_and(|a| a.2.abs() >= TAU)
    }
}

// the control points of a side: two of a line, 2 m + 1 of an arc in m pieces of a quarter turn at most
fn net(r: &Run, m: usize) -> Vec<([f64; 2], f64)> {
    let Some(a) = r.arc else { return vec![(r.p, 1.0), (r.q, 1.0)] };
    let h = a.sweep / m as f64;
    (0..=2 * m)
        .map(|j| {
            let w = if j % 2 == 1 { (0.5 * h).cos() } else { 1.0 };
            let (s, c) = (a.from + 0.5 * h * j as f64).sin_cos();
            let on = [a.c[0] + a.r / w * c, a.c[1] + a.r / w * s];
            (if j == 0 { r.p } else if j == 2 * m { r.q } else { on }, w)
        })
        .collect()
}

// the strips of a section. `inner`: the section moved inwards by some distance and the wanted thickness over that distance;
// corners and arcs move evenly with it. `back`: walked the other way (the walls of a hollow)
//
// A curve moved inwards is followed within `tol`: how far it is off at most comes back in `error` (`wide`: the largest scale)
fn strips(g: &[Run], inner: Option<(&[Run], f64)>, back: bool, wide: f64, tol: f64, error: &mut f64) -> Option<Vec<Strip>> {
    let curve = |i: usize, b: &Bend| -> Option<Strip> {
        let moved = inner.map(|(h, part)| (&h[i], part));
        if moved.is_none() && b.d == 0.0 && b.k == 1.0 {
            let c = &b.c.spline;
            let row = c.points.iter().enumerate().map(|(i, p)| Place { p: [p[0], p[1]], q: [0.0; 2], w: c.weights.as_ref().map_or(1.0, |w| w[i]) }).collect();
            return Some(Strip { row, arc: None, along: Some((c.degree, c.knots.clone(), c.mults.clone())), exact: Some(b.clone()) });
        }
        // the shift at the scale 1 of a wall that keeps its width: how far the inner section stands from the outer one, times the part
        let (r, shift) = match moved {
            Some((h, part)) => (h, part * h.bend.as_ref()?.d),
            None => (&g[i], b.d),
        };
        let f = if moved.is_some() { b.followed(wide, shift.abs(), tol)? } else { b.followed(1.0 * wide, shift.abs() * wide, tol)? };
        *error = error.max(f.error);
        let n = f.c.len();
        let row = (0..n)
            .map(|k| {
                let q = [shift * f.n[k][0], shift * f.n[k][1]];
                // the ends are the corners, number for number
                let end = if k == 0 { Some((g[i].p, r.p)) } else if k + 1 == n { Some((g[i].q, r.q)) } else { None };
                match (moved, end) {
                    (Some((_, part)), Some((p, h))) => Place { p, q: [part * (h[0] - p[0]), part * (h[1] - p[1])], w: 1.0 },
                    (Some(_), None) => Place { p: f.c[k], q, w: 1.0 },
                    (None, Some((_, h))) => Place { p: h, q: [0.0; 2], w: 1.0 },
                    (None, None) => Place { p: [f.c[k][0] + q[0], f.c[k][1] + q[1]], q: [0.0; 2], w: 1.0 },
                }
            })
            .collect();
        Some(Strip { row, arc: None, along: Some((5, f.knots, f.mults)), exact: None })
    };
    let bends: Vec<Option<Strip>> = {
        let mut curve = curve;
        g.iter().enumerate().map(|(i, r)| match &r.bend { Some(b) => curve(i, b).map(Some), None => Some(None) }).collect::<Option<Vec<_>>>()?
    };
    let mut out: Vec<Strip> = g
        .iter()
        .enumerate()
        .zip(bends)
        .map(|((i, r), bend)| {
            if let Some(s) = bend {
                return s;
            }
            let m = r.arc.map_or(1, |a| (a.sweep.abs() / FRAC_PI_2 - num!(param.range_end.solids)).ceil().max(1.0) as usize);
            let mut row: Vec<Place> = net(r, m).iter().map(|&(p, w)| Place { p, q: [0.0; 2], w }).collect();
            let mut arc = r.arc.map(|a| (a.c, [a.r, 0.0], a.sweep));
            if let Some((h, part)) = inner {
                for (x, (p, _)) in row.iter_mut().zip(net(&h[i], m)) {
                    x.q = [part * (p[0] - x.p[0]), part * (p[1] - x.p[1])];
                }
                if let (Some(a), Some(b)) = (&mut arc, h[i].arc) {
                    a.1[1] = part * (b.r - a.1[0]);
                }
            }
            Strip { row, arc, along: None, exact: None }
        })
        .collect();
    if back {
        out.reverse();
        for s in &mut out {
            s.row.reverse();
            if let Some(a) = &mut s.arc {
                a.2 = -a.2;
            }
            if let Some((_, knots, mults)) = &mut s.along {
                let (a, b) = (knots[0], knots[knots.len() - 1]);
                *knots = knots.iter().rev().map(|k| a + b - k).collect();
                mults.reverse();
            }
            // (the curve of the edges is that of the control points then)
            s.exact = None;
        }
    }
    Some(out)
}

/// the walls laid over one outline, ring upon ring
struct Walls {
    faces: Vec<Vec<FaceId>>,
    top: Loop,
    bottom: Loop,
}

// the strips along the rails (counter-clockwise: an outside, clockwise: a hollow)
fn lay_walls(b: &mut Body, g: &[Strip], rails: &[Rail]) -> Walls {
    let n = g.len();
    // the values at the foot of every ring and at the top
    let mut levels: Vec<([f64; 4], f64)> = rails.iter().map(|r| (r.coef[0], r.z[0])).collect();
    let last = &rails[rails.len() - 1];
    levels.push((last.coef[last.coef.len() - 1], last.z[last.z.len() - 1]));
    let up = [0.0, 0.0, 1.0];
    let mut points: Vec<Vec<VertexId>> = Vec::new();
    let mut rims: Vec<Vec<EdgeId>> = Vec::new();
    let ring = |s: &Strip, (f, z): &([f64; 4], f64)| {
        s.arc.map(|(c, r, _)| (Place { p: c, q: [0.0; 2], w: 1.0 }.at(f, *z), r[0] * f[0].hypot(f[1]) + r[1]))
    };
    for l in &levels {
        let v: Vec<VertexId> = g.iter().map(|s| b.push_vertex(s.row[0].at(&l.0, l.1))).collect();
        let e = (0..n).map(|i| {
            let (from, to) = (v[i], v[(i + 1) % n]);
            if let Some((degree, knots, mults)) = &g[i].along {
                // the curve itself at this height, else that of the control points
                let of = g[i].exact.as_ref().and_then(|c| {
                    let s = c.strand(l.0[0], l.0[1]);
                    s.edge(&s.curve().ok()?, from, to, &|p| [p[0], p[1], p[2] + l.1]).ok()
                });
                let edge = of.unwrap_or_else(|| {
                    let plain = g[i].row.iter().all(|x| x.w == 1.0);
                    let curve = SplineCurve { degree: *degree, points: g[i].row.iter().map(|x| x.at(&l.0, l.1)).collect(), weights: (!plain).then(|| g[i].row.iter().map(|x| x.w).collect()), knots: knots.clone(), mults: mults.clone(), closed: false };
                    Edge::Spline { from, to, curve: Box::new(curve), range: [knots[0], knots[knots.len() - 1]], meet: None }
                });
                return b.push_edge(edge);
            }
            let edge = match (ring(&g[i], l), g[i].arc) {
                (Some((center, radius)), Some(_)) if g[i].is_full() => Edge::Circle { center, axis: up, radius, vertex: from },
                (Some((center, radius)), Some(a)) => Edge::Arc { from, to, center, axis: [0.0, 0.0, a.2.signum()], radius },
                _ => Edge::Line { from, to },
            };
            b.push_edge(edge)
        });
        rims.push(e.collect());
        points.push(v);
    }
    // a full circle always runs counter-clockwise
    let flip: Vec<bool> = g.iter().map(|s| s.is_full() && s.arc.is_some_and(|a| a.2 < 0.0)).collect();
    let mut faces = Vec::new();
    for (l, r) in rails.iter().enumerate() {
        let nv = r.coef.len();
        let row = |x: &Place| -> Vec<Vec3> { r.coef.iter().zip(&r.z).map(|(f, z)| x.at(f, *z)).collect() };
        // what a side becomes on a straight rail, if it is no spline
        let plain = |i: usize| -> Option<(Surface, bool)> {
            if r.degree > 1 || g[i].along.is_some() {
                return None;
            }
            let (Some((c0, r0)), Some((c1, r1))) = (ring(&g[i], &levels[l]), ring(&g[i], &levels[l + 1])) else {
                let (a, z) = (row(&g[i].row[0]), row(&g[i].row[1]));
                let mid = |k: usize| -> Vec3 { std::array::from_fn(|x| 0.5 * (a[k][x] + z[k][x])) };
                let w = cross3(sub3(z[0], a[0]), sub3(mid(1), mid(0)));
                let len = dot3(w, w).sqrt();
                return Some((Surface::Plane { origin: a[0], normal: w.map(|x| x / len) }, true));
            };
            let outward = g[i].arc?.2 > 0.0;
            if (c0[0] - c1[0]).hypot(c0[1] - c1[1]) > num!(length.same_point.boolean) {
                return None;
            }
            if (r1 - r0).abs() <= num!(length.same_geometry.solids_screw_mesh) {
                return Some((Surface::Cylinder { origin: c0, axis: up, radius: r0 }, outward));
            }
            let (origin, radius, dir) = if r1 > r0 { (c1, r1, 1.0) } else { (c0, r0, -1.0) };
            let half_angle = ((r1 - r0).abs() / (c1[2] - c0[2])).atan();
            Some((Surface::Cone { origin, axis: [0.0, 0.0, dir], radius, half_angle }, outward))
        };
        let kinds: Vec<Option<(Surface, bool)>> = (0..n).map(plain).collect();
        // the edges that go up; a whole cylinder or cone has none
        let risers: Vec<Option<EdgeId>> = (0..n)
            .map(|i| {
                if g[i].is_full() && kinds[i].is_some() {
                    return None;
                }
                let (from, to) = (points[l][i], points[l + 1][i]);
                Some(b.push_edge(if r.degree == 1 {
                    Edge::Line { from, to }
                } else {
                    let curve = SplineCurve { degree: r.degree, points: row(&g[i].row[0]), weights: None, knots: r.knots.clone(), mults: r.mults.clone(), closed: false };
                    Edge::Spline { from, to, curve: Box::new(curve), range: [r.knots[0], r.knots[r.knots.len() - 1]], meet: None }
                }))
            })
            .collect();
        let made = kinds.into_iter().enumerate().map(|(i, kind)| {
            let (low, high) = ((rims[l][i], flip[i]), (rims[l + 1][i], !flip[i]));
            let (outer, inner) = match (risers[i], risers[(i + 1) % n]) {
                (Some(a), Some(z)) => (vec![low, (z, false), high, (a, true)], vec![]),
                _ => {
                    // the larger circle first, of a cylinder the upper one
                    let first_low = matches!(&kind, Some((Surface::Cone { axis, .. }, _)) if axis[2] < 0.0);
                    if first_low { (vec![low], vec![vec![high]]) } else { (vec![high], vec![vec![low]]) }
                }
            };
            let (surface, outward) = kind.unwrap_or_else(|| {
                let m = (g[i].row.len() - 1) / 2;
                let across = if let Some(a) = &g[i].along { a.clone() } else if g[i].arc.is_some() { (2, (0..=m).map(|k| k as f64).collect(), std::iter::once(3).chain(vec![2; m - 1]).chain([3]).collect()) } else { (1, vec![0.0, 1.0], vec![2, 2]) };
                let s = SplineSurface {
                    degree: [across.0, r.degree],
                    nv,
                    points: g[i].row.iter().flat_map(&row).collect(),
                    weights: g[i].row.iter().any(|x| x.w != 1.0).then_some(()).or(g[i].arc.map(|_| ())).map(|_| g[i].row.iter().flat_map(|x| vec![x.w; nv]).collect()),
                    knots: [across.1, r.knots.clone()],
                    mults: [across.2, r.mults.clone()],
                    closed: [g[i].is_full(), false],
                };
                (Surface::Spline(std::sync::Arc::new(s)), true)
            });
            b.push_face(Face { surface, outward, outer, inner })
        });
        faces.push(made.collect());
    }
    let top = &rims[rims.len() - 1];
    Walls {
        faces,
        top: (0..n).map(|i| (top[i], flip[i])).collect(),
        bottom: (0..n).rev().map(|i| (rims[0][i], !flip[i])).collect(),
    }
}

// the laws of a vase: scale and degrees
pub(crate) fn laws(v: &Vase) -> Result<(Law, Law), VaseRefusal> {
    let no = |why: Refusal, z: Option<f64>, text: String| Err(VaseRefusal { why, z, text });
    if !(v.height.is_finite() && v.tolerance.is_finite()) || v.radius.iter().chain(&v.twist).flatten().any(|x| !x.is_finite()) {
        return no(Refusal::NotFinite, None, "a number of the vase is not finite".into());
    }
    if v.height <= 0.0 || v.tolerance < num!(length.smallest_size.solids) {
        return no(Refusal::NotPositive, None, "the height must be over 0 and the tolerance at least 1e-9 mm".into());
    }
    for (name, p) in [("radius", &v.radius), ("twist", &v.twist)] {
        if p.is_empty() {
            continue;
        }
        let last = p[p.len() - 1][0];
        let fault = if p.len() < 2 {
            Some((p[0][0], "one point is no law, two are the least".to_string()))
        } else if p[0][0].abs() > num!(length.lies_on.geom_tol) {
            Some((p[0][0], format!("the first point must stand at the height 0, not {}", p[0][0])))
        } else if let Some(w) = p.windows(2).find(|w| w[1][0] - w[0][0] <= num!(length.zero_edge.geom_tol)) {
            Some((w[1][0], format!("the height {} follows {}: they must rise", w[1][0], w[0][0])))
        } else if (last - v.height).abs() > num!(length.same_geometry.geom_tol) {
            Some((last, format!("the last point must stand at the height {}, not {last}", v.height)))
        } else {
            None
        };
        if let Some((z, text)) = fault {
            return no(Refusal::LawPoints, Some(z), format!("{name}: {text}"));
        }
    }
    let made = |p: &[[f64; 2]], how: &dyn Fn(f64) -> f64, none: f64| {
        if p.is_empty() {
            return Ok(Law::still(v.height, none));
        }
        let mut p: Vec<[f64; 2]> = p.iter().map(|q| [q[0], how(q[1])]).collect();
        let n = p.len();
        (p[0][0], p[n - 1][0]) = (0.0, v.height);
        Law::new(&p, v.between).map_err(|why| VaseRefusal { why, z: None, text: "the points make no law".into() })
    };
    if let Some(p) = v.radius.iter().find(|p| p[1] <= 0.0) {
        return no(Refusal::RadiusNotPositive, Some(p[0]), format!("the radius {} at the height {} is not over 0", p[1], p[0]));
    }
    let foot = v.radius.first().map_or(1.0, |p| p[1]);
    let k = made(&v.radius, &|r| r / foot, 1.0)?;
    let low = k.range()[0];
    if low[1] <= num!(length.smallest_size.round) {
        return no(Refusal::RadiusNotPositive, Some(low[0]), format!("the smooth curve through the points falls to the radius {:.3} at the height {:.2}: add a point there, or go straight", low[1] * foot, low[0]));
    }
    Ok((k, made(&v.twist, &|t| t, 0.0)?))
}

// the heights that part the walls into rings: where the slope of a straight law changes, else only `low` and the top
pub(crate) fn rings(k: &Law, t: &Law, between: Between, low: f64, height: f64) -> Vec<f64> {
    let mut out = vec![low];
    if between == Between::Straight {
        for l in [k, t] {
            for i in 1..l.points.len() - 1 {
                let z = l.points[i][0];
                let (a, b) = (l.on(i - 1, z)[1], l.on(i, z)[1]);
                if z > low + num!(length.same_point.geom_tol) && (a - b).abs() > num!(length.same_geometry.solids_screw_mesh) * (1.0 + a.abs().max(b.abs())) {
                    out.push(z);
                }
            }
        }
        out.sort_by(f64::total_cmp);
        out.dedup_by(|x, y| (*x - *y).abs() <= num!(length.same_point.geom_tol));
    }
    out.push(height);
    out
}

/// The section `outline`, drawn round the Z axis in z = 0, pulled up to `height` while it turns and grows or shrinks by the
/// laws of `v`: one solid with a flat bottom and a flat top, or an open vase with a wall and a floor. Every horizontal cut
/// is the section, scaled about the Z axis and turned (inside: its `inset` by the wall).
///
/// Walls: one face for each side of the section over the whole height (`Straight`: over each piece). Exact ones where there are
/// such: planes, cylinders and cones where nothing turns and the radius goes straight; an arc whose centre is not on the axis then
/// gives a slanted cone, exact as a spline. An even twist alone, solid, is `twisted`. All others are splines of degree 5
/// along the height within `tolerance`.
///
/// Every body is proved before it is given out: `check`, the edges on their faces, the volume against the closed formula, two
/// closed meshes. Refused, with the height: see the kinds in `Refusal` (LawPoints, RadiusNotPositive, LawTooFast, WallTooThick,
/// WallCorner, VaseUnproven, NotPositive for a floor below 0 or not below the top), and as `prism` for the section.
pub fn vase(outline: &Outline, v: &Vase) -> Result<VaseMade, VaseRefusal> {
    let no = |why: Refusal, z: Option<f64>, text: String| VaseRefusal { why, z, text };
    let (k, mut t) = laws(v)?;
    valid(outline, v.height).map_err(|why| no(why, None, "the section is not a closed outline that can be pulled".into()))?;
    let g = runs(outline);
    let scale = k.range();
    let same = scale[1][1] - scale[0][1] <= num!(relative.result_check.solids_vase);
    // a circle round the axis turns into itself
    if g[0].is_full() && g[0].arc.is_some_and(|a| a.c[0].hypot(a.c[1]) <= num!(length.same_geometry.solids_screw_mesh)) {
        t = Law::still(v.height, 0.0);
    }
    let end = t.at(v.height)[0];
    let mut b = Body::empty();
    let far = reach(outline);
    if v.wall.is_none() && same && g.iter().all(|r| r.bend.is_none()) && t.at(0.0)[0].abs() <= num!(length.same_geometry.solids_screw_mesh) && t.straight(0.0, v.height, num!(length.same_geometry.solids_vase) * end.abs()) {
        // an even twist: the exact body there is already
        let body = twisted(outline, &[], v.height, end).map_err(|why| no(if end.abs() > num!(angle.limit.solids_with_teeth) { Refusal::LawTooFast } else { why }, None, format!("a twist of {end} degrees: 3600 is the most")))?;
        let caps = |up: f64| body.faces.iter().position(|f| matches!(&f.surface, Surface::Plane { normal, .. } if normal[2] * up > num!(angle.limit.solids_with_teeth_2))).map(|i| FaceId(i as u32));
        let (Some(top), Some(bottom)) = (caps(1.0), caps(-1.0)) else { return Err(no(Refusal::VaseUnproven, None, "no flat ends".into())) };
        let outside = (0..body.faces.len() as u32).map(FaceId).filter(|f| *f != top && *f != bottom).collect();
        let made = VaseMade { body, outside, inside: vec![], bottom, top, floor: None, scale, error: 0.0, pieces: 0, volume: sums(&g)[0] * v.height, volume_gap: 0.0 };
        return prove(made, v.tolerance);
    }
    let rails = |low: f64, shift: f64, far: f64| -> Result<Vec<Rail>, VaseRefusal> {
        rings(&k, &t, v.between, low, v.height)
            .windows(2)
            .map(|w| rail(&k, &t, w[0], w[1], [far, shift], v.tolerance).map_err(|z| no(Refusal::LawTooFast, Some(z), format!("from the height {z:.2} on the twist or the radius changes so fast that {PIECES} pieces do not hold the wall within {} mm", v.tolerance))))
            .collect()
    };
    let [area, length, turn] = sums(&g);
    let mut volume = area * k.integral(0.0, v.height, &|k| k * k);
    let outer = rails(0.0, 0.0, far)?;
    let top = b.push_face(plane_face([0.0, 0.0, v.height], [0.0, 0.0, 1.0]));
    let bottom = b.push_face(plane_face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]));
    let mut error = outer.iter().fold(0.0, |m, r| r.error.max(m));
    let pieces = outer.iter().filter(|r| r.degree > 1).map(|r| r.knots.len() - 1).sum();
    let follow = || no(Refusal::LawTooFast, None, format!("a curve of the section bends so sharply that its wall is not held within {} mm", v.tolerance));
    let own = strips(&g, None, false, scale[1][1], v.tolerance, &mut error).ok_or_else(follow)?;
    let walls = lay_walls(&mut b, &own, &outer);
    b.faces[top.0 as usize].outer = walls.top;
    b.faces[bottom.0 as usize].outer = walls.bottom;
    let (mut inside, mut floor) = (Vec::new(), None);
    if let Some(VaseWall { thickness: w, floor: f }) = v.wall {
        if !(w.is_finite() && f.is_finite()) {
            return Err(no(Refusal::NotFinite, None, "the wall or the floor is not a number".into()));
        }
        if w <= num!(length.smallest_size.geom_tol) || f < 0.0 || f >= v.height - num!(length.smallest_size.geom_tol) {
            return Err(no(Refusal::NotPositive, None, "the wall must be over 0, the floor between 0 and the height".into()));
        }
        let f = if f <= num!(length.lies_on.geom_tol) { 0.0 } else { f };
        // the narrowest height decides: what fits there fits everywhere
        let [zn, kn] = k.range_from(f)[0];
        let n = g.len();
        if !same {
            if let Some(i) = (0..n).find(|&i| n > 1 && corner(&g[(i + n - 1) % n], &g[i]) == (false, true)) {
                let p = g[i].p;
                return Err(no(Refusal::WallCorner, None, format!("the section has a sharp corner between an arc or a curve and its neighbour at {:.3} {:.3}: round it, then the wall can follow", p[0], p[1])));
            }
        }
        // a curve that ends in a corner turned inwards would have to be drawn on beyond its end
        if let Some(i) = (0..n).find(|&i| n > 1 && {
            let (a, b) = (&g[(i + n - 1) % n], &g[i]);
            let (s, t) = (a.way(1.0), b.way(0.0));
            (a.bend.is_some() || b.bend.is_some()) && !corner(a, b).0 && s[0] * t[1] - s[1] * t[0] < 0.0
        }) {
            let p = g[i].p;
            return Err(no(Refusal::WallCorner, None, format!("the section has a sharp corner turned inwards beside a curve at {:.3} {:.3}: round it, then the wall can follow", p[0], p[1])));
        }
        let Some(h) = moved_in(&g, w / kn) else {
            // the thickest wall that fits
            let (mut lo, mut hi) = (0.0, w / kn);
            for _ in 0..int!(steps.newton.solids_find) {
                let m = 0.5 * (lo + hi);
                if moved_in(&g, m).is_some() { lo = m } else { hi = m }
            }
            return Err(no(Refusal::WallTooThick, Some(zn), format!("a wall of {w} mm does not fit into the section at the height {zn:.2}, the narrowest: {:.3} mm is the most", (lo * kn * num!(output.rounding.solids_vase)).floor() / num!(output.rounding.solids_vase))));
        };
        // the inner corners of a section that keeps its size move straight anyway: the inner outline is the section
        let mut astray = 0.0;
        let (hollow, shift) = if same {
            (strips(&h, None, true, scale[1][1], v.tolerance, &mut astray).ok_or_else(follow)?, 0.0)
        } else {
            let s = strips(&g, Some((&h, kn)), true, scale[1][1], v.tolerance, &mut astray).ok_or_else(follow)?;
            let q = s.iter().flat_map(|s| &s.row).fold(0.0f64, |m, x| m.max(x.q[0].hypot(x.q[1])));
            (s, q)
        };
        let inner = rails(f, shift, far)?;
        error = inner.iter().fold(error, |m, r| (r.error + astray).max(m));
        let [small, ..] = sums(&h);
        volume -= if same { small * (v.height - f) } else { k.integral(f, v.height, &|k| area * k * k - length * w * k + turn * w * w) };
        let walls = lay_walls(&mut b, &hollow, &inner);
        b.faces[top.0 as usize].inner.push(walls.top);
        if f > 0.0 {
            let id = b.push_face(plane_face([0.0, 0.0, f], [0.0, 0.0, 1.0]));
            b.faces[id.0 as usize].outer = walls.bottom;
            floor = Some(id);
        } else {
            b.faces[bottom.0 as usize].inner.push(walls.bottom);
        }
        // in the order of the outside
        inside = walls.faces.into_iter().flat_map(|r| r.into_iter().rev()).collect();
    }
    let outside = walls.faces.into_iter().flatten().collect();
    prove(VaseMade { body: b, outside, inside, bottom, top, floor, scale, error, pieces, volume, volume_gap: 0.0 }, v.tolerance)
}

// the body holds together, its edges lie on its faces, its volume is that of the formula, its meshes are closed
fn prove(mut m: VaseMade, tol: f64) -> Result<VaseMade, VaseRefusal> {
    let no = |text: String| VaseRefusal { why: trace(Refusal::VaseUnproven, file!(), line!()), z: None, text };
    let mut time = std::time::Instant::now();
    m.body.check().map_err(|_| no("the faces do not close".into()))?;
    if !m.body.has_screw() {
        crate::step_check::check_read(&m.body, num!(length.contact.spline).max(tol)).map_err(|x| no(x.1))?;
    }
    crate::fillet_general::clock(&mut time, "vase: checks");
    let mut skin = 0.0;
    let size = m.body.vertices.iter().flatten().fold(0.0f64, |s, x| s.max(x.abs())) * m.scale[1][1].max(1.0);
    for chord in [num!(mesh.chord.solids_prove) * size, num!(mesh.chord.solids_prove_2) * size] {
        let mesh = if m.body.has_screw() { m.body.mesh(chord) } else { m.body.mesh_checked(chord).map_err(|_| no(format!("no mesh at the chord {chord:.3}")))? };
        if !mesh.is_closed() {
            return Err(no(format!("the mesh at the chord {chord:.3} is open")));
        }
        skin = mesh.triangles.iter().map(|t| {
            let [a, b, c] = t.map(|i| mesh.points[i as usize]);
            let n = cross3(sub3(b, a), sub3(c, a));
            0.5 * dot3(n, n).sqrt()
        }).sum();
    }
    crate::fillet_general::clock(&mut time, "vase: meshes");
    let v = m.body.volume_measured().map_err(|_| no("the volume cannot be measured".into()))?;
    m.volume_gap = v.value - m.volume;
    crate::fillet_general::clock(&mut time, "vase: volume");
    // a wall off by the error moves the volume by the error times its area at most
    let allowed = num!(relative.result_check.solids_prove) * m.error * skin + v.error + num!(relative.result_check.solids_bore_direct_2) * m.volume;
    if !(m.volume_gap.abs() <= allowed) {
        return Err(no(format!("the volume {} is not that of the formula {} (allowed {allowed:.1e})", v.value, m.volume)));
    }
    Ok(m)
}

/// how far a vase wall leans at the worst place
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VaseLean {
    /// from the vertical, 0 to 90
    pub degrees: f64,
    /// the wall goes outwards there as it rises (false: inwards)
    pub outwards: bool,
    /// the place on the outside of the body
    pub point: Vec3,
    /// the side of the section it lies on, counted as the sides were drawn if the outline runs counter-clockwise, and the
    /// place on the drawn section
    pub side: usize,
    pub place: [f64; 2],
}

/// The largest lean of the outside of a vase from the vertical, by the formula, without building it. A point p of the section with the
/// outward normal n moves sideways, per mm of height, by `tan(lean) = k' (p . n) + k t' (p x n)` (k: scale, t: turn in
/// radians). Along a line the second part is straight, along an arc both together are a sine: so the worst place at
/// one height is known exactly; the height is searched. Refused as `vase` for the laws and the section.
pub fn wall_lean(outline: &Outline, v: &Vase) -> Result<VaseLean, VaseRefusal> {
    let (k, t) = laws(v)?;
    valid(outline, v.height).map_err(|why| VaseRefusal { why, z: None, text: "the section is not a closed outline that can be pulled".into() })?;
    let g = runs(outline);
    // the worst place at one height: slope, side, part of the side
    let worst = |s: f64, ds: f64, turn: f64| -> (f64, usize, f64) {
        let mut best = (0.0f64, 0, 0.0);
        for (i, r) in g.iter().enumerate() {
            let mut at = vec![0.0, 1.0];
            if let Some(b) = &r.bend {
                // the worst of many places, then between its neighbours
                let lean = |x: f64| {
                    let x = x.clamp(0.0, 1.0);
                    let (p, w) = (b.at(x), b.way(x));
                    (ds * (p[0] * w[1] - p[1] * w[0]) - s * turn * (p[0] * w[0] + p[1] * w[1])).abs()
                };
                let best = (0..=int!(samples.along.solids_rotation_error)).map(|k| f64::from(k) / int!(samples.along.solids_rotation_error, usize) as f64).max_by(|x, y| lean(*x).total_cmp(&lean(*y))).unwrap_or(0.0);
                let (mut lo, mut hi) = (best - 1.0 / int!(samples.along.solids_rotation_error, usize) as f64, best + 1.0 / int!(samples.along.solids_rotation_error, usize) as f64);
                for _ in 0..int!(steps.bisection.solids_largest_shift) {
                    let (x, y) = (lo + 0.382 * (hi - lo), lo + 0.618 * (hi - lo));
                    if lean(x) >= lean(y) { hi = y } else { lo = x }
                }
                at.extend([best, (0.5 * (lo + hi)).clamp(0.0, 1.0)]);
            }
            if let Some(a) = r.arc {
                // the slope is a constant and (ds c + s turn (c turned by 90 degrees)) . (cos, sin): highest and lowest along that
                let d = [ds * a.c[0] - s * turn * a.c[1], ds * a.c[1] + s * turn * a.c[0]];
                let top = d[1].atan2(d[0]);
                for x in [top, top + PI] {
                    let gone = if a.sweep > 0.0 { (x - a.from).rem_euclid(TAU) } else { -(a.from - x).rem_euclid(TAU) };
                    if gone / a.sweep <= 1.0 {
                        at.push(gone / a.sweep);
                    }
                }
            }
            for x in at {
                let (p, w) = (r.at(x), r.way(x));
                let n = [w[1], -w[0]];
                let slope = ds * (p[0] * n[0] + p[1] * n[1]) + s * turn * (p[0] * n[1] - p[1] * n[0]);
                if slope.abs() > best.0.abs() {
                    best = (slope, i, x);
                }
            }
        }
        best
    };
    let mut joints: Vec<f64> = k.points.iter().chain(&t.points).map(|p| p[0]).collect();
    joints.sort_by(f64::total_cmp);
    joints.dedup_by(|a, b| (*a - *b).abs() <= num!(length.same_point.geom_tol));
    let mut best = ((0.0f64, 0, 0.0), 0.0);
    for w in joints.windows(2) {
        let (i, j) = (k.piece(0.5 * (w[0] + w[1])), t.piece(0.5 * (w[0] + w[1])));
        let at = |z: f64| { let (a, b) = (k.on(i, z), t.on(j, z)); worst(a[0], a[1], b[1].to_radians()) };
        let (n, l) = (96, w[1] - w[0]);
        let place = |m: usize| w[0] + l * m as f64 / n as f64;
        let m = (0..=n).max_by(|a, b| at(place(*a)).0.abs().total_cmp(&at(place(*b)).0.abs())).unwrap_or(0);
        // the golden section between the neighbours
        let (mut a, mut b) = (place(m.saturating_sub(1)), place((m + 1).min(n)));
        for _ in 0..int!(steps.newton.solids_nearest) {
            let (x, y) = (b - 0.618_033_988_75 * (b - a), a + 0.618_033_988_75 * (b - a));
            if at(x).0.abs() >= at(y).0.abs() { b = y } else { a = x }
        }
        for z in [place(m), 0.5 * (a + b)] {
            let x = at(z);
            if x.0.abs() > best.0 .0.abs() {
                best = (x, z);
            }
        }
    }
    let ((slope, side, x), z) = best;
    let place = g[side].at(x);
    let point = Place { p: place, q: [0.0; 2], w: 1.0 }.at(&four(k.at(z), t.at(z))[0], z);
    Ok(VaseLean { degrees: slope.abs().atan().to_degrees(), outwards: slope > 0.0, point, side, place })
}

/// the lean of a wall from the vertical by its outward normal, in degrees: + where it goes outwards as it rises (the normal looks down), -
/// where it goes inwards; 90 or -90 for a flat piece. For colouring the triangles of any body
pub fn normal_lean(normal: Vec3) -> f64 {
    (-normal[2]).atan2(normal[0].hypot(normal[1])).to_degrees()
}
