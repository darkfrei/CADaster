// block 12: is the folded body free of self contact? Every part (a flat piece, a bend) is cut
// into convex pieces that CONTAIN it (triangle prisms for the flat pieces; for a bend slices
// whose outer side is the tangent polygon of the arc). Two convex pieces are clear when a
// separating axis (face normal or edge x edge) keeps them at least CLEAR apart. This can say
// "touching" for parts that are really clear (over-estimate, safe), never "clear" for parts
// that touch. Joined parts (a piece and the bends on its sides) are not compared: the bend lies
// in the strip [from, to] on the outer side of the plane of the joint, and the piece keeps out of
// that strip (checked when the input is parsed, folded_tabs.rs: material beyond the line is
// allowed only beside the strip, at least 1e-6 away), so they only share the joint rectangle.

use crate::folded::*;
use crate::geom::signed_area;
use crate::refusal::Refusal;
use crate::triangulate::triangulate;

#[allow(dead_code)] pub(crate) const CLEAR: f64 = crate::numbers::DEFAULT.length.contact.folded_clear;
#[allow(dead_code)] pub(crate) const SLICE: f64 = crate::numbers::DEFAULT.angle.mesh_step.folded_slice * std::f64::consts::PI / crate::numbers::DEFAULT.angle.mesh_step.folded_slice_2;

pub(crate) struct Convex {
    pts: Vec<V3>,
    normals: Vec<V3>,
    edges: Vec<V3>,
    pub(crate) lo: V3,
    pub(crate) hi: V3,
}

impl Convex {
    /// the prism of a convex polygon `base` (any direction) pushed along `dir`, which must be
    /// square to the plane of the polygon
    pub(crate) fn prism(base: &[V3], dir: V3) -> Convex {
        let d = unit(dir);
        let mut pts: Vec<V3> = base.to_vec();
        pts.extend(base.iter().map(|&p| add(p, dir)));
        let mut normals = vec![d];
        let mut edges = vec![d];
        let n = base.len();
        for i in 0..n {
            let e = sub(base[(i + 1) % n], base[i]);
            let ue = unit(e);
            edges.push(ue);
            let nn = unit(cross(ue, d));
            if len(nn) > num!(angle.limit.folded_prism) {
                normals.push(nn);
            }
        }
        let mut lo = [f64::MAX; 3];
        let mut hi = [f64::MIN; 3];
        for p in &pts {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        Convex { pts, normals, edges, lo, hi }
    }
}

fn span(c: &Convex, ax: V3) -> (f64, f64) {
    let mut lo = f64::MAX;
    let mut hi = f64::MIN;
    for p in &c.pts {
        let d = dot(*p, ax);
        lo = lo.min(d);
        hi = hi.max(d);
    }
    (lo, hi)
}

pub(crate) fn separated(a: &Convex, b: &Convex, eps: f64) -> bool {
    for k in 0..3 {
        if a.lo[k] > b.hi[k] + eps || b.lo[k] > a.hi[k] + eps {
            return true;
        }
    }
    let test = |ax: V3| -> bool {
        let (al, ah) = span(a, ax);
        let (bl, bh) = span(b, ax);
        bl - ah >= eps || al - bh >= eps
    };
    for &ax in a.normals.iter().chain(b.normals.iter()) {
        if test(ax) {
            return true;
        }
    }
    for &ea in &a.edges {
        for &eb in &b.edges {
            let c = cross(ea, eb);
            let l = len(c);
            if l > num!(guard.direction.boolean) && test(mul(c, 1.0 / l)) {
                return true;
            }
        }
    }
    false
}

/// the triangles of a polygon (indices into the polygon, counter-clockwise), or None when the
/// triangulation does not cover the polygon exactly
pub(crate) fn triangles_of(pts: &[[f64; 2]]) -> Option<Vec<[usize; 3]>> {
    let mut p: Vec<[f64; 2]> = pts.to_vec();
    let mut idx: Vec<usize> = (0..p.len()).collect();
    if signed_area(&p) < 0.0 {
        p.reverse();
        idx.reverse();
    }
    let tris = triangulate(&p, &[0]);
    let total: f64 = tris
        .iter()
        .map(|t| {
            let (a, b, c) = (p[t[0] as usize], p[t[1] as usize], p[t[2] as usize]);
            0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs()
        })
        .sum();
    let area = signed_area(&p);
    if !(total.is_finite() && (total - area).abs() <= num!(relative.result_check.folded_triangles_of) * area.abs().max(num!(area.zero.boolean))) {
        return None;
    }
    Some(tris.iter().map(|t| [idx[t[0] as usize], idx[t[1] as usize], idx[t[2] as usize]]).collect())
}

pub(crate) fn check_clear(tree: &Tree, geo: &Geo, t: f64) -> Result<(), Refusal> {
    let nn = tree.nodes.len();
    let mut parts: Vec<Vec<Convex>> = Vec::with_capacity(nn + tree.bends.len());
    for (i, n) in tree.nodes.iter().enumerate() {
        let fr = geo.frames[i];
        let tris = triangles_of(&n.pts).ok_or(Refusal::Unsupported)?;
        let up = mul(fr.n, t);
        let mut v = Vec::new();
        for tr in tris {
            let base: Vec<V3> = tr.iter().map(|&k| fr.at(n.pts[k][0], n.pts[k][1], 0.0)).collect();
            v.push(Convex::prism(&base, up));
        }
        parts.push(v);
    }
    for (j, b) in tree.bends.iter().enumerate() {
        let g = geo.bends[j];
        let ns = ((g.sweep / (num!(angle.mesh_step.folded_slice) * std::f64::consts::PI / num!(angle.mesh_step.folded_slice_2))).ceil() as usize).clamp(1, 64);
        let rr = g.r + t;
        let mut v = Vec::new();
        for k in 0..ns {
            let (ta, tb) = (g.sweep * k as f64 / ns as f64, g.sweep * (k + 1) as f64 / ns as f64);
            let big = rr / (0.5 * (tb - ta)).cos();
            let base = [g.point(b.from, ta, g.r), g.point(b.from, tb, g.r), g.point(b.from, tb, big), g.point(b.from, ta, big)];
            v.push(Convex::prism(&base, mul(g.e, b.to - b.from)));
        }
        parts.push(v);
    }
    // joined parts
    let joined = |i: usize, j: usize| -> bool {
        let (lo, hi) = (i.min(j), i.max(j));
        if lo < nn && hi >= nn {
            let b = &tree.bends[hi - nn];
            return b.parent == lo || b.child == lo;
        }
        false
    };
    for i in 0..parts.len() {
        for j in i + 1..parts.len() {
            if joined(i, j) {
                continue;
            }
            for a in &parts[i] {
                for b in &parts[j] {
                    if !separated(a, b, num!(length.contact.folded_clear)) {
                        return Err(Refusal::SelfOverlap);
                    }
                }
            }
        }
    }
    Ok(())
}
