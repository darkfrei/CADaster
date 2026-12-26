//! A pull with one draft all round whose outline closes everywhere at the same height: the walls on both sides of every stroke of a letter
//! meet over its middle line, and the body ends in a ridge there instead of a flat top. `leaning` (lean.rs) follows an outline side by side
//! and has no way to end so; here the outer outline and its holes are taken together.
//!
//! At the distance d inwards every side has become a piece of a line in the middle, or a point (the round end of a stroke). When every piece
//! is met by another one running the other way, that net of lines is the ridge. The walls are the planes and cones that `leaning` would give.
use crate::boolean_any_trim::with_ends;
use crate::boolean_proof::proved_whole;
use crate::model::*;
use crate::outline::{Outline, Side};
use crate::outline_offset::Piece;
use std::f64::consts::{PI, TAU};

type P2 = [f64; 2];

/// a pull that ends in a ridge
#[derive(Clone, Debug)]
pub struct Ridged {
    /// standing on z = 0
    pub body: Body,
    /// where the walls meet: the pull is no higher
    pub height: f64,
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn len(a: P2) -> f64 {
    a[0].hypot(a[1])
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn up(p: P2, z: f64) -> Vec3 {
    [p[0], p[1], z]
}

// the sides of an outline with the material on their left
pub(crate) fn sides(o: &Outline, hole: bool) -> Option<Vec<Piece>> {
    let mut out: Vec<Piece> = match o {
        Outline::Circle { center, radius } => vec![Piece::Arc { c: *center, r: *radius, a: 0.0, turn: PI }, Piece::Arc { c: *center, r: *radius, a: PI, turn: PI }],
        Outline::Path(p) => (0..p.len()).map(|i| Piece::Seg(p[i], p[(i + 1) % p.len()])).collect(),
        Outline::Bent { start, sides } => {
            let mut p = *start;
            sides.iter().map(|s| Some(match s {
                Side::Line(q) => Piece::Seg(std::mem::replace(&mut p, *q), *q),
                Side::Arc { to, center, ccw } => {
                    let (u, v) = (sub(p, *center), sub(*to, *center));
                    let (a, b) = (u[1].atan2(u[0]), v[1].atan2(v[0]));
                    let turn = if *ccw { b - a } else { a - b }.rem_euclid(TAU);
                    p = *to;
                    Piece::Arc { c: *center, r: 0.5 * (len(u) + len(v)), a, turn: if *ccw { turn } else { -turn } }
                }
                Side::Curve(_) => return None,
            })).collect::<Option<_>>()?
        }
    };
    let area: f64 = out.iter().map(|p| {
        let (a, b) = (p.at(0.0), p.at(1.0));
        0.5 * cross(a, b) + if let Piece::Arc { r, turn, .. } = p { 0.5 * r * r * (turn - turn.sin()) } else { 0.0 }
    }).sum();
    if (area > 0.0) == hole {
        out.reverse();
        out = out.iter().map(Piece::back).collect();
    }
    Some(out)
}

// a side gone inwards by d; None: a point (its centre), or its radius was used up before
pub(crate) fn inwards(p: &Piece, d: f64) -> Option<Piece> {
    match p {
        Piece::Seg(a, b) => {
            let w = p.way(0.0);
            let n = [-w[1] * d, w[0] * d];
            Some(Piece::Seg([a[0] + n[0], a[1] + n[1]], [b[0] + n[0], b[1] + n[1]]))
        }
        Piece::Arc { c, r, a, turn } => {
            let r = r - d * turn.signum();
            (r > num!(length.lies_on.lean_near)).then_some(Piece::Arc { c: *c, r, a: *a, turn: *turn })
        }
    }
}

fn smooth(p: &Piece, q: &Piece) -> bool {
    let (u, v) = (p.way(1.0), q.way(0.0));
    cross(u, v).abs() < num!(angle.parallel.boolean) && dot(u, v) > 0.0
}

// where the corner between two sides is after d: followed in steps, so that it never jumps to another place where they meet
fn corner(p: &Piece, q: &Piece, d: f64) -> Option<P2> {
    let start = p.at(1.0);
    if smooth(p, q) {
        let w = p.way(1.0);
        return Some([start[0] - w[1] * d, start[1] + w[0] * d]);
    }
    let steps = int!(samples.along.ridge);
    let mut at = start;
    for k in 1..=steps {
        let d = d * f64::from(k) / num!(samples.along.ridge);
        at = match (inwards(p, d), inwards(q, d)) {
            (Some(a), Some(b)) => a.meets(&b, num!(length.same_point.geom_tol)).into_iter().min_by(|x, y| len(sub(*x, at)).total_cmp(&len(sub(*y, at))))?,
            (None, _) if k == steps => if let Piece::Arc { c, .. } = p { *c } else { return None },
            (_, None) if k == steps => if let Piece::Arc { c, .. } = q { *c } else { return None },
            _ => return None,
        };
    }
    Some(at)
}

struct Net {
    /// the corner at the beginning of every side, loop by loop
    at: Vec<Vec<usize>>,
    nodes: Vec<P2>,
    /// of every side the pieces of the ridge it ends in, along the side: node to node, and the number of the edge with its sense
    along: Vec<Vec<Vec<(usize, bool)>>>,
    edges: Vec<(usize, usize, Piece)>,
}

// the net of lines at the distance d, when everything closes there
fn net(loops: &[Vec<Piece>], d: f64) -> Option<Net> {
    let near = num!(length.same_point.model_find);
    let mut n = Net { at: vec![], nodes: vec![], along: vec![], edges: vec![] };
    for l in loops {
        let mut at = vec![];
        for i in 0..l.len() {
            let p = corner(&l[(i + l.len() - 1) % l.len()], &l[i], d)?;
            let k = n.nodes.iter().position(|q| len(sub(*q, p)) <= near).unwrap_or_else(|| { n.nodes.push(p); n.nodes.len() - 1 });
            at.push(k);
        }
        n.at.push(at);
    }
    // the sides as they are there, cut at the nodes that lie on them
    let mut open: Vec<(usize, usize, Piece, usize, usize, usize)> = vec![];
    for (j, l) in loops.iter().enumerate() {
        n.along.push(vec![vec![]; l.len()]);
        for (i, side) in l.iter().enumerate() {
            let (u, v) = (n.at[j][i], n.at[j][(i + 1) % l.len()]);
            let whole = match (side, inwards(side, d)) {
                (_, None) => { if u != v { return None } continue }
                (Piece::Seg(..), Some(_)) if u == v => continue,
                (Piece::Seg(..), Some(p)) => {
                    let s = Piece::Seg(n.nodes[u], n.nodes[v]);
                    // (it must still run forward)
                    if dot(s.way(0.0), p.way(0.0)) <= 0.0 { return None }
                    s
                }
                (Piece::Arc { c, turn, .. }, Some(Piece::Arc { r, .. })) => {
                    let (x, y) = (sub(n.nodes[u], *c), sub(n.nodes[v], *c));
                    let (a, b) = (x[1].atan2(x[0]), y[1].atan2(y[0]));
                    let t = if *turn > 0.0 { (b - a).rem_euclid(TAU) } else { -(a - b).rem_euclid(TAU) };
                    if t.abs() * r <= near || (t - turn).abs() > PI { if u == v { continue } return None }
                    Piece::Arc { c: *c, r, a, turn: t }
                }
                _ => return None,
            };
            let mut cuts: Vec<(f64, usize)> = (0..n.nodes.len()).filter_map(|k| whole.param(n.nodes[k], near).map(|t| (t, k))).collect();
            cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            cuts.dedup_by_key(|c| c.1);
            if cuts.first()?.1 != u || cuts.last()?.1 != v {
                return None;
            }
            for (m, w) in cuts.windows(2).enumerate() {
                open.push((w[0].1, w[1].1, whole.part(w[0].0, w[1].0), j, i, m));
            }
        }
    }
    // every piece and the one that runs against it
    let mut used = vec![false; open.len()];
    for x in 0..open.len() {
        if used[x] {
            continue;
        }
        let y = (x + 1..open.len()).find(|y| !used[*y] && open[*y].0 == open[x].1 && open[*y].1 == open[x].0 && len(sub(open[*y].2.at(0.5), open[x].2.at(0.5))) <= near)?;
        (used[x], used[y]) = (true, true);
        n.edges.push((open[x].0, open[x].1, open[x].2));
        let e = n.edges.len() - 1;
        for (o, back) in [(x, false), (y, true)] {
            let (_, _, _, j, i, m) = open[o];
            let list = &mut n.along[j][i];
            if list.len() <= m {
                list.resize(m + 1, (usize::MAX, false));
            }
            list[m] = (e, back);
        }
    }
    (!n.edges.is_empty()).then_some(n)
}

// distances at which something closes: a round end, two walls that face each other
pub(crate) fn guesses(loops: &[Vec<Piece>], most: f64) -> Vec<f64> {
    let all: Vec<&Piece> = loops.iter().flatten().collect();
    let mut d: Vec<f64> = vec![];
    for (i, p) in all.iter().enumerate() {
        if let Piece::Arc { r, turn, .. } = p {
            if *turn > 0.0 {
                d.push(*r);
            }
        }
        for q in &all[i + 1..] {
            match (p, q) {
                (Piece::Seg(a, _), Piece::Seg(b, _)) if cross(p.way(0.0), q.way(0.0)).abs() < num!(angle.parallel.boolean) && dot(p.way(0.0), q.way(0.0)) < 0.0 => d.push(0.5 * cross(p.way(0.0), sub(*b, *a))),
                (Piece::Arc { c, r, turn, .. }, Piece::Arc { c: e, r: s, turn: t, .. }) if len(sub(*c, *e)) <= num!(length.same_point.model_find) && turn * t < 0.0 => d.push(0.5 * (r - s).abs()),
                _ => {}
            }
        }
    }
    d.retain(|x| *x > num!(length.smallest_size.lean_near) && *x <= most + num!(length.lies_on.lean_near));
    d.sort_by(f64::total_cmp);
    d.dedup_by(|a, b| (*a - *b).abs() <= num!(length.same_point.model_find));
    d.truncate(int!(limit.most.ridge, usize));
    d
}

/// The body over an outline and the holes in it, all walls leaning inwards by the same draft (degrees), when they all meet in a ridge at the
/// height or below it. None: they do not meet so, or something of it could not be made and proved
pub fn to_ridge(outer: &Outline, holes: &[Outline], height: f64, degrees: f64) -> Option<Ridged> {
    if !(height > 0.0 && height.is_finite() && degrees > num!(angle.full_turn.boolean) && degrees < num!(angle.limit.lean_leaning)) {
        return None;
    }
    let k = degrees.to_radians().tan();
    let mut loops = vec![sides(outer, false)?];
    for h in holes {
        loops.push(sides(h, true)?);
    }
    guesses(&loops, height * k).into_iter().find_map(|d| {
        let n = net(&loops, d)?;
        built(&loops, &n, d / k, degrees).map(|body| Ridged { body, height: d / k })
    })
}

// The edge between a plane and a cone, or two cones, that lean alike: it lies in a plane (two such cones differ by something linear), so it
// is a conic of the plane and one of the cones
fn bent(p: &Piece, q: &Piece, z: f64, k: f64, ends: [Vec3; 2]) -> Option<Edge> {
    // a cone: its middle, its radius at z = 0, and whether that shrinks (1) or grows (-1)
    let cone = |p: &Piece| if let Piece::Arc { c, r, turn, .. } = p { Some((*c, *r, turn.signum())) } else { None };
    let flat = |p: &Piece| if let Piece::Seg(a, _) = p { let w = p.way(0.0); let l = (1.0 + k * k).sqrt(); Some((up(*a, 0.0), [w[1] / l, -w[0] / l, k / l])) } else { None };
    let (c, r, s) = cone(p).or_else(|| cone(q))?;
    let (o, n) = match (flat(p).or_else(|| flat(q)), cone(q)) {
        (Some(x), _) => x,
        (None, Some((e, t, u))) => {
            // |x - c|^2 - (r - s k z)^2 = |x - e|^2 - (t - u k z)^2
            let n = [2.0 * (e[0] - c[0]), 2.0 * (e[1] - c[1]), 2.0 * k * (r * s - t * u)];
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if l <= num!(length.zero_edge.boolean) { return None }
            (ends[0], n.map(|v| v / l))
        }
        _ => return None,
    };
    // places in between, and is it straight
    let some: Vec<Vec3> = (1..int!(samples.along.ridge)).map(|i| f64::from(i) / num!(samples.along.ridge)).map(|t| corner(p, q, t * z * k).map(|x| up(x, t * z))).collect::<Option<_>>()?;
    let chord = |t: f64| -> Vec3 { std::array::from_fn(|i| ends[0][i] + t * (ends[1][i] - ends[0][i])) };
    if some.iter().all(|x| (0..3).all(|i| (chord(x[2] / z)[i] - x[i]).abs() <= num!(length.lies_on.boolean))) {
        return Some(Edge::Line { from: VertexId(0), to: VertexId(0) });
    }
    crate::lean::conic(o, n, up(c, s * r / k), [0.0, 0.0, -s], (k, 0.0), ends, &some)
}

fn built(loops: &[Vec<Piece>], n: &Net, z: f64, degrees: f64) -> Option<Body> {
    let mut b = Body::empty();
    let half = degrees.to_radians();
    let top: Vec<VertexId> = n.nodes.iter().map(|p| b.push_vertex(up(*p, z))).collect();
    let ridge: Vec<EdgeId> = n.edges.iter().map(|(u, v, p)| {
        let (from, to) = (top[*u], top[*v]);
        b.push_edge(match p {
            Piece::Seg(..) => Edge::Line { from, to },
            Piece::Arc { c, r, turn, .. } => Edge::Arc { from, to, center: up(*c, z), axis: [0.0, 0.0, turn.signum()], radius: *r },
        })
    }).collect();
    let mut floor: Vec<Loop> = vec![];
    for (j, l) in loops.iter().enumerate() {
        let m = l.len();
        let feet: Vec<VertexId> = l.iter().map(|p| b.push_vertex(up(p.at(0.0), 0.0))).collect();
        let foot: Vec<EdgeId> = (0..m).map(|i| {
            let (from, to) = (feet[i], feet[(i + 1) % m]);
            b.push_edge(match &l[i] {
                Piece::Seg(..) => Edge::Line { from, to },
                Piece::Arc { c, r, turn, .. } => Edge::Arc { from, to, center: up(*c, 0.0), axis: [0.0, 0.0, turn.signum()], radius: *r },
            })
        }).collect();
        // the edges that go up: straight where the sides run on smoothly, else where the two walls cross
        let mut rise = vec![];
        for i in 0..m {
            let (from, to) = (feet[i], top[n.at[j][i]]);
            let (p, q) = (&l[(i + m - 1) % m], &l[i]);
            let e = if smooth(p, q) || matches!((p, q), (Piece::Seg(..), Piece::Seg(..))) { Edge::Line { from, to } } else { with_ends(bent(p, q, z, half.tan(), [b.pos(from), b.pos(to)])?, from, to) };
            rise.push(b.push_edge(e));
        }
        for i in 0..m {
            let mut rim: Loop = vec![(foot[i], false), (rise[(i + 1) % m], false)];
            rim.extend(n.along[j][i].iter().rev().map(|(e, back)| (ridge[*e], !back)));
            rim.push((rise[i], true));
            let (surface, outward) = match &l[i] {
                Piece::Seg(a, _) => {
                    let w = l[i].way(0.0);
                    (Surface::Plane { origin: up(*a, 0.0), normal: [w[1] * half.cos(), -w[0] * half.cos(), half.sin()] }, true)
                }
                Piece::Arc { c, r, turn, .. } => (Surface::Cone { origin: up(*c, 0.0), axis: [0.0, 0.0, -turn.signum()], radius: *r, half_angle: half }, *turn > 0.0),
            };
            b.push_face(Face { surface, outward, outer: rim, inner: vec![] });
        }
        floor.push(foot.iter().rev().map(|e| (*e, true)).collect());
    }
    let outer = floor.remove(0);
    b.push_face(Face { surface: Surface::Plane { origin: b.pos(b.edge_ends(outer[0].0, false).0), normal: [0.0, 0.0, -1.0] }, outward: true, outer, inner: floor });
    let v = proved_whole(&b);
    (v.ok()? > 0.0).then_some(b)
}
