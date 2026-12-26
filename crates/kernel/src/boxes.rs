// where things are: boxes that surely hold an edge or a face, and a tree over boxes that finds what is near a place
// without looking at everything.
//
// A box may be larger than the thing, never smaller: what the boxes tell apart IS apart. So a search by boxes leaves
// out only what a test of everything would have found to be far; it never decides that two things are near.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::spline_surface::SplineSurface;
use std::cell::RefCell;
use std::f64::consts::{PI, TAU};

/// the lowest and the highest corner
pub(crate) type Box3 = (Vec3, Vec3);

pub(crate) const NOWHERE: Box3 = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
const EVERYWHERE: Box3 = ([f64::NEG_INFINITY; 3], [f64::INFINITY; 3]);

/// how far (mm) the points of a mesh of a face may lie outside the box of its edges, because a file's edges lie off
/// their surfaces: twice what the reader of the spline faces follows
#[allow(dead_code)] pub(crate) const LOOSE: f64 = crate::numbers::DEFAULT.length.margin.solids_loose;

pub(crate) fn hold(b: &mut Box3, p: Vec3) {
    for k in 0..3 {
        b.0[k] = b.0[k].min(p[k]);
        b.1[k] = b.1[k].max(p[k]);
    }
}

pub(crate) fn join(a: &Box3, b: &Box3) -> Box3 {
    (std::array::from_fn(|k| a.0[k].min(b.0[k])), std::array::from_fn(|k| a.1[k].max(b.1[k])))
}

/// is there more than m between the two, along one of the axes
pub(crate) fn apart(a: &Box3, b: &Box3, m: f64) -> bool {
    (0..3).any(|k| a.0[k] > b.1[k] + m || b.0[k] > a.1[k] + m)
}

pub(crate) fn box_of(t: &[Vec3]) -> Box3 {
    let mut b = NOWHERE;
    t.iter().for_each(|p| hold(&mut b, *p));
    b
}

/// the whole curve of an edge, with both its vertices
pub(crate) fn edge_box(b: &Body, e: EdgeId) -> Box3 {
    let (from, to) = b.edge_ends(e, false);
    let mut out = box_of(&[b.pos(from), b.pos(to)]);
    // c + u cos t + w sin t over the angles from t0 on: the places where a coordinate turns back
    let mut round = |c: Vec3, u: Vec3, w: Vec3, t0: f64, sweep: f64| {
        for k in 0..3 {
            let (far, top) = (u[k].hypot(w[k]), w[k].atan2(u[k]));
            for (t, x) in [(top, c[k] + far), (top + PI, c[k] - far)] {
                if (t - t0 + num!(angle.full_turn.solids)).rem_euclid(TAU) <= sweep + num!(angle.full_turn.solids_edge_box) {
                    out.0[k] = out.0[k].min(x);
                    out.1[k] = out.1[k].max(x);
                }
            }
        }
    };
    match &b.edges[e.0 as usize] {
        Edge::Line { .. } => {}
        Edge::Circle { center, axis, .. } => {
            let u = sub3(b.pos(from), *center);
            round(*center, u, cross3(*axis, u), 0.0, TAU);
        }
        Edge::Arc { center, axis, .. } => {
            let u = sub3(b.pos(from), *center);
            round(*center, u, cross3(*axis, u), 0.0, b.arc_sweep(e));
        }
        Edge::Ellipse { center, major, minor, .. } => round(*center, *major, *minor, 0.0, TAU),
        Edge::EllipseArc { center, major, minor, .. } => {
            let (t0, sweep) = b.ellipse_arc_range(e).unwrap_or((0.0, TAU));
            round(*center, *major, *minor, t0, sweep);
        }
        // these two bend one way: they stay in the triangle of their ends and the point where the end tangents meet
        Edge::Parabola { apex, axis, refdir, focal, .. } => {
            let ((s, t), y) = (b.parabola_params(e), cross3(*axis, *refdir));
            hold(&mut out, std::array::from_fn(|i| apex[i] + focal * (s * t * refdir[i] + (s + t) * y[i])));
        }
        Edge::Hyperbola { center, axis, refdir, a, b: w, .. } => {
            let ((s, t), y) = (b.hyperbola_params(e), cross3(*axis, *refdir));
            let (m, h) = ((s + t) / 2.0, ((t - s) / 2.0).cosh());
            hold(&mut out, std::array::from_fn(|i| center[i] + (a * m.cosh() * refdir[i] + w * m.sinh() * y[i]) / h));
        }
        // a piece of a spline stays among the control points of its own pieces
        Edge::Spline { curve, range, .. } => {
            let (lo, hi) = (range[0].min(range[1]), range[0].max(range[1]));
            let (mut k, p) = (0, curve.degree);
            for (i, m) in curve.mults.iter().enumerate() {
                // (the pieces from the last knot up to `lo` to the first one from `hi` on)
                let next = curve.knots.get(i + 1).copied().unwrap_or(f64::INFINITY);
                k += m;
                if next >= lo && curve.knots[i] <= hi && k > p {
                    let last = k.min(curve.points.len());
                    curve.points[(k - 1 - p).min(last)..last].iter().for_each(|q| hold(&mut out, *q));
                }
            }
        }
        // (about the Z axis)
        Edge::Helix { rise, .. } => {
            let q = b.pos(from);
            let r = q[0].hypot(q[1]);
            hold(&mut out, [-r, -r, q[2]]);
            hold(&mut out, [r, r, q[2] + rise]);
        }
    }
    out
}

/// how often a loop goes round an axis (counted with its sense); None: it runs into the axis
fn turns(b: &Body, l: &Loop, o: Vec3, z: Vec3) -> Option<i64> {
    let angle = |p: Vec3, q: Vec3| {
        let flat = |p: Vec3| -> Vec3 { let v = sub3(p, o); let h = dot3(v, z); std::array::from_fn(|i| v[i] - h * z[i]) };
        let (u, v) = (flat(p), flat(q));
        (dot3(u, u) > num!(guard.direction.solids) && dot3(v, v) > num!(guard.direction.solids)).then(|| dot3(cross3(u, v), z).atan2(dot3(u, v)))
    };
    let mut all = 0.0;
    for &(e, back) in l {
        // (between two neighbours the angle must stay well under half a turn)
        let ps = b.edge_curve(e)?.samples(8);
        let mut own = 0.0;
        for w in ps.windows(2) {
            own += angle(w[0], w[1]).filter(|a| a.abs() < num!(angle.limit.solids_turns))?;
        }
        all += if back { -own } else { own };
    }
    Some((all / TAU).round() as i64)
}

/// a face, and every point that a mesh of it can have. `of`: the boxes of its edges
pub(crate) fn face_box(b: &Body, f: &Face, of: &dyn Fn(EdgeId) -> Box3) -> Box3 {
    let mut out = std::iter::once(&f.outer).chain(f.inner.iter()).flatten().fold(NOWHERE, |x, u| join(&x, &of(u.0)));
    match &f.surface {
        // (a mesh of a flat face has the points of its edges only)
        Surface::Plane { .. } => return out,
        // through every point of the face runs a straight line of the surface, which leaves the face at its edges on both
        // sides: the point lies between two points of the edges
        Surface::Cylinder { .. } => {}
        // so it is on a cone, but where the line ends in the tip
        Surface::Cone { origin, axis, radius, half_angle } => {
            let whole: Option<i64> = std::iter::once(&f.outer).chain(f.inner.iter()).map(|l| turns(b, l, *origin, *axis)).sum();
            if whole != Some(0) {
                hold(&mut out, crate::measure::cone_apex(*origin, *axis, *radius, *half_angle));
            }
        }
        // the whole ball, the whole ring
        Surface::Sphere { origin, radius, .. } => {
            hold(&mut out, origin.map(|x| x - radius));
            hold(&mut out, origin.map(|x| x + radius));
        }
        Surface::Torus { origin, axis, major, minor } => {
            let far: Vec3 = std::array::from_fn(|k| major.abs() * (1.0 - axis[k] * axis[k]).max(0.0).sqrt() + minor);
            hold(&mut out, sub3(*origin, far));
            hold(&mut out, std::array::from_fn(|k| origin[k] + far[k]));
        }
        // among its control points (their weights are above 0)
        Surface::Spline(s) => s.points.iter().for_each(|p| hold(&mut out, *p)),
        Surface::Screw { .. } => return EVERYWHERE,
    }
    (out.0.map(|x| x - num!(length.margin.solids_loose)), out.1.map(|x| x + num!(length.margin.solids_loose)))
}

/// the boxes of all faces of a body
pub(crate) fn face_boxes(b: &Body) -> Vec<Box3> {
    let edges: Vec<Box3> = (0..b.edges.len() as u32).map(|e| edge_box(b, EdgeId(e))).collect();
    b.faces.iter().map(|f| face_box(b, f, &|e| edges[e.0 as usize])).collect()
}

/// how many things a leaf of the tree holds
#[allow(dead_code)] const LEAF: usize = crate::numbers::DEFAULT.limit.most.solids_leaf as usize;

/// a tree over boxes: a node holds a run of `order` and the box around them; its two halves follow it
pub(crate) struct Tree {
    boxes: Vec<Box3>,
    order: Vec<u32>,
    nodes: Vec<Node>,
}

struct Node {
    all: Box3,
    /// the run of a leaf (empty: not a leaf)
    run: [u32; 2],
    /// the node after everything below this one
    next: u32,
}

impl Tree {
    pub fn new(boxes: Vec<Box3>) -> Tree {
        let n = boxes.len();
        let mut t = Tree { order: (0..n as u32).collect(), nodes: Vec::with_capacity(2 * n / int!(limit.most.solids_leaf, usize) + 1), boxes };
        if n > 0 {
            t.halve(0, n);
        }
        t
    }

    fn halve(&mut self, a: usize, z: usize) {
        let all = self.order[a..z].iter().fold(NOWHERE, |x, i| join(&x, &self.boxes[*i as usize]));
        let own = self.nodes.len();
        self.nodes.push(Node { all, run: [0; 2], next: 0 });
        if z - a <= int!(limit.most.solids_leaf, usize) {
            self.nodes[own].run = [a as u32, z as u32];
        } else {
            let middle = |i: u32, k: usize| { let b = &self.boxes[i as usize]; b.0[k] + b.1[k] };
            let wide = |k: usize| { let (lo, hi) = self.order[a..z].iter().fold((f64::INFINITY, f64::NEG_INFINITY), |m, i| (m.0.min(middle(*i, k)), m.1.max(middle(*i, k)))); hi - lo };
            let w = [wide(0), wide(1), wide(2)];
            let k = (0..3).max_by(|i, j| w[*i].total_cmp(&w[*j])).unwrap_or(0);
            let (boxes, m) = (&self.boxes, (z - a) / 2);
            let at = |i: &u32| boxes[*i as usize].0[k] + boxes[*i as usize].1[k];
            self.order[a..z].select_nth_unstable_by(m, |i, j| at(i).total_cmp(&at(j)));
            self.halve(a, a + m);
            self.halve(a + m, z);
        }
        self.nodes[own].next = self.nodes.len() as u32;
    }

    /// the box around everything
    pub fn all(&self) -> Box3 {
        self.nodes.first().map_or(NOWHERE, |n| n.all)
    }

    /// is `is` true for one of the things whose box comes within m of the box q
    pub fn any(&self, q: &Box3, m: f64, mut is: impl FnMut(usize) -> bool) -> bool {
        self.walk(|b| !apart(b, q, m), |i| is(i))
    }

    /// the things whose box the ray from p along d may meet
    pub fn along(&self, p: Vec3, d: Vec3, mut each: impl FnMut(usize)) {
        // (a hair wider than the boxes, so that a ray along a side of one is not lost to rounding)
        let all = self.all();
        let hair = num!(relative.factor_on_tolerance.solids_torus_run) * (0..3).fold(1.0f64, |m, k| m.max(p[k].abs()).max(all.0[k].abs()).max(all.1[k].abs()));
        let meets = |b: &Box3| {
            let (mut from, mut to) = (0.0f64, f64::INFINITY);
            for k in 0..3 {
                let (lo, hi) = (b.0[k] - hair - p[k], b.1[k] + hair - p[k]);
                if d[k] == 0.0 {
                    if lo > 0.0 || hi < 0.0 {
                        return false;
                    }
                } else {
                    let (s, t) = (lo / d[k], hi / d[k]);
                    (from, to) = (from.max(s.min(t)), to.min(s.max(t)));
                }
            }
            from <= to * (1.0 + num!(relative.factor_on_tolerance.solids_along))
        };
        self.walk(meets, |i| {
            each(i);
            false
        });
    }

    fn walk(&self, meets: impl Fn(&Box3) -> bool, mut is: impl FnMut(usize) -> bool) -> bool {
        let mut i = 0;
        while let Some(n) = self.nodes.get(i) {
            if !meets(&n.all) {
                i = n.next as usize;
                continue;
            }
            for j in &self.order[n.run[0] as usize..n.run[1] as usize] {
                if meets(&self.boxes[*j as usize]) && is(*j as usize) {
                    return true;
                }
            }
            i += 1;
        }
        false
    }
}

// ---------------------------------------------------------------- spline surfaces

/// most pieces that one question may look at, and how often a piece is halved at most
#[allow(dead_code)] const MOST: usize = crate::numbers::DEFAULT.limit.most.solids_most_2 as usize;
#[allow(dead_code)] const DEEP: u8 = crate::numbers::DEFAULT.limit.most.solids_deep as u8;

/// A whole spline surface (not only the part that a face takes of it) covered by the hulls of its pieces: a piece lies among
/// its control points, as their weights are above 0. Pieces are halved where a question is not settled by the hull, and kept.
/// It tells that something is surely clear of the surface; that it is not, it does not tell
pub(crate) struct Cover<'a> {
    s: &'a SplineSurface,
    flat: [Vec<f64>; 2],
    /// the pieces between two knots each way: the numbers of their knots, and their boxes in a tree
    spans: Vec<[usize; 2]>,
    tree: Tree,
    /// the pieces in the form of Bezier, the halves behind the whole: `first[i]` is the place of span i (0: not made yet)
    pieces: RefCell<(Vec<Piece>, Vec<u32>)>,
}

/// control points with weights (x w, y w, z w, w), `wide` of them along v
struct Piece {
    net: Vec<[f64; 4]>,
    middle: Vec3,
    /// no point is farther from the middle
    reach: f64,
    halves: Option<[u32; 2]>,
    deep: u8,
}

impl Piece {
    fn new(net: Vec<[f64; 4]>, deep: u8) -> Piece {
        let all = net.iter().fold(NOWHERE, |mut b, p| { hold(&mut b, [p[0] / p[3], p[1] / p[3], p[2] / p[3]]); b });
        let middle: Vec3 = std::array::from_fn(|k| (all.0[k] + all.1[k]) / 2.0);
        let reach = net.iter().map(|p| { let d: Vec3 = std::array::from_fn(|k| p[k] / p[3] - middle[k]); dot3(d, d) }).fold(0.0, f64::max).sqrt();
        Piece { net, middle, reach, halves: None, deep }
    }
}

fn mixed(a: &[f64; 4], b: &[f64; 4], t: f64) -> [f64; 4] {
    std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
}

/// the control points of Bezier for the piece from knot k to the next one of a spline, from the p + 1 control points it has
/// there (de Boor's scheme with the two knots as arguments)
fn bezier(u: &[f64], p: usize, k: usize, own: &[[f64; 4]]) -> Vec<[f64; 4]> {
    (0..=p)
        .map(|j| {
            let mut d = own.to_vec();
            for r in 1..=p {
                let t = if r <= p - j { u[k] } else { u[k + 1] };
                for i in (r..=p).rev() {
                    let (lo, hi) = (u[k - p + i], u[k + 1 + i - r]);
                    d[i] = mixed(&d[i - 1], &d[i], (t - lo) / (hi - lo));
                }
            }
            d[p]
        })
        .collect()
}

impl<'a> Cover<'a> {
    pub fn new(s: &'a SplineSurface) -> Cover<'a> {
        let flat = [0, 1].map(|k| s.knots[k].iter().zip(&s.mults[k]).flat_map(|(x, &m)| std::iter::repeat(*x).take(m)).collect::<Vec<f64>>());
        let n = [s.points.len() / s.nv, s.nv];
        let own = [0, 1].map(|k| (s.degree[k]..n[k]).filter(|&i| flat[k][i + 1] > flat[k][i]).collect::<Vec<usize>>());
        let spans: Vec<[usize; 2]> = own[0].iter().flat_map(|&i| own[1].iter().map(move |&j| [i, j])).collect();
        let boxes = spans.iter().map(|&[i, j]| {
            let mut b = NOWHERE;
            for a in i - s.degree[0]..=i {
                s.points[a * s.nv + j - s.degree[1]..=a * s.nv + j].iter().for_each(|p| hold(&mut b, *p));
            }
            b
        });
        let tree = Tree::new(boxes.collect());
        Cover { s, flat, pieces: RefCell::new((Vec::new(), vec![0; spans.len()])), spans, tree }
    }

    fn piece(&self, span: usize) -> Piece {
        let ([p, q], [i, j]) = (self.s.degree, self.spans[span]);
        let at = |a: usize, b: usize| {
            let k = a * self.s.nv + b;
            let (x, w) = (self.s.points[k], self.s.weights.as_ref().map_or(1.0, |w| w[k]));
            [x[0] * w, x[1] * w, x[2] * w, w]
        };
        // along v in every row, then along u
        let rows: Vec<Vec<[f64; 4]>> = (i - p..=i).map(|a| bezier(&self.flat[1], q, j, &(j - q..=j).map(|b| at(a, b)).collect::<Vec<_>>())).collect();
        let columns: Vec<Vec<[f64; 4]>> = (0..=q).map(|b| bezier(&self.flat[0], p, i, &rows.iter().map(|r| r[b]).collect::<Vec<_>>())).collect();
        Piece::new((0..=p).flat_map(|a| columns.iter().map(move |c| c[a])).collect(), 0)
    }

    // the two halves of a piece, across its longer side
    fn halved(&self, of: &Piece) -> [Piece; 2] {
        let wide = self.s.degree[1] + 1;
        let rows: Vec<&[[f64; 4]]> = of.net.chunks(wide).collect();
        let long = |line: &mut dyn Iterator<Item = &[f64; 4]>| {
            let p: Vec<Vec3> = line.map(|p| [p[0] / p[3], p[1] / p[3], p[2] / p[3]]).collect();
            p.windows(2).map(|w| { let d = sub3(w[1], w[0]); dot3(d, d).sqrt() }).sum::<f64>()
        };
        let along_v = rows.iter().map(|r| long(&mut r.iter())).fold(0.0, f64::max);
        let along_u = (0..wide).map(|b| long(&mut rows.iter().map(|r| &r[b]))).fold(0.0, f64::max);
        let half = |line: Vec<[f64; 4]>| -> [Vec<[f64; 4]>; 2] {
            let mut d = line;
            let (mut a, mut z) = (vec![d[0]], vec![d[d.len() - 1]]);
            while d.len() > 1 {
                d = d.windows(2).map(|w| mixed(&w[0], &w[1], 0.5)).collect();
                a.push(d[0]);
                z.push(d[d.len() - 1]);
            }
            z.reverse();
            [a, z]
        };
        let nets = if along_v >= along_u {
            let h: Vec<[Vec<[f64; 4]>; 2]> = rows.iter().map(|r| half(r.to_vec())).collect();
            [0, 1].map(|k| h.iter().flat_map(|x| x[k].iter().copied()).collect::<Vec<_>>())
        } else {
            let h: Vec<[Vec<[f64; 4]>; 2]> = (0..wide).map(|b| half(rows.iter().map(|r| r[b]).collect())).collect();
            [0, 1].map(|k| (0..rows.len()).flat_map(|a| h.iter().map(move |x| (x, a))).map(|(x, a)| x[k][a]).collect::<Vec<_>>())
        };
        nets.map(|n| Piece::new(n, of.deep + 1))
    }

    // is `clear` true for pieces that cover the surface within m of the box q
    fn all_clear(&self, q: &Box3, m: f64, clear: impl Fn(&Piece) -> bool) -> bool {
        let mut todo: Vec<u32> = Vec::new();
        let mut held = self.pieces.borrow_mut();
        let (pieces, first) = &mut *held;
        self.tree.any(q, m, |i| {
            if first[i] == 0 {
                pieces.push(self.piece(i));
                first[i] = pieces.len() as u32;
            }
            todo.push(first[i] - 1);
            false
        });
        let mut looks = 0;
        while let Some(i) = todo.pop() {
            let p = &pieces[i as usize];
            if clear(p) {
                continue;
            }
            looks += 1;
            if p.deep >= int!(limit.most.solids_deep, u8) || looks > int!(limit.most.solids_most_2, usize) {
                return false;
            }
            let halves = match p.halves {
                Some(h) => h,
                None => {
                    let at = pieces.len() as u32;
                    let made = self.halved(p);
                    pieces.extend(made);
                    pieces[i as usize].halves = Some([at, at + 1]);
                    [at, at + 1]
                }
            };
            todo.extend(halves);
        }
        true
    }

    /// is every point of the surface surely at least r away from c. A hull that lies wholly beyond a plane at the distance r is
    /// clear: near the place where a ball touches the surface that settles it with few pieces
    pub fn clear_of_ball(&self, c: Vec3, r: f64) -> bool {
        self.all_clear(&(c, c), r, |p| {
            let d = sub3(p.middle, c);
            let l = dot3(d, d).sqrt();
            l - p.reach >= r || (l > 0.0 && p.net.iter().all(|q| (0..3).map(|k| (q[k] / q[3] - c[k]) * d[k]).sum::<f64>() >= r * l))
        })
    }

    /// does nothing of the surface come near: `near(p, r)` tells whether something lies within r of the point p; all of it lies in
    /// the box q
    pub fn clear_of(&self, q: &Box3, m: f64, near: impl Fn(Vec3, f64) -> bool) -> bool {
        self.all_clear(q, m, |p| !near(p.middle, p.reach + m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spline::SplineCurve;

    pub(super) struct Rng(pub u64);
    impl Rng {
        pub fn next(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
        pub fn point(&mut self, r: f64) -> Vec3 {
            std::array::from_fn(|_| r * (2.0 * self.next() - 1.0))
        }
        fn unit(&mut self) -> Vec3 {
            crate::sphere_torus::unit(self.point(1.0))
        }
    }

    #[test]
    fn the_tree_finds_what_a_look_at_all_finds() {
        let mut r = Rng(4711);
        for n in [0, 1, 5, 6, 7, 40, 700] {
            let boxes: Vec<Box3> = (0..n).map(|_| { let (p, s) = (r.point(10.0), r.next()); (p, std::array::from_fn(|k| p[k] + s * (k + 1) as f64 * 0.3)) }).collect();
            let t = Tree::new(boxes.clone());
            for _ in 0..60 {
                let (p, m) = (r.point(11.0), 0.5 * r.next());
                let q = (p, p.map(|x| x + 2.0 * r.next()));
                let mut found = vec![];
                assert!(!t.any(&q, m, |i| { found.push(i); false }));
                found.sort();
                assert_eq!(found, (0..n).filter(|i| !apart(&boxes[*i], &q, m)).collect::<Vec<_>>());
                // a ray: every box it surely goes through
                let d = r.unit();
                let mut met = vec![];
                t.along(p, d, |i| met.push(i));
                for (i, b) in boxes.iter().enumerate() {
                    let through = (1..400).any(|k| { let x: Vec3 = std::array::from_fn(|c| p[c] + d[c] * k as f64 * 0.1); !apart(&(x, x), b, 0.0) });
                    assert!(!through || met.contains(&i));
                }
            }
        }
    }

    #[test]
    fn a_box_holds_every_point_of_its_edge() {
        let mut r = Rng(99);
        for round in 0..400 {
            let (c, n) = (r.point(20.0), r.unit());
            let (x, y) = crate::sphere_torus::frame(n);
            let (rad, small) = (0.1 + 5.0 * r.next(), 0.05 + r.next());
            let at = |t: f64, a: f64, b: f64| -> Vec3 { std::array::from_fn(|i| c[i] + a * t.cos() * x[i] + b * t.sin() * y[i]) };
            let (s, t) = (7.0 * r.next(), 7.0 * r.next());
            let (v, w) = (VertexId(0), VertexId(1));
            let mut b = Body::empty();
            let scale = |v: Vec3, k: f64| v.map(|q| q * k);
            let (edge, ends) = match round % 8 {
                0 => (Edge::Circle { center: c, axis: n, radius: rad, vertex: v }, [at(s, rad, rad); 2]),
                1 => (Edge::Arc { from: v, to: w, center: c, axis: n, radius: rad }, [at(s, rad, rad), at(t, rad, rad)]),
                2 => (Edge::Ellipse { center: c, major: scale(x, rad + small), minor: scale(y, rad), vertex: v }, [at(s, rad + small, rad); 2]),
                3 => (Edge::EllipseArc { from: v, to: w, center: c, major: scale(x, rad + small), minor: scale(y, rad) }, [at(s, rad + small, rad), at(t, rad + small, rad)]),
                4 => {
                    let p = |t: f64| -> Vec3 { std::array::from_fn(|i| c[i] + small * t * t * x[i] + 2.0 * small * t * y[i]) };
                    (Edge::Parabola { from: v, to: w, apex: c, axis: n, refdir: x, focal: small }, [p(s - 3.0), p(s + t - 2.0)])
                }
                5 => {
                    let p = |t: f64| -> Vec3 { std::array::from_fn(|i| c[i] + rad * t.cosh() * x[i] + small * t.sinh() * y[i]) };
                    (Edge::Hyperbola { from: v, to: w, center: c, axis: n, refdir: x, a: rad, b: small }, [p(s / 3.0 - 1.0), p((s + t) / 3.0 - 0.9)])
                }
                6 => (Edge::Helix { from: v, to: w, angle: 3.0 * s, rise: t }, [c, [c[0] * (3.0 * s).cos() - c[1] * (3.0 * s).sin(), c[0] * (3.0 * s).sin() + c[1] * (3.0 * s).cos(), c[2] + t]]),
                _ => {
                    let degree = 1 + (round / 8) % 5;
                    let knots: Vec<f64> = (0..6).map(|k| k as f64 + 0.5 * r.next()).collect();
                    let mut mults = vec![1 + (round / 40) % degree; 6];
                    (mults[0], mults[5]) = (degree + 1, degree + 1);
                    let count = mults.iter().sum::<usize>() - degree - 1;
                    let weights = (round % 16 > 7).then(|| (0..count).map(|_| 0.2 + r.next()).collect());
                    let curve = SplineCurve { degree, points: (0..count).map(|_| r.point(9.0)).collect(), weights, knots: knots.clone(), mults, closed: false };
                    assert_eq!(curve.fault(), None);
                    let (a, z) = (knots[0] + (knots[5] - knots[0]) * r.next(), knots[0] + (knots[5] - knots[0]) * r.next());
                    let ends = [curve.point(a), curve.point(z)];
                    (Edge::Spline { from: v, to: w, curve: Box::new(curve), range: [a, z], meet: None }, ends)
                }
            };
            b.vertices = ends.to_vec();
            b.edges.push(edge);
            let hull = edge_box(&b, EdgeId(0));
            let points = if round % 8 == 6 {
                (0..=300).map(|k| crate::screw::helix_at(ends[0], 3.0 * s, t, k as f64 / 300.0)).collect()
            } else {
                b.edge_curve(EdgeId(0)).unwrap().samples(200)
            };
            for p in &points {
                assert!(!apart(&hull, &(*p, *p), 1e-9), "{:?}: {p:?} is not in {hull:?}", b.edges[0]);
            }
            // and it is no larger than it must be (but for the splines, the helix and the two that bend one way)
            if round % 8 < 4 {
                let own = box_of(&points);
                assert!((0..3).all(|k| (own.0[k] - hull.0[k]).abs() < 1e-3 * rad && (own.1[k] - hull.1[k]).abs() < 1e-3 * rad), "{:?}: {own:?} {hull:?}", b.edges[0]);
            }
        }
    }

    #[test]
    fn the_cover_lies_round_its_surface() {
        let mut r = Rng(2024);
        for round in 0..24 {
            let degree = [1 + round % 4, 1 + (round / 3) % 5];
            let line = |r: &mut Rng, p: usize| {
                let knots: Vec<f64> = (0..5).map(|k| k as f64 + 0.6 * r.next()).collect();
                let mut m: Vec<usize> = (0..5).map(|_| 1 + (r.next() * p as f64) as usize).collect();
                (m[0], m[4]) = (p + 1, p + 1);
                (knots, m)
            };
            let ((ku, mu), (kv, mv)) = (line(&mut r, degree[0]), line(&mut r, degree[1]));
            let (nu, nv) = (mu.iter().sum::<usize>() - degree[0] - 1, mv.iter().sum::<usize>() - degree[1] - 1);
            let points = (0..nu * nv).map(|k| { let q = r.point(0.8); [(k / nv) as f64 * 1.5 + q[0], (k % nv) as f64 * 1.5 + q[1], q[2]] }).collect();
            let weights = (round % 2 == 1).then(|| (0..nu * nv).map(|_| 0.3 + r.next()).collect());
            let s = SplineSurface { degree, nv, points, weights, knots: [ku, kv], mults: [mu, mv], closed: [false; 2] };
            assert_eq!(s.fault(), None);
            let (cover, mut patch) = (Cover::new(&s), crate::spline_surface::Patch::seeded(&s));
            // every piece is the surface there: a point of it lies in the ball round the piece, at every depth
            for i in 0..cover.spans.len() {
                let mut p = cover.piece(i);
                let u = [0, 1].map(|k| (cover.flat[k][cover.spans[i][k]], cover.flat[k][cover.spans[i][k] + 1]));
                for _ in 0..9 {
                    for _ in 0..20 {
                        // (somewhere on it: a mean of its corners by the weights of Bernstein is what `at` gives; here only the whole span)
                        if p.deep == 0 {
                            let x = patch.at([0, 1].map(|k| u[k].0 + (u[k].1 - u[k].0) * r.next())).p;
                            let d = sub3(x, p.middle);
                            assert!(dot3(d, d).sqrt() <= p.reach + 1e-9);
                        }
                    }
                    let corner = p.net[0];
                    let x = [corner[0] / corner[3], corner[1] / corner[3], corner[2] / corner[3]];
                    assert!(patch.nearest(x).1 < 1e-7, "the corner of a piece lies on the surface");
                    let k = usize::from(r.next() < 0.5);
                    let [a, b] = cover.halved(&p);
                    p = if k == 0 { a } else { b };
                }
            }
            // what it calls clear is clear, and a little more room settles it
            let mut settled = 0;
            for _ in 0..60 {
                let c: Vec3 = { let q = r.point(4.0); [q[0] + 3.0, q[1] + 3.0, q[2]] };
                let true_one = patch.nearest(c).1;
                assert!(!cover.clear_of_ball(c, true_one * 1.0001 + 1e-9));
                settled += u32::from(cover.clear_of_ball(c, true_one * 0.99));
                let lone = |p: Vec3, r: f64| { let d = sub3(p, c); dot3(d, d).sqrt() <= r };
                assert!(!cover.clear_of(&(c, c), true_one * 1.0001 + 1e-9, lone));
                assert!(cover.clear_of(&(c, c), true_one * 0.97, lone) || true_one < 0.05);
            }
            // (`nearest` is a search: here and there it finds a place that is not the nearest)
            assert!(settled >= 55, "{settled}");
        }
    }
}
