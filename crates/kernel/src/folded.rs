// block 12: a sheet with flanges bent on chosen sides (see PASSPORT-folded.md)
//
// The body is described by its FLAT pieces (polygons of the sheet) and the bends between them.
// This file holds the public types, the checks of the input (`Tree`), and the placement of every
// piece and bend in space (`Geo`). The overlap test is in folded_clear.rs, the boundary model in
// folded_build.rs, the flat blank in folded_flat.rs.

use crate::geom::{dist, signed_area};
use crate::model::Body;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::validate::{check_path, finite};

pub(crate) type V3 = [f64; 3];

/// a flat piece bent up from a side of its parent piece (the plate, or another flange)
#[derive(Clone, Debug, PartialEq)]
pub struct Flange {
    /// the side of the parent polygon it grows from: from point `side` to the next point
    pub side: usize,
    /// the bend runs along that side from `from` to `to`, mm from the first point of the
    /// side (0 <= from < to <= length of the side)
    pub from: f64,
    pub to: f64,
    /// degrees, 0 < |angle| < 180: above 0 the sheet is bent towards its UPPER face,
    /// below 0 towards its lower face
    pub angle: f64,
    /// the inside radius of the bend, > 0
    pub radius: f64,
    /// the flat piece after the bend, a closed simple polygon in (s, w): s runs along the
    /// parent side from its first point (the same s as `from` and `to`), w runs along the
    /// sheet away from the END of the bend. It must have ONE whole side that is exactly
    /// the segment (from, 0)-(to, 0) (in either direction); every other point has w > 0.
    /// The polygon may be wider or narrower than the bend elsewhere, and may be given
    /// clockwise or counter-clockwise.
    ///
    /// Parent material beside the bend (tabs and slits, block 14): the parent polygon may
    /// reach beyond the line of the side the bend sits on (on its outer side), but only
    /// outside the strip of the bend. Exactly: a parent edge that reaches more than 1e-7
    /// beyond that line must have, along all of its part beyond the line, a position along
    /// the side (the same s as `from`, `to`) of at most `from - 1e-6` or at least
    /// `to + 1e-6`, else `Unsupported`.
    /// Edges are tested, not points, so an edge that bridges over the bend is refused even
    /// when its end points lie beside it; a slit narrower than 1e-6 (a tab touching the
    /// bend) is refused. Material beside the strip is free: whether the bent child, its
    /// bends or flanges run into such a tab is decided by the self-contact test as for any
    /// other two parts (`SelfOverlap`).
    pub outline: Vec<[f64; 2]>,
    /// flanges of this piece: `side` counts the sides of `outline` as given
    pub flanges: Vec<Flange>,
}

/// the flat blank the body is cut from
#[derive(Clone, Debug, PartialEq)]
pub struct Blank {
    /// the outer outline, counter-clockwise, in the coordinates of the plate
    pub outline: Vec<[f64; 2]>,
    /// the bend lines (the middle line of every bend zone): from, to, the angle of the bend
    /// (degrees, as given, with its sign)
    pub bends: Vec<([f64; 2], [f64; 2], f64)>,
}

/// the folded body. `base` is the plate: a closed simple polygon in the plane z = 0 (either
/// direction), the sheet lies between z = 0 (lower face) and z = thickness (upper face).
pub fn folded(base: &[[f64; 2]], thickness: f64, flanges: &[Flange]) -> Result<Body, Refusal> {
    let tree = Tree::parse(base, thickness, flanges, None)?;
    let geo = Geo::new(&tree, thickness);
    crate::folded_clear::check_clear(&tree, &geo, thickness)?;
    crate::folded_build::build(&tree, &geo, thickness)
}

/// the flat blank the body is cut from. `k`: where the fibre that keeps its length lies,
/// from the inside of the bend, as a part of the thickness (0 < k <= 1): a bend of angle a
/// (radians) takes a strip of the flat sheet that is |a| (radius + k thickness) wide.
pub fn develop(base: &[[f64; 2]], thickness: f64, flanges: &[Flange], k: f64) -> Result<Blank, Refusal> {
    let tree = Tree::parse(base, thickness, flanges, Some(k))?;
    crate::folded_flat::develop(&tree, thickness, k)
}

// ---------------------------------------------------------------------------------------
// vector helpers

pub(crate) fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub(crate) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(crate) fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub(crate) fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(crate) fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub(crate) fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
pub(crate) fn unit(a: V3) -> V3 {
    let l = len(a);
    if l > 0.0 {
        mul(a, 1.0 / l)
    } else {
        a
    }
}

// ---------------------------------------------------------------------------------------
// the checked input

/// one flat piece: the plate (index 0) or the polygon of a flange
pub(crate) struct Node {
    /// the polygon in the coordinates of the piece (plate: x, y; flange: s, w), as given
    pub pts: Vec<[f64; 2]>,
    /// index of the bend that leads to this piece
    pub bend: Option<usize>,
    /// the side of `pts` that is the joint to the parent bend (0 for the plate: unused)
    pub joint: usize,
    /// the bends that start on sides of this piece
    pub kids: Vec<usize>,
    /// is the polygon counter-clockwise in its own coordinates
    pub ccw: bool,
}

pub(crate) struct Bend {
    pub parent: usize,
    pub child: usize,
    pub side: usize,
    pub from: f64,
    pub to: f64,
    pub deg: f64,
    pub alpha: f64,
    pub radius: f64,
    pub cos: f64,
    pub sin: f64,
}

pub(crate) struct Tree {
    pub nodes: Vec<Node>,
    pub bends: Vec<Bend>,
}

#[allow(dead_code)] const MAX_NODES: usize = crate::numbers::DEFAULT.limit.most.folded_max_nodes as usize;
#[allow(dead_code)] const MAX_COORD: f64 = crate::numbers::DEFAULT.limit.largest_size.folded_max_coord;
#[allow(dead_code)] pub(crate) const JOINT_TOL: f64 = crate::numbers::DEFAULT.length.same_point.folded_joint_tol;
#[allow(dead_code)] const SNAP: f64 = crate::numbers::DEFAULT.length.same_point.folded_snap;
#[allow(dead_code)] pub(crate) const MIN_CUT: f64 = crate::numbers::DEFAULT.length.smallest_size.folded_min_cut;
#[allow(dead_code)] const MIN_THICK: f64 = crate::numbers::DEFAULT.length.smallest_size.folded_min_thick;
#[allow(dead_code)] const MIN_ARC: f64 = crate::numbers::DEFAULT.length.smallest_size.folded_min_arc;

impl Node {
    pub fn side(&self, i: usize) -> ([f64; 2], [f64; 2]) {
        (self.pts[i], self.pts[(i + 1) % self.pts.len()])
    }

    pub fn side_len(&self, i: usize) -> f64 {
        let (a, b) = self.side(i);
        dist(a, b)
    }

    /// unit direction of side i and the unit vector square to it pointing away from the inside
    pub fn side_frame(&self, i: usize) -> ([f64; 2], [f64; 2]) {
        let (a, b) = self.side(i);
        let l = dist(a, b);
        let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        let o = if self.ccw { [d[1], -d[0]] } else { [-d[1], d[0]] };
        (d, o)
    }
}

fn sin_cos(deg: f64) -> (f64, f64) {
    if deg == 90.0 {
        (1.0, 0.0)
    } else if deg == -90.0 {
        (-1.0, 0.0)
    } else {
        deg.to_radians().sin_cos()
    }
}

impl Tree {
    /// all checks, in the order of the specification: NotFinite, NotPositive, the outline
    /// refusals, Unsupported
    pub fn parse(base: &[[f64; 2]], thickness: f64, flanges: &[Flange], k: Option<f64>) -> Result<Tree, Refusal> {
        // flatten without recursion (parents before children)
        let mut items: Vec<(&[[f64; 2]], Option<&Flange>, Option<usize>)> = vec![(base, None, None)];
        let mut stack: Vec<(usize, &Flange)> = Vec::new();
        for f in flanges.iter().rev() {
            stack.push((0, f));
        }
        while let Some((parent, f)) = stack.pop() {
            if items.len() >= int!(limit.most.folded_max_nodes, usize) {
                return Err(Refusal::Unsupported);
            }
            items.push((&f.outline, Some(f), Some(parent)));
            let me = items.len() - 1;
            for g in f.flanges.iter().rev() {
                stack.push((me, g));
            }
        }
        // NotFinite
        let fin = |v: f64| v.is_finite();
        if !fin(thickness) || k.map_or(false, |k| !fin(k)) {
            return Err(Refusal::NotFinite);
        }
        for (pts, f, _) in &items {
            if !finite(&Outline::Path(pts.to_vec())) {
                return Err(Refusal::NotFinite);
            }
            if let Some(f) = f {
                if !(fin(f.from) && fin(f.to) && fin(f.angle) && fin(f.radius)) {
                    return Err(Refusal::NotFinite);
                }
            }
        }
        // NotPositive
        if thickness <= 0.0 || k.map_or(false, |k| k <= 0.0 || k > 1.0) {
            return Err(Refusal::NotPositive);
        }
        for (_, f, _) in &items {
            if let Some(f) = f {
                if f.radius <= 0.0 || f.to <= f.from {
                    return Err(Refusal::NotPositive);
                }
            }
        }
        // numbers so large that the arithmetic below would no longer be exact
        let big = |v: f64| v.abs() > num!(limit.largest_size.folded_max_coord);
        if big(thickness) || items.iter().any(|(pts, f, _)| pts.iter().any(|q| big(q[0]) || big(q[1])) || f.map_or(false, |f| big(f.from) || big(f.to) || big(f.angle) || big(f.radius))) {
            return Err(Refusal::Unsupported);
        }
        // the outline refusals of prism
        for (pts, _, _) in &items {
            check_path(&Outline::Path(pts.to_vec()))?;
        }
        // Unsupported
        if thickness < num!(length.smallest_size.folded_min_thick) {
            return Err(Refusal::Unsupported);
        }
        let mut nodes: Vec<Node> = Vec::with_capacity(items.len());
        let mut bends: Vec<Bend> = Vec::new();
        for (idx, (pts, f, parent)) in items.iter().enumerate() {
            let mut pts = pts.to_vec();
            let ccw = signed_area(&pts) > 0.0;
            let mut node = Node { pts: Vec::new(), bend: None, joint: 0, kids: Vec::new(), ccw };
            if let (Some(f), Some(pi)) = (f, parent) {
                let p = &nodes[*pi];
                if f.side >= p.pts.len() {
                    return Err(Refusal::Unsupported);
                }
                let deg = f.angle;
                if !(deg.abs() > 0.0 && deg.abs() < 180.0) {
                    return Err(Refusal::Unsupported);
                }
                let alpha = deg.to_radians();
                if alpha.abs() * f.radius < num!(length.smallest_size.folded_min_arc) {
                    return Err(Refusal::Unsupported);
                }
                // the joint side of a piece is glued to its own bend: nothing grows from it
                if p.bend.is_some() && f.side == p.joint {
                    return Err(Refusal::Unsupported);
                }
                let l = p.side_len(f.side);
                if f.from < -num!(length.lies_on.folded_snap) || f.to > l + num!(length.lies_on.folded_snap) {
                    return Err(Refusal::Unsupported);
                }
                let (from, to) = (f.from.max(0.0), f.to.min(l));
                if to - from < num!(length.smallest_size.folded_min_cut) {
                    return Err(Refusal::Unsupported);
                }
                // the joint side of the outline
                let m = pts.len();
                let near = |q: [f64; 2], s: f64| (q[0] - s).abs() <= num!(length.same_point.folded_joint_tol) && q[1].abs() <= num!(length.same_point.folded_joint_tol);
                let mut joint = None;
                for i in 0..m {
                    let (a, b) = (pts[i], pts[(i + 1) % m]);
                    if (near(a, f.from) && near(b, f.to)) || (near(a, f.to) && near(b, f.from)) {
                        if joint.is_some() {
                            return Err(Refusal::Unsupported);
                        }
                        joint = Some(i);
                    }
                }
                let Some(j) = joint else { return Err(Refusal::Unsupported) };
                for (i, q) in pts.iter().enumerate() {
                    if i != j && i != (j + 1) % m && q[1] <= num!(length.lies_on.folded_joint_tol) {
                        return Err(Refusal::Unsupported);
                    }
                }
                // snap the two joint points exactly onto the bend
                let (qa, qb) = (pts[j], pts[(j + 1) % m]);
                let first_is_from = (qa[0] - f.from).abs() <= (qa[0] - f.to).abs();
                pts[j] = [if first_is_from { from } else { to }, 0.0];
                pts[(j + 1) % m] = [if first_is_from { to } else { from }, 0.0];
                let _ = qb;
                // parent material beyond the line of the side (tabs beside the bend) must
                // keep clear of the strip of the bend: a parent EDGE that reaches more than
                // JOINT_TOL beyond the line may not come, with its part beyond the line
                // (o >= 0), within MIN_CUT of [from, to] along the side (see `Flange`)
                if crate::folded_tabs::blocks_strip(p, f.side, from, to) {
                    return Err(Refusal::Unsupported);
                }
                let (s, c) = sin_cos(deg);
                let bi = bends.len();
                bends.push(Bend { parent: *pi, child: idx, side: f.side, from, to, deg, alpha, radius: f.radius, cos: c, sin: s });
                node.bend = Some(bi);
                node.joint = j;
                nodes[*pi].kids.push(bi);
            }
            node.pts = pts;
            node.ccw = signed_area(&node.pts) > 0.0;
            nodes.push(node);
        }
        let tree = Tree { nodes, bends };
        tree.check_sides()?;
        Ok(tree)
    }

    // the bends of one side must not share more than a point, and the cut points of a side
    // must not lie closer than MIN_CUT (but equal ones are fine)
    fn check_sides(&self) -> Result<(), Refusal> {
        for (ni, n) in self.nodes.iter().enumerate() {
            let _ = ni;
            for side in 0..n.pts.len() {
                let mut ivs: Vec<(f64, f64)> = n.kids.iter().map(|&b| &self.bends[b]).filter(|b| b.side == side).map(|b| (b.from, b.to)).collect();
                if ivs.is_empty() {
                    continue;
                }
                ivs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                for w in ivs.windows(2) {
                    if w[1].0 < w[0].1 - num!(length.contact.folded_snap) {
                        return Err(Refusal::Unsupported);
                    }
                }
                let l = n.side_len(side);
                let mut cuts = vec![0.0, l];
                for iv in &ivs {
                    cuts.push(iv.0);
                    cuts.push(iv.1);
                }
                cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                for w in cuts.windows(2) {
                    let d = w[1] - w[0];
                    if d > num!(length.same_point.folded_snap) && d < num!(length.smallest_size.folded_min_cut) {
                        return Err(Refusal::Unsupported);
                    }
                }
            }
        }
        Ok(())
    }

    /// the bends that start on a side of a node
    pub fn kids_on(&self, node: usize, side: usize) -> Vec<usize> {
        self.nodes[node].kids.iter().copied().filter(|&b| self.bends[b].side == side).collect()
    }

    /// the sorted distinct cut points along a side (0 and the length included)
    pub fn cuts(&self, node: usize, side: usize) -> Vec<f64> {
        let l = self.nodes[node].side_len(side);
        let mut c = vec![0.0, l];
        for b in self.kids_on(node, side) {
            c.push(self.bends[b].from);
            c.push(self.bends[b].to);
        }
        c.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut out: Vec<f64> = Vec::new();
        for v in c {
            if out.last().map_or(true, |&p| v - p > num!(length.same_point.folded_snap)) {
                out.push(v);
            }
        }
        let last = out.len() - 1;
        out[last] = l;
        out
    }
}

// ---------------------------------------------------------------------------------------
// placement in space

#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    pub o: V3,
    pub x: V3,
    pub y: V3,
    pub n: V3,
}

impl Frame {
    /// the point at (u, v) in the plane of the piece and the height h above its lower face
    pub fn at(&self, u: f64, v: f64, h: f64) -> V3 {
        [
            self.o[0] + u * self.x[0] + v * self.y[0] + h * self.n[0],
            self.o[1] + u * self.x[1] + v * self.y[1] + h * self.n[1],
            self.o[2] + u * self.x[2] + v * self.y[2] + h * self.n[2],
        ]
    }
}

/// the rolled part of one bend: the point at (s, theta, rho) is `axis0 + s e + rho (u0 cos theta
/// + o sin theta)`; theta runs from 0 (the start rectangle on the parent) to `sweep`
#[derive(Clone, Copy, Debug)]
pub(crate) struct BendGeo {
    pub axis0: V3,
    pub e: V3,
    pub u0: V3,
    pub o: V3,
    pub sweep: f64,
    pub r: f64,
}

impl BendGeo {
    pub fn point(&self, s: f64, theta: f64, rho: f64) -> V3 {
        let (st, ct) = theta.sin_cos();
        let u: V3 = std::array::from_fn(|i| self.u0[i] * ct + self.o[i] * st);
        std::array::from_fn(|i| self.axis0[i] + s * self.e[i] + rho * u[i])
    }

    /// the point of the axis at s
    pub fn axis_at(&self, s: f64) -> V3 {
        add(self.axis0, mul(self.e, s))
    }
}

pub(crate) struct Geo {
    pub frames: Vec<Frame>,
    pub bends: Vec<BendGeo>,
}

impl Geo {
    pub fn new(tree: &Tree, t: f64) -> Geo {
        let mut frames: Vec<Frame> = Vec::with_capacity(tree.nodes.len());
        frames.push(Frame { o: [0.0; 3], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], n: [0.0, 0.0, 1.0] });
        let mut bends: Vec<BendGeo> = Vec::with_capacity(tree.bends.len());
        for b in &tree.bends {
            let pf = frames[b.parent];
            let p = &tree.nodes[b.parent];
            let (a2, _) = p.side(b.side);
            let (d2, o2) = p.side_frame(b.side);
            let a3 = pf.at(a2[0], a2[1], 0.0);
            let e = unit(add(mul(pf.x, d2[0]), mul(pf.y, d2[1])));
            let o = unit(add(mul(pf.x, o2[0]), mul(pf.y, o2[1])));
            let n = pf.n;
            let (c, s) = (b.cos, b.sin);
            let wdir = add(mul(o, c), mul(n, s));
            let nc = sub(mul(n, c), mul(o, s));
            let r = b.radius;
            let (origin, axis0, u0) = if b.alpha > 0.0 {
                (add(a3, mul(sub(n, nc), t + r)), add(a3, mul(n, t + r)), mul(n, -1.0))
            } else {
                (add(a3, mul(sub(nc, n), r)), sub(a3, mul(n, r)), n)
            };
            frames.push(Frame { o: origin, x: e, y: wdir, n: nc });
            bends.push(BendGeo { axis0, e, u0, o, sweep: b.alpha.abs(), r });
        }
        Geo { frames, bends }
    }
}
