// block 14: parent material beside a bend (tabs and slits). A parent polygon may reach beyond
// the line of the side a bend sits on, but only outside the strip [from, to] of the bend (see
// the doc comment of `Flange`). The bend lies in that strip on the outer side of the line, the
// rest of the parent outside it, so a piece and the bends on its sides still share only the joint
// rectangle and need no self-contact test of their own. `beyond` gives the part of a piece that
// lies beyond the line of one of its sides, for `folded_clashes`, which reports how near such a
// tab comes to the bend beside it.

use crate::folded::Node;
use crate::folded_clear::triangles_of;

/// position along side `side` (from its first point) and distance beyond its line (positive on
/// the outer side) of a point of the node
fn along_out(n: &Node, side: usize, q: [f64; 2]) -> (f64, f64) {
    let (a, _) = n.side(side);
    let (e, o) = n.side_frame(side);
    let d = [q[0] - a[0], q[1] - a[1]];
    (d[0] * e[0] + d[1] * e[1], d[0] * o[0] + d[1] * o[1])
}

/// does any edge of the node that reaches more than JOINT_TOL beyond the line of `side` come,
/// with its part beyond the line (o >= 0), within MIN_CUT of the range [from, to] along that
/// side. (The part from o = 0 on, not from o = JOINT_TOL: an edge that leaves the end of the
/// bend at a small angle would otherwise start more than MIN_CUT beside the strip.)
pub(crate) fn blocks_strip(n: &Node, side: usize, from: f64, to: f64) -> bool {
    let m = n.pts.len();
    for i in 0..m {
        let (s0, o0) = along_out(n, side, n.pts[i]);
        let (s1, o1) = along_out(n, side, n.pts[(i + 1) % m]);
        if o0 <= num!(length.lies_on.folded_joint_tol) && o1 <= num!(length.lies_on.folded_joint_tol) {
            continue;
        }
        // the part of the edge with o >= 0
        let clip = |sa: f64, oa: f64, sb: f64, ob: f64| -> f64 { sa + (sb - sa) * (oa / (oa - ob)) };
        let (pa, pb) = if o0 >= 0.0 && o1 >= 0.0 {
            (s0, s1)
        } else if o0 >= 0.0 {
            (s0, clip(s0, o0, s1, o1))
        } else {
            (clip(s0, o0, s1, o1), s1)
        };
        let (lo, hi) = (pa.min(pb), pa.max(pb));
        if !(lo.is_finite() && hi.is_finite()) || (hi > from - num!(length.smallest_size.folded_min_cut) && lo < to + num!(length.smallest_size.folded_min_cut)) {
            return true;
        }
    }
    false
}

/// the part of the node beyond the line of `side` as convex polygons in the coordinates of the
/// node (its triangles clipped by the line); slivers that reach no more than JOINT_TOL beyond
/// the line (the triangles at the side itself) are left out. Empty for a node that lies on one
/// side of the line. None when the triangulation does not cover the polygon.
pub(crate) fn beyond(n: &Node, side: usize) -> Option<Vec<Vec<[f64; 2]>>> {
    if n.pts.iter().all(|&q| along_out(n, side, q).1 <= num!(length.lies_on.folded_joint_tol)) {
        return Some(Vec::new());
    }
    let tris = triangles_of(&n.pts)?;
    let mut out = Vec::new();
    for tr in tris {
        let poly: Vec<([f64; 2], f64)> = tr.iter().map(|&k| (n.pts[k], along_out(n, side, n.pts[k]).1)).collect();
        if poly.iter().all(|p| p.1 <= num!(length.lies_on.folded_joint_tol)) {
            continue;
        }
        // Sutherland-Hodgman against o >= 0
        let mut cut: Vec<[f64; 2]> = Vec::new();
        for i in 0..3 {
            let (p, op) = poly[i];
            let (q, oq) = poly[(i + 1) % 3];
            if op >= 0.0 {
                cut.push(p);
            }
            if (op >= 0.0) != (oq >= 0.0) {
                let t = op / (op - oq);
                cut.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
            }
        }
        if cut.len() >= 3 {
            out.push(cut);
        }
    }
    Some(out)
}
