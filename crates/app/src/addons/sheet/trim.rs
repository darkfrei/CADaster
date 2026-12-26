// trim: cut flat pieces of a folded sheet so that two pieces that run into each other
// stand `gap` apart.
//
// A folded sheet (kernel::folded) is a tree of flat pieces: the plate and the flanges, each
// a polygon of the sheet, as thick as the sheet and cut square to it. When the person draws
// the outlines freely, two pieces may come too near or run into each other. This file cuts
// the polygon of one piece, of the other, or of both, so that the two stand `gap` apart.
//
// How the cut is found:
// - a piece A is cut against a piece B: every point of A whose column through the
//   thickness comes nearer than `gap` to B has to go. B is split into convex parts; for one
//   convex part the points of A's plane whose column is nearer than `gap` form a convex
//   region with a rounded border. We walk around that border (rays from a point inside,
//   the border found by bisection) and put a tangent line through every point found: the
//   polygon of those tangent lines holds the whole region, it only stands a little
//   outside it where the border is rounded. Points are added until no corner of that
//   polygon stands more than ROUND farther than `gap` from B.
// - the polygon of A minus all those regions is the new outline. If that falls apart we
//   keep the part with the joint (where A is bent from its parent; for the plate: the
//   largest part) and say what fell away.
// - Both, planes that meet: as flange.rs does for walls at a corner. Seen along the line
//   where the two upper faces meet, each piece is a strip that ends square; both strips
//   stand back from that line by the same amount, found by bisection, so that they are
//   `gap` apart. A piece loses what lies on the far side of its cut line, but only where
//   it comes nearer than `gap` to what the other piece keeps.
// - Both, one plane: the cut runs along a line through the overlap, each piece keeps its
//   side, `gap` / 2 away from it. The line: through the two points where the outlines
//   cross that lie farthest apart (two strips that overlap at a corner give the mitre
//   through the inner and the outer corner). If the outlines do not cross (the pieces only
//   come near), the line lies square to the shortest way between them, in its middle.

// not wired to the interface yet: the supervisor connects it later
#![allow(dead_code)]

use cadaster_kernel as kernel;
use kernel::Flange;

type V2 = [f64; 2];
type V3 = [f64; 3];

/// which of the two pieces is cut
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    First,
    Second,
    Both,
}

/// the sheet after the cut
#[derive(Clone, Debug)]
pub struct Trimmed {
    /// the plate may be the piece that is cut
    pub base: Vec<[f64; 2]>,
    pub flanges: Vec<Flange>,
    /// what was done, one plain line per changed piece, for the person
    pub notes: Vec<String>,
}

/// the most a straight cut may stand farther from the other piece than `gap` where the true
/// border is rounded (mm)
#[allow(dead_code)] pub const ROUND: f64 = cadaster_kernel::numbers::DEFAULT.mesh.chord.sheet_app_round;

// ---------------------------------------------------------------- small vector helpers
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: V3) -> V3 {
    let l = norm(a);
    if l < num!(guard.direction.sheet_app) { a } else { mul(a, 1.0 / l) }
}
fn sub2(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn add2(a: V2, b: V2) -> V2 {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul2(a: V2, k: f64) -> V2 {
    [a[0] * k, a[1] * k]
}
fn dot2(a: V2, b: V2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross2(a: V2, b: V2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn len2(a: V2) -> f64 {
    a[0].hypot(a[1])
}
fn dist2(a: V2, b: V2) -> f64 {
    len2(sub2(a, b))
}

/// signed area: above 0 counter-clockwise
fn area(p: &[V2]) -> f64 {
    let n = p.len();
    (0..n).map(|i| cross2(p[i], p[(i + 1) % n])).sum::<f64>() * 0.5
}

fn centroid(p: &[V2]) -> V2 {
    let n = p.len();
    let (mut cx, mut cy, mut a) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (u, v) = (p[i], p[(i + 1) % n]);
        let c = cross2(u, v);
        a += c;
        cx += (u[0] + v[0]) * c;
        cy += (u[1] + v[1]) * c;
    }
    if a.abs() < num!(area.zero.sheet_app_centroid) {
        let k = 1.0 / n.max(1) as f64;
        return [p.iter().map(|q| q[0]).sum::<f64>() * k, p.iter().map(|q| q[1]).sum::<f64>() * k];
    }
    [cx / (3.0 * a), cy / (3.0 * a)]
}

fn ccw(p: &[V2]) -> Vec<V2> {
    let mut q = p.to_vec();
    if area(&q) < 0.0 {
        q.reverse();
    }
    q
}

/// is the point inside the polygon (crossing count; either direction)
fn inside(x: V2, p: &[V2]) -> bool {
    let n = p.len();
    let mut c = false;
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        if (a[1] > x[1]) != (b[1] > x[1]) {
            let s = a[0] + (x[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if x[0] < s {
                c = !c;
            }
        }
    }
    c
}

/// the point of segment a-b nearest to x
fn near_on_seg(x: V2, a: V2, b: V2) -> V2 {
    let d = sub2(b, a);
    let l = dot2(d, d);
    let t = if l < num!(guard.division.mesh) { 0.0 } else { (dot2(sub2(x, a), d) / l).clamp(0.0, 1.0) };
    add2(a, mul2(d, t))
}

/// keep the part of a polygon with a . x <= c (Sutherland-Hodgman)
fn clip_half(p: &[V2], a: V2, c: f64) -> Vec<V2> {
    let n = p.len();
    let mut out = vec![];
    for i in 0..n {
        let (u, v) = (p[i], p[(i + 1) % n]);
        let (fu, fv) = (dot2(a, u) - c, dot2(a, v) - c);
        if fu <= 0.0 {
            out.push(u);
        }
        if (fu < 0.0 && fv > 0.0) || (fu > 0.0 && fv < 0.0) {
            let t = fu / (fu - fv);
            out.push(add2(u, mul2(sub2(v, u), t)));
        }
    }
    if out.len() < 3 || area(&out).abs() < num!(area.zero.boolean) { vec![] } else { out }
}

// exact sine and cosine for right angles, so that square walls stay square
fn sincos_deg(a: f64) -> (f64, f64) {
    if a == 90.0 {
        (1.0, 0.0)
    } else if a == -90.0 {
        (-1.0, 0.0)
    } else {
        a.to_radians().sin_cos()
    }
}

// ---------------------------------------------------------------- pieces in space
/// where a flat piece lies: the point of local (u, v) at height h above its lower face is
/// o + u x + v y + h n (as in the passport of `folded`)
#[derive(Clone, Copy, Debug)]
struct Frame {
    o: V3,
    x: V3,
    y: V3,
    n: V3,
}

impl Frame {
    fn at(&self, p: V2, h: f64) -> V3 {
        add(add(add(self.o, mul(self.x, p[0])), mul(self.y, p[1])), mul(self.n, h))
    }
    fn local(&self, q: V3) -> V2 {
        let d = sub(q, self.o);
        [dot(d, self.x), dot(d, self.y)]
    }
}

const PLATE: Frame = Frame { o: [0.0; 3], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], n: [0.0, 0.0, 1.0] };

/// one flat piece of the tree, ready for the geometry
#[derive(Clone, Debug)]
struct Piece {
    path: Vec<usize>,
    poly: Vec<V2>,
    frame: Frame,
    /// for a flange: the joint (from, to), where it is bent from its parent
    joint: Option<(f64, f64)>,
}

fn name(path: &[usize]) -> String {
    if path.is_empty() {
        String::from("the plate")
    } else {
        let p: Vec<String> = path.iter().map(|i| i.to_string()).collect();
        format!("flange {}", p.join("."))
    }
}

/// the frame of a child flange from its parent piece (formulas of the passport of `folded`)
fn child_frame(parent: &Frame, poly: &[V2], f: &Flange, t: f64, who: &str) -> Result<Frame, String> {
    let n = poly.len();
    if f.side >= n {
        return Err(format!("{who} grows from side {} but its parent has only the sides 0 to {}", f.side, n.saturating_sub(1)));
    }
    let (a2, b2) = (poly[f.side], poly[(f.side + 1) % n]);
    let l = dist2(a2, b2);
    if !(l > num!(length.zero_edge.solids_way)) {
        return Err(format!("{who} grows from a side of length 0"));
    }
    let e2 = mul2(sub2(b2, a2), 1.0 / l);
    let o2 = if area(poly) > 0.0 { [e2[1], -e2[0]] } else { [-e2[1], e2[0]] };
    let e = add(mul(parent.x, e2[0]), mul(parent.y, e2[1]));
    let o = add(mul(parent.x, o2[0]), mul(parent.y, o2[1]));
    let nn = parent.n;
    let a = parent.at(a2, 0.0);
    let (s, c) = sincos_deg(f.angle);
    let wdir = add(mul(o, c), mul(nn, s));
    let nc = sub(mul(nn, c), mul(o, s));
    let origin = if f.angle > 0.0 { add(a, mul(sub(nn, nc), t + f.radius)) } else { add(a, mul(sub(nc, nn), f.radius)) };
    Ok(Frame { o: origin, x: e, y: wdir, n: nc })
}

fn locate(base: &[V2], t: f64, flanges: &[Flange], path: &[usize]) -> Result<Piece, String> {
    let mut frame = PLATE;
    let mut poly = base.to_vec();
    let mut list = flanges;
    let mut joint = None;
    for (k, &i) in path.iter().enumerate() {
        let who = name(&path[..=k]);
        let Some(f) = list.get(i) else {
            return Err(format!("there is no {who}"));
        };
        frame = child_frame(&frame, &poly, f, t, &who)?;
        poly = f.outline.clone();
        joint = Some((f.from, f.to));
        list = &f.flanges;
    }
    if poly.len() < 3 {
        return Err(format!("{} has no closed outline", name(path)));
    }
    Ok(Piece { path: path.to_vec(), poly, frame, joint })
}

fn get_mut<'a>(list: &'a mut [Flange], path: &[usize]) -> Option<&'a mut Flange> {
    let (first, rest) = path.split_first()?;
    let f = list.get_mut(*first)?;
    if rest.is_empty() { Some(f) } else { get_mut(&mut f.flanges, rest) }
}

// ---------------------------------------------------------------- convex parts
fn is_convex(p: &[V2]) -> bool {
    let n = p.len();
    let s = area(p).signum();
    (0..n).all(|i| {
        let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
        cross2(sub2(b, a), sub2(c, b)) * s >= -num!(angle.parallel.solids) * dist2(a, b).max(1.0) * dist2(b, c).max(1.0)
    })
}

/// drop points that lie on the straight line between their neighbours (for splitting only)
fn drop_straight(p: &[V2]) -> Vec<V2> {
    let mut q = p.to_vec();
    let mut changed = true;
    while changed && q.len() > 3 {
        changed = false;
        let n = q.len();
        for i in 0..n {
            let (a, b, c) = (q[(i + n - 1) % n], q[i], q[(i + 1) % n]);
            let l = dist2(a, c);
            if dist2(a, b) < num!(square.zero.sheet_app) || (l > 0.0 && cross2(sub2(b, a), sub2(c, a)).abs() / l < num!(length.lies_on.model_draw_curves) && dot2(sub2(b, a), sub2(c, b)) >= 0.0) {
                q.remove(i);
                changed = true;
                break;
            }
        }
    }
    q
}

/// triangles of a simple polygon (ear clipping), counter-clockwise
fn triangulate(p: &[V2]) -> Vec<[V2; 3]> {
    let mut q = ccw(&drop_straight(p));
    let mut out = vec![];
    let mut guard = 0;
    while q.len() > int!(steps.retries.sheet_app_triangulate) && guard < int!(steps.retries.sheet_app_triangulate_2) {
        guard += 1;
        let n = q.len();
        let mut found = None;
        for i in 0..n {
            let (a, b, c) = (q[(i + n - 1) % n], q[i], q[(i + 1) % n]);
            if cross2(sub2(b, a), sub2(c, b)) <= num!(area.zero.sheet_app_subtract_loops) {
                continue;
            }
            let empty = (0..n).all(|j| {
                if j == i || j == (i + n - 1) % n || j == (i + 1) % n {
                    return true;
                }
                let x = q[j];
                !(cross2(sub2(b, a), sub2(x, a)) > 0.0 && cross2(sub2(c, b), sub2(x, b)) > 0.0 && cross2(sub2(a, c), sub2(x, c)) > 0.0)
            });
            if empty {
                found = Some(i);
                break;
            }
        }
        // a polygon with rounding trouble: cut the most convex corner
        let i = found.unwrap_or_else(|| {
            (0..n)
                .max_by(|&i, &j| {
                    let f = |i: usize| cross2(sub2(q[i], q[(i + n - 1) % n]), sub2(q[(i + 1) % n], q[i]));
                    f(i).partial_cmp(&f(j)).unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or(0)
        });
        let (a, b, c) = (q[(i + n - 1) % n], q[i], q[(i + 1) % n]);
        if cross2(sub2(b, a), sub2(c, b)) > 0.0 {
            out.push([a, b, c]);
        }
        q.remove(i);
    }
    if q.len() == 3 && area(&q) > 0.0 {
        out.push([q[0], q[1], q[2]]);
    }
    out
}

/// convex parts that together are the polygon: the polygon itself if it is convex, else its
/// triangles joined again where the union stays convex
fn convex_parts(p: &[V2]) -> Vec<Vec<V2>> {
    let q = drop_straight(p);
    if is_convex(&q) {
        return vec![ccw(&q)];
    }
    let mut parts: Vec<Vec<V2>> = triangulate(&q).iter().map(|t| t.to_vec()).collect();
    let same = |a: V2, b: V2| dist2(a, b) < num!(square.zero.sheet_app);
    loop {
        let mut merged = false;
        'outer: for i in 0..parts.len() {
            for j in i + 1..parts.len() {
                let (a, b) = (&parts[i], &parts[j]);
                for ia in 0..a.len() {
                    let (u, v) = (a[ia], a[(ia + 1) % a.len()]);
                    for jb in 0..b.len() {
                        if same(b[jb], v) && same(b[(jb + 1) % b.len()], u) {
                            // splice b into a along the shared edge u-v
                            let mut m = vec![];
                            for k in 0..=ia {
                                m.push(a[k]);
                            }
                            for k in 2..b.len() {
                                m.push(b[(jb + k) % b.len()]);
                            }
                            for k in ia + 1..a.len() {
                                m.push(a[k]);
                            }
                            if is_convex(&m) && area(&m) > 0.0 {
                                parts[i] = m;
                                parts.remove(j);
                                merged = true;
                                break 'outer;
                            }
                        }
                    }
                }
            }
        }
        if !merged {
            break;
        }
    }
    parts
}

// ---------------------------------------------------------------- distances in space
/// a convex prism: the convex polygon q (counter-clockwise) of a frame, from h = 0 to h = t
struct Prism {
    q: Vec<V2>,
    f: Frame,
    t: f64,
    centre: V3,
    radius: f64,
}

impl Prism {
    fn new(q: Vec<V2>, f: Frame, t: f64) -> Prism {
        let c = centroid(&q);
        let centre = f.at(c, 0.5 * t);
        let radius = q.iter().map(|p| dist2(*p, c)).fold(0.0, f64::max).hypot(0.5 * t);
        Prism { q, f, t, centre, radius }
    }
    fn corners(&self) -> Vec<V3> {
        let mut v: Vec<V3> = self.q.iter().map(|p| self.f.at(*p, 0.0)).collect();
        v.extend(self.q.iter().map(|p| self.f.at(*p, self.t)));
        v
    }
    fn edges(&self) -> Vec<(V3, V3)> {
        let n = self.q.len();
        let mut e = vec![];
        for i in 0..n {
            let (a, b) = (self.q[i], self.q[(i + 1) % n]);
            e.push((self.f.at(a, 0.0), self.f.at(b, 0.0)));
            e.push((self.f.at(a, self.t), self.f.at(b, self.t)));
            e.push((self.f.at(a, 0.0), self.f.at(a, self.t)));
        }
        e
    }
    /// the point of the prism nearest to p
    fn nearest(&self, p: V3) -> V3 {
        let d = sub(p, self.f.o);
        let (u, h) = ([dot(d, self.f.x), dot(d, self.f.y)], dot(d, self.f.n));
        let n = self.q.len();
        let mut inside_all = true;
        for i in 0..n {
            if cross2(sub2(self.q[(i + 1) % n], self.q[i]), sub2(u, self.q[i])) < 0.0 {
                inside_all = false;
                break;
            }
        }
        let w = if inside_all {
            u
        } else {
            let mut best = (f64::MAX, u);
            for i in 0..n {
                let c = near_on_seg(u, self.q[i], self.q[(i + 1) % n]);
                let d = dist2(c, u);
                if d < best.0 {
                    best = (d, c);
                }
            }
            best.1
        };
        self.f.at(w, h.clamp(0.0, self.t))
    }
}

/// the nearest points of two segments (p1-q1, p2-q2)
fn seg_seg(p1: V3, q1: V3, p2: V3, q2: V3) -> (V3, V3) {
    let (d1, d2, r) = (sub(q1, p1), sub(q2, p2), sub(p1, p2));
    let (a, e, f) = (dot(d1, d1), dot(d2, d2), dot(d2, r));
    let (s, t);
    if a <= num!(square.zero.sheet_app_seg_seg) && e <= num!(square.zero.sheet_app_seg_seg) {
        return (p1, p2);
    }
    if a <= num!(square.zero.sheet_app_seg_seg) {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = dot(d1, r);
        if e <= num!(square.zero.sheet_app_seg_seg) {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = dot(d1, d2);
            let den = a * e - b * b;
            let mut s0 = if den > num!(square.zero.sheet_app_seg_seg) * a * e { ((b * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
            let mut t0 = (b * s0 + f) / e;
            if t0 < 0.0 {
                t0 = 0.0;
                s0 = (-c / a).clamp(0.0, 1.0);
            } else if t0 > 1.0 {
                t0 = 1.0;
                s0 = ((b - c) / a).clamp(0.0, 1.0);
            }
            s = s0;
            t = t0;
        }
    }
    (add(p1, mul(d1, s)), add(p2, mul(d2, t)))
}

/// distance of a segment to a convex prism, with the two nearest points (0 when they meet)
fn seg_prism(a: V3, b: V3, pr: &Prism) -> (f64, V3, V3) {
    // do they meet: clip the segment by the faces of the prism
    let la = sub(a, pr.f.o);
    let lb = sub(b, pr.f.o);
    let pa = [dot(la, pr.f.x), dot(la, pr.f.y), dot(la, pr.f.n)];
    let pb = [dot(lb, pr.f.x), dot(lb, pr.f.y), dot(lb, pr.f.n)];
    let d = sub(pb, pa);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    let mut meet = true;
    let n = pr.q.len();
    let mut limit = |num: f64, den: f64| {
        // keep den * t <= num
        if den.abs() < num!(guard.division.mesh) {
            if num < 0.0 {
                meet = false;
            }
        } else if den > 0.0 {
            t1 = t1.min(num / den);
        } else {
            t0 = t0.max(num / den);
        }
    };
    for i in 0..n {
        let (u, v) = (pr.q[i], pr.q[(i + 1) % n]);
        let nrm = [v[1] - u[1], u[0] - v[0]];
        let c = nrm[0] * u[0] + nrm[1] * u[1];
        limit(c - nrm[0] * pa[0] - nrm[1] * pa[1], nrm[0] * d[0] + nrm[1] * d[1]);
    }
    limit(pa[2], -d[2]);
    limit(pr.t - pa[2], d[2]);
    if meet && t0 <= t1 {
        let p = add(a, mul(sub(b, a), t0));
        return (0.0, p, p);
    }
    let mut best = (f64::MAX, a, a);
    for p in [a, b] {
        let c = pr.nearest(p);
        let dd = norm(sub(p, c));
        if dd < best.0 {
            best = (dd, p, c);
        }
    }
    for (e0, e1) in pr.edges() {
        let (ps, pe) = seg_seg(a, b, e0, e1);
        let dd = norm(sub(ps, pe));
        if dd < best.0 {
            best = (dd, ps, pe);
        }
    }
    best
}

/// distance of two convex prisms with the nearest points
fn prism_prism(a: &Prism, b: &Prism) -> (f64, V3, V3) {
    let mut best = (f64::MAX, a.centre, b.centre);
    for (e0, e1) in a.edges() {
        let r = seg_prism(e0, e1, b);
        if r.0 < best.0 {
            best = r;
        }
        if best.0 == 0.0 {
            return best;
        }
    }
    for (e0, e1) in b.edges() {
        let r = seg_prism(e0, e1, a);
        if r.0 < best.0 {
            best = (r.0, r.2, r.1);
        }
        if best.0 == 0.0 {
            return best;
        }
    }
    best
}

/// how far the outline of the other piece may be filled in (at concave corners only) before
/// the region to cut is worked out (mm)
#[allow(dead_code)] const FILL: f64 = cadaster_kernel::numbers::DEFAULT.march.step.sheet_app_fill;

/// the outline with concave points dropped where they lie within `eps` of the line between
/// their new neighbours: a polygon that holds the old one (it only grows into the notches)
/// and has fewer concave corners, so fewer convex parts. Dense rounded notches left by an
/// earlier cut would otherwise give dozens of nearly equal parts.
fn fill_notches(p: &[V2], eps: f64) -> Vec<V2> {
    let mut q = ccw(p);
    // for every kept point: the points dropped after it, to keep the deviation honest
    let mut dropped: Vec<Vec<V2>> = vec![vec![]; q.len()];
    let mut changed = true;
    while changed && q.len() > 4 {
        changed = false;
        let n = q.len();
        for i in 0..n {
            let (ia, ic) = ((i + n - 1) % n, (i + 1) % n);
            let (a, b, c) = (q[ia], q[i], q[ic]);
            if cross2(sub2(b, a), sub2(c, b)) >= 0.0 {
                continue; // not concave
            }
            let l = dist2(a, c);
            if l < num!(length.zero_edge.solids_way) {
                continue;
            }
            // every point that disappears between a and c stays within eps of the chord,
            // on the inner side (the chord passes outside the polygon)
            let mut gone: Vec<V2> = dropped[ia].clone();
            gone.push(b);
            gone.extend(dropped[i].iter().copied());
            let ok = gone.iter().all(|x| {
                let s = cross2(sub2(c, a), sub2(*x, a)) / l;
                s >= -num!(param.range_end.boolean) && s <= eps && dot2(sub2(*x, a), sub2(c, a)) >= 0.0 && dot2(sub2(*x, c), sub2(a, c)) >= 0.0
            });
            if !ok {
                continue;
            }
            // the chord must not cross the rest of the outline
            let crosses = (0..n).any(|j| {
                let (u, v) = (q[j], q[(j + 1) % n]);
                if j == ia || j == i || (j + 1) % n == ia || j == ic {
                    return false;
                }
                let (d1, d2) = (sub2(c, a), sub2(v, u));
                let den = cross2(d1, d2);
                if den.abs() < num!(guard.division.mesh) {
                    return false;
                }
                let t = cross2(sub2(u, a), d2) / den;
                let w = cross2(sub2(u, a), d1) / den;
                (-num!(param.range_end.boolean)..=1.0 + num!(param.range_end.boolean)).contains(&t) && (-num!(param.range_end.boolean)..=1.0 + num!(param.range_end.boolean)).contains(&w)
            });
            if crosses {
                continue;
            }
            dropped[ia] = gone;
            q.remove(i);
            dropped.remove(i);
            changed = true;
            break;
        }
    }
    q
}

/// convex parts that hold the piece, for working out the region to cut: its outline with
/// the dense notches filled (at most FILL)
fn cover(p: &Piece, t: f64) -> Vec<Prism> {
    let q = if p.poly.len() > 8 { fill_notches(&p.poly, num!(march.step.sheet_app_fill)) } else { p.poly.clone() };
    convex_parts(&q).into_iter().map(|c| Prism::new(c, p.frame, t)).collect()
}

fn prisms(p: &Piece, t: f64) -> Vec<Prism> {
    convex_parts(&p.poly).into_iter().map(|q| Prism::new(q, p.frame, t)).collect()
}

/// the smallest distance of two pieces, with the nearest points
fn piece_distance(a: &Piece, b: &Piece, t: f64) -> (f64, V3, V3) {
    let (pa, pb) = (prisms(a, t), prisms(b, t));
    let mut best = (f64::MAX, [0.0; 3], [0.0; 3]);
    for x in &pa {
        for y in &pb {
            if norm(sub(x.centre, y.centre)) - x.radius - y.radius > best.0 {
                continue;
            }
            let r = prism_prism(x, y);
            if r.0 < best.0 {
                best = r;
            }
        }
    }
    best
}

/// the smallest distance of two flat pieces of a folded sheet and the nearest point on each
/// (0 when they run into each other). Paths as for `trim`.
pub fn distance(base: &[[f64; 2]], t: f64, flanges: &[Flange], first: &[usize], second: &[usize]) -> Result<(f64, [f64; 3], [f64; 3]), String> {
    if !(t > 0.0 && t.is_finite()) {
        return Err(String::from("the thickness of the sheet must be a number above 0"));
    }
    check_tree(base, flanges)?;
    let a = locate(base, t, flanges, first)?;
    let b = locate(base, t, flanges, second)?;
    Ok(piece_distance(&a, &b, t))
}

// ---------------------------------------------------------------- the region to remove
/// the points of the plane of `fa` (h = 0) whose column through the thickness t comes
/// nearer than g to the convex prism: a polygon that holds the whole region (tangent lines
/// at points of its border), and how much farther than g its corners stand at most.
/// None when no column comes nearer than g.
fn near_region(fa: &Frame, t: f64, pr: &Prism, g: f64) -> Option<(Vec<V2>, f64)> {
    let f = |x: V2| -> (f64, V2) {
        let (d, ps, pc) = seg_prism(fa.at(x, 0.0), fa.at(x, t), pr);
        if d <= 0.0 {
            return (0.0, [0.0, 0.0]);
        }
        let gr = mul(sub(ps, pc), 1.0 / d);
        (d, [dot(gr, fa.x), dot(gr, fa.y)])
    };
    // a point inside the region: the column nearest to the prism
    let corners = pr.corners();
    let hs: Vec<f64> = corners.iter().map(|c| dot(sub(*c, fa.o), fa.n)).collect();
    let mut centre = None;
    for (c, h) in corners.iter().zip(&hs) {
        if *h >= 0.0 && *h <= t {
            centre = Some(fa.local(*c));
            break;
        }
    }
    if centre.is_none() {
        let (hmin, hmax) = hs.iter().fold((f64::MAX, f64::MIN), |m, h| (m.0.min(*h), m.1.max(*h)));
        if hmax < 0.0 {
            let i = (0..hs.len()).max_by(|&i, &j| hs[i].total_cmp(&hs[j])).unwrap_or(0);
            centre = Some(fa.local(corners[i]));
        } else if hmin > t {
            let i = (0..hs.len()).min_by(|&i, &j| hs[i].total_cmp(&hs[j])).unwrap_or(0);
            centre = Some(fa.local(corners[i]));
        } else {
            // the prism passes through the slab between two corners
            'find: for i in 0..corners.len() {
                for j in 0..corners.len() {
                    if hs[i] < 0.0 && hs[j] > t {
                        let mid = 0.5 * t;
                        let k = (mid - hs[i]) / (hs[j] - hs[i]);
                        centre = Some(fa.local(add(corners[i], mul(sub(corners[j], corners[i]), k))));
                        break 'find;
                    }
                }
            }
        }
    }
    let c = centre?;
    let f0 = f(c).0;
    if !(f0 < g - num!(length.contact.solids)) {
        return None;
    }
    let reach = corners.iter().map(|q| dist2(fa.local(*q), c)).fold(0.0, f64::max) + g + t + 1.0;
    // the border in one direction: bisection along the ray
    let border = |th: f64| -> (f64, V2, V2) {
        let dir = [th.cos(), th.sin()];
        let (mut lo, mut hi) = (0.0, reach);
        for _ in 0..int!(steps.bisection.sheet_app_near_region) {
            let mid = 0.5 * (lo + hi);
            if f(add2(c, mul2(dir, mid))).0 < g { lo = mid } else { hi = mid }
        }
        let b = add2(c, mul2(dir, hi));
        let gr = f(b).1;
        let l = len2(gr);
        let m = if l > num!(guard.direction.solids) { mul2(gr, 1.0 / l) } else { dir };
        (th, b, m)
    };
    // the corner between the tangent lines of two border points (two points when the lines
    // are nearly the same line)
    let corner = |s: &(f64, V2, V2), r: &(f64, V2, V2)| -> Vec<V2> {
        let (b0, m0, b1, m1) = (s.1, s.2, r.1, r.2);
        let det = cross2(m0, m1);
        if det.abs() > num!(angle.parallel.boolean) && dot2(m0, m1) > -num!(angle.sharp_edge.sheet_app_near_region) {
            let (c0, c1) = (dot2(m0, b0), dot2(m1, b1));
            vec![[(c0 * m1[1] - c1 * m0[1]) / det, (m0[0] * c1 - m1[0] * c0) / det]]
        } else {
            let p = add2(b1, mul2(m0, dot2(m0, sub2(b0, b1))));
            if dist2(p, b1) < num!(square.zero.sheet_app) { vec![b1] } else { vec![p, b1] }
        }
    };
    let tau = std::f64::consts::TAU;
    let mut s: Vec<(f64, V2, V2)> = (0..int!(samples.along.sheet_app_near_region)).map(|k| border(tau * k as f64 / 24.0)).collect();
    loop {
        let n = s.len();
        let mut out = Vec::with_capacity(2 * n);
        let mut more = false;
        for k in 0..n {
            out.push(s[k]);
            let next = if k + 1 == n { (s[0].0 + tau, s[0].1, s[0].2) } else { s[k + 1] };
            if next.0 - s[k].0 < num!(march.step.sheet_app_near_region) || n > int!(limit.most.sheet_app_near_region) {
                continue;
            }
            let wide = dot2(s[k].2, next.2) < num!(angle.same_direction.boolean);
            let far = corner(&s[k], &next).iter().any(|v| f(*v).0 - g > num!(mesh.chord.sheet_app_round));
            if wide || far {
                out.push(border(0.5 * (s[k].0 + next.0)));
                more = true;
            }
        }
        s = out;
        if !more {
            break;
        }
    }
    let n = s.len();
    let mut poly: Vec<V2> = vec![];
    for k in 0..n {
        for v in corner(&s[k], &s[(k + 1) % n]) {
            if poly.last().is_none_or(|l| dist2(*l, v) > num!(square.zero.sheet_app)) {
                poly.push(v);
            }
        }
    }
    let excess = poly.iter().map(|v| f(*v).0 - g).fold(0.0, f64::max);
    if poly.len() < 3 {
        return None;
    }
    Some((ccw(&poly), excess))
}

// ---------------------------------------------------------------- polygon minus regions
/// points closer than this are one point (mm)
#[allow(dead_code)] const TOL: f64 = cadaster_kernel::numbers::DEFAULT.length.lies_on.sheet_app_tol;
/// a point nearer than this to a segment lies on it, segments nearer than this run along
/// each other (mm); larger than TOL so that near copies of a line count as the same line
/// everywhere the same way
#[allow(dead_code)] const ON: f64 = cadaster_kernel::numbers::DEFAULT.length.lies_on.sheet_app_on;

/// a polygon minus a set of regions (simple polygons): the closed loops of what is left,
/// counter-clockwise for parts, clockwise for holes
fn subtract(p: &[V2], cuts: &[Vec<V2>]) -> Result<Vec<Vec<V2>>, String> {
    subtract_loops(&[ccw(p)], cuts)
}

/// as `subtract`, for a region given by loops: parts counter-clockwise, holes clockwise
fn subtract_loops(loops_in: &[Vec<V2>], cuts: &[Vec<V2>]) -> Result<Vec<Vec<V2>>, String> {
    let all: Vec<V2> = loops_in.iter().flatten().copied().collect();
    let bb = |q: &[V2]| q.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |m, x| [m[0].min(x[0]), m[1].min(x[1]), m[2].max(x[0]), m[3].max(x[1])]);
    let pb = bb(&all);
    // only what lies near the polygon matters: clip every region to its box (grown by 1)
    let (x0, y0, x1, y1) = (pb[0] - 1.0, pb[1] - 1.0, pb[2] + 1.0, pb[3] + 1.0);
    let mut cuts: Vec<Vec<V2>> = cuts
        .iter()
        .filter(|c| c.len() >= 3 && area(c).abs() > num!(area.zero.sheet_app_subtract_loops))
        .map(|c| {
            let c = ccw(c);
            let c = clip_half(&c, [1.0, 0.0], x1);
            let c = clip_half(&c, [-1.0, 0.0], -x0);
            let c = clip_half(&c, [0.0, 1.0], y1);
            clip_half(&c, [0.0, -1.0], -y0)
        })
        .filter(|c| c.len() >= 3 && area(c) > num!(area.zero.sheet_app_subtract_loops))
        .collect();
    // a region that lies inside another one adds nothing (regions are convex up to rounding)
    let within = |a: &[V2], b: &[V2]| {
        let n = b.len();
        a.iter().all(|x| (0..n).all(|i| cross2(sub2(b[(i + 1) % n], b[i]), sub2(*x, b[i])) >= -num!(length.lies_on.sheet_app) * dist2(b[(i + 1) % n], b[i])))
    };
    let mut k = 0;
    while k < cuts.len() {
        if (0..cuts.len()).any(|j| j != k && within(&cuts[k], &cuts[j]) && !(j > k && within(&cuts[j], &cuts[k]))) {
            cuts.remove(k);
        } else {
            k += 1;
        }
    }
    if cuts.is_empty() {
        return Ok(loops_in.to_vec());
    }
    // all edges: owner 0 is the polygon, k + 1 the region k
    let mut segs: Vec<(V2, V2, usize)> = vec![];
    for q in loops_in {
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + 1) % q.len()]);
            if dist2(a, b) > num!(square.zero.sheet_app) {
                segs.push((a, b, 0));
            }
        }
    }
    for (k, q) in cuts.iter().enumerate() {
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + 1) % q.len()]);
            if dist2(a, b) > num!(square.zero.sheet_app) {
                segs.push((a, b, k + 1));
            }
        }
    }
    let mut splits: Vec<Vec<(f64, V2)>> = segs.iter().map(|s| vec![(0.0, s.0), (1.0, s.1)]).collect();
    let param = |s: &(V2, V2, usize), x: V2| {
        let d = sub2(s.1, s.0);
        dot2(sub2(x, s.0), d) / dot2(d, d)
    };
    for i in 0..segs.len() {
        for j in i + 1..segs.len() {
            if segs[i].2 == segs[j].2 {
                continue;
            }
            let (a, b, c, d) = (segs[i].0, segs[i].1, segs[j].0, segs[j].1);
            if a[0].max(b[0]) < c[0].min(d[0]) - num!(length.margin.sheet_app_subtract_loops) || c[0].max(d[0]) < a[0].min(b[0]) - num!(length.margin.sheet_app_subtract_loops) || a[1].max(b[1]) < c[1].min(d[1]) - num!(length.margin.sheet_app_subtract_loops) || c[1].max(d[1]) < a[1].min(b[1]) - num!(length.margin.sheet_app_subtract_loops) {
                continue;
            }
            let (r, s) = (sub2(b, a), sub2(d, c));
            let (rl, sl) = (len2(r), len2(s));
            let den = cross2(r, s);
            let snap = |x: V2| -> V2 {
                for e in [a, b, c, d] {
                    if dist2(x, e) < num!(length.same_point.sheet_app_tol) {
                        return e;
                    }
                }
                x
            };
            if den.abs() > num!(angle.parallel.solids) * rl * sl {
                let t = cross2(sub2(c, a), s) / den;
                let u = cross2(sub2(c, a), r) / den;
                let (tt, tu) = (num!(length.same_point.sheet_app_tol) / rl, num!(length.same_point.sheet_app_tol) / sl);
                if t < -tt || t > 1.0 + tt || u < -tu || u > 1.0 + tu {
                    continue;
                }
                let x = snap(add2(a, mul2(r, t.clamp(0.0, 1.0))));
                splits[i].push((param(&segs[i], x), x));
                splits[j].push((param(&segs[j], x), x));
            } else if cross2(sub2(c, a), r).abs() / rl < num!(length.lies_on.sheet_app_on) && cross2(sub2(d, a), r).abs() / rl < num!(length.lies_on.sheet_app_on) {
                // on one line: each takes the ends of the other that lie inside it
                for x in [c, d] {
                    let k = param(&segs[i], x);
                    if k > 0.0 && k < 1.0 {
                        splits[i].push((k, x));
                    }
                }
                for x in [a, b] {
                    let k = param(&segs[j], x);
                    if k > 0.0 && k < 1.0 {
                        splits[j].push((k, x));
                    }
                }
            }
        }
    }
    // one table of points (hashed on a grid of 1e-6, points closer than TOL are one)
    type Grid = std::collections::HashMap<(i64, i64), Vec<usize>>;
    let mut pool: Vec<V2> = vec![];
    let mut grid: Grid = Grid::new();
    fn id(pool: &mut Vec<V2>, grid: &mut Grid, x: V2) -> usize {
        let (cx, cy) = ((x[0] * num!(samples.grid.sheet_app_id)).floor() as i64, (x[1] * num!(samples.grid.sheet_app_id)).floor() as i64);
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(v) = grid.get(&(cx + dx, cy + dy)) {
                    for &i in v {
                        if dist2(pool[i], x) < num!(length.same_point.sheet_app_tol) {
                            return i;
                        }
                    }
                }
            }
        }
        pool.push(x);
        grid.entry((cx, cy)).or_default().push(pool.len() - 1);
        pool.len() - 1
    }
    for sp in splits.iter() {
        for x in sp {
            id(&mut pool, &mut grid, x.1);
        }
    }
    // every point of the table that lies on a segment splits it (so that no edge passes a
    // point that the edges on the other side end at)
    let pts = pool.clone();
    for (k, sg) in segs.iter().enumerate() {
        let (a, b) = (sg.0, sg.1);
        let (lx, hx, ly, hy) = (a[0].min(b[0]) - num!(length.lies_on.sheet_app_on), a[0].max(b[0]) + num!(length.lies_on.sheet_app_on), a[1].min(b[1]) - num!(length.lies_on.sheet_app_on), a[1].max(b[1]) + num!(length.lies_on.sheet_app_on));
        for x in &pts {
            if x[0] < lx || x[0] > hx || x[1] < ly || x[1] > hy {
                continue;
            }
            let t = param(sg, *x);
            if t > 0.0 && t < 1.0 && dist2(*x, add2(a, mul2(sub2(b, a), t))) < num!(length.lies_on.sheet_app_on) {
                splits[k].push((t, *x));
            }
        }
    }
    let mut pieces: Vec<(usize, usize, usize)> = vec![];
    for (k, sp) in splits.iter_mut().enumerate() {
        sp.sort_by(|x, y| x.0.total_cmp(&y.0));
        let ids: Vec<usize> = sp.iter().map(|x| id(&mut pool, &mut grid, x.1)).collect();
        for w in ids.windows(2) {
            if w[0] != w[1] {
                pieces.push((w[0], w[1], segs[k].2));
            }
        }
    }
    // where does a piece of edge lie against a region (given by its own pieces, as split
    // and snapped, so that all tests see the same border): its middle point decides; a
    // middle point on the border of the region (a piece that runs along a side of it) is
    // decided by the direction: does the region lie on the same side as the region the
    // piece belongs to (both counter-clockwise, their insides on the left)
    #[derive(PartialEq)]
    enum At {
        In,
        Out,
        Same,
        Opposite,
    }
    let owners = cuts.len() + 1;
    let mut border: Vec<Vec<(V2, V2)>> = vec![vec![]; owners];
    for (u, v, o) in &pieces {
        border[*o].push((pool[*u], pool[*v]));
    }
    let inside_b = |x: V2, segs: &[(V2, V2)]| {
        let mut c = false;
        for (a, b) in segs {
            if (a[1] > x[1]) != (b[1] > x[1]) {
                let s = a[0] + (x[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                if x[0] < s {
                    c = !c;
                }
            }
        }
        c
    };
    let at = |m: V2, dir: V2, segs: &[(V2, V2)]| -> At {
        // a side of the region along the piece (parallel, nearer than ON) decides first
        let mut along: Option<(f64, f64)> = None;
        let mut near = false;
        for (a, b) in segs {
            let d = dist2(m, near_on_seg(m, *a, *b));
            if d > num!(length.lies_on.sheet_app_on) {
                continue;
            }
            near = true;
            let e = sub2(*b, *a);
            let el = len2(e);
            if el > 0.0 && (cross2(dir, e) / el).abs() < num!(angle.parallel.solids_turned) && along.is_none_or(|x| d < x.0) {
                along = Some((d, dot2(dir, e)));
            }
        }
        if let Some((_, s)) = along {
            return if s > 0.0 { At::Same } else { At::Opposite };
        }
        let x = if near { add2(m, mul2([-dir[1], dir[0]], num!(march.nudge.sheet_app_subtract_loops) * num!(length.lies_on.sheet_app_tol))) } else { m };
        if inside_b(x, segs) { At::In } else { At::Out }
    };
    let mut kept: Vec<(usize, usize)> = vec![];
    for (u, v, owner) in pieces {
        let (a, b) = (pool[u], pool[v]);
        let d = sub2(b, a);
        let l = len2(d);
        let m = mul2(add2(a, b), 0.5);
        let dir = [d[0] / l, d[1] / l];
        if owner == 0 {
            // a piece of the polygon stays if no region takes the inside next to it
            if !(1..owners).any(|k| matches!(at(m, dir, &border[k]), At::In | At::Same)) {
                kept.push((u, v));
            }
        } else {
            // a piece of the border of a region becomes border of what is left when it lies
            // inside the polygon and no other region takes its outer side. Where it runs
            // along the border of the polygon, the polygon's own edge is that border; where
            // it runs along the border of another region on the same side, only the region
            // with the lower number gives the border (so it is never there twice)
            let in_p = at(m, dir, &border[0]) == At::In;
            if in_p && (1..owners).all(|k| k == owner || { let w = at(m, dir, &border[k]); w == At::Out || (w == At::Same && k > owner) }) {
                kept.push((v, u));
            }
        }
    }
    kept.sort();
    kept.dedup();
    // edges that run both ways cancel
    let both: Vec<(usize, usize)> = kept.iter().filter(|e| kept.binary_search(&(e.1, e.0)).is_ok()).copied().collect();
    kept.retain(|e| !both.contains(e));
    // chain into loops; at a point with several ways on take the one that turns most left
    let mut used = vec![false; kept.len()];
    let mut loops = vec![];
    for s in 0..kept.len() {
        if used[s] {
            continue;
        }
        let start = kept[s].0;
        let mut cur = s;
        let mut pts = vec![];
        let mut steps = 0;
        loop {
            used[cur] = true;
            pts.push(pool[kept[cur].0]);
            let v = kept[cur].1;
            if v == start {
                break;
            }
            let din = sub2(pool[v], pool[kept[cur].0]);
            let mut best: Option<(f64, usize)> = None;
            for (k, e) in kept.iter().enumerate() {
                if !used[k] && e.0 == v {
                    let dout = sub2(pool[e.1], pool[v]);
                    let ang = cross2(din, dout).atan2(dot2(din, dout));
                    if best.is_none_or(|b| ang > b.0) {
                        best = Some((ang, k));
                    }
                }
            }
            let Some((_, k)) = best else {
                return Err(String::from("the outline after the cut could not be closed (a rounding problem); try a slightly different gap"));
            };
            cur = k;
            steps += 1;
            if steps > kept.len() + 2 {
                return Err(String::from("the outline after the cut could not be closed (a rounding problem); try a slightly different gap"));
            }
        }
        if pts.len() >= 3 {
            loops.push(pts);
        }
    }
    Ok(loops)
}

/// remove points closer than 1e-7 to their neighbour and points on a straight line between
/// their neighbours, but keep the points the polygon had before (`keep`)
fn clean(p: &[V2], keep: &[V2]) -> Vec<V2> {
    let orig = |x: V2| keep.iter().any(|q| dist2(*q, x) < num!(square.zero.sheet_app));
    let mut q = p.to_vec();
    let mut changed = true;
    while changed && q.len() > 3 {
        changed = false;
        let n = q.len();
        for i in 0..n {
            let (a, b, c) = (q[(i + n - 1) % n], q[i], q[(i + 1) % n]);
            if dist2(b, c) < num!(square.zero.sheet_app_clean) {
                // drop the one that is new
                let k = if orig(b) && !orig(c) { (i + 1) % n } else { i };
                q.remove(k);
                changed = true;
                break;
            }
            let l = dist2(a, c);
            let off = if l > 0.0 { cross2(sub2(b, a), sub2(c, a)).abs() / l } else { 0.0 };
            let spike = off < num!(length.lies_on.sheet_app) && dot2(sub2(b, a), sub2(c, b)) < 0.0;
            if spike || (off < num!(length.lies_on.sheet_app) && !orig(b)) {
                q.remove(i);
                changed = true;
                break;
            }
        }
    }
    q
}

// ---------------------------------------------------------------- changing the tree
/// the stretches of a polygon on the line w = 0 between `lo` and `hi`
fn joint_stretches(p: &[V2], lo: f64, hi: f64) -> Vec<(f64, f64)> {
    let n = p.len();
    let mut out: Vec<(f64, f64)> = vec![];
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        if a[1].abs() < num!(length.lies_on.sheet_app) && b[1].abs() < num!(length.lies_on.sheet_app) {
            let (s0, s1) = (a[0].min(b[0]).max(lo), a[0].max(b[0]).min(hi));
            if s1 - s0 > num!(length.zero_edge.solids) {
                out.push((s0, s1));
            }
        }
    }
    // stretches that touch are one
    out.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut merged: Vec<(f64, f64)> = vec![];
    for s in out {
        match merged.last_mut() {
            Some(m) if s.0 <= m.1 + num!(length.zero_edge.solids) => m.1 = m.1.max(s.1),
            _ => merged.push(s),
        }
    }
    merged
}

/// from the loops left after a cut: the new outline of a piece, its new joint, and the
/// children moved along. `old` is the outline before, `joint` its joint (for a flange).
fn rebuild(old: &[V2], loops: Vec<Vec<V2>>, joint: Option<(f64, f64)>, children: &mut [Flange], path: &[usize], notes: &mut Vec<String>) -> Result<(Vec<V2>, Option<(f64, f64)>), String> {
    let who = name(path);
    let parts: Vec<&Vec<V2>> = loops.iter().filter(|l| area(l) > num!(area.zero.sheet_app_rebuild)).collect();
    let holes: Vec<&Vec<V2>> = loops.iter().filter(|l| area(l) < -num!(area.zero.sheet_app_rebuild)).collect();
    if parts.is_empty() {
        return Err(format!("nothing would be left of {who}; cut the other piece instead"));
    }
    let pick = match joint {
        Some((lo, hi)) => {
            let len = |l: &Vec<V2>| joint_stretches(l, lo, hi).iter().map(|s| s.1 - s.0).sum::<f64>();
            let k = (0..parts.len()).max_by(|&i, &j| len(parts[i]).total_cmp(&len(parts[j]))).unwrap_or(0);
            if len(parts[k]) <= num!(length.zero_edge.solids) {
                return Err(format!("the cut would take away the whole joint of {who} (the side where it is bent from its parent); cut the other piece instead"));
            }
            k
        }
        None => (0..parts.len()).max_by(|&i, &j| area(parts[i]).total_cmp(&area(parts[j]))).unwrap_or(0),
    };
    let chosen = parts[pick].clone();
    if holes.iter().any(|h| inside(h[0], &chosen)) {
        return Err(format!("{who} would need a window (a hole inside the piece), but outlines have no holes; cut the other piece instead"));
    }
    for (k, p) in parts.iter().enumerate() {
        if k != pick {
            notes.push(format!("{who}: a part of {:.2} mm2 is no longer joined to the rest and falls away", area(p)));
        }
    }
    let mut q = clean(&chosen, old);
    if (area(&q) > 0.0) != (area(old) > 0.0) {
        q.reverse();
    }
    if q.len() < 3 || area(&q).abs() < num!(area.zero.sheet_app) {
        return Err(format!("nothing would be left of {who}; cut the other piece instead"));
    }
    let mut new_joint = None;
    if let Some((lo, hi)) = joint {
        let st = joint_stretches(&q, lo, hi);
        if st.len() != 1 {
            return Err(format!("the cut would split the joint of {who} in two; cut the other piece instead"));
        }
        let (f, t) = st[0];
        // the rules of `folded`: one whole side is the joint, every other point has w > 0
        let on_joint = |x: &V2| x[1].abs() < num!(length.lies_on.sheet_app) && x[0] >= f - num!(length.lies_on.sheet_app) && x[0] <= t + num!(length.lies_on.sheet_app);
        let n_on = q.iter().filter(|x| on_joint(x)).count();
        if n_on != 2 || q.iter().any(|x| !on_joint(x) && x[1] <= num!(length.lies_on.model_turn_round)) {
            return Err(format!("after the cut {who} would touch its bend line outside its joint; cut the other piece instead"));
        }
        for x in q.iter_mut() {
            if on_joint(x) {
                x[1] = 0.0;
            }
        }
        if f > lo + num!(param.range_end.solids) || t < hi - num!(param.range_end.solids) {
            notes.push(format!("{who}: its bend is shorter now, it runs from {f:.3} to {t:.3} (was {lo:.3} to {hi:.3})"));
        }
        new_joint = Some((f, t));
    }
    remap_children(old, &q, children, path, notes)?;
    Ok((q, new_joint))
}

/// after the outline of a piece changed from `old` to `new`: find for every child the side
/// that still carries its bend, shorten the child where its side got shorter (only where the
/// cut stands square to the side), and count its s from the new first point of the side
fn remap_children(old: &[V2], new: &[V2], children: &mut [Flange], path: &[usize], notes: &mut Vec<String>) -> Result<(), String> {
    let n = old.len();
    let m = new.len();
    for (ci, c) in children.iter_mut().enumerate() {
        let mut cpath = path.to_vec();
        cpath.push(ci);
        let who = name(&cpath);
        if c.side >= n {
            return Err(format!("{who} grows from a side that its parent does not have"));
        }
        let (a, b) = (old[c.side], old[(c.side + 1) % n]);
        let l = dist2(a, b);
        let e = mul2(sub2(b, a), 1.0 / l);
        let off_line = |x: V2| cross2(e, sub2(x, a)).abs();
        let mut found = vec![];
        for i in 0..m {
            let (p, q) = (new[i], new[(i + 1) % m]);
            if off_line(p) < num!(length.lies_on.model_turn_round) && off_line(q) < num!(length.lies_on.model_turn_round) && dot2(sub2(q, p), e) > 0.0 {
                let (s0, s1) = (dot2(sub2(p, a), e), dot2(sub2(q, a), e));
                let (lo, hi) = (s0.max(c.from), s1.min(c.to));
                if hi - lo > num!(length.zero_edge.solids) {
                    found.push((i, s0, s1, lo, hi));
                }
            }
        }
        if found.is_empty() {
            return Err(format!("the cut would take away the whole bend of {who} that grows from {}; cut the other piece instead, or remove {who}", name(path)));
        }
        if found.len() > 1 {
            return Err(format!("the cut would split the bend of {who} in two; cut the other piece instead"));
        }
        let (i, s0, _, lo, hi) = found[0];
        let square = |p: V2, q: V2| {
            let d = sub2(q, p);
            dot2(d, e).abs() / len2(d) < num!(angle.square.round_edge_seg)
        };
        let cut_lo = lo > c.from + num!(param.range_end.solids);
        let cut_hi = hi < c.to - num!(param.range_end.solids);
        if cut_lo && !square(new[(i + m - 1) % m], new[i]) || cut_hi && !square(new[(i + 1) % m], new[(i + 2) % m]) {
            return Err(format!("the cut would run across the bend of {who} at a slant (a bend can only end square); cut the other piece instead, or move {who} away from the cut"));
        }
        if cut_lo || cut_hi {
            // the cut goes on square through the bend into the child
            let big = 1e7;
            let mut rects = vec![];
            if cut_lo {
                rects.push(vec![[-big, -1.0], [lo, -1.0], [lo, big], [-big, big]]);
            }
            if cut_hi {
                rects.push(vec![[hi, -1.0], [big, -1.0], [big, big], [hi, big]]);
            }
            let loops = subtract(&c.outline, &rects)?;
            let old_child = c.outline.clone();
            let (q, j) = rebuild(&old_child, loops, Some((c.from, c.to)), &mut c.flanges, &cpath, notes)?;
            c.outline = q;
            if let Some((f, t)) = j {
                c.from = f;
                c.to = t;
            }
            notes.push(format!("{who} follows the cut of {}: its bend now runs from {lo:.3} to {hi:.3}", name(path)));
        }
        // count s from the new first point of the side
        if s0.abs() > 0.0 {
            for x in c.outline.iter_mut() {
                x[0] -= s0;
            }
            c.from -= s0;
            c.to -= s0;
        }
        c.side = i;
    }
    Ok(())
}

/// cut the regions (polygons in space, lying in the plane h = 0 of the piece) out of the
/// piece at `path`; true when something changed
fn apply(base: &mut Vec<V2>, flanges: &mut [Flange], t: f64, path: &[usize], regions: &[Vec<V3>], notes: &mut Vec<String>) -> Result<bool, String> {
    let p = locate(base, t, flanges, path)?;
    let cuts: Vec<Vec<V2>> = regions.iter().map(|r| r.iter().map(|q| p.frame.local(*q)).collect()).collect();
    let loops = match subtract(&p.poly, &cuts) {
        Ok(l) => l,
        Err(_) => {
            // one region after the other, the outline cleaned between the steps: only two
            // outlines meet in each step
            let mut state = vec![ccw(&p.poly)];
            for c in &cuts {
                let next = subtract_loops(&state, std::slice::from_ref(c))?;
                state = next.iter().map(|l| clean(l, &p.poly)).filter(|l| l.len() >= 3 && area(l).abs() > num!(area.zero.sheet_app_rebuild)).collect();
            }
            state
        }
    };
    let before = area(&p.poly).abs();
    let left: f64 = loops.iter().map(|l| area(l)).sum();
    if loops.len() == 1 && (left - before).abs() < num!(area.zero.sheet_app) {
        return Ok(false);
    }
    let mut children = match get_mut(flanges, path) {
        Some(f) => std::mem::take(&mut f.flanges),
        None if path.is_empty() => std::mem::take(&mut flanges.to_vec()),
        None => return Err(format!("there is no {}", name(path))),
    };
    let (q, j) = rebuild(&p.poly, loops, p.joint, &mut children, path, notes)?;
    let gone = before - area(&q).abs();
    notes.push(format!("{}: {:.3} mm2 cut away", name(path), gone));
    if path.is_empty() {
        *base = q;
        for (k, c) in children.into_iter().enumerate() {
            flanges[k] = c;
        }
    } else if let Some(f) = get_mut(flanges, path) {
        f.outline = q;
        if let Some((a, b)) = j {
            f.from = a;
            f.to = b;
        }
        f.flanges = children;
    }
    Ok(true)
}

/// the regions to cut from piece `a` so that it keeps g from the convex parts `parts`
/// (polygons in space) and the largest excess of their straight cuts
fn regions_against(a: &Piece, t: f64, parts: &[Prism], g: f64, keep: Option<(V2, f64)>) -> (Vec<Vec<V3>>, f64) {
    let mut out = vec![];
    let mut excess = 0.0f64;
    for pr in parts {
        if let Some((d, ex)) = near_region(&a.frame, t, pr, g) {
            let d = match keep {
                // only on the far side of the cut line: a . x <= c is cut
                Some((n, c)) => clip_half(&d, n, c),
                None => d,
            };
            if d.len() >= 3 {
                excess = excess.max(ex);
                out.push(d.iter().map(|x| a.frame.at(*x, 0.0)).collect());
            }
        }
    }
    (out, excess)
}

/// the bend of flange f (on its parent piece of frame `pf` and outline `pp`) as convex
/// slices of at most 5 degrees that hold it (inner chord, outer tangent lines)
fn bend_prisms(pf: &Frame, pp: &[V2], f: &Flange, t: f64) -> Vec<Prism> {
    let n = pp.len();
    if f.side >= n || !(f.to > f.from) || !(f.angle.abs() < 180.0) {
        return vec![];
    }
    let (a2, b2) = (pp[f.side], pp[(f.side + 1) % n]);
    let l = dist2(a2, b2);
    if !(l > num!(length.zero_edge.solids_way)) {
        return vec![];
    }
    let e2 = mul2(sub2(b2, a2), 1.0 / l);
    let o2 = if area(pp) > 0.0 { [e2[1], -e2[0]] } else { [-e2[1], e2[0]] };
    let e = add(mul(pf.x, e2[0]), mul(pf.y, e2[1]));
    let o = add(mul(pf.x, o2[0]), mul(pf.y, o2[1]));
    let a = pf.at(a2, 0.0);
    let (axis, u0) = if f.angle > 0.0 { (add(a, mul(pf.n, t + f.radius)), mul(pf.n, -1.0)) } else { (sub(a, mul(pf.n, f.radius)), pf.n) };
    let total = f.angle.abs().to_radians();
    let k = (total / 5f64.to_radians()).ceil().max(num!(mesh.segments.sheet_app_bend_prisms)) as usize;
    let (ri, ro) = (f.radius, f.radius + t);
    let frame = Frame { o: add(axis, mul(e, f.from)), x: u0, y: o, n: e };
    (0..k)
        .map(|i| {
            let (th0, th1) = (total * i as f64 / k as f64, total * (i + 1) as f64 / k as f64);
            let pt = |th: f64, rho: f64| [rho * th.cos(), rho * th.sin()];
            let mid = 0.5 * (th0 + th1);
            let q = vec![pt(th0, ri), pt(th0, ro), pt(mid, ro / (0.5 * (th1 - th0)).cos()), pt(th1, ro), pt(th1, ri)];
            Prism::new(ccw(&q), frame, f.to - f.from)
        })
        .collect()
}

/// the bends that touch piece `path`: its own (from its parent) and those of its children,
/// each with the name of the flange it belongs to
fn bends_at(base: &[V2], t: f64, flanges: &[Flange], path: &[usize]) -> Result<Vec<(String, Vec<Prism>)>, String> {
    let me = locate(base, t, flanges, path)?;
    let mut out = vec![];
    if let Some((last, up)) = path.split_last() {
        let parent = locate(base, t, flanges, up)?;
        let list: &[Flange] = if up.is_empty() { flanges } else { get_ref(flanges, up).map(|f| &f.flanges[..]).unwrap_or(&[]) };
        if let Some(f) = list.get(*last) {
            out.push((name(path), bend_prisms(&parent.frame, &parent.poly, f, t)));
        }
    }
    let children = if path.is_empty() { flanges } else { get_ref(flanges, path).map(|f| &f.flanges[..]).unwrap_or(&[]) };
    for (i, c) in children.iter().enumerate() {
        let mut cp = path.to_vec();
        cp.push(i);
        out.push((name(&cp), bend_prisms(&me.frame, &me.poly, c, t)));
    }
    Ok(out)
}

fn get_ref<'a>(list: &'a [Flange], path: &[usize]) -> Option<&'a Flange> {
    let (first, rest) = path.split_first()?;
    let f = list.get(*first)?;
    if rest.is_empty() { Some(f) } else { get_ref(&f.flanges, rest) }
}

/// bends cannot be cut: refuse when a bend at one of the two pieces still runs into the
/// other piece or into a bend at it (`folded` would refuse the body)
fn bends_clear(base: &[V2], t: f64, flanges: &[Flange], first: &[usize], second: &[usize]) -> Result<(), String> {
    let (a, b) = (locate(base, t, flanges, first)?, locate(base, t, flanges, second)?);
    let (ba, bb) = (bends_at(base, t, flanges, first)?, bends_at(base, t, flanges, second)?);
    let hits = |xs: &[Prism], ys: &[Prism]| xs.iter().any(|x| ys.iter().any(|y| norm(sub(x.centre, y.centre)) - x.radius - y.radius < num!(length.contact.sheet_app) && prism_prism(x, y).0 < num!(length.contact.sheet_app)));
    for (bends, other) in [(&ba, &b), (&bb, &a)] {
        let flat = prisms(other, t);
        for (who, sl) in bends.iter() {
            if hits(sl, &flat) {
                return Err(format!("the bend of {who} runs into {} (or nearly touches it); a bend cannot be cut: make that bend shorter (its from / to) or move {} away", name(&other.path), name(&other.path)));
            }
        }
    }
    for (wa, sa) in ba.iter() {
        for (wb, sb) in bb.iter() {
            if wa != wb && hits(sa, sb) {
                return Err(format!("the bend of {wa} runs into the bend of {wb}; a bend cannot be cut: make one of them shorter (its from / to)"));
            }
        }
    }
    Ok(())
}

/// a point of the piece that must stay: the middle of the joint, for the plate its centre
fn anchor(p: &Piece) -> V2 {
    match p.joint {
        Some((f, t)) => [0.5 * (f + t), 0.0],
        None => centroid(&p.poly),
    }
}

/// the convex parts of a piece, only what lies where a . x <= c (in its own coordinates)
fn parts_where(p: &Piece, t: f64, half: Option<(V2, f64)>) -> Vec<Prism> {
    let q = if p.poly.len() > 8 { fill_notches(&p.poly, num!(march.step.sheet_app_fill)) } else { p.poly.clone() };
    convex_parts(&q)
        .into_iter()
        .filter_map(|q| {
            let q = match half {
                Some((n, c)) => clip_half(&q, n, c),
                None => q,
            };
            if q.len() >= 3 { Some(Prism::new(ccw(&q), p.frame, t)) } else { None }
        })
        .collect()
}

/// a half-plane given in space (points with nrm . (x - p0) <= c) in the coordinates of a piece
fn half_in(fr: &Frame, nrm: V3, p0: V3, c: f64) -> (V2, f64) {
    let a = [dot(nrm, fr.x), dot(nrm, fr.y)];
    (a, c - dot(nrm, sub(fr.o, p0)))
}

// distance of two convex polygons in the plane; 0 when they meet (as in flange.rs)
fn apart(a: &[V2], b: &[V2]) -> f64 {
    let split = |p: &[V2], q: &[V2]| {
        (0..p.len()).any(|i| {
            let (u, v) = (p[i], p[(i + 1) % p.len()]);
            let n = [v[1] - u[1], u[0] - v[0]];
            let side = |x: &V2| (x[0] - u[0]) * n[0] + (x[1] - u[1]) * n[1];
            let own = p.iter().map(side).fold(0.0f64, |m, x| if x.abs() > m.abs() { x } else { m });
            q.iter().all(|x| side(x) * own < 0.0 || own == 0.0 && side(x) != 0.0)
        })
    };
    if !split(a, b) && !split(b, a) {
        return 0.0;
    }
    let mut best = f64::MAX;
    for (p, q) in [(a, b), (b, a)] {
        for x in p {
            for i in 0..q.len() {
                best = best.min(dist2(*x, near_on_seg(*x, q[i], q[(i + 1) % q.len()])));
            }
        }
    }
    best
}

/// a half-plane of the plane of a piece, given in space: the points x with
/// n . (x - p) <= c are cut away
type Half = (V3, V3, f64);

fn half_local(fr: &Frame, h: &Half) -> (V2, f64) {
    half_in(fr, h.0, h.1, h.2)
}

/// Both: the cut line of each piece (what lies on its far side may be cut), and a few words
/// on how it was found
fn both_lines(a: &Piece, b: &Piece, t: f64, g: f64) -> Result<(Half, Half, String), String> {
    let (fa, fb) = (a.frame, b.frame);
    let axis = cross(fa.n, fb.n);
    let (ha, hb);
    let how;
    if norm(axis) < num!(guard.direction.boolean) {
        // parallel planes: Both only when they are one plane (the same slab)
        let h0 = dot(sub(fb.o, fa.o), fa.n);
        let h1 = h0 + t * dot(fb.n, fa.n);
        let (lo, hi) = (h0.min(h1), h0.max(h1));
        if lo.abs() > num!(length.lies_on.model) || (hi - t).abs() > num!(length.lies_on.model) {
            return Err(format!(
                "{} and {} lie in parallel planes that are not the same plane: they cannot both be cut back from a common line; choose First (cut {}) or Second (cut {})",
                name(&a.path), name(&b.path), name(&a.path), name(&b.path)
            ));
        }
        // the line in the coordinates of a
        let pb: Vec<V2> = b.poly.iter().map(|y| fa.local(fb.at(*y, 0.0))).collect();
        let pa = &a.poly;
        let mut cross_pts: Vec<V2> = vec![];
        for i in 0..pa.len() {
            for j in 0..pb.len() {
                let (p, q, r, s) = (pa[i], pa[(i + 1) % pa.len()], pb[j], pb[(j + 1) % pb.len()]);
                let (d1, d2) = (sub2(q, p), sub2(s, r));
                let den = cross2(d1, d2);
                if den.abs() < num!(angle.parallel.step) {
                    continue;
                }
                let u = cross2(sub2(r, p), d2) / den;
                let v = cross2(sub2(r, p), d1) / den;
                if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                    cross_pts.push(add2(p, mul2(d1, u)));
                }
            }
        }
        let mut far = (0.0, [0.0; 2], [0.0; 2]);
        for i in 0..cross_pts.len() {
            for j in i + 1..cross_pts.len() {
                let d = dist2(cross_pts[i], cross_pts[j]);
                if d > far.0 {
                    far = (d, cross_pts[i], cross_pts[j]);
                }
            }
        }
        let (ra, rb) = (anchor(a), fa.local(fb.at(anchor(b), 0.0)));
        let (m0, mut nm);
        if far.0 > num!(length.contact.sheet_app) {
            m0 = mul2(add2(far.1, far.2), 0.5);
            let d = mul2(sub2(far.2, far.1), 1.0 / far.0);
            nm = [-d[1], d[0]];
            how = String::from("along the line through the two points where their outlines cross");
        } else {
            if inside(pa[0], &pb) || inside(pb[0], pa) {
                return Err(format!("{} and {} lie one inside the other: Both cannot split them; choose First or Second", name(&a.path), name(&b.path)));
            }
            // the shortest way between the outlines
            let mut best = (f64::MAX, [0.0; 2], [0.0; 2]);
            for (p, q, flip) in [(pa.as_slice(), pb.as_slice(), false), (pb.as_slice(), pa.as_slice(), true)] {
                for x in p {
                    for i in 0..q.len() {
                        let y = near_on_seg(*x, q[i], q[(i + 1) % q.len()]);
                        let d = dist2(*x, y);
                        if d < best.0 {
                            best = if flip { (d, y, *x) } else { (d, *x, y) };
                        }
                    }
                }
            }
            if best.0 < num!(length.contact.sheet_app_both_lines) {
                return Err(format!("{} and {} touch in a point: Both cannot find a line between them; choose First or Second", name(&a.path), name(&b.path)));
            }
            m0 = mul2(add2(best.1, best.2), 0.5);
            nm = mul2(sub2(best.1, best.2), 1.0 / best.0);
            how = String::from("square to the shortest way between them, in its middle");
        }
        let (sa, sb) = (dot2(nm, sub2(ra, m0)), dot2(nm, sub2(rb, m0)));
        if sa * sb >= 0.0 {
            return Err(format!("{} and {} keep their joints on the same side of any line through their overlap: Both is not possible; choose First or Second", name(&a.path), name(&b.path)));
        }
        if sa < 0.0 {
            nm = mul2(nm, -1.0);
        }
        // in space: a keeps nm . (x - m0) >= g/2, b keeps <= -g/2
        let n3 = add(mul(fa.x, nm[0]), mul(fa.y, nm[1]));
        let p0 = fa.at(m0, 0.0);
        ha = (n3, p0, 0.5 * g); // cut from a: n3 . (x - p0) <= g/2
        hb = (mul(n3, -1.0), p0, 0.5 * g); // cut from b
    } else {
        // planes that meet: the line where the upper faces meet, as in flange.rs
        let v = unit(axis);
        let (ua, ub) = (fa.at([0.0, 0.0], t), fb.at([0.0, 0.0], t));
        let (refa, refb) = (fa.at(anchor(a), t), fb.at(anchor(b), t));
        let mid = mul(add(refa, refb), 0.5);
        let (da, db, dc) = (dot(fa.n, ua), dot(fb.n, ub), dot(v, mid));
        let det = dot(fa.n, cross(fb.n, v));
        let x0 = mul(add(add(mul(cross(fb.n, v), da), mul(cross(v, fa.n), db)), mul(cross(fa.n, fb.n), dc)), 1.0 / det);
        // the ways into each piece, square to the line, towards what it keeps
        let way = |f: &Frame, r: V3, p: &Piece| -> Result<V3, String> {
            let mut w = unit(cross(f.n, v));
            let mut s = dot(sub(r, x0), w);
            if s.abs() < num!(angle.parallel.model) {
                s = dot(sub(f.at(centroid(&p.poly), t), x0), w);
            }
            if s.abs() < num!(angle.parallel.model) {
                return Err(format!("{} lies across the line where the two pieces meet: Both cannot tell which side it keeps; choose First or Second", name(&p.path)));
            }
            if s < 0.0 {
                w = mul(w, -1.0);
            }
            Ok(w)
        };
        let (pa, pb) = (way(&fa, refa, a)?, way(&fb, refb, b)?);
        // seen along the line each piece is a strip that ends square; how far must the
        // ends stand back from the line so that the strips are g apart
        let size = [a, b]
            .iter()
            .flat_map(|p| p.poly.iter().map(move |q| norm(sub(p.frame.at(*q, 0.0), x0))))
            .fold(0.0, f64::max);
        let (b1, b2) = (pa, cross(v, pa));
        let flat = |x: V3| [dot(x, b1), dot(x, b2)];
        let strip = |back: f64, into: V3, normal: V3| {
            let far = size + 1000.0 + back;
            [mul(into, back), sub(mul(into, back), mul(normal, t)), sub(mul(into, far), mul(normal, t)), mul(into, far)].map(flat)
        };
        let far_apart = |back: f64| apart(&strip(back, pa, fa.n), &strip(back, pb, fb.n));
        let (mut lo, mut hi) = (0.0, 10.0 * (g + t) + 1.0);
        while far_apart(hi) < g {
            hi *= 2.0;
            if hi > num!(limit.largest_size.sheet_app_both_lines) {
                return Err(format!("{} and {} meet at so small an angle that they cannot be cut back far enough; choose First or Second", name(&a.path), name(&b.path)));
            }
        }
        if far_apart(lo) >= g {
            hi = lo;
        }
        for _ in 0..int!(steps.bisection.sheet_app_both_lines) {
            let mid = 0.5 * (lo + hi);
            if far_apart(mid) < g { lo = mid } else { hi = mid }
        }
        let back = hi;
        // cut from each: (x - x0) . way <= back
        ha = (pa, x0, back);
        hb = (pb, x0, back);
        how = format!("both cut back by {back:.4} mm from the line where their upper faces meet");
    }
    Ok((ha, hb, how))
}

/// every number of the tree must be a number, every flange a possible one: checked first,
/// so that nothing below can run away on junk
fn check_tree(base: &[V2], flanges: &[Flange]) -> Result<(), String> {
    fn finite(p: &[V2]) -> bool {
        p.iter().all(|q| q[0].is_finite() && q[1].is_finite() && q[0].abs() < num!(limit.largest_size.sheet_app_finite) && q[1].abs() < num!(limit.largest_size.sheet_app_finite))
    }
    fn walk(list: &[Flange], path: &mut Vec<usize>) -> Result<(), String> {
        for (i, f) in list.iter().enumerate() {
            path.push(i);
            let who = name(path);
            if !finite(&f.outline) || !(f.from.is_finite() && f.to.is_finite() && f.radius.is_finite() && f.angle.is_finite()) {
                return Err(format!("{who} has a number that is not a number (or is too large)"));
            }
            if f.outline.len() < 3 {
                return Err(format!("{who} has no closed outline"));
            }
            if !(f.angle != 0.0 && f.angle.abs() < 180.0) || !(f.radius > 0.0) || !(f.to > f.from) {
                return Err(format!("{who}: the angle lies between -180 and 180 (not 0), the radius above 0, and `to` above `from`"));
            }
            walk(&f.flanges, path)?;
            path.pop();
        }
        Ok(())
    }
    if base.len() < 3 || !finite(base) {
        return Err(String::from("the plate needs a closed outline of numbers"));
    }
    walk(flanges, &mut vec![])
}

/// the flanges with the outlines of the chosen pieces cut so that the two flat pieces
/// `first` and `second` are `gap` apart. A piece is named by its path: [] is the plate,
/// [i] is flanges[i], [i, j] its flange j, and so on.
///
/// After the cut the smallest distance of the two pieces is at least `gap`. Where a cut face
/// stands against a flat face of the other piece it is exactly `gap` away; where the true
/// border of the region is rounded (around an edge or a corner of the other piece) the cut
/// is made of straight pieces that stand between `gap` and `gap` + ROUND away (the notes
/// give the largest value for every cut).
pub fn trim(base: &[[f64; 2]], t: f64, flanges: &[Flange], first: &[usize], second: &[usize], gap: f64, cut: Cut) -> Result<Trimmed, String> {
    if !(t > 0.0 && t.is_finite()) {
        return Err(String::from("the thickness of the sheet must be a number above 0"));
    }
    if !(gap > 0.0 && gap.is_finite()) {
        return Err(String::from("the gap must be a number above 0"));
    }
    if first == second {
        return Err(String::from("choose two different pieces"));
    }
    check_tree(base, flanges)?;
    let joined = |a: &[usize], b: &[usize]| b.len() == a.len() + 1 && b[..a.len()] == *a;
    if joined(first, second) || joined(second, first) {
        return Err(format!("{} and {} are joined by a bend; they cannot be trimmed against each other", name(first), name(second)));
    }
    let a = locate(base, t, flanges, first)?;
    let b = locate(base, t, flanges, second)?;
    let mut notes = vec![];
    let (d0, _, _) = piece_distance(&a, &b, t);
    if d0 >= gap - num!(length.contact.solids) {
        notes.push(format!("{} and {} are already {:.4} mm apart (gap {gap}): nothing changed", name(first), name(second), d0));
        bends_clear(base, t, flanges, first, second)?;
        return Ok(Trimmed { base: base.to_vec(), flanges: flanges.to_vec(), notes });
    }
    let mut nb = base.to_vec();
    let mut nf = flanges.to_vec();
    match cut {
        Cut::First | Cut::Second => {
            let (x, y) = if cut == Cut::First { (&a, &b) } else { (&b, &a) };
            let (regions, excess) = regions_against(x, t, &cover(y, t), gap, None);
            let excess = if y.poly.len() > 8 { excess + num!(march.step.sheet_app_fill) } else { excess };
            apply(&mut nb, &mut nf, t, &x.path, &regions, &mut notes)?;
            notes.push(format!("{}: cut where it came nearer than {gap} mm to {}; the new cut faces stand between {gap} and {:.6} mm from it", name(&x.path), name(&y.path), gap + excess));
        }
        Cut::Both => {
            // step 1: each piece loses, beyond its cut line, what comes nearer than gap to
            // what the other keeps for sure (its side of its own cut line). Beyond their
            // lines the two may still meet each other; then step 2: each loses, beyond its
            // line, what comes nearer than gap to the other piece as step 1 left it. That
            // is always enough (each piece of step 2 lies inside its piece of step 1) and
            // cuts less than keeping away from the whole other piece (step 3, kept as a
            // last resort).
            let (ha, hb, how) = both_lines(&a, &b, t, gap)?;
            let flip = |h: (V2, f64)| (mul2(h.0, -1.0), -h.1);
            let mut against: (Vec<Prism>, Vec<Prism>) = (parts_where(&b, t, Some(flip(half_local(&b.frame, &hb)))), parts_where(&a, t, Some(flip(half_local(&a.frame, &ha)))));
            let mut done = false;
            for step in 1..=int!(steps.retries.sheet_app_triangulate) {
                let (ra, ea) = regions_against(&a, t, &against.0, gap, Some(half_local(&a.frame, &ha)));
                let (rb, eb) = regions_against(&b, t, &against.1, gap, Some(half_local(&b.frame, &hb)));
                let (mut tb, mut tf, mut tn) = (base.to_vec(), flanges.to_vec(), vec![]);
                apply(&mut tb, &mut tf, t, first, &ra, &mut tn)?;
                // (the regions are points in space: right also if the coordinates of the
                // second piece moved because it grows from the first)
                apply(&mut tb, &mut tf, t, second, &rb, &mut tn)?;
                let a2 = locate(&tb, t, &tf, first)?;
                let b2 = locate(&tb, t, &tf, second)?;
                if piece_distance(&a2, &b2, t).0 >= gap - num!(length.contact.spline) {
                    let fill = if a.poly.len() > 8 || b.poly.len() > 8 { num!(march.step.sheet_app_fill) } else { 0.0 };
                    tn.push(format!("{} and {}: {how}; cut faces that follow a rounded border stand up to {:.6} mm away", name(first), name(second), gap + ea.max(eb) + fill));
                    if step > 1 {
                        tn.push(format!("(the pieces reached past each other beyond their cut lines; step {step} of 3 was needed)"));
                    }
                    (nb, nf) = (tb, tf);
                    notes.extend(tn);
                    done = true;
                    break;
                }
                against = if step == 1 {
                    // the pieces as step 1 left them, in the frames they had before
                    let to_old = |p: &Piece, old: &Piece| Piece { poly: p.poly.iter().map(|x| old.frame.local(p.frame.at(*x, 0.0))).collect(), frame: old.frame, ..old.clone() };
                    (cover(&to_old(&b2, &b), t), cover(&to_old(&a2, &a), t))
                } else {
                    (cover(&b, t), cover(&a, t))
                };
            }
            if !done {
                return Err(format!("Both could not separate {} and {}; choose First or Second", name(first), name(second)));
            }
        }
    }
    let a2 = locate(&nb, t, &nf, first)?;
    let b2 = locate(&nb, t, &nf, second)?;
    let (d1, _, _) = piece_distance(&a2, &b2, t);
    if d1 < gap - num!(length.contact.spline) {
        return Err(format!("the cut could not keep {} and {} {gap} mm apart (they would be {d1:.6} mm apart); this is an error of the program, please report it", name(first), name(second)));
    }
    notes.push(format!("{} and {} are now {d1:.6} mm apart", name(first), name(second)));
    bends_clear(&nb, t, &nf, first, second)?;
    Ok(Trimmed { base: nb, flanges: nf, notes })
}

#[cfg(test)]
mod tests {
    // Every case: build the flanges, trim, `folded` must build the result; the STEP of the
    // whole body and of each of the two pieces alone (plate + its chain) go to
    // trim-checks/out with a small description, so that trim-checks/measure.py can measure
    // the distance with OpenCascade, independently of the formulas here.
    use super::*;
    use std::fmt::Write as _;

    const T: f64 = 2.0;
    const R: f64 = 2.0;

    fn plate() -> Vec<V2> {
        vec![[0.0, 0.0], [200.0, 0.0], [200.0, 100.0], [0.0, 100.0]]
    }

    /// a wall with square ends on a side of length `len`: the bend from 1 to len - 1; `lo`,
    /// `hi`: how far the wall reaches beyond the bend at its ends, from w = `wc` up
    fn wall(side: usize, len: f64, angle: f64, h: f64, lo: f64, hi: f64, wc: f64) -> Flange {
        let (f, t) = (1.0, len - 1.0);
        let mut o = vec![[f, 0.0], [t, 0.0]];
        if hi > 0.0 {
            o.push([t + hi, wc]);
        }
        o.push([t + hi, h]);
        o.push([f - lo, h]);
        if lo > 0.0 {
            o.push([f - lo, wc]);
        }
        Flange { side, from: f, to: t, angle, radius: R, outline: o, flanges: vec![] }
    }

    fn out_dir() -> std::path::PathBuf {
        let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../trim-checks/out");
        let d = if d.parent().map(|p| p.exists()).unwrap_or(false) { d } else { std::env::temp_dir().join("trim-out") };
        let _ = std::fs::create_dir_all(&d);
        d
    }

    fn chain(fl: &[Flange], path: &[usize]) -> Vec<Flange> {
        if path.is_empty() {
            return vec![];
        }
        let mut f = fl[path[0]].clone();
        f.flanges = chain(&fl[path[0]].flanges, &path[1..]);
        vec![f]
    }

    fn piece_json(base: &[V2], fl: &[Flange], path: &[usize], file: &str) -> String {
        let p = locate(base, T, fl, path).unwrap();
        let body = kernel::folded(base, T, &chain(fl, path)).expect("the chain of a piece alone must build");
        std::fs::write(out_dir().join(file), body.step("piece")).unwrap();
        let (mut u0, mut u1, mut v0, mut v1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for q in &p.poly {
            u0 = u0.min(q[0]);
            u1 = u1.max(q[0]);
            v0 = v0.min(q[1]);
            v1 = v1.max(q[1]);
        }
        let m = 0.01;
        let v0 = if path.is_empty() { v0 - m } else { 0.0 };
        let f = p.frame;
        let poly: Vec<String> = p.poly.iter().map(|q| { let w = f.at(*q, 0.0); format!("[{},{},{}]", w[0], w[1], w[2]) }).collect();
        format!(
            "{{\"poly\":[{}],\"step\":\"{file}\",\"o\":[{},{},{}],\"x\":[{},{},{}],\"y\":[{},{},{}],\"n\":[{},{},{}],\"u\":[{},{}],\"v\":[{},{}],\"h\":[{},{}]}}",
            poly.join(","), f.o[0], f.o[1], f.o[2], f.x[0], f.x[1], f.x[2], f.y[0], f.y[1], f.y[2], f.n[0], f.n[1], f.n[2], u0 - m, u1 + m, v0, v1 + m, -m, T + m
        )
    }

    /// trim, build, write; returns the result and my own distance after
    fn run(tag: &str, base: &[V2], fl: &[Flange], a: &[usize], b: &[usize], gap: f64, cut: Cut) -> Result<(Trimmed, f64), String> {
        let r = trim(base, T, fl, a, b, gap, cut)?;
        let body = match kernel::folded(&r.base, T, &r.flanges) {
            Ok(b) => b,
            Err(e) => return Err(format!("folded refused the result: {e:?}; notes: {:?}", r.notes)),
        };
        let changed = r.base != base || r.flanges != fl;
        let full = format!("{tag}.step");
        std::fs::write(out_dir().join(&full), body.step("trimmed")).unwrap();
        let ja = piece_json(&r.base, &r.flanges, a, &format!("{tag}-a.step"));
        let jb = piece_json(&r.base, &r.flanges, b, &format!("{tag}-b.step"));
        let d = distance(&r.base, T, &r.flanges, a, b)?.0;
        let mut s = String::new();
        let _ = write!(s, "{{\"name\":\"{tag}\",\"gap\":{gap},\"changed\":{changed},\"mine\":{d},\"full\":\"{full}\",\"a\":{ja},\"b\":{jb}}}");
        std::fs::write(out_dir().join(format!("{tag}.json")), s).unwrap();
        println!("{tag}: distance {d:.7}  changed {changed}");
        for n in &r.notes {
            println!("    {n}");
        }
        Ok((r, d))
    }

    fn cuts() -> [(Cut, &'static str); 3] {
        [(Cut::Both, "both"), (Cut::First, "first"), (Cut::Second, "second")]
    }

    #[test]
    fn helpers_subtract_and_parts() {
        // a square minus a band through it: two parts
        let sq = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let band = vec![[4.0, -1.0], [6.0, -1.0], [6.0, 11.0], [4.0, 11.0]];
        let l = subtract(&sq, &[band]).unwrap();
        assert_eq!(l.len(), 2);
        assert!((l.iter().map(|x| area(x)).sum::<f64>() - 80.0).abs() < 1e-9);
        // a window: a hole loop
        let w = vec![[4.0, 4.0], [6.0, 4.0], [6.0, 6.0], [4.0, 6.0]];
        let l = subtract(&sq, &[w]).unwrap();
        assert!(l.iter().any(|x| area(x) < 0.0));
        // a notch from an edge, given by two overlapping regions
        let n1 = vec![[8.0, 4.0], [12.0, 4.0], [12.0, 6.0], [8.0, 6.0]];
        let n2 = vec![[7.0, 4.5], [9.0, 4.5], [9.0, 5.5], [7.0, 5.5]];
        let l = subtract(&sq, &[n1, n2]).unwrap();
        assert_eq!(l.len(), 1);
        assert!((area(&l[0]) - (100.0 - 4.0 - 1.0)).abs() < 1e-9, "{}", area(&l[0]));
        // an L shape splits into convex parts of the same area
        let lsh = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 2.0], [2.0, 2.0], [2.0, 10.0], [0.0, 10.0]];
        let parts = convex_parts(&lsh);
        assert!(parts.iter().all(|p| is_convex(p)));
        assert!((parts.iter().map(|p| area(p)).sum::<f64>() - area(&lsh)).abs() < 1e-9);
    }

    #[test]
    fn helpers_distance_of_prisms() {
        let f = PLATE;
        let a = Prism::new(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], f, 1.0);
        let g = Frame { o: [3.0, 0.0, 0.0], ..PLATE };
        let b = Prism::new(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], g, 1.0);
        assert!((prism_prism(&a, &b).0 - 2.0).abs() < 1e-12);
        let g = Frame { o: [2.0, 2.0, 2.0], ..PLATE };
        let b = Prism::new(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], g, 1.0);
        assert!((prism_prism(&a, &b).0 - 3f64.sqrt()).abs() < 1e-12);
    }

    // 1. neighbouring walls with square ends that run into each other at a corner
    #[test]
    fn case1_corner_walls() {
        let mut fails = vec![];
        for (a0, a1, e0) in [(90.0, 90.0, 4.5), (60.0, 90.0, 4.5), (60.0, 70.0, 4.5), (120.0, 45.0, 8.0)] {
            // the end of wall 0 reaches e0 beyond its bend (from 2 mm up), into the
            // neighbour, which stands 2 to 4 mm out at its foot; the end of wall 1 reaches
            // 15 mm out (from 10 mm up), into wall 0
            let fl = vec![wall(0, 200.0, a0, 40.0, 0.0, e0, 2.0), wall(1, 100.0, a1, 40.0, 15.0, 0.0, 10.0)];
            assert!(matches!(kernel::folded(&plate(), T, &fl), Err(kernel::Refusal::SelfOverlap)), "{a0}/{a1} must collide before");
            for gap in [0.2, 1.0] {
                for (cut, cn) in cuts() {
                    let tag = format!("c1-{a0}-{a1}-g{gap}-{cn}");
                    match run(&tag, &plate(), &fl, &[0], &[1], gap, cut) {
                        Ok((_, d)) => assert!(d >= gap - 1e-7),
                        Err(e) => {
                            println!("{tag}: REFUSED {e}");
                            fails.push(tag);
                        }
                    }
                }
            }
        }
        println!("case 1 refused: {fails:?}");
    }

    // 2. a rim against the wall of the neighbour (the taller one beside the rim)
    #[test]
    fn case2_rim_against_wall() {
        let mut w0 = wall(0, 200.0, 90.0, 30.0, 0.0, 0.0, 0.0);
        // the top side (side 2) runs from x = 199 back to x = 1; the rim reaches beyond x = 199
        w0.flanges.push(Flange { side: 2, from: 0.0, to: 198.0, angle: -90.0, radius: R, outline: vec![[0.0, 0.0], [198.0, 0.0], [198.0, 20.0], [-16.0, 20.0], [-16.0, 5.0]], flanges: vec![] });
        let w1 = wall(1, 100.0, 90.0, 60.0, 20.0, 0.0, 10.0);
        let fl = vec![w0, w1];
        assert!(kernel::folded(&plate(), T, &fl).is_err());
        for gap in [0.2, 1.0] {
            for (cut, cn) in cuts() {
                let tag = format!("c2-g{gap}-{cn}");
                match run(&tag, &plate(), &fl, &[0, 0], &[1], gap, cut) {
                    Ok((_, d)) => assert!(d >= gap - 1e-7),
                    Err(e) => println!("{tag}: REFUSED {e}"),
                }
            }
        }
    }

    // 3. two rims in one plane that overlap at the corner
    #[test]
    fn case3_rims_in_one_plane() {
        let mut w0 = wall(0, 200.0, 90.0, 30.0, 0.0, 0.0, 0.0);
        w0.flanges.push(Flange { side: 2, from: 0.0, to: 198.0, angle: -90.0, radius: R, outline: vec![[0.0, 0.0], [198.0, 0.0], [198.0, 20.0], [-31.0, 20.0], [-31.0, 5.0]], flanges: vec![] });
        let mut w1 = wall(1, 100.0, 90.0, 30.0, 0.0, 0.0, 0.0);
        w1.flanges.push(Flange { side: 2, from: 0.0, to: 98.0, angle: -90.0, radius: R, outline: vec![[0.0, 0.0], [98.0, 0.0], [129.0, 5.0], [129.0, 20.0], [0.0, 20.0]], flanges: vec![] });
        let fl = vec![w0, w1];
        assert!(kernel::folded(&plate(), T, &fl).is_err());
        for gap in [0.2, 1.0] {
            for (cut, cn) in cuts() {
                let tag = format!("c3-g{gap}-{cn}");
                match run(&tag, &plate(), &fl, &[0, 0], &[1, 0], gap, cut) {
                    Ok((_, d)) => assert!(d >= gap - 1e-7),
                    Err(e) => println!("{tag}: REFUSED {e}"),
                }
            }
        }
    }

    // 4. a wall leaning inward against the opposite wall, and against its return rim
    #[test]
    fn case4_leaning_wall() {
        let lean = wall(0, 200.0, 120.0, 220.0, 0.0, 0.0, 0.0);
        let opp = wall(2, 200.0, 90.0, 250.0, 0.0, 0.0, 0.0);
        let fl = vec![lean.clone(), opp];
        assert!(kernel::folded(&plate(), T, &fl).is_err());
        for (cut, cn) in cuts() {
            let tag = format!("c4a-{cn}");
            match run(&tag, &plate(), &fl, &[0], &[1], 0.2, cut) {
                Ok((_, d)) => assert!(d >= 0.2 - 1e-7),
                Err(e) => println!("{tag}: REFUSED {e}"),
            }
        }
        let mut opp = wall(2, 200.0, 90.0, 150.0, 0.0, 0.0, 0.0);
        opp.flanges.push(Flange { side: 2, from: 0.0, to: 198.0, angle: 90.0, radius: R, outline: vec![[0.0, 0.0], [198.0, 0.0], [198.0, 40.0], [0.0, 40.0]], flanges: vec![] });
        let fl = vec![lean, opp];
        assert!(kernel::folded(&plate(), T, &fl).is_err());
        for (cut, cn) in cuts() {
            let tag = format!("c4b-{cn}");
            match run(&tag, &plate(), &fl, &[0], &[1, 0], 0.2, cut) {
                Ok((_, d)) => assert!(d >= 0.2 - 1e-7),
                Err(e) => println!("{tag}: REFUSED {e}"),
            }
        }
    }

    fn hem(from: f64, to: f64, wall_len: f64, last: Vec<V2>) -> Flange {
        hem_r(from, to, wall_len, last, R)
    }

    /// a wall, on its top a piece bent back over the plate, on that one more piece bent down;
    /// the piece over the plate lies r + wall_len + r above the upper face of the plate
    fn hem_r(from: f64, to: f64, wall_len: f64, last: Vec<V2>, r: f64) -> Flange {
        let w = to - from;
        let mut lastf = vec![];
        if !last.is_empty() {
            lastf.push(Flange { side: 2, from: 0.0, to: w, angle: 90.0, radius: R, outline: last, flanges: vec![] });
        }
        let top = Flange { side: 2, from: 0.0, to: w, angle: 90.0, radius: r, outline: vec![[0.0, 0.0], [w, 0.0], [w, 30.0], [0.0, 30.0]], flanges: lastf };
        Flange { side: 0, from, to, angle: 90.0, radius: r, outline: vec![[from, 0.0], [to, 0.0], [to, wall_len], [from, wall_len]], flanges: vec![top] }
    }

    // 5. a hem whose last piece comes down into the plate
    #[test]
    fn case5_hem() {
        // inside the plate: the plate would need a window
        let fl = vec![hem(50.0, 150.0, 20.0, vec![[0.0, 0.0], [100.0, 0.0], [100.0, 40.0], [0.0, 40.0]])];
        assert!(kernel::folded(&plate(), T, &fl).is_err());
        for (cut, cn) in cuts() {
            let tag = format!("c5a-{cn}");
            match run(&tag, &plate(), &fl, &[0, 0, 0], &[], 0.2, cut) {
                Ok((_, d)) => assert!(d >= 0.2 - 1e-7),
                Err(e) => println!("{tag}: REFUSED {e}"),
            }
        }
        let r = trim(&plate(), T, &fl, &[0, 0, 0], &[], 0.2, Cut::Second);
        assert!(r.as_ref().is_err_and(|e| e.contains("window")), "{:?}", r.map(|x| x.notes));
        // the last piece reaches beyond the end of the plate: a notch from the edge
        let fl = vec![hem(150.0, 199.0, 20.0, vec![[0.0, 0.0], [49.0, 0.0], [69.0, 5.0], [69.0, 40.0], [0.0, 40.0]])];
        assert!(kernel::folded(&plate(), T, &fl).is_err());
        for (cut, cn) in cuts() {
            let tag = format!("c5b-{cn}");
            match run(&tag, &plate(), &fl, &[0, 0, 0], &[], 0.2, cut) {
                Ok((_, d)) => assert!(d >= 0.2 - 1e-7),
                Err(e) => println!("{tag}: REFUSED {e}"),
            }
        }
        // the hem piece itself lies 0.15 over the plate: parallel planes
        let fl = vec![hem_r(50.0, 150.0, 0.05, vec![], 0.05)];
        assert!(kernel::folded(&plate(), T, &fl).is_ok());
        let d = distance(&plate(), T, &fl, &[0, 0], &[]).unwrap().0;
        assert!((d - 0.15).abs() < 1e-9, "{d}");
        for (cut, cn) in cuts() {
            let r = trim(&plate(), T, &fl, &[0, 0], &[], 0.2, cut);
            println!("c5c-{cn}: {:?}", r.as_ref().map(|x| &x.notes));
            assert!(r.is_err());
        }
        let e = trim(&plate(), T, &fl, &[0, 0], &[], 0.2, Cut::Both).unwrap_err();
        assert!(e.contains("parallel") && e.contains("First") && e.contains("Second"), "{e}");
    }

    // 6. a flange on the end edge of a wall against the neighbouring wall
    #[test]
    fn case6_second_level() {
        let mut w0 = wall(0, 200.0, 90.0, 40.0, 0.0, 0.0, 0.0);
        w0.flanges.push(Flange { side: 1, from: 5.0, to: 35.0, angle: 60.0, radius: R, outline: vec![[5.0, 0.0], [35.0, 0.0], [35.0, 15.0], [5.0, 15.0]], flanges: vec![] });
        let w1 = wall(1, 100.0, 90.0, 40.0, 0.0, 0.0, 0.0);
        let fl = vec![w0, w1];
        assert!(kernel::folded(&plate(), T, &fl).is_err());
        for gap in [0.2, 1.0] {
            for (cut, cn) in cuts() {
                let tag = format!("c6-g{gap}-{cn}");
                match run(&tag, &plate(), &fl, &[0, 0], &[1], gap, cut) {
                    Ok((_, d)) => assert!(d >= gap - 1e-7),
                    Err(e) => println!("{tag}: REFUSED {e}"),
                }
            }
        }
    }

    // 7. joints and the bends of children
    #[test]
    fn case7_joints_and_children() {
        // the whole joint would go: the hem piece over the plate
        let fl = vec![hem_r(50.0, 150.0, 0.05, vec![], 0.05)];
        let e = trim(&plate(), T, &fl, &[0, 0], &[], 0.2, Cut::First).unwrap_err();
        println!("c7a: {e}");
        assert!(e.contains("joint") || e.contains("nothing"));
        // a wall with a rim over its whole top is cut square: the rim follows
        let mut w0 = wall(0, 200.0, 90.0, 40.0, 0.0, 15.0, 10.0);
        // top side (side 3) runs from x = 214 back to x = 1, length 213
        w0.flanges.push(Flange { side: 3, from: 0.0, to: 213.0, angle: -90.0, radius: R, outline: vec![[0.0, 0.0], [213.0, 0.0], [213.0, 20.0], [0.0, 20.0]], flanges: vec![] });
        let w1 = wall(1, 100.0, 90.0, 40.0, 15.0, 0.0, 10.0);
        let fl = vec![w0.clone(), w1];
        let (r, _) = run("c7b-first", &plate(), &fl, &[0], &[1], 0.2, Cut::First).unwrap();
        assert!(r.notes.iter().any(|n| n.contains("follows")), "{:?}", r.notes);
        assert!(r.flanges[0].flanges[0].to < 213.0 - 10.0);
        // the neighbour leans: the cut runs across the bend of the rim at a slant
        let w1 = wall(1, 100.0, 120.0, 60.0, 15.0, 0.0, 1.0);
        let fl = vec![w0, w1];
        let e = trim(&plate(), T, &fl, &[0], &[1], 0.2, Cut::First).unwrap_err();
        println!("c7c: {e}");
        assert!(e.contains("slant"));
    }

    // 8. already far enough apart: nothing changes
    #[test]
    fn case8_far_enough() {
        let fl = vec![wall(0, 200.0, 90.0, 40.0, 0.0, 0.0, 0.0), wall(1, 100.0, 90.0, 40.0, 0.0, 0.0, 0.0)];
        for (cut, _) in cuts() {
            let r = trim(&plate(), T, &fl, &[0], &[1], 0.2, cut).unwrap();
            assert_eq!(r.flanges, fl);
            assert!(r.notes[0].contains("nothing changed"), "{:?}", r.notes);
        }
    }

    // junk never panics: every answer is Ok or a sentence
    #[test]
    fn junk_never_panics() {
        let good = vec![wall(0, 200.0, 90.0, 40.0, 0.0, 4.5, 2.0), wall(1, 100.0, 90.0, 40.0, 15.0, 0.0, 10.0)];
        let mut cases: Vec<(Vec<V2>, f64, Vec<Flange>, Vec<usize>, Vec<usize>, f64)> = vec![
            (plate(), T, good.clone(), vec![0], vec![7], 0.2),
            (plate(), T, good.clone(), vec![0, 3], vec![1], 0.2),
            (plate(), T, good.clone(), vec![0], vec![0], 0.2),
            (plate(), T, good.clone(), vec![], vec![0], 0.2),
            (plate(), f64::NAN, good.clone(), vec![0], vec![1], 0.2),
            (plate(), T, good.clone(), vec![0], vec![1], -1.0),
            (plate(), T, good.clone(), vec![0], vec![1], f64::INFINITY),
            (vec![], T, good.clone(), vec![0], vec![1], 0.2),
            (vec![[0.0, 0.0], [1.0, 0.0]], T, vec![], vec![], vec![0], 0.2),
        ];
        let mut bad = good.clone();
        bad[1].outline[2][0] = f64::NAN;
        cases.push((plate(), T, bad, vec![0], vec![1], 0.2));
        let mut bad = good.clone();
        bad[1].angle = 1e300;
        cases.push((plate(), T, bad, vec![0], vec![1], 0.2));
        let mut bad = good.clone();
        bad[1].side = 99;
        cases.push((plate(), T, bad, vec![0], vec![1], 0.2));
        let mut bad = good.clone();
        bad[0].outline = vec![[1.0, 0.0], [199.0, 0.0], [1.0, 0.0]];
        cases.push((plate(), T, bad, vec![0], vec![1], 0.2));
        let mut bad = good.clone();
        bad[0].outline = vec![[1.0, 0.0], [199.0, 0.0], [1.0, 40.0], [199.0, 40.0]]; // crossing
        cases.push((plate(), T, bad, vec![0], vec![1], 0.2));
        for (b, t, f, x, y, g) in cases {
            for (cut, _) in cuts() {
                let r = trim(&b, t, &f, &x, &y, g, cut);
                if let Err(e) = &r {
                    assert!(!e.is_empty());
                }
            }
        }
    }

    // 9. random plates with walls and rims
    #[test]
    #[ignore = "slow"]
    fn case9_random() {
        let mut seed: u64 = 0x2545F4914F6CDD1D;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let (mut bodies, mut named, mut bad, mut collided) = (0, 0, 0, 0);
        let mut measured = 0;
        let mut kinds = std::collections::BTreeMap::new();
        let (mut bodies3, mut repaired) = (0, 0);
        for case in 0..300 {
            let (wx, wy) = (100.0 + 200.0 * rnd(), 60.0 + 140.0 * rnd());
            let base = vec![[0.0, 0.0], [wx, 0.0], [wx, wy], [0.0, wy]];
            let lens = [wx, wy, wx, wy];
            let count = 2 + (rnd() * 3.0) as usize;
            let mut sides: Vec<usize> = (0..4).collect();
            for i in 0..4 {
                let j = i + (rnd() * (4 - i) as f64) as usize;
                sides.swap(i, j.min(3));
            }
            let mut fl = vec![];
            for &s in sides.iter().take(count) {
                let angle = 30.0 + 120.0 * rnd();
                let h = 10.0 + 60.0 * rnd();
                let (lo, hi) = (rnd() * 25.0, rnd() * 25.0);
                let mut w = wall(s, lens[s], angle, h, lo, hi, 5.0 + 5.0 * rnd());
                if rnd() < 0.4 {
                    // a rim on the top side of the wall, over the whole top
                    let top = if hi > 0.0 { 3 } else { 2 };
                    let (a, b) = (w.outline[top], w.outline[(top + 1) % w.outline.len()]);
                    let len = dist2(a, b);
                    let rl = 5.0 + 20.0 * rnd();
                    let sign = if rnd() < 0.5 { -1.0 } else { 1.0 };
                    w.flanges.push(Flange { side: top, from: 0.0, to: len, angle: sign * (30.0 + 120.0 * rnd()), radius: R, outline: vec![[0.0, 0.0], [len, 0.0], [len, rl], [0.0, rl]], flanges: vec![] });
                }
                fl.push(w);
            }
            let mut paths: Vec<Vec<usize>> = vec![vec![]];
            for (i, w) in fl.iter().enumerate() {
                paths.push(vec![i]);
                for j in 0..w.flanges.len() {
                    paths.push(vec![i, j]);
                }
            }
            if kernel::folded(&base, T, &fl).is_err() {
                collided += 1;
            }
            let (mut cb, mut cf) = (base.clone(), fl.clone());
            let mut refused = vec![];
            for i in 0..paths.len() {
                for j in i + 1..paths.len() {
                    let (a, b) = (&paths[i], &paths[j]);
                    let joined = |x: &Vec<usize>, y: &Vec<usize>| y.len() == x.len() + 1 && y[..x.len()] == x[..];
                    if joined(a, b) || joined(b, a) {
                        continue;
                    }
                    let r = trim(&cb, T, &cf, a, b, 0.2, Cut::Both).or_else(|_| trim(&cb, T, &cf, a, b, 0.2, Cut::First));
                    match r {
                        Ok(r) => {
                            cb = r.base;
                            cf = r.flanges;
                        }
                        Err(e) => refused.push(format!("{} / {}: {e}", name(a), name(b))),
                    }
                }
            }
            // for information: the same with a second fall-back (Both, then First, then Second)
            {
                let (mut xb, mut xf) = (base.clone(), fl.clone());
                for i in 0..paths.len() {
                    for j in i + 1..paths.len() {
                        let (a, b) = (&paths[i], &paths[j]);
                        let joined = |x: &Vec<usize>, y: &Vec<usize>| y.len() == x.len() + 1 && y[..x.len()] == x[..];
                        if joined(a, b) || joined(b, a) {
                            continue;
                        }
                        let r = trim(&xb, T, &xf, a, b, 0.2, Cut::Both).or_else(|_| trim(&xb, T, &xf, a, b, 0.2, Cut::First)).or_else(|_| trim(&xb, T, &xf, a, b, 0.2, Cut::Second));
                        if let Ok(r) = r {
                            xb = r.base;
                            xf = r.flanges;
                        }
                    }
                }
                if kernel::folded(&xb, T, &xf).is_ok() {
                    bodies3 += 1;
                }
            }
            let was_bad = kernel::folded(&base, T, &fl).is_err();
            match kernel::folded(&cb, T, &cf) {
                Ok(body) => {
                    bodies += 1;
                    if was_bad {
                        repaired += 1;
                    }
                    if measured < 20 && cf != fl {
                        // measure one changed pair of each of 20 bodies
                        'pairs: for i in 0..paths.len() {
                            for j in i + 1..paths.len() {
                                let (a, b) = (&paths[i], &paths[j]);
                                let joined = |x: &Vec<usize>, y: &Vec<usize>| y.len() == x.len() + 1 && y[..x.len()] == x[..];
                                if joined(a, b) || joined(b, a) || measured >= 20 {
                                    continue;
                                }
                                let before = distance(&base, T, &fl, a, b).map(|x| x.0).unwrap_or(f64::MAX);
                                if before >= 0.2 {
                                    continue;
                                }
                                let d = distance(&cb, T, &cf, a, b).unwrap().0;
                                let tag = format!("c9-{case}-{}-{}", a.iter().map(|x| x.to_string()).collect::<String>(), b.iter().map(|x| x.to_string()).collect::<String>());
                                let full = format!("{tag}.step");
                                std::fs::write(out_dir().join(&full), body.step("random")).unwrap();
                                let ja = piece_json(&cb, &cf, a, &format!("{tag}-a.step"));
                                let jb = piece_json(&cb, &cf, b, &format!("{tag}-b.step"));
                                std::fs::write(out_dir().join(format!("{tag}.json")), format!("{{\"name\":\"{tag}\",\"gap\":0.2,\"changed\":true,\"mine\":{d},\"full\":\"{full}\",\"a\":{ja},\"b\":{jb}}}")).unwrap();
                                measured += 1;
                                break 'pairs;
                            }
                        }
                    }
                }
                Err(e) => {
                    for r in &refused {
                        let k = r.split(": ").nth(1).unwrap_or("").split(';').next().unwrap_or("").chars().filter(|c| !c.is_ascii_digit()).collect::<String>();
                        *kinds.entry(k).or_insert(0) += 1;
                    }
                    if refused.is_empty() {
                        bad += 1;
                        println!("case {case}: folded refused {e:?} and no pair was refused");
                    } else {
                        named += 1;
                    }
                }
            }
        }
        for (k, n) in &kinds {
            println!("refusal x{n}: {k}");
        }
        println!("random: {collided} of 300 collided before; {bodies} end in a body ({repaired} of them had collided), {named} not but with a named refusal, {bad} not and nothing refused; {measured} written for measuring");
        println!("random, with Second as a second fall-back: {bodies3} of 300 end in a body");
        assert_eq!(bad, 0);
    }
}
