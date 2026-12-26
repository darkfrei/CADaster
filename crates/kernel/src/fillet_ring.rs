// fillets on full circles where two faces of revolution about the circle's axis meet: planes
// square to it, cylinders, cones, spheres centred on it, tori about it.
//
// Everything happens in the half plane through the axis, with the coordinates (rho, h): rho the
// distance from the axis, h the height along it from the plane of the circle. A face shows there as
// a straight line or a circle, its offset by the radius as one again. Where the two offsets meet
// is the centre of the ball; turned about the axis it runs on a circle, so the ball sweeps a torus.

use crate::boolean_pool::{len3, scale3, unit3};
use crate::boxes::{edge_box, Box3};
use crate::fillet::{Filleted, Look};
use crate::fillet_chain::Spread;
use crate::fillet_clear::{bulge, chain, Room};
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;
use std::f64::consts::{PI, TAU};

type P2 = [f64; 2];

fn add(a: P2, b: P2, k: f64) -> P2 {
    [a[0] + k * b[0], a[1] + k * b[1]]
}
fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// how far the circle may lie off the faces, and their axes off each other
#[allow(dead_code)] const OFF: f64 = crate::numbers::DEFAULT.march.nudge.fillet_off;

/// the picture of a face in the half plane, near the point p of the edge
struct Side {
    face: FaceId,
    p: P2,
    /// the outward normal and the way into the face, at p
    m: P2,
    t: P2,
    /// centre and radius of a circle, and 1 when the normal points away from the centre, else -1
    round: Option<(P2, f64, f64)>,
}

impl Side {
    /// the distance along the picture from p, the way the face runs
    fn along(&self, q: P2) -> f64 {
        match self.round {
            None => dot(sub(q, self.p), self.t),
            Some((c, r, _)) => {
                let (a, b) = (sub(self.p, c), sub(q, c));
                let turn = if cross(a, self.t) > 0.0 { 1.0 } else { -1.0 };
                r * (turn * cross(a, b).atan2(dot(a, b))).rem_euclid(TAU)
            }
        }
    }
    /// a distance that `along` surely gives, or more, for every point in a box (below 0: not known). Told for a flat face,
    /// which runs away from the axis or towards it
    fn surely(&self, ring: &Ring, of: &Box3) -> f64 {
        if self.round.is_some() || self.t[1] != 0.0 {
            return -1.0;
        }
        // from the centre of the circle to the nearest and to the farthest corner of the box
        let (mut least, mut most, mut high) = (0.0, 0.0, 0.0);
        for k in 0..3 {
            let (lo, hi) = (of.0[k] - ring.center[k], of.1[k] - ring.center[k]);
            least += (lo.max(-hi).max(0.0)).powi(2);
            most += lo.abs().max(hi.abs()).powi(2);
            high += lo.abs().max(hi.abs()) * ring.n[k].abs();
        }
        // (the distance from the axis: a little less than that from the centre, as far as the box leaves the plane)
        if self.t[0] > 0.0 { (f64::max(0.0, least - high * high)).sqrt() - self.p[0] } else { self.p[0] - f64::sqrt(most) }
    }
    /// the point of the picture nearest to the centre of a ball beside it
    fn touch(&self, c: P2) -> P2 {
        match self.round {
            None => add(c, self.m, -dot(sub(c, self.p), self.m)),
            Some((o, r, _)) => {
                let d = sub(c, o);
                add(o, d, r / d[0].hypot(d[1]))
            }
        }
    }
    /// the piece from p to the point q
    fn piece(&self, q: P2) -> Piece {
        match self.round {
            None => Piece::Line(self.p, q),
            Some((c, r, _)) => {
                let a = sub(self.p, c);
                let turn = if cross(a, self.t) > 0.0 { 1.0 } else { -1.0 };
                Piece::Arc { c, r, from: a[1].atan2(a[0]), sweep: turn * self.along(q) / r }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Piece {
    Line(P2, P2),
    Arc { c: P2, r: f64, from: f64, sweep: f64 },
}

impl Piece {
    /// points along it, the first one included, the last one not
    fn points(&self, chord: f64) -> Vec<P2> {
        match *self {
            Piece::Line(a, _) => vec![a],
            Piece::Arc { c, r, from, sweep } => {
                let n = pieces(r, sweep.abs(), chord);
                (0..n)
                    .map(|k| {
                        let (s, x) = (from + sweep * k as f64 / n as f64).sin_cos();
                        [c[0] + r * x, c[1] + r * s]
                    })
                    .collect()
            }
        }
    }
    fn reversed(&self) -> Piece {
        match *self {
            Piece::Line(a, b) => Piece::Line(b, a),
            Piece::Arc { c, r, from, sweep } => Piece::Arc { c, r, from: from + sweep, sweep: -sweep },
        }
    }
    /// the integral of rho^2 dh along it
    fn moment(&self) -> f64 {
        match *self {
            Piece::Line(a, b) => (b[1] - a[1]) * (a[0] * a[0] + a[0] * b[0] + b[0] * b[0]) / 3.0,
            Piece::Arc { c, r, from, sweep } => {
                let f = |a: f64| {
                    let s = a.sin();
                    c[0] * c[0] * s + c[0] * r * (a + s * a.cos()) + r * r * (s - s * s * s / 3.0)
                };
                r * (f(from + sweep) - f(from))
            }
        }
    }
}

fn pieces(r: f64, turn: f64, chord: f64) -> usize {
    ((turn / (2.0 * (1.0 - (chord / r).min(num!(mesh.segments.fillet_pieces))).acos())).ceil() as usize).max(4)
}

/// a full circle where two faces of revolution about its axis meet in a corner
pub(crate) struct Ring {
    sides: [Side; 2],
    center: Vec3,
    n: Vec3,
    vertex: VertexId,
    pub convex: bool,
    /// the angle between the two outward normals
    pub phi: f64,
}

/// None: one of the faces is not a face of revolution about the circle's axis
pub(crate) fn ring_of(b: &Body, faces: [FaceId; 2], (center, axis, radius, vertex): (Vec3, Vec3, f64, VertexId)) -> Option<Result<Ring, Refusal>> {
    let n = unit3(axis)?;
    let p = [radius, 0.0];
    // faces[0] walks the circle forward, counter-clockwise about n
    let one = side_of(b, faces[0], center, n, p, true)?;
    let two = side_of(b, faces[1], center, n, p, false)?;
    let phi = cross(one.m, two.m).abs().atan2(dot(one.m, two.m));
    if phi < num!(angle.same_direction.fillet_smooth) {
        return Some(Err(Refusal::EdgeSmooth));
    }
    if phi < (PI / num!(angle.limit.fillet_min_angle_2)) || phi > PI - (PI / num!(angle.limit.fillet_min_angle_2)) {
        return Some(Err(Refusal::EdgeAngle));
    }
    let convex = dot(two.t, one.m) < 0.0;
    Some(Ok(Ring { sides: [one, two], center, n, vertex, convex, phi }))
}

fn side_of(b: &Body, face: FaceId, center: Vec3, n: Vec3, p: P2, ccw: bool) -> Option<Side> {
    let f = &b.faces[face.0 as usize];
    let out = if f.outward { 1.0 } else { -1.0 };
    // height of a point over the circle's plane, if it lies on the axis
    let on_axis = |o: Vec3| (len3(cross3(sub3(o, center), n)) < num!(march.nudge.fillet_off)).then(|| dot3(sub3(o, center), n));
    let along = |a: Vec3| unit3(a).filter(|a| len3(cross3(*a, n)) < num!(angle.parallel.fillet)).map(|a| dot3(a, n).signum());
    let mut round = None;
    let m = match &f.surface {
        Surface::Plane { origin, normal } => {
            let up = along(*normal)?;
            (dot3(sub3(*origin, center), n).abs() < num!(march.nudge.fillet_off)).then_some([0.0, up])?
        }
        Surface::Cylinder { origin, axis, radius } => {
            along(*axis)?;
            on_axis(*origin)?;
            ((radius - p[0]).abs() < num!(march.nudge.fillet_off)).then_some([out, 0.0])?
        }
        Surface::Cone { origin, axis, radius, half_angle } => {
            let up = along(*axis)?;
            let h = on_axis(*origin)?;
            let (s, c) = half_angle.sin_cos();
            // the radius grows along the cone's axis
            let gap = p[0] - (radius - up * h * half_angle.tan());
            ((gap * c).abs() < num!(march.nudge.fillet_off)).then_some([out * c, -out * up * s])?
        }
        Surface::Sphere { origin, radius, .. } => {
            round = Some(([0.0, on_axis(*origin)?], *radius, out));
            [0.0; 2]
        }
        Surface::Torus { origin, axis, major, minor } => {
            along(*axis)?;
            round = Some(([*major, on_axis(*origin)?], *minor, out));
            [0.0; 2]
        }
        _ => return None,
    };
    let m = match round {
        None => m,
        Some((c, r, k)) => {
            let d = sub(p, c);
            let l = d[0].hypot(d[1]);
            ((l - r).abs() < num!(march.nudge.fillet_off)).then_some([k * d[0] / l, k * d[1] / l])?
        }
    };
    // the face lies to the left of its walk, seen from outside
    let t = if ccw { [-m[1], m[0]] } else { [m[1], -m[0]] };
    Some(Side { face, p, m, t, round })
}

impl Ring {
    /// where the offsets of both faces meet: the centre of the ball and its two touch points
    fn ball(&self, r: f64) -> Option<(P2, [P2; 2])> {
        // both faces are moved into the material at an outer edge, out of it at an inner one
        let s = if self.convex { -r } else { r };
        let found: Vec<P2> = match (&self.sides[0], &self.sides[1]) {
            (a, b) if a.round.is_none() && b.round.is_none() => {
                // (c - p) . m1 = s and (c - p) . m2 = s
                let k = cross(a.m, b.m);
                vec![[a.p[0] + s * (b.m[1] - a.m[1]) / k, a.p[1] + s * (a.m[0] - b.m[0]) / k]]
            }
            (a, b) => {
                let (a, b) = if a.round.is_some() { (a, b) } else { (b, a) };
                let (c, q, k) = a.round?;
                let q = q + k * s;
                if q < num!(length.smallest_size.fillet_gap) {
                    return None;
                }
                // the line that holds the centres: x . m = d from c
                let (m, d) = match b.round {
                    None => (b.m, dot(sub(b.p, c), b.m) + s),
                    Some((c2, q2, k2)) => {
                        let q2 = q2 + k2 * s;
                        let w = sub(c2, c);
                        let l = w[0].hypot(w[1]);
                        if q2 < num!(length.smallest_size.fillet_gap) || l < num!(length.zero_edge.solids) {
                            return None;
                        }
                        ([w[0] / l, w[1] / l], (l * l + q * q - q2 * q2) / (2.0 * l))
                    }
                };
                if d.abs() >= q {
                    return None;
                }
                let x = (q * q - d * d).sqrt();
                [x, -x].iter().map(|x| [c[0] + d * m[0] - x * m[1], c[1] + d * m[1] + x * m[0]]).collect()
            }
        };
        let near = |c: &P2| {
            let d = sub(*c, self.sides[0].p);
            d[0].hypot(d[1])
        };
        let c = found.into_iter().min_by(|x, y| near(x).total_cmp(&near(y)))?;
        let touch = [self.sides[0].touch(c), self.sides[1].touch(c)];
        // the ball must not reach over the axis, nor its touch circles
        let fits = c[0] >= num!(length.smallest_size.fillet_gap) && touch.iter().all(|t| t[0] >= num!(length.smallest_size.fillet_gap));
        // each touch point lies ahead on its face, less than half round a circle, short of the axis
        let ahead = self.sides.iter().zip(&touch).all(|(s, t)| {
            let l = s.along(*t);
            l >= num!(length.smallest_size.fillet_gap) && s.round.map_or(true, |x| l < PI * x.1) && s.piece(*t).points(num!(march.step.fillet_ball) * r).iter().all(|q| q[0] >= num!(length.smallest_size.fillet_gap))
        });
        (fits && ahead).then_some((c, touch))
    }

    /// rounds the edge; gives the room and the volume added (taken away: below 0). `at`: the edges of every vertex, where
    /// they are known
    pub fn round(&self, look: Look, out: &mut Filleted, e: EdgeId, r: f64, chord: f64, at: Option<&Spread>) -> Result<(Room, f64), Refusal> {
        let b = &mut out.body;
        let users = (0..b.edges.len()).filter(|&k| {
            let (x, y) = b.edge_ends(EdgeId(k as u32), false);
            x == self.vertex || y == self.vertex
        });
        if at.map_or_else(|| users.count(), |at| at[self.vertex.0 as usize].len()) != 1 {
            return Err(Refusal::EdgeEndCrowded);
        }
        let (c, touch) = self.ball(r).ok_or(Refusal::RadiusTooLarge)?;
        // each face must be free as far as its touch circle
        for (s, t) in self.sides.iter().zip(&touch) {
            let need = s.along(*t) + num!(length.contact.fillet_gap);
            let face = &b.faces[s.face.0 as usize];
            for u in std::iter::once(&face.outer).chain(face.inner.iter()).flatten().filter(|u| u.0 != e) {
                if look == Look::Near {
                    // (an edge that is not cut into points: surely far enough)
                    let of = edge_box(b, u.0);
                    if s.surely(self, &of) > need + bulge(b, u.0, &of) {
                        continue;
                    }
                }
                let (mut pts, off) = chain(b, u.0).ok_or(Refusal::Unsupported)?;
                // where a straight piece passes the axis it comes nearest to it
                let extra: Vec<Vec3> = pts.windows(2).filter_map(|w| self.nearest(w[0], w[1])).collect();
                pts.extend(extra);
                if pts.iter().any(|q| s.along(self.flat(*q)) < need + off) {
                    return Err(Refusal::RadiusTooLarge);
                }
            }
        }
        // the outline of the section: along one face, the ball, back along the other
        let (a0, a1) = (sub(touch[0], c), sub(touch[1], c));
        let ball = Piece::Arc { c, r, from: a0[1].atan2(a0[0]), sweep: cross(a0, a1).atan2(dot(a0, a1)) };
        let outline = [self.sides[0].piece(touch[0]), ball, self.sides[1].piece(touch[1]).reversed()];
        // Pappus and Green: 2 pi x the integral of rho over the section = pi x that of rho^2 dh
        let volume = (PI * outline.iter().map(Piece::moment).sum::<f64>()).abs();

        let u = sub3(b.pos(self.vertex), self.center);
        let u = unit3(sub3(u, scale3(self.n, dot3(u, self.n)))).ok_or(Refusal::EdgeLoose)?;
        let v = cross3(self.n, u);
        let at = |u: Vec3, q: P2| -> Vec3 { std::array::from_fn(|i| self.center[i] + q[0] * u[i] + q[1] * self.n[i]) };
        let section: Vec<P2> = outline.iter().flat_map(|p| p.points(chord)).collect();
        let far = section.iter().map(|q| q[0]).fold(0.0, f64::max);
        let n = pieces(far, TAU, chord);
        let rings: Vec<Vec<Vec3>> = (0..n)
            .map(|k| {
                let (s, x) = (TAU * k as f64 / n as f64).sin_cos();
                let dir = std::array::from_fn(|i| x * u[i] + s * v[i]);
                section.iter().map(|q| at(dir, *q)).collect()
            })
            .collect();
        let mut room = Room::new(&rings, true, self.sides.iter().map(|s| s.face).collect());
        room.slack = num!(mesh.heuristic.fillet_free_near) * chord;

        // the edge stays as the touch circle of the flat face, or of the first one
        let k = (0..2).find(|&k| matches!(b.faces[self.sides[k].face.0 as usize].surface, Surface::Plane { .. })).unwrap_or(0);
        let (keep, new) = (touch[k], touch[1 - k]);
        b.vertices[self.vertex.0 as usize] = at(u, keep);
        let Edge::Circle { center, axis, radius, .. } = &mut b.edges[e.0 as usize] else { return Err(Refusal::EdgeKind) };
        (*center, *radius) = (at(u, [0.0, keep[1]]), keep[0]);
        let axis = *axis;
        let vertex = b.push_vertex(at(u, new));
        let ring = b.push_edge(Edge::Circle { center: at(u, [0.0, new[1]]), axis, radius: new[0], vertex });
        let other = &mut b.faces[self.sides[1 - k].face.0 as usize];
        let old = std::iter::once(&mut other.outer).chain(other.inner.iter_mut()).flatten().find(|x| x.0 == e).ok_or(Refusal::BrokenModel)?;
        // side 0 walks forward, side 1 backward; the new face the other way
        let back = old.1;
        old.0 = ring;
        let (one, two) = (vec![(e, back)], vec![(ring, !back)]);
        let (outer, inner) = if keep[0] > new[0] { (one, two) } else { (two, one) };
        let surface = Surface::Torus { origin: at(u, [0.0, c[1]]), axis: self.n, major: c[0], minor: r };
        out.faces.push(b.push_face(Face { surface, outward: self.convex, outer, inner: vec![inner] }));
        Ok((room, if self.convex { -volume } else { volume }))
    }

    fn flat(&self, q: Vec3) -> P2 {
        let d = sub3(q, self.center);
        [len3(cross3(d, self.n)), dot3(d, self.n)]
    }

    // the point of a segment that is nearest to the axis, when it is not an end
    fn nearest(&self, a: Vec3, b: Vec3) -> Option<Vec3> {
        let square = |v: Vec3| sub3(v, scale3(self.n, dot3(v, self.n)));
        let (d, w) = (square(sub3(b, a)), square(sub3(a, self.center)));
        let t = -dot3(w, d) / dot3(d, d);
        (t > 0.0 && t < 1.0).then(|| std::array::from_fn(|i| a[i] + t * (b[i] - a[i])))
    }
}
