// deleting faces, third part (defeature.rs): what a group of faces is called, and what became of the faces beside it. Only words: nothing is decided
// here but which side of an edge is a fillet or a chamfer (`band`).

use crate::boolean_pool::len3;
use crate::defeature::{edge_convex, loops_of, normal_at};
use crate::fillet_chain::Around;
use crate::geom::{cross3, dot3, sub3};
use crate::local::{Change, Source};
use crate::model::*;

/// a face that rounds (true) or breaks an edge between two others, and its radius or width
pub(crate) fn band(at: &Around, f: usize) -> Option<(bool, f64)> {
    let b = at.body;
    let face = &b.faces[f];
    // the borders: the neighbour, a point, both normals there, the length and whether it is an outer edge
    let mut sides: Vec<(usize, Vec3, Vec3, Vec3, f64, Option<bool>)> = Vec::new();
    for &(e, back) in loops_of(face).flatten() {
        let Some(g) = at.uses[e.0 as usize][usize::from(!back)].map(|g| g.0 as usize).filter(|g| *g != f && !crate::defeature_way::one_surface(face, &b.faces[*g], 1.0)) else { continue };
        let ps = b.edge_curve(e)?.samples(8);
        let p = ps[ps.len() / 2];
        let long = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
        sides.push((g, p, normal_at(face, p)?, normal_at(&b.faces[g], p)?, long, edge_convex(at, e)));
    }
    let area = |i: usize| b.face_terms_checked(&b.faces[i]).map_or(0.0, |t| t.1);
    let round = match &face.surface {
        Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } => Some(*radius),
        Surface::Torus { minor, .. } => Some(*minor),
        Surface::Spline(_) => Some(0.0),
        _ => None,
    };
    if let Some(r) = round {
        let soft: Vec<_> = sides.iter().filter(|s| len3(cross3(s.2, s.3)) < num!(angle.parallel.defeature) && dot3(s.2, s.3) > 0.0).collect();
        let turned = soft.iter().any(|x| soft.iter().any(|y| x.0 != y.0 && dot3(x.2, y.2) < num!(angle.sharp_edge.defeature_band_3) && dot3(x.2, y.2) > -num!(angle.sharp_edge.defeature_band_4)));
        return turned.then_some((true, r));
    }
    if !matches!(face.surface, Surface::Plane { .. } | Surface::Cone { .. }) {
        return None;
    }
    let own = area(f);
    for (i, x) in sides.iter().enumerate() {
        for y in &sides[i + 1..] {
            let lean = |s: &(usize, Vec3, Vec3, Vec3, f64, Option<bool>)| (num!(angle.sharp_edge.defeature_band)..num!(angle.sharp_edge.defeature_band_2)).contains(&dot3(s.2, s.3));
            if x.0 != y.0 && x.5.is_some() && x.5 == y.5 && lean(x) && lean(y) && area(x.0) >= num!(relative.factor_on_tolerance.defeature_band) * own && area(y.0) >= num!(relative.factor_on_tolerance.defeature_band) * own {
                // (on both sides of it: the other two faces are farther turned from each other than it is from them)
                let (n, m) = (x.3, y.3);
                if dot3(n, m) < dot3(x.2, n).min(dot3(y.2, m)) - num!(relative.result_check.defeature_band) {
                    return Some((false, own / x.4.max(y.4)));
                }
            }
        }
    }
    None
}

/// a size in words
pub(crate) fn size(x: f64) -> String {
    let s = format!("{:.3}", x);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn list(l: &[f64]) -> String {
    let l: Vec<String> = l.iter().map(|x| size(*x)).collect();
    match l.len() {
        0 => String::new(),
        1 => l[0].clone(),
        n => format!("{} and {}", l[..n - 1].join(", "), l[n - 1]),
    }
}

fn axis_of(s: &Surface) -> Option<(Vec3, Vec3)> {
    match s {
        Surface::Cylinder { origin, axis, .. } | Surface::Cone { origin, axis, .. } | Surface::Torus { origin, axis, .. } => Some((*origin, *axis)),
        _ => None,
    }
}

// how far the edges of a face reach along a direction
fn extent(b: &Body, f: &Face, z: Vec3) -> [f64; 2] {
    let mut r = [f64::INFINITY, f64::NEG_INFINITY];
    for p in loops_of(f).flatten().filter_map(|u| b.edge_curve(u.0)).flat_map(|c| c.samples(8)) {
        let h = dot3(p, z);
        r = [r[0].min(h), r[1].max(h)];
    }
    r
}

// the largest radius of a cone face
fn widest(b: &Body, f: &Face) -> f64 {
    let Some((o, z)) = axis_of(&f.surface) else { return 0.0 };
    loops_of(f).flatten().filter_map(|u| b.edge_curve(u.0)).flat_map(|c| c.samples(4)).map(|p| len3(cross3(sub3(p, o), z))).fold(0.0, f64::max)
}

fn area_of(b: &Body, f: usize) -> f64 {
    b.face_terms_checked(&b.faces[f]).map_or(0.0, |t| t.1)
}

/// the faces that are chosen, in words
pub(crate) fn gone(at: &Around, faces: &[usize]) -> String {
    let b = at.body;
    let n = faces.len();
    let bands: Vec<_> = faces.iter().map(|f| band(at, *f)).collect();
    let fillets = bands.iter().filter(|x| x.is_some_and(|x| x.0)).count();
    // (the corner where fillets meet is a ball or a patch without two smooth sides across)
    if fillets > 0 && faces.iter().zip(&bands).all(|(f, x)| x.is_some_and(|x| x.0) || matches!(b.faces[*f].surface, Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spline(_))) {
        let mut r: Vec<f64> = bands.iter().flatten().map(|x| x.1).filter(|x| *x > 0.0).collect();
        r.sort_by(f64::total_cmp);
        r.dedup_by(|a, b| (*a - *b).abs() < num!(param.range_end.sheet_app));
        let of = if r.is_empty() { String::new() } else { format!(" of radius {}", list(&r)) };
        return if n == 1 { format!("the fillet{of}") } else { format!("a chain of {n} fillets{of}") };
    }
    let round: Vec<(usize, Vec3, Vec3)> = faces.iter().filter_map(|f| axis_of(&b.faces[*f].surface).map(|a| (*f, a.0, a.1))).collect();
    let ground = faces.iter().any(|f| !matches!(b.faces[*f].surface, Surface::Cylinder { .. }));
    if let Some(m) = crate::defeature::floor_of(at, faces).filter(|_| ground) {
        return if m.is_empty() { "the floor of a hollow".into() } else { "the floor of a counterbore".into() };
    }
    let flat: Vec<usize> = faces.iter().copied().filter(|f| matches!(b.faces[*f].surface, Surface::Plane { .. })).collect();
    if let Some(&(first, o, z)) = round.first() {
        let one_axis = round.len() + flat.len() == n
            && round.iter().all(|x| len3(cross3(x.2, z)) < num!(angle.parallel.model) && len3(cross3(sub3(x.1, o), z)) < num!(length.lies_on.model))
            && flat.iter().all(|f| matches!(&b.faces[*f].surface, Surface::Plane { normal, .. } if len3(cross3(*normal, z)) < num!(angle.parallel.model)));
        if one_axis {
            // (all the way round, not a rounded corner or half a hole)
            let full = round.iter().any(|x| {
                let f = &b.faces[x.0];
                let Surface::Cylinder { radius, .. } = &f.surface else { return true };
                let r = extent(b, f, z);
                let same: f64 = round.iter().filter(|y| matches!(&b.faces[y.0].surface, Surface::Cylinder { radius: s, .. } if (s - radius).abs() < num!(length.same_geometry.model))).map(|y| area_of(b, y.0)).sum();
                same > num!(relative.result_check.defeature_gone_2) * radius * (r[1] - r[0]).max(num!(guard.division.mesh_bend)) * if b.faces[x.0].inner.is_empty() { 1.0 } else { num!(relative.result_check.defeature_gone) }
            });
            let hollow = if full { round.iter().filter(|x| !b.faces[x.0].outward).count() } else { usize::MAX };
            let mut d: Vec<f64> = round.iter().filter_map(|x| if let Surface::Cylinder { radius, .. } = &b.faces[x.0].surface { Some(2.0 * radius) } else { None }).collect();
            d.sort_by(f64::total_cmp);
            d.dedup_by(|a, b| (*a - *b).abs() < num!(param.range_end.sheet_app));
            let wide = 2.0 * widest(b, &b.faces[first]);
            if hollow == round.len() {
                if d.is_empty() {
                    return format!("the countersink of diameter {}", size(wide));
                }
                let floor = flat.iter().any(|f| b.faces[*f].inner.is_empty());
                if d.len() == 1 && !floor && flat.iter().any(|f| !b.faces[*f].inner.is_empty()) {
                    return format!("the counterbore of diameter {}", size(d[0]));
                }
                if d.len() == 1 && !floor && round.iter().any(|x| matches!(b.faces[x.0].surface, Surface::Cone { .. })) {
                    return format!("the hole of diameter {} with its countersink", size(d[0]));
                }
                return if d.len() > 1 { format!("the stepped hole of diameters {}", list(&d)) } else { format!("the {}hole of diameter {}", if floor { "blind " } else { "" }, size(d[0])) };
            }
            if hollow == 0 && full {
                if bands[0].is_some() && n == 1 {
                    return format!("the chamfer {} wide", size(bands[0].map_or(0.0, |x| x.1)));
                }
                if d.is_empty() {
                    return "the cone".into();
                }
                let cap = flat.iter().any(|f| b.faces[*f].inner.is_empty());
                let ring = flat.iter().filter(|f| !b.faces[**f].inner.is_empty()).count();
                return match (cap, ring) {
                    (true, _) => format!("the pin of diameter {}", list(&d)),
                    (false, 2..) => format!("the groove down to diameter {}", size(d[0])),
                    _ => format!("the round step of diameter {}", list(&d)),
                };
            }
        }
    }
    if !bands.is_empty() && bands.iter().all(|x| x.is_some_and(|x| !x.0)) {
        let w = bands.iter().flatten().map(|x| x.1).fold(0.0, f64::max);
        return if n == 1 { format!("the chamfer {} wide", size(w)) } else { format!("a chain of {n} chamfers") };
    }
    // by the borders: outer edges round a hollow, inner edges round what stands out
    let mut bend = [0usize; 2];
    for &f in faces {
        for &(e, back) in loops_of(&b.faces[f]).flatten() {
            if at.uses[e.0 as usize][usize::from(!back)].is_some_and(|g| !faces.contains(&(g.0 as usize))) {
                if let Some(x) = edge_convex(at, e) {
                    bend[usize::from(x)] += 1;
                }
            }
        }
    }
    if n == 1 {
        return crate::local::words(b, faces[0]);
    }
    match bend {
        [0, _] => format!("a pocket of {n} faces"),
        [_, 0] => format!("a boss of {n} faces"),
        _ => format!("a group of {n} faces"),
    }
}

/// what became of the faces round the gap; "" when there is nothing to tell
pub(crate) fn stays(at: &Around, gone: &[usize], made: &Change) -> String {
    let (old, new) = (at.body, &made.body);
    let now = Around::new(new);
    let mut out: Vec<String> = Vec::new();
    let (mut whole, mut shut) = (0, 0);
    let mut round: Vec<usize> = gone.iter().flat_map(|f| loops_of(&old.faces[*f]).flatten()).flat_map(|u| at.uses[u.0 .0 as usize]).flatten().map(|f| f.0 as usize).filter(|f| !gone.contains(f)).collect();
    round.sort_unstable();
    round.dedup();
    // is there a wall of a hollow round the face: its diameter and depth
    let sunk = |f: usize| -> Option<(f64, f64)> {
        new.faces[f].outer.iter().find_map(|&(e, back)| {
            let g = now.uses[e.0 as usize][usize::from(!back)]?.0 as usize;
            let Surface::Cylinder { axis, radius, .. } = &new.faces[g].surface else { return None };
            if new.faces[g].outward || edge_convex(&now, e) != Some(false) {
                return None;
            }
            let r = extent(new, &new.faces[g], *axis);
            Some((2.0 * radius, r[1] - r[0]))
        })
    };
    let mut told: Vec<(f64, bool)> = Vec::new();
    for f in round {
        let Some(k) = made.faces.iter().position(|s| *s == Source::Old(f as u32)) else { continue };
        let (was, is) = (&old.faces[f], &new.faces[k]);
        match &is.surface {
            Surface::Plane { .. } => {
                if is.inner.len() >= was.inner.len() || was.inner.is_empty() {
                    continue;
                }
                if is.inner.iter().any(|l| l.iter().any(|u| !matches!(made.edges[u.0 .0 as usize], Source::Old(_)))) {
                    continue;
                }
                match sunk(k) {
                    Some((d, h)) => out.push(format!("its counterbore stays as a pocket of diameter {}, depth {}", size(d), size(h))),
                    None if is.inner.is_empty() => whole += 1,
                    None => shut += 1,
                }
            }
            Surface::Cone { .. } if !is.outward && loops_of(is).count() < loops_of(was).count() => out.push(format!("its countersink stays as a conical dimple of diameter {}", size(2.0 * widest(new, is)))),
            Surface::Cylinder { axis, radius, .. } if !is.outward => {
                let (x, y) = (extent(old, was, *axis), extent(new, is, *axis));
                if y[1] - y[0] <= x[1] - x[0] + num!(length.margin.defeature_along) {
                    continue;
                }
                let through = loops_of(is).flatten().filter(|u| !matches!(new.edges[u.0 .0 as usize], Edge::Line { .. })).all(|u| edge_convex(&now, u.0) == Some(true));
                if told.iter().any(|t| (t.0 - radius).abs() < num!(length.same_geometry.solids)) {
                    continue;
                }
                told.push((*radius, through));
                out.push(if through { format!("it is a hole of diameter {} now, through", size(2.0 * radius)) } else { format!("it is a hole of diameter {} now, {} deep", size(2.0 * radius), size(y[1] - y[0])) });
            }
            _ if is.outward && loops_of(is).count() < loops_of(was).count() => whole += 1,
            _ => {}
        }
    }
    if out.is_empty() && whole + shut == 0 {
        // the new edges tell: all outer ones where a hollow went through
        let fresh: Vec<Option<bool>> = (0..new.edges.len()).filter(|e| !matches!(made.edges[*e], Source::Old(_))).map(|e| edge_convex(&now, EdgeId(e as u32))).collect();
        if crate::defeature::floor_of(at, gone).is_some() || gone.iter().any(|f| crate::defeature::floor_of(at, &[*f]).is_some_and(|m| !m.is_empty())) {
            let through = fresh.iter().filter(|x| **x == Some(true)).count() > 0;
            return if through { "its walls go on: it is a cutout right through now".into() } else { "its walls go on to the next floor".into() };
        }
        return if gone.iter().any(|f| band(at, *f).is_some()) { "the edge is sharp again".into() } else { "the faces round it close the gap".into() };
    }
    match whole {
        0 => {}
        1 => out.push("the face round it is whole".into()),
        n => out.push(format!("the {n} faces round it are whole")),
    }
    if shut > 0 {
        out.push(if shut == 1 { "its mouth is closed".into() } else { format!("its {shut} mouths are closed") });
    }
    out.join("; ")
}
