// STEP reader and writer, stage 7: B_SPLINE_SURFACE_WITH_KNOTS, plain and rational. Attribute order from
// ISO 10303-42: degrees, rows of control points (u outer, v inner), form, closed flags, self-intersect;
// multiplicities and knots of u and v, knot form; rows of weights.

use crate::geom::sub3;
use crate::model::Vec3;
use crate::p21::{Ent, Val};
use crate::spline_surface::SplineSurface;
use crate::step_read::{as_bool, as_f64, as_list, as_ref, Rd, StepRefusal};

pub(crate) fn is_spline_surface(e: &Ent) -> bool {
    e.part("B_SPLINE_SURFACE_WITH_KNOTS").is_some()
}

/// the surface entity `id`, lengths times `mm`
pub(crate) fn spline_surface(rd: &Rd, id: u64, mm: f64) -> Result<SplineSurface, StepRefusal> {
    let e = rd.ent(id)?;
    match raw(e) {
        Some((degree, rows, weights, knots, mults, closed)) => {
            let nv = rows.first().map_or(0, |r| r.len());
            if rows.iter().any(|r| r.len() != nv) || weights.as_ref().is_some_and(|w| w.len() != rows.len() || w.iter().any(|r| r.len() != nv)) {
                return rd.bad(id, "has rows of different lengths");
            }
            let mut points = Vec::with_capacity(rows.len() * nv);
            for r in rows.iter().flatten() {
                let p: Vec3 = rd.point(*r)?;
                points.push(p.map(|x| x * mm));
            }
            let s = SplineSurface { degree, nv, points, weights: weights.map(|w| w.concat()), knots, mults, closed };
            match s.fault() {
                Some(t) => rd.bad(id, t),
                None => Ok(s),
            }
        }
        None => rd.bad(id, "is a spline surface whose numbers cannot be read"),
    }
}

type Raw = ([usize; 2], Vec<Vec<u64>>, Option<Vec<Vec<f64>>>, [Vec<f64>; 2], [Vec<usize>; 2], [bool; 2]);

fn raw(e: &Ent) -> Option<Raw> {
    // the parameters of the surface, those of its knots, those of its weights
    let (s, k, w): (&[Val], &[Val], Option<&Val>) = if e.is_complex() {
        const KNOWN: [&str; 8] = [
            "BOUNDED_SURFACE",
            "B_SPLINE_SURFACE",
            "B_SPLINE_SURFACE_WITH_KNOTS",
            "GEOMETRIC_REPRESENTATION_ITEM",
            "RATIONAL_B_SPLINE_SURFACE",
            "REPRESENTATION_ITEM",
            "SURFACE",
            "",
        ];
        if !e.parts.iter().all(|p| KNOWN.contains(&p.0.as_str())) {
            return None;
        }
        let w = match e.part("RATIONAL_B_SPLINE_SURFACE") {
            Some(w) => Some(w.first()?),
            None => None,
        };
        (e.part("B_SPLINE_SURFACE")?, e.part("B_SPLINE_SURFACE_WITH_KNOTS")?, w)
    } else {
        let p = &e.parts[0].1;
        (p.get(1..8)?, p.get(8..)?, None)
    };
    let size = |v: &Val| -> Option<usize> { if let Val::Int(i) = v { usize::try_from(*i).ok() } else { None } };
    let numbers = |v: &Val| -> Option<Vec<f64>> { as_list(v)?.iter().map(as_f64).collect() };
    let counts = |v: &Val| -> Option<Vec<usize>> { as_list(v)?.iter().map(size).collect() };
    let rows = as_list(s.get(2)?)?.iter().map(|r| as_list(r)?.iter().map(as_ref).collect::<Option<Vec<u64>>>()).collect::<Option<Vec<_>>>()?;
    let weights = match w {
        Some(w) => Some(as_list(w)?.iter().map(numbers).collect::<Option<Vec<_>>>()?),
        None => None,
    };
    let flag = |i: usize| s.get(i).and_then(as_bool).unwrap_or(false);
    Some((
        [size(s.first()?)?, size(s.get(1)?)?],
        rows,
        weights,
        [numbers(k.get(2)?)?, numbers(k.get(3)?)?],
        [counts(k.first()?)?, counts(k.get(1)?)?],
        [flag(4), flag(5)],
    ))
}

/// the text of the surface entity; `point` writes a control point and gives its number
pub(crate) fn surface_text(s: &SplineSurface, point: &mut dyn FnMut(Vec3) -> usize, reals: &dyn Fn(&[f64]) -> String) -> String {
    let ids: Vec<String> = s.points.iter().map(|p| format!("#{}", point(*p))).collect();
    let rows = |v: &[String]| v.chunks(s.nv).map(|r| format!("({})", r.join(","))).collect::<Vec<_>>().join(",");
    let ints = |v: &[usize]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
    let tf = |b: bool| if b { ".T." } else { ".F." };
    let shape = format!("{},{},({}),.UNSPECIFIED.,{},{},.F.", s.degree[0], s.degree[1], rows(&ids), tf(s.closed[0]), tf(s.closed[1]));
    let knots = format!("({}),({}),({}),({}),.UNSPECIFIED.", ints(&s.mults[0]), ints(&s.mults[1]), reals(&s.knots[0]), reals(&s.knots[1]));
    match &s.weights {
        None => format!("B_SPLINE_SURFACE_WITH_KNOTS('',{},{})", shape, knots),
        Some(w) => {
            let w: Vec<String> = w.chunks(s.nv).map(|r| format!("({})", reals(r))).collect();
            format!(
                "( BOUNDED_SURFACE() B_SPLINE_SURFACE({}) B_SPLINE_SURFACE_WITH_KNOTS({}) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(({})) REPRESENTATION_ITEM('') SURFACE() )",
                shape,
                knots,
                w.join(",")
            )
        }
    }
}

/// is `p` a point where a side of the surface is drawn together
pub(crate) fn drawn_together(s: &SplineSurface, p: Vec3, tol: f64) -> bool {
    let nu = s.points.len() / s.nv;
    let near = |q: Vec3| { let d = sub3(q, p); crate::geom::dot3(d, d).sqrt() <= tol };
    [0, nu - 1].iter().any(|i| (0..s.nv).all(|j| near(s.points[i * s.nv + j]))) || [0, s.nv - 1].iter().any(|j| (0..nu).all(|i| near(s.points[i * s.nv + j])))
}
