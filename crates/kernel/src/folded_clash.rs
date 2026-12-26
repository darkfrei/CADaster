// block 13: where a folded sheet runs into itself. The parts of the folded sheet (flat pieces and
// bends) are cut into convex prisms (flat pieces: triangle prisms, exact; bends: slices that
// contain the bend, fine enough that they exceed it by at most BEND_ERR mm), the nearest pair of
// convex parts of every two parts that are not joined is found exactly (folded_clash_cv.rs), and
// the pairs that are nearer than the clearance, or that `folded` would refuse, are listed.

use crate::folded::*;
use crate::folded_clash_cv::{box_gap, common_point, distance, penetrates, Cv};
use crate::folded_clear::{separated, triangles_of, Convex};
use crate::refusal::Refusal;

#[allow(dead_code)] const MAX_ENTRIES: usize = crate::numbers::DEFAULT.limit.most.folded_max_entries as usize;
/// the slices of a bend exceed the bend by at most this (mm) in every direction
#[allow(dead_code)] pub(crate) const BEND_ERR: f64 = crate::numbers::DEFAULT.mesh.chord.folded_bend_err;
#[allow(dead_code)] const MAX_SLICES: usize = crate::numbers::DEFAULT.samples.along.folded_max_slices as usize;

/// one part of a folded sheet: the flat piece reached by going from the plate into
/// flange `path[0]`, from there into its flange `path[1]` and so on (an empty path is the
/// plate); `bend` true: not the flat piece itself but the bend that leads to it
#[derive(Clone, Debug, PartialEq)]
pub struct SheetPart {
    pub path: Vec<usize>,
    pub bend: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clash {
    pub first: SheetPart,
    pub second: SheetPart,
    /// how far apart the two parts are at their nearest; 0 when they touch or run into
    /// each other
    pub distance: f64,
    /// the nearest points of the two parts in space (the same point twice, a point of the
    /// common region, when they run into each other)
    pub at: [[f64; 3]; 2],
    /// the same two points in the coordinates of their flat pieces: (s, w) of the
    /// `outline` of that flange (for the plate: x, y); for a bend: s along the bend and
    /// the angle turned so far in degrees, 0 at the parent
    pub on: [[f64; 2]; 2],
    /// true: the parts run into each other (they share volume), false: they only come
    /// nearer than the clearance, or touch
    pub overlap: bool,
}

/// every pair of parts of the folded sheet that are not joined to each other and are
/// nearer than `clearance` (>= 0), nearest first. An empty list: the sheet is clear, and
/// with clearance 0 `folded` builds it. Parts that are joined (a piece and the bends that
/// start or end on it) are not compared, as in `folded`; except that the part of a piece
/// beyond the line of a side that carries a bend (a tab beside the bend, separated from it
/// by a slit) is compared with that bend.
pub fn folded_clashes(base: &[[f64; 2]], thickness: f64, flanges: &[Flange], clearance: f64) -> Result<Vec<Clash>, Refusal> {
    if !clearance.is_finite() {
        return Err(Refusal::NotFinite);
    }
    let tree = match Tree::parse(base, thickness, flanges, None) {
        Ok(t) => t,
        Err(Refusal::NotFinite) => return Err(Refusal::NotFinite),
        Err(e) => return Err(if clearance < 0.0 { Refusal::NotPositive } else { e }),
    };
    if clearance < 0.0 {
        return Err(Refusal::NotPositive);
    }
    let geo = Geo::new(&tree, thickness);
    let paths = node_paths(flanges);
    if paths.len() != tree.nodes.len() {
        return Err(Refusal::Unsupported);
    }
    clashes(&tree, &geo, thickness, clearance, &paths)
}

/// the path of every node, in the order of the tree (the plate first)
fn node_paths(flanges: &[Flange]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = vec![Vec::new()];
    let mut stack: Vec<(Vec<usize>, &Flange)> = Vec::new();
    for (i, f) in flanges.iter().enumerate().rev() {
        stack.push((vec![i], f));
    }
    while let Some((path, f)) = stack.pop() {
        out.push(path.clone());
        for (i, g) in f.flanges.iter().enumerate().rev() {
            let mut p = path.clone();
            p.push(i);
            stack.push((p, g));
        }
    }
    out
}

struct Res {
    d: f64,
    p: V3,
    q: V3,
    overlap: bool,
}

/// the nearest pair among two lists of convex parts; None when nothing is nearer than `thresh`
fn nearest(a: &[Cv], b: &[Cv], thresh: f64) -> Option<Res> {
    let mut best: Option<Res> = None;
    for x in a {
        for y in b {
            let lim = best.as_ref().map_or(thresh, |r| r.d.min(thresh));
            if box_gap(x, y) > lim {
                continue;
            }
            if penetrates(x, y) {
                let p = common_point(x, y);
                return Some(Res { d: 0.0, p, q: p, overlap: true });
            }
            let (d, p, q) = distance(x, y);
            if d <= thresh && best.as_ref().map_or(true, |r| d < r.d) {
                best = Some(Res { d, p, q, overlap: false });
            }
        }
    }
    best
}

/// the slices of bend j, fine enough that they exceed the bend by at most BEND_ERR
fn fine_slices(tree: &Tree, geo: &Geo, t: f64, j: usize) -> Vec<Cv> {
    let b = &tree.bends[j];
    let g = geo.bends[j];
    let rr = g.r + t;
    let h = (rr / (rr + num!(mesh.chord.folded_bend_err))).acos();
    let ns = if h > 0.0 { ((g.sweep / (2.0 * h)).ceil() as usize).clamp(1, int!(samples.along.folded_max_slices, usize)) } else { int!(samples.along.folded_max_slices, usize) };
    let mut v = Vec::with_capacity(ns);
    for k in 0..ns {
        let (ta, tb) = (g.sweep * k as f64 / ns as f64, g.sweep * (k + 1) as f64 / ns as f64);
        let big = rr / (0.5 * (tb - ta)).cos();
        let base = [g.point(b.from, ta, g.r), g.point(b.from, tb, g.r), g.point(b.from, tb, big), g.point(b.from, ta, big)];
        if let Some(c) = Cv::prism(&base, mul(g.e, b.to - b.from)) {
            v.push(c);
        }
    }
    v
}

fn clashes(tree: &Tree, geo: &Geo, t: f64, clearance: f64, paths: &[Vec<usize>]) -> Result<Vec<Clash>, Refusal> {
    let nn = tree.nodes.len();
    let total = nn + tree.bends.len();
    // coarse convex parts, as `folded` builds them (to know what `folded` would refuse), and the
    // exact convex parts of the flat pieces
    let mut coarse: Vec<Vec<Convex>> = Vec::with_capacity(total);
    let mut flat: Vec<Vec<Cv>> = Vec::with_capacity(nn);
    for (i, n) in tree.nodes.iter().enumerate() {
        let fr = geo.frames[i];
        let tris = triangles_of(&n.pts).ok_or(Refusal::Unsupported)?;
        let up = mul(fr.n, t);
        let mut v = Vec::new();
        let mut w = Vec::new();
        for tr in tris {
            let base: Vec<V3> = tr.iter().map(|&k| fr.at(n.pts[k][0], n.pts[k][1], 0.0)).collect();
            v.push(Convex::prism(&base, up));
            if let Some(c) = Cv::prism(&base, up) {
                w.push(c);
            }
        }
        coarse.push(v);
        flat.push(w);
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
        coarse.push(v);
    }
    // the box of every part
    let boxes: Vec<([f64; 3], [f64; 3])> = coarse
        .iter()
        .map(|p| {
            let mut lo = [f64::MAX; 3];
            let mut hi = [f64::MIN; 3];
            for c in p {
                for k in 0..3 {
                    lo[k] = lo[k].min(c.lo[k]);
                    hi[k] = hi[k].max(c.hi[k]);
                }
            }
            (lo, hi)
        })
        .collect();
    let margin = clearance.max(num!(length.contact.folded_clear)) * num!(relative.factor_on_tolerance.folded_clashes) + num!(length.contact.solids);
    let joined = |i: usize, j: usize| -> bool {
        let (lo, hi) = (i.min(j), i.max(j));
        if lo < nn && hi >= nn {
            let b = &tree.bends[hi - nn];
            return b.parent == lo || b.child == lo;
        }
        false
    };
    let mut fine: Vec<Option<Vec<Cv>>> = (0..tree.bends.len()).map(|_| None).collect();
    let mut out: Vec<Clash> = Vec::new();
    for i in 0..total {
        for j in i + 1..total {
            if joined(i, j) {
                // a piece and a bend on one of its sides: only the material of the piece beyond
                // the line of that side (a tab beside the bend, block 14) is compared; `folded`
                // never refuses this pair (the input check keeps such tabs off the strip)
                if i < nn && tree.bends[j - nn].parent == i {
                    let b = &tree.bends[j - nn];
                    let tabs = crate::folded_tabs::beyond(&tree.nodes[i], b.side).ok_or(Refusal::Unsupported)?;
                    if tabs.is_empty() {
                        continue;
                    }
                    let fr = geo.frames[i];
                    let up = mul(fr.n, t);
                    let cvs: Vec<Cv> = tabs.iter().filter_map(|poly| Cv::prism(&poly.iter().map(|q| fr.at(q[0], q[1], 0.0)).collect::<Vec<V3>>(), up)).collect();
                    if fine[j - nn].is_none() {
                        fine[j - nn] = Some(fine_slices(tree, geo, t, j - nn));
                    }
                    let res = nearest(&cvs, fine[j - nn].as_deref().unwrap_or(&[]), clearance);
                    if let Some(r) = res {
                        out.push(Clash {
                            first: SheetPart { path: paths[i].clone(), bend: false },
                            second: SheetPart { path: paths[b.child].clone(), bend: true },
                            distance: r.d,
                            at: [r.p, r.q],
                            on: [local(tree, geo, i, r.p), local(tree, geo, j, r.q)],
                            overlap: r.overlap,
                        });
                    }
                }
                continue;
            }
            let (bi, bj) = (&boxes[i], &boxes[j]);
            if (0..3).any(|k| bi.0[k] - bj.1[k] > margin || bj.0[k] - bi.1[k] > margin) {
                continue;
            }
            // would `folded` refuse the pair
            let flagged = coarse[i].iter().any(|a| coarse[j].iter().any(|b| !separated(a, b, num!(length.contact.folded_clear))));
            let thresh = if flagged { f64::INFINITY } else { clearance };
            for k in [i, j] {
                if k >= nn && fine[k - nn].is_none() {
                    fine[k - nn] = Some(fine_slices(tree, geo, t, k - nn));
                }
            }
            let res = {
                let a: &[Cv] = if i < nn { &flat[i] } else { fine[i - nn].as_deref().unwrap_or(&[]) };
                let b: &[Cv] = if j < nn { &flat[j] } else { fine[j - nn].as_deref().unwrap_or(&[]) };
                nearest(a, b, thresh)
            };
            let Some(r) = res else { continue };
            let part = |k: usize| -> SheetPart {
                if k < nn {
                    SheetPart { path: paths[k].clone(), bend: false }
                } else {
                    SheetPart { path: paths[tree.bends[k - nn].child].clone(), bend: true }
                }
            };
            out.push(Clash { first: part(i), second: part(j), distance: r.d, at: [r.p, r.q], on: [local(tree, geo, i, r.p), local(tree, geo, j, r.q)], overlap: r.overlap });
        }
    }
    out.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap_or(std::cmp::Ordering::Equal));
    out.truncate(int!(limit.most.folded_max_entries, usize));
    Ok(out)
}

/// the coordinates of a point of part k in its flat piece: (s, w) of a piece, (s, signed
/// angle in degrees) of a bend
fn local(tree: &Tree, geo: &Geo, k: usize, p: V3) -> [f64; 2] {
    let nn = tree.nodes.len();
    if k < nn {
        let fr = geo.frames[k];
        let d = sub(p, fr.o);
        return [dot(d, fr.x), dot(d, fr.y)];
    }
    let g = geo.bends[k - nn];
    let s = dot(sub(p, g.axis0), g.e);
    let d = sub(p, g.axis_at(s));
    let th = dot(d, g.o).atan2(dot(d, g.u0)).clamp(0.0, g.sweep);
    let sign = if tree.bends[k - nn].alpha < 0.0 { -1.0 } else { 1.0 };
    [s, sign * th.to_degrees()]
}
