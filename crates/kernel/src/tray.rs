// tray: a section carried along the four sides of a rectangle and cut at the corners by the
// mitre planes, with an optional floor plate (see PASSPORT-tray.md)

use crate::bent::{self, Seg};
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::validate::{finite, validate};
use std::collections::HashMap;
use std::f64::consts::PI;

#[allow(dead_code)] const EPS: f64 = crate::numbers::DEFAULT.length.lies_on.folded_eps;

/// a tray: `section` is the closed cross-section of one side in the plane (u, v): u points
/// OUTWARD, square to the side, measured from the side of the rectangle; v is up (z).
/// The rectangle is [0, width] x [0, depth] in z = 0. The section is a closed outline of
/// lines and arcs (`Outline::Path` or `Outline::Bent`); its part with the smallest u must be
/// ONE straight vertical side (the cut end of the sheet towards the middle), at u = u0 with
/// -min(width, depth)/2 <= u0 <= 0. With `floor` the rectangle inside (the points farther than
/// |u0| from every side) is filled with a plate between the two v of that vertical side, and
/// floor and sides are one body without a seam. Without `floor` the vertical side stays an
/// inner wall (a frame). Refusals: NotFinite, NotPositive, the outline refusals of `prism`,
/// Unsupported (smallest-u part not one vertical line, u0 > 0, a circle), SelfOverlap (the
/// section reaches inward beyond the middle, or sides would touch face to face, or a frame
/// whose inner walls collapse).
pub fn tray(width: f64, depth: f64, section: &Outline, floor: bool) -> Result<Body, Refusal> {
    if !width.is_finite() || !depth.is_finite() || !finite(section) {
        return Err(Refusal::NotFinite);
    }
    if width <= 0.0 || depth <= 0.0 {
        return Err(Refusal::NotPositive);
    }
    validate(section, &[], 1.0)?;
    let mut g = match section {
        Outline::Circle { .. } => return Err(Refusal::Unsupported),
        Outline::Path(p) => (0..p.len()).map(|i| Seg { from: p[i], to: p[(i + 1) % p.len()], arc: None }).collect::<Vec<_>>(),
        Outline::Bent { start, sides } => bent::segs(*start, sides),
    };
    if bent::area(&g) < 0.0 {
        g = bent::reverse(&g);
    }
    // the smallest-u part, checked on the sides as given (two collinear sides are two sides)
    min_u_side(&g)?;
    let g = merge_lines(g);
    let sv = min_u_side(&g)?;
    let t = Tray::new(width, depth, g, sv, floor)?;
    let body = t.build();
    // safety net: never hand out a body that is not closed or whose volume is not the formula
    let expected = t.expected_volume();
    if body.check().is_err() || !((body.volume() - expected).abs() <= num!(relative.result_check.folded_triangles_of) * expected.abs().max(1.0)) {
        return Err(Refusal::Unsupported);
    }
    Ok(body)
}

fn dir(s: &Seg) -> [f64; 2] {
    [s.to[0] - s.from[0], s.to[1] - s.from[1]]
}

// smallest u of a side (an arc may reach it inside)
fn side_min_u(s: &Seg) -> f64 {
    let mut m = s.from[0].min(s.to[0]);
    if let (Some((c, _)), crate::arcs::Prim::Arc(a)) = (s.arc, s.prim()) {
        if a.on(PI) {
            m = m.min(c[0] - s.radius());
        }
    }
    m
}

// the index of the one vertical straight side with the smallest u, else Unsupported
fn min_u_side(g: &[Seg]) -> Result<usize, Refusal> {
    let n = g.len();
    let m = g.iter().map(side_min_u).fold(f64::MAX, f64::min);
    let low: Vec<usize> = (0..n).filter(|&j| g[j].from[0] < m + num!(length.lies_on.folded_eps)).collect();
    if low.len() != 2 {
        return Err(Refusal::Unsupported);
    }
    let sv = if (low[0] + 1) % n == low[1] {
        low[0]
    } else if (low[1] + 1) % n == low[0] {
        low[1]
    } else {
        return Err(Refusal::Unsupported);
    };
    let s = &g[sv];
    if s.arc.is_some() || (s.from[1] - s.to[1]).abs() <= num!(length.lies_on.folded_eps) || s.to[0] >= m + num!(length.lies_on.folded_eps) {
        return Err(Refusal::Unsupported);
    }
    // no other side may touch the smallest u (an arc whose tangent point is not at a joint)
    for (j, s) in g.iter().enumerate() {
        if j != sv && s.arc.is_some() && side_min_u(s) < m + num!(length.lies_on.folded_eps) && s.from[0] > m + num!(length.lies_on.folded_eps) && s.to[0] > m + num!(length.lies_on.folded_eps) {
            return Err(Refusal::Unsupported);
        }
    }
    Ok(sv)
}

// consecutive collinear lines become one line
fn merge_lines(g: Vec<Seg>) -> Vec<Seg> {
    let n = g.len();
    let joins = |a: &Seg, b: &Seg| -> bool {
        if a.arc.is_some() || b.arc.is_some() {
            return false;
        }
        let (d, e) = (dir(a), dir(b));
        let (la, lb) = (d[0].hypot(d[1]), e[0].hypot(e[1]));
        (d[0] * e[1] - d[1] * e[0]).abs() <= num!(angle.parallel.round) * la * lb && d[0] * e[0] + d[1] * e[1] > 0.0
    };
    let Some(start) = (0..n).find(|&i| !joins(&g[(i + n - 1) % n], &g[i])) else { return g };
    let mut out: Vec<Seg> = Vec::new();
    for k in 0..n {
        let s = g[(start + k) % n];
        match out.last_mut() {
            Some(last) if joins(last, &s) => last.to = s.to,
            _ => out.push(s),
        }
    }
    out
}

const CORNER_DIR: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
const OUT: [[f64; 2]; 4] = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]];
const ALONG: [[f64; 2]; 4] = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]];

struct Tray {
    w: f64,
    d: f64,
    floor: bool,
    n: usize,
    // joint j is the start of side j; the section is counter-clockwise in (u, v)
    pts: Vec<[f64; 2]>,
    // arc of a side: centre, counter-clockwise, radius
    arcs: Vec<Option<([f64; 2], bool, f64)>>,
    sv: usize,
    // the plate has no size: the four corners of the joints at u0 are one point
    degenerate: bool,
    // A and the integral of u over the section
    area: f64,
    mom: f64,
}

impl Tray {
    fn new(w: f64, d: f64, g: Vec<Seg>, sv: usize, floor: bool) -> Result<Tray, Refusal> {
        let n = g.len();
        let mut pts: Vec<[f64; 2]> = g.iter().map(|s| s.from).collect();
        let arcs: Vec<Option<([f64; 2], bool, f64)>> = g.iter().map(|s| s.arc.map(|(c, ccw)| (c, ccw, s.radius()))).collect();
        let u0 = pts[sv][0].min(pts[(sv + 1) % n][0]);
        if u0 > num!(length.zero_edge.folded_eps) {
            return Err(Refusal::Unsupported);
        }
        let mn = w.min(d);
        let len_min = mn + 2.0 * u0;
        let mut degenerate = false;
        if len_min < -num!(length.zero_edge.folded_eps) {
            return Err(Refusal::SelfOverlap);
        } else if len_min <= num!(length.zero_edge.folded_eps) {
            // the sides meet in the middle: fine for a square with a floor, else faces would
            // touch face to face (rectangle) or the walls of a frame would collapse
            if (w - d).abs() > num!(length.same_geometry.folded_eps) || !floor {
                return Err(Refusal::SelfOverlap);
            }
            degenerate = true;
            pts[sv][0] = -0.5 * mn;
            pts[(sv + 1) % n][0] = -0.5 * mn;
        } else if len_min < num!(length.smallest_size.round) {
            return Err(Refusal::SelfOverlap);
        } else if u0 > 0.0 {
            pts[sv][0] = 0.0;
            pts[(sv + 1) % n][0] = 0.0;
        }
        // a horizontal line is exactly horizontal
        for i in 0..n {
            let j = (i + 1) % n;
            if arcs[i].is_none() && (pts[j][1] - pts[i][1]).abs() <= num!(length.lies_on.folded_eps) {
                pts[j][1] = pts[i][1];
            }
        }
        let area = bent::area(&g);
        let mom = first_moment_u(&pts, &arcs);
        Ok(Tray { w, d, floor, n, pts, arcs, sv, degenerate, area, mom })
    }

    fn expected_volume(&self) -> f64 {
        let (w, d) = (self.w, self.d);
        let mut v = self.area * (2.0 * w + 2.0 * d) + 8.0 * self.mom;
        if self.floor {
            let (jt, jb) = (self.pts[self.sv], self.pts[(self.sv + 1) % self.n]);
            let u0 = jt[0];
            v += (w + 2.0 * u0) * (d + 2.0 * u0) * (jt[1] - jb[1]);
        }
        v
    }

    fn horizontal(&self, i: usize) -> bool {
        self.arcs[i].is_none() && self.pts[i][1] == self.pts[(i + 1) % self.n][1]
    }

    fn build(&self) -> Body {
        let mut b = Body::empty();
        let mut m = Maps { vert: HashMap::new(), gen: HashMap::new(), mit: HashMap::new() };
        let n = self.n;
        let (jtop, jbot) = (self.sv, (self.sv + 1) % n);
        for i in 0..n {
            if i == self.sv && self.floor {
                continue;
            }
            let a = i;
            let bb = (i + 1) % n;
            if self.horizontal(i) {
                let top = self.pts[bb][0] < self.pts[a][0];
                let (jo, ji) = if top { (a, bb) } else { (bb, a) };
                let drop_inner = self.floor && (ji == jtop || ji == jbot);
                let z = self.pts[a][1];
                let mut outer = Vec::new();
                let mut inner = Vec::new();
                let ks: Vec<usize> = if top { vec![0, 1, 2, 3] } else { vec![3, 2, 1, 0] };
                for &k in &ks {
                    if let Some(e) = self.gen_edge(&mut b, &mut m, k, jo) {
                        outer.push((e, !top));
                    }
                }
                if !drop_inner {
                    for &k in ks.iter().rev() {
                        if let Some(e) = self.gen_edge(&mut b, &mut m, k, ji) {
                            inner.push((e, top));
                        }
                    }
                }
                let normal = [0.0, 0.0, if top { 1.0 } else { -1.0 }];
                let f = Face {
                    surface: Surface::Plane { origin: [0.0, 0.0, z], normal },
                    outward: true,
                    outer,
                    inner: if inner.is_empty() { Vec::new() } else { vec![inner] },
                };
                b.push_face(f);
                continue;
            }
            for k in 0..4 {
                let k1 = (k + 1) % 4;
                let mut lp: Loop = Vec::new();
                let ga = self.gen_edge(&mut b, &mut m, k, a);
                let gb = self.gen_edge(&mut b, &mut m, k, bb);
                let mend = self.mitre_edge(&mut b, &mut m, k1, i);
                let mstart = self.mitre_edge(&mut b, &mut m, k, i);
                if let Some(e) = ga {
                    lp.push((e, false));
                }
                lp.push(self.directed(&b, &mut m, mend, k1, a, bb, false));
                if let Some(e) = gb {
                    lp.push((e, true));
                }
                lp.push(self.directed(&b, &mut m, mstart, k, a, bb, true));
                let surface = self.surface(i, k);
                let outward = self.arcs[i].map_or(true, |(_, ccw, _)| ccw);
                b.push_face(Face { surface, outward, outer: lp, inner: Vec::new() });
            }
        }
        if self.floor && !self.degenerate {
            // the plate: its top and bottom, unless a horizontal side of the section lies in
            // the same plane (then the face of that side already covers the plate)
            let prev = (self.sv + self.n - 1) % self.n;
            let next = (self.sv + 1) % self.n;
            if !self.horizontal(prev) {
                let mut lp = Vec::new();
                for k in 0..4 {
                    if let Some(e) = self.gen_edge(&mut b, &mut m, k, jtop) {
                        lp.push((e, false));
                    }
                }
                let z = self.pts[jtop][1];
                b.push_face(Face { surface: Surface::Plane { origin: [0.0, 0.0, z], normal: [0.0, 0.0, 1.0] }, outward: true, outer: lp, inner: Vec::new() });
            }
            if !self.horizontal(next) {
                let mut lp = Vec::new();
                for k in (0..4).rev() {
                    if let Some(e) = self.gen_edge(&mut b, &mut m, k, jbot) {
                        lp.push((e, true));
                    }
                }
                let z = self.pts[jbot][1];
                b.push_face(Face { surface: Surface::Plane { origin: [0.0, 0.0, z], normal: [0.0, 0.0, -1.0] }, outward: true, outer: lp, inner: Vec::new() });
            }
        }
        b
    }

    fn corner(&self, c: usize) -> [f64; 2] {
        [[0.0, 0.0], [self.w, 0.0], [self.w, self.d], [0.0, self.d]][c]
    }

    // the point of the section (u, v) at the corner c (on its mitre plane)
    fn at(&self, c: usize, p: [f64; 2]) -> Vec3 {
        let (q, dc) = (self.corner(c), CORNER_DIR[c]);
        [q[0] + p[0] * dc[0], q[1] + p[0] * dc[1], p[1]]
    }

    fn degenerate_joint(&self, j: usize) -> bool {
        self.degenerate && (j == self.sv || j == (self.sv + 1) % self.n)
    }

    fn vertex(&self, b: &mut Body, m: &mut Maps, c: usize, j: usize) -> VertexId {
        let c = if self.degenerate_joint(j) { 0 } else { c };
        if let Some(&v) = m.vert.get(&(c, j)) {
            return v;
        }
        let v = b.push_vertex(self.at(c, self.pts[j]));
        m.vert.insert((c, j), v);
        v
    }

    // the line of joint j along side k (None when it has no length)
    fn gen_edge(&self, b: &mut Body, m: &mut Maps, k: usize, j: usize) -> Option<EdgeId> {
        if let Some(&e) = m.gen.get(&(k, j)) {
            return e;
        }
        let (v0, v1) = (self.vertex(b, m, k, j), self.vertex(b, m, (k + 1) % 4, j));
        let e = (v0 != v1).then(|| b.push_edge(Edge::Line { from: v0, to: v1 }));
        m.gen.insert((k, j), e);
        e
    }

    // the cut of side i of the section by the mitre plane of corner c: a line or an elliptic arc
    // that runs along the section from joint i to joint i + 1 (a line) or with t increasing
    fn mitre_edge(&self, b: &mut Body, m: &mut Maps, c: usize, i: usize) -> EdgeId {
        if let Some(&e) = m.mit.get(&(c, i)) {
            return e;
        }
        let j = (i + 1) % self.n;
        let (va, vb) = (self.vertex(b, m, c, i), self.vertex(b, m, c, j));
        let e = match self.arcs[i] {
            None => b.push_edge(Edge::Line { from: va, to: vb }),
            Some((ctr, ccw, r)) => {
                let dc = CORNER_DIR[c];
                let center = self.at(c, ctr);
                let (from, to) = if ccw { (va, vb) } else { (vb, va) };
                b.push_edge(Edge::EllipseArc { from, to, center, major: [r * dc[0], r * dc[1], 0.0], minor: [0.0, 0.0, r] })
            }
        };
        m.mit.insert((c, i), e);
        e
    }

    // the edge e walked from the vertex of (c, from) to that of (c, to); `rev` swaps the two
    fn directed(&self, b: &Body, m: &mut Maps, e: EdgeId, c: usize, from: usize, to: usize, rev: bool) -> (EdgeId, bool) {
        let (cf, ct) = (if self.degenerate_joint(from) { 0 } else { c }, if self.degenerate_joint(to) { 0 } else { c });
        let (v0, v1) = (m.vert[&(cf, from)], m.vert[&(ct, to)]);
        let forward = b.edge_ends(e, false) == (v0, v1);
        (e, forward == rev)
    }

    fn surface(&self, i: usize, k: usize) -> Surface {
        let (a, bb) = (self.pts[i], self.pts[(i + 1) % self.n]);
        let (o, e) = (OUT[k], ALONG[k]);
        let base = self.corner(k);
        match self.arcs[i] {
            None => {
                let (du, dv) = (bb[0] - a[0], bb[1] - a[1]);
                let l = du.hypot(dv);
                // normal = (dv out - du ez) / l, through the start of the side on corner k
                let normal = [dv * o[0] / l, dv * o[1] / l, -du / l];
                Surface::Plane { origin: self.at(k, a), normal }
            }
            Some((c, _, r)) => Surface::Cylinder { origin: [base[0] + c[0] * o[0], base[1] + c[0] * o[1], c[1]], axis: [e[0], e[1], 0.0], radius: r },
        }
    }
}

struct Maps {
    vert: HashMap<(usize, usize), VertexId>,
    gen: HashMap<(usize, usize), Option<EdgeId>>,
    mit: HashMap<(usize, usize), EdgeId>,
}

// integral of u over the section (counter-clockwise): the closed integral of u^2/2 dv
fn first_moment_u(pts: &[[f64; 2]], arcs: &[Option<([f64; 2], bool, f64)>]) -> f64 {
    let n = pts.len();
    let mut s = 0.0;
    for i in 0..n {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        match arcs[i] {
            None => {
                let (du, dv) = (q[0] - p[0], q[1] - p[1]);
                s += dv * (p[0] * p[0] + p[0] * du + du * du / 3.0) / 2.0;
            }
            Some((c, ccw, r)) => {
                let th0 = (p[1] - c[1]).atan2(p[0] - c[0]);
                let th1 = (q[1] - c[1]).atan2(q[0] - c[0]);
                let tau = 2.0 * PI;
                let sweep = if ccw { (th1 - th0).rem_euclid(tau) } else { -((th0 - th1).rem_euclid(tau)) };
                let th1 = th0 + sweep;
                let f = |t: f64| {
                    c[0] * c[0] * t.sin() + 2.0 * c[0] * r * (t / 2.0 + (2.0 * t).sin() / 4.0) + r * r * (t.sin() - t.sin().powi(3) / 3.0)
                };
                s += 0.5 * r * (f(th1) - f(th0));
            }
        }
    }
    s
}
