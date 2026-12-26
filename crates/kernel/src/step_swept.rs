// STEP writer and reader: spline surfaces that are a curve turned round an axis, or a conic pulled along a line, are written as
// what they are: SURFACE_OF_REVOLUTION, SURFACE_OF_LINEAR_EXTRUSION (ISO 10303-42), the curve as ELLIPSE, PARABOLA or HYPERBOLA between
// two parameters (TRIMMED_CURVE) or as a B-spline curve. Other programs measure and offset such faces exactly; as rational spline
// surfaces they are the same shape, but OpenCascade's volume of them is off by some 1e-4 at its usual setting.
// The reader takes the same forms back to the same spline surface. Other curves in these entities (a line, a circle, a conic without
// ends) are refused by name.

use crate::geom::{cross3, dot3, sub3};
use crate::model::Vec3;
use crate::p21::Val;
use crate::span::Span;
use crate::spline::SplineCurve;
use crate::spline_surface::SplineSurface;
use crate::step::Writer;
use crate::step_conic::{conic_of_piece, Conic};
use crate::step_read::{as_bool, as_f64, as_list, as_ref, Rd, StepRefusal};
use std::f64::consts::{FRAC_1_SQRT_2, TAU};

/// a circle of four quarters as a rational quadratic: its control points in units of the radius
const RIM: [[f64; 2]; 9] = [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [-1.0, 1.0], [-1.0, 0.0], [-1.0, -1.0], [0.0, -1.0], [1.0, -1.0], [1.0, 0.0]];

fn len(v: Vec3) -> f64 {
    dot3(v, v).sqrt()
}
fn at(o: Vec3, x: Vec3, a: f64, y: Vec3, b: f64) -> Vec3 {
    std::array::from_fn(|i| o[i] + a * x[i] + b * y[i])
}

/// the surface made by turning a curve once round the axis through `o` along the unit `z`, from where the curve lies
pub(crate) fn revolved(c: &SplineCurve, o: Vec3, z: Vec3) -> SplineSurface {
    let nv = c.points.len();
    let own = |j: usize| c.weights.as_ref().map_or(1.0, |w| w[j]);
    // of every control point: its foot on the axis, the arm to it, and that arm a quarter turn on
    let arms: Vec<(Vec3, Vec3, Vec3)> = c.points.iter().map(|p| {
        let h = dot3(sub3(*p, o), z);
        let foot = at(o, z, h, z, 0.0);
        let x = sub3(*p, foot);
        (foot, x, cross3(z, x))
    }).collect();
    SplineSurface {
        degree: [2, c.degree],
        nv,
        points: RIM.iter().flat_map(|q| arms.iter().map(move |(f, x, y)| at(*f, *x, q[0], *y, q[1]))).collect(),
        weights: Some((0..9 * nv).map(|k| if k / nv % 2 == 1 { FRAC_1_SQRT_2 * own(k % nv) } else { own(k % nv) }).collect()),
        knots: [vec![0.0, 1.0, 2.0, 3.0, 4.0], c.knots.clone()],
        mults: [vec![3, 2, 2, 2, 3], c.mults.clone()],
        closed: [true, false],
    }
}

/// a curve pulled by the vector `d`
pub(crate) fn extruded(c: &SplineCurve, d: Vec3) -> SplineSurface {
    SplineSurface {
        degree: [c.degree, 1],
        nv: 2,
        points: c.points.iter().flat_map(|p| [*p, at(*p, d, 1.0, d, 0.0)]).collect(),
        weights: c.weights.as_ref().map(|w| w.iter().flat_map(|x| [*x, *x]).collect()),
        knots: [c.knots.clone(), vec![0.0, len(d)]],
        mults: [c.mults.clone(), vec![2, 2]],
        closed: [false; 2],
    }
}

// the row of control points along v at u's start as a curve
fn first_row(s: &SplineSurface) -> SplineCurve {
    SplineCurve { degree: s.degree[1], points: s.points[..s.nv].to_vec(), weights: s.weights.as_ref().map(|w| w[..s.nv].to_vec()).filter(|w| w.iter().any(|x| *x != w[0])), knots: s.knots[1].clone(), mults: s.mults[1].clone(), closed: false }
}

// the same surface with the same parameters: only then a file gives back what was written into it
fn alike(a: &SplineSurface, b: &SplineSurface) -> bool {
    let size = a.points.iter().map(|p| len(sub3(*p, a.points[0]))).fold(0.0, f64::max);
    let scale = a.weights.as_ref().map_or(1.0, |w| w[0]);
    a.points.len() == b.points.len()
        && (&a.knots, &a.mults, a.closed) == (&b.knots, &b.mults, b.closed)
        && a.points.iter().zip(&b.points).all(|(p, q)| len(sub3(*p, *q)) <= num!(length.same_geometry.step) * size)
        && match (&a.weights, &b.weights) {
            (None, None) => true,
            (Some(v), Some(w)) => v.iter().zip(w).all(|(v, w)| (v / scale - w / w0(b)).abs() <= num!(length.same_geometry.solids_screw_mesh)),
            _ => false,
        }
}

fn w0(s: &SplineSurface) -> f64 {
    s.weights.as_ref().map_or(1.0, |w| w[0])
}

// is the surface a curve turned once round an axis: the curve, a point of the axis, its direction
fn is_revolved(s: &SplineSurface) -> Option<(SplineCurve, Vec3, Vec3)> {
    if s.degree[0] != 2 || s.mults[0] != [3, 2, 2, 2, 3] || s.points.len() != 9 * s.nv || s.weights.is_none() {
        return None;
    }
    let p = |i: usize, j: usize| s.points[i * s.nv + j];
    // the widest circle tells the axis
    let j = (0..s.nv).max_by(|a, b| len(sub3(p(0, *a), p(4, *a))).total_cmp(&len(sub3(p(0, *b), p(4, *b)))))?;
    let o: Vec3 = std::array::from_fn(|i| 0.5 * (p(0, j)[i] + p(4, j)[i]));
    let n = cross3(sub3(p(0, j), o), sub3(p(2, j), o));
    if !(len(n) > 0.0) {
        return None;
    }
    let z = n.map(|x| x / len(n));
    // (an axis along one of the space, but for the dust of a turn, is that one)
    let z = if z.iter().filter(|x| x.abs() < num!(angle.parallel.step)).count() == 2 { z.map(|x| if x.abs() < 0.5 { 0.0 } else { x.signum() }) } else { z };
    let c = first_row(s);
    alike(s, &revolved(&c, o, z)).then_some((c, o, z))
}

// is it a conic pulled along a line: the conic, the way
fn is_extruded_conic(s: &SplineSurface) -> Option<(SplineCurve, Vec3)> {
    if s.degree != [2, 1] || s.nv != 2 || s.mults[1] != [2, 2] || s.weights.is_none() {
        return None;
    }
    let column = |v: &[f64]| v.iter().step_by(2).copied().collect::<Vec<_>>();
    let c = SplineCurve { degree: 2, points: s.points.iter().step_by(2).copied().collect(), weights: s.weights.as_ref().map(|w| column(w)), knots: s.knots[0].clone(), mults: s.mults[0].clone(), closed: false };
    let d = sub3(s.points[1], s.points[0]);
    (len(d) > 0.0 && alike(s, &extruded(&c, d)) && conic_kept(&c).is_some()).then_some((c, d))
}

// the conic all pieces of a quadratic spline lie on, and its parameters at both ends
fn conic_of(c: &SplineCurve) -> Option<(Conic, f64, f64)> {
    let n = c.knots.len() - 1;
    if c.degree != 2 || c.points.len() != 2 * n + 1 || c.mults[1..n].iter().any(|m| *m != 2) {
        return None;
    }
    let w = |i: usize| c.weights.as_ref().map_or(1.0, |w| w[i]);
    let piece = |k: usize| conic_of_piece([c.points[2 * k], c.points[2 * k + 1], c.points[2 * k + 2]], [w(2 * k), w(2 * k + 1), w(2 * k + 2)]);
    let k = piece(0)?;
    let size = c.points.iter().map(|p| len(sub3(*p, c.points[0]))).fold(0.0, f64::max);
    let (a, b) = c.domain();
    if (0..=int!(samples.along.step_check_read, usize) * n).any(|i| k.gap(c.point(a + (b - a) * i as f64 / (int!(samples.along.step_check_read, usize) * n) as f64)) > num!(length.lies_on.boolean) * size) {
        return None;
    }
    let (t0, mut t1) = (k.param(c.points[0]), k.param(c.points[2 * n]));
    if let Conic::Ellipse { .. } = k {
        // a quarter turn at most for each piece
        while t1 <= t0 {
            t1 += TAU;
        }
        if t1 - t0 > num!(angle.limit.step_conic_of) * TAU * n as f64 {
            return None;
        }
    }
    (t1 > t0).then_some((k, t0, t1))
}

// the conic of a curve that `read_curve` makes again as it is, with the same pieces, weights and knots
fn conic_kept(c: &SplineCurve) -> Option<(Conic, f64, f64)> {
    let k = conic_of(c)?;
    let n = c.knots.len() - 1;
    let w = |i: usize| c.weights.as_ref().map_or(1.0, |w| w[i]);
    let pieces = match k.0 {
        Conic::Ellipse { .. } => Span::ellipse([0.0; 2], [1.0, 0.0], [0.0, 1.0], k.1, k.2).len(),
        _ => 1,
    };
    (n == pieces && (0..=n).all(|i| c.knots[i] == i as f64 && (w(2 * i) - 1.0).abs() <= num!(relative.result_check.step_conic_kept)) && (0..n).all(|i| (w(2 * i + 1) - w(1)).abs() <= num!(relative.result_check.step_conic_kept))).then_some(k)
}

/// a surface that is a conic turned about an axis: the conic, a point of the axis, its direction
pub(crate) fn turned_conic(s: &SplineSurface) -> Option<(Conic, Vec3, Vec3)> {
    if s.degree != [2, 2] {
        return None;
    }
    let (c, o, z) = is_revolved(s)?;
    Some((conic_of(&c)?.0, o, z))
}

/// the entity of a surface that is a turned curve or a pulled conic (its text); None: any other spline surface
pub(crate) fn swept_text(s: &SplineSurface, w: &mut Writer) -> Option<String> {
    if let Some((c, o, z)) = is_revolved(s) {
        let c = curve(&c, w);
        let (p, d) = (w.point(o), w.direction(z));
        let a = w.add(&format!("AXIS1_PLACEMENT('',#{p},#{d})"));
        return Some(format!("SURFACE_OF_REVOLUTION('',#{c},#{a})"));
    }
    let (c, d) = is_extruded_conic(s)?;
    let c = curve(&c, w);
    let l = len(d);
    let e = w.direction(d.map(|x| x / l));
    let v = w.add(&format!("VECTOR('',#{e},{})", crate::step::real(l)));
    Some(format!("SURFACE_OF_LINEAR_EXTRUSION('',#{c},#{v})"))
}

fn curve(c: &SplineCurve, w: &mut Writer) -> usize {
    let real = crate::step::real;
    let Some((k, t0, t1)) = conic_kept(c) else {
        let text = crate::step::spline_curve_text(c, &mut |p| w.point(p));
        return w.add(&text);
    };
    let place = |w: &mut Writer, o: Vec3, z: Vec3, x: Vec3| {
        let (p, u) = (w.point(o), |v: Vec3| v.map(|x| x / len(v)));
        w.placement(p, u(z), u(x))
    };
    let basis = match k {
        Conic::Ellipse { center, major, minor } => {
            let a = place(w, center, cross3(major, minor), major);
            w.add(&format!("ELLIPSE('',#{a},{},{})", real(len(major)), real(len(minor))))
        }
        Conic::Parabola { apex, axis, refdir, focal } => {
            let a = place(w, apex, axis, refdir);
            w.add(&format!("PARABOLA('',#{a},{})", real(focal)))
        }
        Conic::Hyperbola { center, axis, refdir, a: x, b: y } => {
            let a = place(w, center, axis, refdir);
            w.add(&format!("HYPERBOLA('',#{a},{},{})", real(x), real(y)))
        }
    };
    w.add(&format!("TRIMMED_CURVE('',#{basis},(PARAMETER_VALUE({})),(PARAMETER_VALUE({})),.T.,.PARAMETER.)", real(t0), real(t1)))
}

// ---------------------------------------------------------------- reading

/// is this one of the two entities
pub(crate) fn is_swept(e: &crate::p21::Ent) -> bool {
    !e.is_complex() && matches!(e.name(), "SURFACE_OF_REVOLUTION" | "SURFACE_OF_LINEAR_EXTRUSION")
}

/// the spline surface such an entity is; `rad`: the size of the file's angle unit
pub(crate) fn swept_surface(rd: &Rd, id: u64, mm: f64, rad: Option<f64>) -> Result<SplineSurface, StepRefusal> {
    let (name, p) = rd.simple(id, &["SURFACE_OF_REVOLUTION", "SURFACE_OF_LINEAR_EXTRUSION"])?;
    let c = read_curve(rd, rd.ref_at(id, p, 1)?, mm, rad)?;
    let way = rd.ref_at(id, p, 2)?;
    if name == "SURFACE_OF_LINEAR_EXTRUSION" {
        let (_, v) = rd.simple(way, &["VECTOR"])?;
        let (d, l) = (rd.direction(rd.ref_at(way, v, 1)?)?, rd.f64_at(way, v, 2)? * mm);
        if !(l > 0.0) {
            return rd.bad(way, "is a vector of length zero");
        }
        // (the surface goes on for ever along the vector; the piece that is held is as long as the vector)
        return Ok(extruded(&c, d.map(|x| x * l)));
    }
    let (_, a) = rd.simple(way, &["AXIS1_PLACEMENT"])?;
    let o = rd.point(rd.ref_at(way, a, 1)?)?.map(|x| x * mm);
    let z = match as_ref(rd.arg(way, a, 2)?) {
        Some(r) => rd.direction(r)?,
        None => [0.0, 0.0, 1.0],
    };
    // the curve lies in a plane with the axis (else the surface is still right, but none we write)
    Ok(revolved(&c, o, z))
}

fn read_curve(rd: &Rd, id: u64, mm: f64, rad: Option<f64>) -> Result<SplineCurve, StepRefusal> {
    let e = rd.ent(id)?;
    if let Some((degree, refs, mults, weights)) = crate::step_conic::spline_parts(e) {
        let Some((knots, closed)) = crate::step_conic::spline_knots(e) else { return rd.bad(id, "is a spline whose knots cannot be read") };
        let points = refs.iter().map(|r| rd.point(*r).map(|p| p.map(|x| x * mm))).collect::<Result<Vec<_>, _>>()?;
        let c = SplineCurve { degree: usize::try_from(degree).unwrap_or(0), points, weights, knots, mults: mults.iter().map(|m| usize::try_from(*m).unwrap_or(0)).collect(), closed };
        return match c.fault() {
            Some(t) => rd.bad(id, t),
            None => Ok(c),
        };
    }
    if e.is_complex() || e.name() != "TRIMMED_CURVE" {
        return rd.bad(id, "is the curve of a turned or pulled surface, but neither a spline nor a conic with two ends: not read yet");
    }
    let (_, p) = rd.simple(id, &["TRIMMED_CURVE"])?;
    let basis = rd.ref_at(id, p, 1)?;
    let end = |k: usize| p.get(k).and_then(as_list).and_then(|l| l.iter().find_map(|v| match v {
        Val::Typed(n, b) if n == "PARAMETER_VALUE" => match &**b {
            Val::List(l) => l.first().and_then(as_f64),
            v => as_f64(v),
        },
        _ => None,
    }));
    let (Some(t0), Some(t1), Some(true)) = (end(2), end(3), p.get(4).and_then(as_bool)) else {
        return rd.bad(id, "is trimmed by points or against its curve: not read yet");
    };
    let (kind, k) = rd.simple(basis, &["ELLIPSE", "PARABOLA", "HYPERBOLA"])?;
    let f = rd.frame(rd.ref_at(basis, k, 1)?)?;
    let o = f.o.map(|x| x * mm);
    let a = rd.f64_at(basis, k, 2)? * mm;
    let b = if kind == "PARABOLA" { a } else { rd.f64_at(basis, k, 3)? * mm };
    if !(a > 0.0 && b > 0.0) {
        return rd.bad(basis, "is a conic with a size that is not positive");
    }
    // in the plane of the conic: spans, then into space
    let spans = match kind {
        "ELLIPSE" => {
            let Some(r) = rad else { return rd.bad(id, "needs an angle, but the file states no plane-angle unit the reader understands") };
            let (t0, mut t1) = (t0 * r, t1 * r);
            while t1 <= t0 {
                t1 += TAU;
            }
            Span::ellipse([0.0; 2], [a, 0.0], [0.0, b], t0, t1)
        }
        _ if !(t1 > t0) => return rd.bad(id, "is a piece of a conic without length"),
        "PARABOLA" => {
            let q = |t: f64| [a * t * t, 2.0 * a * t];
            vec![Span::conic(q(t0), [a * t0 * t1, a * (t0 + t1)], q(t1), 1.0)]
        }
        _ => {
            let q = |t: f64| [a * t.cosh(), b * t.sinh()];
            let (m, h) = (0.5 * (t0 + t1), (0.5 * (t1 - t0)).cosh());
            vec![Span::conic(q(t0), q(m).map(|x| x / h), q(t1), h)]
        }
    };
    let n = spans.len();
    let lay = |q: [f64; 2]| at(o, f.x, q[0], f.y, q[1]);
    let mut points = vec![lay(spans[0].p[0])];
    points.extend(spans.iter().flat_map(|s| [lay(s.p[1]), lay(s.p[2])]));
    let weights: Vec<f64> = (0..=2 * n).map(|i| if i % 2 == 1 { spans[i / 2].w[1] } else { 1.0 }).collect();
    let mults = (0..=n).map(|i| if i == 0 || i == n { 3 } else { 2 }).collect();
    let c = SplineCurve { degree: 2, points, weights: (kind != "PARABOLA").then_some(weights), knots: (0..=n).map(|i| i as f64).collect(), mults, closed: false };
    match c.fault() {
        Some(t) => rd.bad(id, t),
        None => Ok(c),
    }
}
