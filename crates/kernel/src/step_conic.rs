// STEP reader, stage 4: conic edges. ELLIPSE, HYPERBOLA and PARABOLA entities, and
// B-spline curves of degree 2 made of whole Bezier pieces, which are read as the conic they
// are when their control points and weights prove it (one rational quadratic Bezier piece is
// always an arc of one conic; several pieces must be arcs of the same one).
//
// The mathematics: a rational quadratic Bezier piece (P0, 1), (P1, w), (P2, 1) is an
// ellipse arc for w < 1, a parabola arc for w = 1, a hyperbola arc for w > 1. With M the
// middle of P0 P2, its point at t = 1/2 is S = (M + w P1) / (1 + w), and the centre of an
// ellipse or hyperbola is C = M + (M - P1) w^2 / (1 - w^2). S - C and (P2 - P0) / 2 are then
// conjugate semi-diameters (scaled by cos / cosh of the half sweep), from which the
// principal axes follow.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::p21::{Ent, Val};
use crate::step_read::{as_f64, as_list, as_ref, Rd, StepRefusal};

fn len(v: Vec3) -> f64 {
    dot3(v, v).sqrt()
}
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: Vec3, k: f64) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn unit(a: Vec3) -> Vec3 {
    mul(a, 1.0 / len(a))
}

/// a conic in space with a parameter that runs one way along it
#[derive(Clone, Copy, Debug)]
pub(crate) enum Conic {
    /// C + major cos t + minor sin t (major, minor square to each other, |major| >= |minor|)
    Ellipse { center: Vec3, major: Vec3, minor: Vec3 },
    /// C + a cosh t refdir + b sinh t (axis x refdir)
    Hyperbola { center: Vec3, axis: Vec3, refdir: Vec3, a: f64, b: f64 },
    /// apex + f t^2 refdir + 2 f t (axis x refdir)
    Parabola { apex: Vec3, axis: Vec3, refdir: Vec3, focal: f64 },
}

impl Conic {
    pub fn point(&self, t: f64) -> Vec3 {
        match *self {
            Conic::Ellipse { center, major, minor } => add(center, add(mul(major, t.cos()), mul(minor, t.sin()))),
            Conic::Hyperbola { center, axis, refdir, a, b } => add(center, add(mul(refdir, a * t.cosh()), mul(cross3(axis, refdir), b * t.sinh()))),
            Conic::Parabola { apex, axis, refdir, focal } => add(apex, add(mul(refdir, focal * t * t), mul(cross3(axis, refdir), 2.0 * focal * t))),
        }
    }

    /// the parameter of the conic point nearest to p (exact for points on the conic)
    pub fn param(&self, p: Vec3) -> f64 {
        match *self {
            Conic::Ellipse { center, major, minor } => {
                let v = sub3(p, center);
                (dot3(v, minor) / dot3(minor, minor)).atan2(dot3(v, major) / dot3(major, major))
            }
            Conic::Hyperbola { center, axis, refdir, b, .. } => (dot3(sub3(p, center), cross3(axis, refdir)) / b).asinh(),
            Conic::Parabola { apex, axis, refdir, focal } => dot3(sub3(p, apex), cross3(axis, refdir)) / (2.0 * focal),
        }
    }

    /// distance of p from the conic (an upper bound, tight near the conic)
    pub fn gap(&self, p: Vec3) -> f64 {
        len(sub3(p, self.point(self.param(p))))
    }

    /// the same conic with its parameter running the other way
    pub fn reversed(self) -> Conic {
        match self {
            Conic::Ellipse { center, major, minor } => Conic::Ellipse { center, major, minor: mul(minor, -1.0) },
            Conic::Hyperbola { center, axis, refdir, a, b } => Conic::Hyperbola { center, axis: mul(axis, -1.0), refdir, a, b },
            Conic::Parabola { apex, axis, refdir, focal } => Conic::Parabola { apex, axis: mul(axis, -1.0), refdir, focal },
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Conic::Ellipse { .. } => "ellipse",
            Conic::Hyperbola { .. } => "hyperbola",
            Conic::Parabola { .. } => "parabola",
        }
    }

    /// the kernel edge from `from` to `to` along the conic with its parameter growing; a
    /// closed ellipse when from == to
    pub fn edge(&self, from: VertexId, to: VertexId) -> Option<Edge> {
        Some(match *self {
            Conic::Ellipse { center, major, minor } => {
                if from == to {
                    Edge::Ellipse { center, major, minor, vertex: from }
                } else {
                    Edge::EllipseArc { from, to, center, major, minor }
                }
            }
            Conic::Hyperbola { center, axis, refdir, a, b } => {
                if from == to {
                    return None;
                }
                Edge::Hyperbola { from, to, center, axis, refdir, a, b }
            }
            Conic::Parabola { apex, axis, refdir, focal } => {
                if from == to {
                    return None;
                }
                Edge::Parabola { from, to, apex, axis, refdir, focal }
            }
        })
    }
}

/// an ellipse from two conjugate semi-diameters d1, d2 (point C + d1 cos s + d2 sin s), in
/// principal form with the same direction of travel
pub(crate) fn principal_ellipse(center: Vec3, d1: Vec3, d2: Vec3) -> Conic {
    let s0 = 0.5 * (2.0 * dot3(d1, d2)).atan2(dot3(d1, d1) - dot3(d2, d2));
    let (sn, cs) = s0.sin_cos();
    let mut major = add(mul(d1, cs), mul(d2, sn));
    let mut minor = add(mul(d1, -sn), mul(d2, cs));
    if len(minor) > len(major) {
        let m = major;
        major = minor;
        minor = mul(m, -1.0);
    }
    Conic::Ellipse { center, major, minor }
}

// a hyperbola from conjugate semi-diameters (point C + d1 cosh u + d2 sinh u)
fn principal_hyperbola(center: Vec3, d1: Vec3, d2: Vec3) -> Option<Conic> {
    let s = dot3(d1, d1) + dot3(d2, d2);
    let th = -2.0 * dot3(d1, d2) / s;
    if !(th.abs() < 1.0) {
        return None;
    }
    let u0 = 0.5 * th.atanh();
    let av = add(mul(d1, u0.cosh()), mul(d2, u0.sinh()));
    let bv = add(mul(d1, u0.sinh()), mul(d2, u0.cosh()));
    let n = cross3(av, bv);
    if len(n) == 0.0 {
        return None;
    }
    Some(Conic::Hyperbola { center, axis: unit(n), refdir: unit(av), a: len(av), b: len(bv) })
}

/// the conic of one rational quadratic Bezier piece, its parameter running from P0 to P2;
/// None when the piece is degenerate (its points in one line, a weight not positive)
pub(crate) fn conic_of_piece(p: [Vec3; 3], w: [f64; 3]) -> Option<Conic> {
    if !(w.iter().all(|x| *x > 0.0 && x.is_finite())) {
        return None;
    }
    let w = w[1] / (w[0] * w[2]).sqrt();
    let (p0, p1, p2) = (p[0], p[1], p[2]);
    let m = mul(add(p0, p2), 0.5);
    let chord = sub3(p2, p0);
    let n = cross3(sub3(p1, p0), chord);
    if len(n) <= num!(relative.degenerate.boolean) * len(chord) * len(sub3(p1, p0)).max(len(chord)) {
        return None;
    }
    if (w - 1.0).abs() <= num!(relative.result_check.step_conic_kept) {
        // a parabola: B(t) = P0 + 2 t E + t^2 D with E = P1 - P0, D = P0 - 2 P1 + P2
        let d = add(sub3(p0, mul(p1, 2.0)), p2);
        let dl = len(d);
        if dl == 0.0 {
            return None;
        }
        let x = mul(d, 1.0 / dl);
        let e = sub3(p1, p0);
        let e_par = dot3(e, x);
        let ep = sub3(e, mul(x, e_par));
        let e_perp = len(ep);
        if e_perp == 0.0 {
            return None;
        }
        let y = mul(ep, 1.0 / e_perp);
        // along x: x = alpha y^2 + beta y in the (x, y) frame at P0
        let alpha = dl / (4.0 * e_perp * e_perp);
        let beta = e_par / e_perp;
        let y0 = -beta / (2.0 * alpha);
        let x0 = -beta * beta / (4.0 * alpha);
        let apex = add(p0, add(mul(x, x0), mul(y, y0)));
        let focal = 1.0 / (4.0 * alpha);
        return Some(Conic::Parabola { apex, axis: unit(cross3(x, y)), refdir: x, focal });
    }
    let s = mul(add(m, mul(p1, w)), 1.0 / (1.0 + w));
    let c = add(m, mul(sub3(m, p1), w * w / (1.0 - w * w)));
    let d1 = sub3(s, c);
    let k = dot3(sub3(m, c), d1) / dot3(d1, d1);
    let half = mul(chord, 0.5);
    if w < 1.0 {
        let sin_phi = (1.0 - k * k).max(0.0).sqrt();
        if sin_phi == 0.0 {
            return None;
        }
        Some(principal_ellipse(c, d1, mul(half, 1.0 / sin_phi)))
    } else {
        let sinh_phi = (k * k - 1.0).max(0.0).sqrt();
        if sinh_phi == 0.0 {
            return None;
        }
        principal_hyperbola(c, d1, mul(half, 1.0 / sinh_phi))
    }
}

/// the point of a rational quadratic Bezier piece at t
pub(crate) fn piece_point(p: &[Vec3; 3], w: &[f64; 3], t: f64) -> Vec3 {
    let b = [(1.0 - t) * (1.0 - t) * w[0], 2.0 * t * (1.0 - t) * w[1], t * t * w[2]];
    let s = b[0] + b[1] + b[2];
    std::array::from_fn(|i| (b[0] * p[0][i] + b[1] * p[1][i] + b[2] * p[2][i]) / s)
}

// the parts of a B-spline curve entity: (degree, points, multiplicities, weights)
pub(crate) type SplineParts = (i64, Vec<u64>, Vec<i64>, Option<Vec<f64>>);

/// the knots of a B-spline curve entity and its closed_curve flag
pub(crate) fn spline_knots(e: &Ent) -> Option<(Vec<f64>, bool)> {
    let (knots, closed) = if e.is_complex() {
        (e.part("B_SPLINE_CURVE_WITH_KNOTS")?.get(1)?, e.part("B_SPLINE_CURVE")?.get(3)?)
    } else {
        (e.parts[0].1.get(7)?, e.parts[0].1.get(4)?)
    };
    let k = as_list(knots)?.iter().map(as_f64).collect::<Option<Vec<f64>>>()?;
    Some((k, crate::step_read::as_bool(closed).unwrap_or(false)))
}

pub(crate) fn spline_parts(e: &Ent) -> Option<SplineParts> {
    let ints = |v: &Val| -> Option<Vec<i64>> {
        as_list(v)?.iter().map(|x| if let Val::Int(i) = x { Some(*i) } else { None }).collect()
    };
    let refs = |v: &Val| -> Option<Vec<u64>> { as_list(v)?.iter().map(as_ref).collect() };
    if e.is_complex() {
        let bs = e.part("B_SPLINE_CURVE")?;
        let wk = e.part("B_SPLINE_CURVE_WITH_KNOTS")?;
        let deg = match bs.first()? {
            Val::Int(d) => *d,
            _ => return None,
        };
        let weights = match e.part("RATIONAL_B_SPLINE_CURVE") {
            Some(r) => Some(as_list(r.first()?)?.iter().map(as_f64).collect::<Option<Vec<f64>>>()?),
            None => None,
        };
        // only these parts may be there
        let known = ["BOUNDED_CURVE", "B_SPLINE_CURVE", "B_SPLINE_CURVE_WITH_KNOTS", "CURVE", "GEOMETRIC_REPRESENTATION_ITEM", "RATIONAL_B_SPLINE_CURVE", "REPRESENTATION_ITEM"];
        if !e.parts.iter().all(|p| known.contains(&p.0.as_str())) {
            return None;
        }
        Some((deg, refs(bs.get(1)?)?, ints(wk.first()?)?, weights))
    } else if e.name() == "B_SPLINE_CURVE_WITH_KNOTS" {
        let ps = &e.parts[0].1;
        let deg = match ps.get(1)? {
            Val::Int(d) => *d,
            _ => return None,
        };
        Some((deg, refs(ps.get(2)?)?, ints(ps.get(6)?)?, None))
    } else {
        None
    }
}

/// is this entity a B-spline curve made of whole quadratic Bezier pieces (the shape of a
/// conic or a chain of conic arcs)? Decided on the entity alone.
pub(crate) fn conic_shaped(e: &Ent) -> bool {
    let Some((deg, pts, mult, weights)) = spline_parts(e) else { return false };
    if deg != 2 || mult.len() < 2 || mult[0] != 3 || mult[mult.len() - 1] != 3 || mult[1..mult.len() - 1].iter().any(|&m| m != 2) {
        return false;
    }
    let pieces = mult.len() - 1;
    if pts.len() != 2 * pieces + 1 {
        return false;
    }
    match weights {
        Some(w) => w.len() == pts.len() && w.iter().all(|x| *x > 0.0),
        None => true,
    }
}

/// the one conic a conic-shaped spline lies on (parameter from its first control point to its
/// last), proved within `tol` (mm): every piece's conic must hold the points of every piece.
/// None when it is not one conic.
pub(crate) fn spline_conic(rd: &Rd, id: u64, mm: f64, tol: f64) -> Result<Option<Conic>, StepRefusal> {
    let e = rd.ent(id)?;
    let Some((_, pts, mult, weights)) = spline_parts(e) else { return Ok(None) };
    let mut p = Vec::with_capacity(pts.len());
    for &q in &pts {
        let v = rd.point(q)?;
        p.push(mul(v, mm));
    }
    let w = weights.unwrap_or_else(|| vec![1.0; p.len()]);
    let pieces = mult.len() - 1;
    let piece = |k: usize| -> ([Vec3; 3], [f64; 3]) { ([p[2 * k], p[2 * k + 1], p[2 * k + 2]], [w[2 * k], w[2 * k + 1], w[2 * k + 2]]) };
    let (p0, w0) = piece(0);
    let Some(conic) = conic_of_piece(p0, w0) else { return Ok(None) };
    // every piece: its points on the conic, and the parameter keeps running the same way
    let mut last = conic.param(p0[0]);
    for k in 0..pieces {
        let (pk, wk) = piece(k);
        if let Some(ck) = conic_of_piece(pk, wk) {
            if ck.kind() != conic.kind() {
                return Ok(None);
            }
        } else {
            return Ok(None);
        }
        for j in 0..=int!(samples.along.step_spline_conic) {
            let q = piece_point(&pk, &wk, j as f64 / int!(samples.along.step_spline_conic, usize) as f64);
            if conic.gap(q) > tol {
                return Ok(None);
            }
        }
        // direction: the middle of the piece lies after its start
        let (a, m, b) = (conic.param(pk[0]), conic.param(piece_point(&pk, &wk, 0.5)), conic.param(pk[2]));
        let forward = match conic {
            Conic::Ellipse { .. } => {
                let tau = std::f64::consts::TAU;
                let d1 = (m - a).rem_euclid(tau);
                let d2 = (b - a).rem_euclid(tau);
                d1 > 0.0 && d1 < d2
            }
            _ => a < m && m < b,
        };
        if !forward {
            return Ok(None);
        }
        if !matches!(conic, Conic::Ellipse { .. }) && k > 0 && a < last - num!(param.range_end.solids) {
            return Ok(None);
        }
        last = b;
    }
    Ok(Some(conic))
}
