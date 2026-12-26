// faces on spline surfaces, stage 7 of the STEP reader: the loops of a face in the parameters (u, v) of
// its surface, the check of a face, and its measures.
//
// The files read here give the edges in space only. Every edge is followed along its feet on the surface
// (spline_surface.rs), from its middle to both ends. An edge that runs along an end of the
// parameter range is held there. On a closed surface the seam has two places: the edges beside it
// say which one is meant. A side of the surface whose control points fall together (a pole) is a
// point in space and a straight way in (u, v) between the edge that comes in and the one that
// goes out.
//
// The flux of p - c through the region is the double integral of (S - c) . (Su x Sv) in (u, v), its
// area that of |Su x Sv|; by Green's theorem - (closed integral of G(u, v) du) with G the integral of
// the same along v from the start of the range. For a plain spline the flux's inner integral is one of
// polynomials (Gauss's rule is exact); everything else is numerical, with an error estimate.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::sphere_torus::EdgeCurve;
use crate::spline::{gauss, integrate_to};
use crate::spline_surface::{Jet, Patch, SplineSurface};

pub(crate) type P2 = [f64; 2];

fn len(v: Vec3) -> f64 {
    dot3(v, v).sqrt()
}

/// how far from the surface an edge is still followed where the file's uncertainty is not at hand (mm);
/// the reader has held it to that uncertainty before
#[allow(dead_code)] pub(crate) const FAR: f64 = crate::numbers::DEFAULT.length.contact.spline_far;

/// why a face on a spline surface is not taken
#[derive(Clone, Debug)]
pub(crate) struct Fault {
    pub edge: Option<EdgeId>,
    pub text: String,
}

fn fault<T>(edge: Option<EdgeId>, text: impl Into<String>) -> Result<T, Fault> {
    Err(Fault { edge, text: text.into() })
}

/// one edge of a loop with its way on the surface
pub(crate) struct Side<'a> {
    pub edge: EdgeId,
    pub rev: bool,
    pub curve: EdgeCurve<'a>,
    // rising parameters of the curve, its points and their feet, walked forward
    ts: Vec<f64>,
    points: Vec<Vec3>,
    uv: Vec<P2>,
    /// the parameter that stands still (the edge runs along an end of the range)
    pub fix: Option<usize>,
    /// the largest distance of the edge from the surface
    pub gap: f64,
}

/// a face on a spline surface, its loops followed in (u, v)
pub(crate) struct Trimmed<'a> {
    pub patch: Patch<'a>,
    pub loops: Vec<Vec<Side<'a>>>,
}

impl Side<'_> {
    /// the foot of the curve point at t, from the nearest place followed before
    fn at(&self, patch: &Patch, t: f64) -> (Vec3, Vec3, P2, Jet) {
        let (p, dp) = (self.curve.at)(t);
        let k = self.ts.partition_point(|x| *x < t).clamp(1, self.ts.len() - 1);
        let (a, b) = (self.ts[k - 1], self.ts[k]);
        let w = ((t - a) / (b - a)).clamp(0.0, 1.0);
        let start = [0, 1].map(|i| self.uv[k - 1][i] + w * (self.uv[k][i] - self.uv[k - 1][i]));
        let (q, j, _) = patch.foot(p, start, self.fix);
        (p, dp, q, j)
    }

    /// first and last place in walking order
    pub fn ends(&self) -> (P2, P2) {
        let (a, b) = (self.uv[0], self.uv[self.uv.len() - 1]);
        if self.rev {
            (b, a)
        } else {
            (a, b)
        }
    }

    /// the places in (u, v) of points that lie along the edge in its forward direction, not held to the
    /// range: a point beside the end of the range (within the file's uncertainty) is given a
    /// place as far outside. So edges that run beside each other keep their order
    pub fn follow(&self, patch: &Patch, points: &[Vec3]) -> Vec<P2> {
        let far = |i: usize, p: Vec3| dot3(sub3(self.points[i], p), sub3(self.points[i], p));
        let n = self.points.len();
        let mut at = 0;
        points
            .iter()
            .enumerate()
            .map(|(k, p)| {
                // onward to the nearest place: the distance falls, then grows
                let mut best = at;
                for i in at..n {
                    if far(i, *p) < far(best, *p) {
                        best = i;
                    } else if i > best + 40 {
                        break;
                    }
                }
                at = best;
                if k == 0 || k + 1 == points.len() {
                    at = if k == 0 { 0 } else { n - 1 };
                }
                patch.beside(*p, settled(patch, *p, self.uv[at], 2.0 * self.gap + num!(iterate.residual.spline)))
            })
            .collect()
    }

    pub fn walked(&self) -> Vec<P2> {
        if self.rev {
            self.uv.iter().rev().copied().collect()
        } else {
            self.uv.clone()
        }
    }
}

/// a `Side` without its curve, the edge in the numbers of the face: what face_kept.rs keeps of a followed face
pub(crate) struct Walk {
    edge: u32,
    rev: bool,
    ts: Vec<f64>,
    points: Vec<Vec3>,
    uv: Vec<P2>,
    fix: Option<usize>,
    gap: f64,
}

impl Walk {
    /// its size in numbers of 8 bytes
    pub(crate) fn size(&self) -> usize {
        8 + self.ts.len() + 3 * self.points.len() + 2 * self.uv.len()
    }
}

impl<'a> Trimmed<'a> {
    /// the loops without their curves; `edges`: the edges of the face in its own numbers
    pub(crate) fn walks(&self, edges: &[EdgeId]) -> Vec<Vec<Walk>> {
        self.loops.iter().map(|l| l.iter().map(|s| Walk { edge: edges.iter().position(|e| *e == s.edge).unwrap_or(0) as u32, rev: s.rev, ts: s.ts.clone(), points: s.points.clone(), uv: s.uv.clone(), fix: s.fix, gap: s.gap }).collect()).collect()
    }

    /// the followed face again, from what was kept of it and the curves of the body it is asked of
    pub(crate) fn again(body: &'a Body, s: &'a SplineSurface, walks: &[Vec<Walk>], edges: &[EdgeId]) -> Option<Trimmed<'a>> {
        let side = |w: &Walk| {
            let edge = *edges.get(w.edge as usize)?;
            Some(Side { edge, rev: w.rev, curve: body.edge_curve(edge)?, ts: w.ts.clone(), points: w.points.clone(), uv: w.uv.clone(), fix: w.fix, gap: w.gap })
        };
        let loops = walks.iter().map(|l| l.iter().map(side).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>()?;
        Some(Trimmed { patch: Patch::seeded(s), loops })
    }
}

/// the measures of a face: flux of p - c, area (0 when not asked for), their errors
pub(crate) struct SplineTerms {
    pub flux: f64,
    pub area: f64,
    pub flux_err: f64,
    pub area_err: f64,
}

pub(crate) fn shoelace(p: &[P2]) -> f64 {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>() / 2.0
}

impl Body {
    /// the loops of a spline face in its parameters. `tol`: how far the edges may lie off the surface
    pub(crate) fn trimmed<'a>(&'a self, f: &'a Face, s: &'a SplineSurface, tol: f64) -> Result<Trimmed<'a>, Fault> {
        let patch = Patch::seeded(s);
        let mut loops = Vec::new();
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            // every edge with the ways it may take (two along a seam)
            let mut ways: Vec<Vec<Side<'a>>> = Vec::new();
            for &(e, rev) in l {
                ways.push(self.ways(&patch, e, rev, tol)?);
            }
            loops.push(choose(&patch, ways, tol, f.outward)?);
        }
        Ok(Trimmed { patch, loops })
    }

    fn ways<'a>(&'a self, patch: &Patch, e: EdgeId, rev: bool, tol: f64) -> Result<Vec<Side<'a>>, Fault> {
        let make = || -> Option<EdgeCurve<'a>> { self.edge_curve(e) };
        let Some(curve) = make() else { return fault(Some(e), "is of a kind that is not followed on a spline surface") };
        // as dense as the check of spline edges
        let n = match &self.edges[e.0 as usize] {
            Edge::Spline { curve, .. } => curve.dense(),
            _ => int!(samples.along.spline_dense),
        };
        let mut ts = vec![curve.cuts[0]];
        for w in curve.cuts.windows(2) {
            ts.extend((1..=n).map(|k| if k == n { w[1] } else { w[0] + (w[1] - w[0]) * k as f64 / n as f64 }));
        }
        let points: Vec<Vec3> = ts.iter().map(|t| (curve.at)(*t).0).collect();
        // start where the edge is not at a corner
        let m = points.len() / 2;
        let starts = patch.feet_soon(points[m], tol);
        let mut out: Vec<Side<'a>> = Vec::new();
        let mut worst = f64::INFINITY;
        let nearest = starts.first().map_or(0.0, |x| x.1);
        for (q, d) in starts {
            worst = worst.min(d);
            if d > tol || d > num!(relative.factor_on_tolerance.spline_ways_2) * nearest + num!(length.contact.sheet_app) {
                continue;
            }
            let Some(uv) = trace(patch, &points, m, q, tol, None, &mut worst) else { continue };
            // along an end of the range: held there, when it is as near to it as to the surface
            let gap = |uv: &[P2]| uv.iter().zip(&points).map(|(q, p)| len(sub3(patch.spot(*q), *p))).fold(0.0, f64::max);
            let mut gap0 = gap(&uv);
            let mut uv = uv;
            let mut fix = None;
            // (as near sideways as the file is loose; a sharp file is held to 1e-6 of the patch)
            let near = (3.0 * gap0).max((100.0 * gap0).min(num!(relative.factor_on_tolerance.spline_ways))).max(num!(length.contact.sheet_app) * (patch.size[0] + patch.size[1])).min(tol.min(num!(relative.factor_on_tolerance.spline_ways)));
            for k in 0..2 {
                for end in [patch.lo[k], patch.hi[k]] {
                    let range = patch.hi[k] - patch.lo[k];
                    if fix.is_some() || uv.iter().any(|q| (q[k] - end).abs() > num!(length.margin.spline_ways) * range) {
                        continue;
                    }
                    let mut held = uv.clone();
                    held.iter_mut().for_each(|q| q[k] = end);
                    for i in 0..held.len() {
                        held[i] = patch.foot(points[i], held[i], Some(k)).0;
                    }
                    let g = gap(&held);
                    if g <= near {
                        (uv, gap0, fix) = (held, g, Some(k));
                    }
                }
            }
            let Some(curve) = make() else { continue };
            out.push(Side { edge: e, rev, curve, ts: ts.clone(), points: points.clone(), uv, fix, gap: gap0 });
        }
        if out.is_empty() {
            return fault(Some(e), format!("leaves the spline surface by {:.3e} mm, {:.1e} is allowed", worst, tol));
        }
        Ok(out)
    }
}

// the foot of a point from the place `from`. Beside a pole the angle turns by a third of a turn within a hair, and the way to the foot can
// end at the side of the range: where it is farther off than `most`, it is sought anew from places all round, as far from the pole
fn settled(patch: &Patch, p: Vec3, from: P2, most: f64) -> P2 {
    let (mut f, _, mut d) = patch.foot(p, from, None);
    if d <= most {
        return f;
    }
    for k in 0..2 {
        for i in 0..int!(steps.retries.spline_settled) {
            let mut q = from;
            q[k] = patch.lo[k] + (patch.hi[k] - patch.lo[k]) * (i as f64 + 0.5) / 24.0;
            let (g, _, e) = patch.foot(p, q, None);
            if e < num!(relative.result_check.spline_settled) * d {
                (f, d) = (g, e);
            }
        }
    }
    f
}

// the feet of points along an edge, followed from the place m, whose foot is q, to both ends
fn trace(patch: &Patch, points: &[Vec3], m: usize, q: P2, tol: f64, fix: Option<usize>, worst: &mut f64) -> Option<Vec<P2>> {
    let mut uv = vec![q; points.len()];
    for back in [false, true] {
        let way: Vec<usize> = if back { (0..m).rev().collect() } else { (m + 1..points.len()).collect() };
        let (mut one, mut two) = (q, q);
        let mut wide = len(sub3(patch.spot(q), points[m]));
        for i in way {
            // straight on from the last two places, else from the last one, else from anywhere
            let ahead = [0, 1].map(|k| 2.0 * one[k] - two[k]);
            let (mut f, _, mut d) = patch.foot(points[i], ahead, fix);
            // farther off than the edge was so far: perhaps the steps went astray
            if d > num!(relative.factor_on_tolerance.spline_trace) * wide + num!(length.contact.spline) {
                let (g, _, e) = patch.foot(points[i], one, fix);
                if e < d {
                    (f, d) = (g, e);
                }
                if d > num!(relative.factor_on_tolerance.spline_trace) * wide + num!(length.contact.spline) {
                    // on a seam the point has two places, equally near: the one the edge comes to by the shorter turn (beside a pole
                    // the angle may go round by a third of a turn from one point to the next)
                    let feet = patch.feet_soon(points[i], num!(iterate.residual.spline));
                    if let Some(x) = feet.into_iter().min_by(|a, b| step(patch, a.0, one).total_cmp(&step(patch, b.0, one))) {
                        // another place only when it is clearly the right one, and when the surface between
                        // the two stays beside the edge (over a pole). Else the edge would go on at the other
                        // side of a seam
                        let near = |t: f64| len(sub3(patch.spot([0, 1].map(|k| one[k] + t * (x.0[k] - one[k]))), points[i]));
                        let back_to = if back { i + 1 } else { i - 1 };
                        let most = 2.0 * len(sub3(points[i], points[back_to])) + num!(march.reach.spline_trace) * tol;
                        if x.1 < 0.5 * d && [0.25, 0.5, 0.75].into_iter().all(|t| near(t) <= most) {
                            (f, d) = x;
                        }
                    }
                }
                if d > tol {
                    *worst = d;
                    return None;
                }
            }
            wide = wide.max(d);
            uv[i] = f;
            two = one;
            one = f;
        }
    }
    Some(uv)
}

// the distance of two places in parts of the range
fn step(patch: &Patch, a: P2, b: P2) -> f64 {
    (0..2).map(|k| ((a[k] - b[k]) / (patch.hi[k] - patch.lo[k])).abs()).fold(0.0, f64::max)
}

// one way for every edge of a loop, so that each starts where the one before ends
fn choose<'a>(patch: &Patch, mut ways: Vec<Vec<Side<'a>>>, tol: f64, outward: bool) -> Result<Vec<Side<'a>>, Fault> {
    let n = ways.len();
    let first = ways.iter().position(|w| w.len() == 1).unwrap_or(0);
    let mut best: Option<(f64, Vec<usize>)> = None;
    // with a seam at the start both of its places are tried, and both senses of the rest
    let tries = if ways[first].len() == 1 { 1 } else { ways[first].len() << (n - 1).min(int!(steps.retries.spline_choose)) };
    for t in 0..tries {
        let k = t % ways[first].len();
        let turn = t / ways[first].len();
        let mut pick = vec![0; n];
        pick[first] = k;
        let mut at = ways[first][k].ends().1;
        let mut sum = 0.0;
        for i in 1..n {
            let here = (first + i) % n;
            let w = &ways[here];
            // the other use of a seam takes the other place
            let taken: Vec<usize> = (0..i).map(|j| (first + j) % n).filter(|&j| w.len() > 1 && ways[j][0].edge == w[0].edge).map(|j| pick[j]).collect();
            let mut free: Vec<usize> = (0..w.len()).filter(|j| !taken.contains(j)).collect();
            if free.is_empty() {
                free = (0..w.len()).collect();
            }
            free.sort_by(|&a, &b| step(patch, w[a].ends().0, at).total_cmp(&step(patch, w[b].ends().0, at)));
            let j = if tries > 1 && i <= int!(steps.retries.spline_choose) && turn >> (i - 1) & 1 == 1 { free[free.len() - 1] } else { free[0] };
            sum += step(patch, w[j].ends().0, at);
            pick[here] = j;
            at = w[j].ends().1;
        }
        sum += step(patch, ways[first][k].ends().0, at);
        // a loop that would enclose nothing, or its outside, comes last
        if tries > 1 {
            let poly: Vec<P2> = (0..n).flat_map(|i| ways[i][pick[i]].walked()).collect();
            let whole = (0..2).map(|k| patch.hi[k] - patch.lo[k]).product::<f64>();
            if shoelace(&poly) * if outward { 1.0 } else { -1.0 } <= num!(area.zero.sheet_app) * whole {
                sum += 1e6;
            }
        }
        if best.as_ref().map_or(true, |b| sum < b.0 - num!(iterate.residual.boolean)) {
            best = Some((sum, pick));
        }
    }
    let pick = best.map(|b| b.1).unwrap_or_default();
    let mut out: Vec<Side<'a>> = Vec::with_capacity(n);
    for (w, k) in ways.iter_mut().zip(pick) {
        out.push(w.swap_remove(k));
    }
    // a way between two edges must be a point in space (a side drawn together)
    for i in 0..n {
        let (a, b) = (out[i].ends().1, out[(i + 1) % n].ends().0);
        if step(patch, a, b) > num!(march.reach.spline_choose) {
            let p = patch.spot(a);
            let wide = [0.25, 0.5, 0.75, 1.0].iter().map(|t| len(sub3(patch.spot([0, 1].map(|k| a[k] + t * (b[k] - a[k]))), p))).fold(0.0, f64::max);
            // both ends and the way between them within the uncertainty of one point
            let loose = num!(relative.factor_on_tolerance.spline_trace) * tol;
            if wide > loose {
                return fault(
                    Some(out[(i + 1) % n].edge),
                    format!("does not start on the surface where the edge before it ends ({:.3e} mm apart in between): a point drawn together that cannot be ordered", wide),
                );
            }
        }
    }
    Ok(out)
}

impl Trimmed<'_> {
    /// the loops as closed polygons in (u, v)
    pub fn polygons(&self) -> Vec<Vec<P2>> {
        self.loops.iter().map(|l| l.iter().flat_map(|s| s.walked()).collect()).collect()
    }

    /// is the region bounded the right way round, on the side the body says
    pub fn check(&self, outward: bool) -> Result<(), Fault> {
        let polys = self.polygons();
        let side = if outward { 1.0 } else { -1.0 };
        let areas: Vec<f64> = polys.iter().map(|p| side * shoelace(p)).collect();
        let k = (0..areas.len()).max_by(|&a, &b| areas[a].abs().total_cmp(&areas[b].abs())).unwrap_or(0);
        let whole = (0..2).map(|k| self.patch.hi[k] - self.patch.lo[k]).product::<f64>();
        if !(areas[k] > num!(area.zero.boolean) * whole) {
            return fault(None, "its outer loop does not run the way its side (same_sense) says, or encloses nothing");
        }
        if areas.iter().enumerate().any(|(i, a)| i != k && *a >= 0.0) {
            return fault(None, "an inner loop runs the wrong way round");
        }
        // the surface inside the loops: a normal everywhere, and no fold
        let p = &self.patch;
        let per = [0, 1].map(|k| if p.s.knots[k].len() > int!(samples.along.spline_check) { 2 } else { 4 });
        let (us, vs) = (p.lines(0, per[0]), p.lines(1, per[1]));
        let mid = |x: &[f64]| x.windows(2).map(|w| (w[0] + w[1]) / 2.0).collect::<Vec<f64>>();
        let (us, vs) = (mid(&us), mid(&vs));
        let inside = |q: P2| polys.iter().flat_map(|l| (0..l.len()).map(move |i| (l[i], l[(i + 1) % l.len()]))).filter(|(a, b)| crate::geom::crosses_ray(*a, *b, q)).count() % 2 == 1;
        let mut last: Vec<Option<(P2, Vec3)>> = vec![None; vs.len()];
        // a sharp ridge turns the normal quickly but step by step; in a fold it jumps to the other side
        let folds = |a: P2, b: P2| {
            let n: Vec<Vec3> = (0..=int!(samples.along.spline_check_2)).map(|i| p.normal([0, 1].map(|k| a[k] + (b[k] - a[k]) * i as f64 / int!(samples.along.spline_check_2, usize) as f64))).collect();
            n.windows(2).any(|w| dot3(w[0], w[1]) < -num!(angle.limit.spline_check))
        };
        for u in &us {
            let mut before: Option<(P2, Vec3)> = None;
            for (j, v) in vs.iter().enumerate() {
                let q = [*u, *v];
                if !inside(q) {
                    before = None;
                    last[j] = None;
                    continue;
                }
                let jet = p.first(q);
                let n = jet.cross();
                let l = len(n);
                if !(l > num!(relative.degenerate.chamfer) * len(jet.u) * len(jet.v)) || l < num!(relative.degenerate.boolean_level) * p.unit_area() {
                    return fault(None, format!("its normal vanishes inside the face, near ({:.4}, {:.4}, {:.4})", jet.p[0], jet.p[1], jet.p[2]));
                }
                let n: Vec3 = std::array::from_fn(|i| n[i] / l);
                for (at, o) in [before, last[j]].into_iter().flatten() {
                    if dot3(n, o) < -num!(angle.limit.spline_check) && folds(at, q) {
                        return fault(None, format!("the surface folds back on itself near ({:.4}, {:.4}, {:.4})", jet.p[0], jet.p[1], jet.p[2]));
                    }
                }
                before = Some((q, n));
                last[j] = Some((q, n));
            }
        }
        Ok(())
    }

    /// the largest distance of an edge from the surface, and that edge
    pub fn widest(&self) -> (f64, Option<EdgeId>) {
        self.loops.iter().flatten().fold((0.0, None), |m, s| if s.gap > m.0 { (s.gap, Some(s.edge)) } else { m })
    }

    /// the area of the slits between the edges and the surface (length x largest distance), and the reach
    /// of the edges from c
    pub fn slits(&self, c: Vec3) -> (f64, f64) {
        self.loops.iter().flatten().fold((0.0, 0.0), |(a, r), s| {
            let long: f64 = s.points.windows(2).map(|w| len(sub3(w[1], w[0]))).sum();
            (a + long * s.gap, s.points.iter().map(|q| len(sub3(*q, c))).fold(r, f64::max))
        })
    }

    /// flux of p - c through the region, seen along dS/du x dS/dv, and its area
    pub fn terms(&self, c: Vec3, outward: bool, area: bool) -> SplineTerms {
        let p = &self.patch;
        let side = if outward { 1.0 } else { -1.0 };
        let flat = |j: [Vec3; 3]| -> [f64; 2] {
            let n = cross3(j[1], j[2]);
            [dot3(sub3(j[0], c), n), if area { len(n) } else { 0.0 }]
        };
        // the inner integral runs along the parameter with fewer pieces, `n`; the loops are then integrated
        // over the other one, `o`: - G du, or + G dv
        let o = usize::from(p.s.knots[1].len() > p.s.knots[0].len());
        let n = 1 - o;
        let side = if o == 0 { side } else { -side };
        // the inner rule: exact for the flux of a plain spline
        let plain = p.s.weights.is_none();
        let order = if plain && !area { (3 * p.s.degree[n]).div_ceil(2).max(1) } else { 12 };
        let rule = gauss(order);
        let inner = |x: f64, end: f64, parts: usize| -> [f64; 2] {
            let mut s = [0.0; 2];
            if end <= p.lo[n] {
                return s;
            }
            let line = p.line(o, x);
            for w in p.cuts(n, p.lo[n], end).windows(2) {
                let h = (w[1] - w[0]) / parts as f64;
                for i in 0..parts {
                    let mid = w[0] + (i as f64 + 0.5) * h;
                    for (x, g) in &rule {
                        let f = flat(line.quick(mid + h / 2.0 * x));
                        s[0] += g * h / 2.0 * f[0];
                        s[1] += g * h / 2.0 * f[1];
                    }
                }
            }
            s
        };
        let ranges = [p.hi[0] - p.lo[0], p.hi[1] - p.lo[1]];
        // what counts as nothing: 1e-11 of a face as large as the patch, as far off as it is
        let size = p.size[0] * p.size[1];
        let reach = self.loops.iter().flatten().flat_map(|s| s.points.iter()).map(|q| len(sub3(*q, c))).fold(0.0, f64::max);
        let floor = [num!(iterate.integral.spline_terms) * size * reach, num!(iterate.integral.spline_terms) * size];
        // how finely the inner rule must cut where it is not exact, and what it leaves
        let (mut parts, mut left) = (1, [0.0; 2]);
        if !(plain && !area) {
            let probe: Vec<f64> = (0..int!(samples.along.spline_terms)).map(|k| p.lo[o] + ranges[o] * (k as f64 + 0.5) / 7.0).collect();
            loop {
                left = [0.0; 2];
                for u in &probe {
                    let (a, b) = (inner(*u, p.hi[n], parts), inner(*u, p.hi[n], 2 * parts));
                    for i in 0..2 {
                        left[i] = f64::max(left[i], (a[i] - b[i]).abs() * ranges[o]);
                    }
                }
                if parts >= int!(limit.most.spline_terms) || (left[0] <= floor[0] && left[1] <= floor[1]) {
                    break;
                }
                parts *= 2;
            }
        }
        let mut out = SplineTerms { flux: 0.0, area: 0.0, flux_err: left[0], area_err: left[1] };
        let turn = if o == 0 { 1.0 } else { -1.0 };
        let mut add = |s: [f64; 2], err: f64, k: f64| {
            out.flux -= turn * k * s[0];
            out.area -= side * k * s[1];
            // the estimate is one number, the area scaled up to the flux
            out.flux_err += err;
            out.area_err += if area { err / reach.max(1.0) } else { 0.0 };
        };
        for l in &self.loops {
            for (i, s) in l.iter().enumerate() {
                let sign = if s.rev { -1.0 } else { 1.0 };
                // nothing along lines of constant `o`, nor at the start of `n`
                let idle = s.fix == Some(o) || (s.fix == Some(n) && s.uv[0][n] <= p.lo[n]);
                if !idle && s.fix.is_none() {
                    let cuts = self.joints(s);
                    let at = |t: f64| -> (Vec3, Vec3) {
                        let (x, dx, q, j) = s.at(p, t);
                        let d = p.drift(x, dx, q, &j, s.fix);
                        ([q[0], q[1], 0.0], [d[0], d[1], 0.0])
                    };
                    let scale = reach.max(1.0);
                    let (g, err) = integrate_to(
                        &cuts,
                        &at,
                        &|q, d| {
                            if d[o] == 0.0 {
                                return [0.0; 2];
                            }
                            let g = inner(q[o], q[n], parts);
                            [g[0] * d[o], g[1] * d[o] * scale]
                        },
                        &[floor[0], floor[1] * scale],
                        9,
                    );
                    add([g[0], g[1] / scale], err, sign);
                }
                // a way straight in (u, v) needs no feet: an edge held at an end of `n`, and the step to the next
                // edge. For the flux of a plain spline the rule is exact
                let mut straight = |a: P2, b: P2, k: f64| {
                    if a[o] == b[o] || a[n].max(b[n]) <= p.lo[n] {
                        return;
                    }
                    let at = |u: f64| a[n] + (u - a[o]) / (b[o] - a[o]) * (b[n] - a[n]);
                    if plain && !area && a[n] == b[n] {
                        let rule = gauss((3 * p.s.degree[o]).div_ceil(2).max(1));
                        for w in p.cuts(o, a[o], b[o]).windows(2) {
                            for (x, g) in &rule {
                                let i = inner((w[0] + w[1]) / 2.0 + (w[1] - w[0]) / 2.0 * x, a[n], parts);
                                add([g * (w[1] - w[0]) / 2.0 * i[0], 0.0], 0.0, k);
                            }
                        }
                        return;
                    }
                    let scale = reach.max(1.0);
                    let cuts: Vec<f64> = p.cuts(o, a[o], b[o]).iter().map(|u| (u - a[o]) / (b[o] - a[o])).collect();
                    let (g, err) = integrate_to(
                        &cuts,
                        &|t| ([a[o] + t * (b[o] - a[o]), 0.0, 0.0], [b[o] - a[o], 0.0, 0.0]),
                        &|q, d| {
                            let g = inner(q[0], at(q[0]), parts);
                            [g[0] * d[0], g[1] * d[0] * scale]
                        },
                        &[floor[0], floor[1] * scale],
                        9,
                    );
                    add([g[0], g[1] / scale], err, k);
                };
                let (from, to) = s.ends();
                if !idle && s.fix.is_some() {
                    straight(from, to, 1.0);
                }
                straight(to, l[(i + 1) % l.len()].ends().0, 1.0);
            }
        }
        out
    }

    // where the integrand along an edge may be less smooth: the curve's own pieces and the knots of the
    // surface it crosses
    fn joints(&self, s: &Side) -> Vec<f64> {
        let p = &self.patch;
        let mut cuts = s.curve.cuts.clone();
        for k in 0..2 {
            if s.fix == Some(k) {
                continue;
            }
            for x in &p.s.knots[k][1..p.s.knots[k].len() - 1] {
                for i in 1..s.uv.len() {
                    if (s.uv[i - 1][k] - x) * (s.uv[i][k] - x) < 0.0 {
                        // halving to the crossing
                        let (mut a, mut b) = (s.ts[i - 1], s.ts[i]);
                        let below = s.uv[i - 1][k] < *x;
                        for _ in 0..int!(steps.bisection.spline_joints) {
                            let m = (a + b) / 2.0;
                            if (s.at(p, m).2[k] < *x) == below {
                                a = m;
                            } else {
                                b = m;
                            }
                        }
                        cuts.push((a + b) / 2.0);
                    }
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        let range = cuts[cuts.len() - 1] - cuts[0];
        let last = cuts[cuts.len() - 1];
        cuts.dedup_by(|b, a| *b - *a < num!(param.range_end.solids) * range);
        if let Some(x) = cuts.last_mut() {
            *x = last;
        }
        cuts
    }

    /// the flux of p - c through the strips from the feet of the edges to the edges, its error, the
    /// area and the largest width of the strips
    pub fn strips(&self, c: Vec3) -> (f64, f64, f64, f64) {
        let p = &self.patch;
        let (mut flux, mut err, mut area, mut width) = (0.0, 0.0, 0.0, 0.0f64);
        let reach = self.loops.iter().flatten().flat_map(|s| s.points.iter()).map(|q| len(sub3(*q, c))).fold(0.0, f64::max);
        for l in &self.loops {
            for (i, s) in l.iter().enumerate() {
                let long: f64 = s.points.windows(2).map(|w| len(sub3(w[1], w[0]))).sum();
                let cuts = self.joints(s);
                // as `at` gives the point in space, the surface's side is looked up again in f: both in one
                let both = |t: f64| -> f64 {
                    let (x, dx, q, j) = s.at(p, t);
                    let d = p.drift(x, dx, q, &j, s.fix);
                    let dq: Vec3 = std::array::from_fn(|i| j.u[i] * d[0] + j.v[i] * d[1]);
                    let (e, de) = (sub3(x, j.p), sub3(dx, dq));
                    let o = sub3(j.p, c);
                    let half: Vec3 = std::array::from_fn(|i| dq[i] + de[i] / 2.0);
                    -dot3(o, cross3(half, e))
                };
                let (g, e) = integrate_to(&cuts, &|t| ([both(t), 0.0, 0.0], [1.0, 0.0, 0.0]), &|v, _| [v[0]], &[num!(iterate.integral.spline_strips) * reach * reach * long.max(s.gap)], 9);
                flux += if s.rev { -g[0] } else { g[0] };
                err += e;
                area += long * s.points.iter().zip(&s.uv).map(|(x, q)| len(sub3(*x, p.at(*q).p))).sum::<f64>() / s.uv.len() as f64;
                width = width.max(s.gap);
                // a straight piece closes the gap to the next edge; its strip is as narrow as it is short
                let ends = |s: &Side| if s.rev { (s.points[s.points.len() - 1], s.points[0]) } else { (s.points[0], s.points[s.points.len() - 1]) };
                let next = &l[(i + 1) % l.len()];
                let on = len(sub3(p.at(s.ends().1).p, p.at(next.ends().0).p));
                let jump = len(sub3(ends(s).1, ends(next).0)).max(on);
                err += jump * (jump + s.gap) * reach;
            }
        }
        (flux, err, area, width)
    }
}
