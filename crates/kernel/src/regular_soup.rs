// well shaped triangles for a mesh that has no body behind it: the standard bolts and nuts with their real thread (fastener.rs) are
// made as columns of triangles, long ones on the head and the shank. The mesh is taken apart along its sharp lines; pieces of planes,
// cylinders and cones round Z get the regular nets of regular_mesh.rs, the others (flanks of a thread, its run-out) even triangles
// on the surface of the mesh given.

use crate::geom::{cross3, dot3, sub3};
use crate::mesh::Mesh;
use crate::patch_mesh::{Skin, V3};
use crate::refusal::Refusal;
use crate::regular_mesh::{far, len, packed, shaped, tidy, Caps, Field, First, Kind, RegularAsk, Under};
use std::collections::HashMap;

/// a piece of a mesh as a surface to stand on
pub(crate) struct Fine {
    p: Vec<V3>,
    t: Vec<[u32; 3]>,
    n: Vec<V3>,
    // the triangles at every point
    at: Vec<Vec<u32>>,
}

fn normal(p: [V3; 3]) -> V3 {
    let n = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
    n.map(|x| x / len(n).max(num!(guard.division.mesh)))
}

// the point of a triangle nearest to q
fn nearest([a, b, c]: [V3; 3], q: V3) -> V3 {
    let (ab, ac, aq) = (sub3(b, a), sub3(c, a), sub3(q, a));
    let (d00, d01, d11, d20, d21) = (dot3(ab, ab), dot3(ab, ac), dot3(ac, ac), dot3(aq, ab), dot3(aq, ac));
    let d = d00 * d11 - d01 * d01;
    if d > 0.0 {
        let (v, w) = ((d11 * d20 - d01 * d21) / d, (d00 * d21 - d01 * d20) / d);
        if v >= 0.0 && w >= 0.0 && v + w <= 1.0 {
            return std::array::from_fn(|i| a[i] + v * ab[i] + w * ac[i]);
        }
    }
    let on = |a: V3, b: V3| -> V3 {
        let d = sub3(b, a);
        let t = (dot3(sub3(q, a), d) / dot3(d, d).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
        std::array::from_fn(|i| a[i] + t * d[i])
    };
    [on(a, b), on(b, c), on(c, a)].into_iter().min_by(|x, y| far(*x, q).total_cmp(&far(*y, q))).unwrap_or(a)
}

impl Fine {
    fn new(m: &Mesh, list: &[usize]) -> Fine {
        let mut own: HashMap<u32, u32> = HashMap::new();
        let mut p = Vec::new();
        let t: Vec<[u32; 3]> = list.iter().map(|i| m.triangles[*i].map(|k| *own.entry(k).or_insert_with(|| { p.push(m.points[k as usize]); p.len() as u32 - 1 }))).collect();
        let mut at = vec![Vec::new(); p.len()];
        for (i, v) in t.iter().enumerate() {
            v.iter().for_each(|k| at[*k as usize].push(i as u32));
        }
        let n = t.iter().map(|v| normal(v.map(|k| p[k as usize]))).collect();
        Fine { p, t, n, at }
    }

    fn corners(&self, t: usize) -> [V3; 3] {
        self.t[t].map(|k| self.p[k as usize])
    }

    pub fn middle(&self, t: usize) -> V3 {
        let p = self.corners(t.min(self.t.len() - 1));
        std::array::from_fn(|i| (p[0][i] + p[1][i] + p[2][i]) / 3.0)
    }

    /// the bend round Z
    pub fn bend(&self, t: usize) -> f64 {
        let p = self.middle(t);
        1.0 / p[0].hypot(p[1]).max(num!(guard.division.mesh_bend))
    }

    /// the nearest point, walking on from triangle `t`: point, triangle, normal
    pub fn foot(&self, q: V3, t: usize) -> (V3, usize, V3) {
        let mut t = t.min(self.t.len() - 1);
        let mut p = nearest(self.corners(t), q);
        let mut d = far(p, q);
        for _ in 0..int!(steps.retries.mesh_foot) {
            let mut to = None;
            // inside the triangle and near it: no other one is nearer (the piece bends softly)
            let c = self.corners(t);
            if d < num!(relative.result_check.mesh_mesh_regular) * far(c[0], c[1]) && (0..3).all(|i| { let e = sub3(c[(i + 1) % 3], c[i]); dot3(cross3(e, sub3(p, c[i])), self.n[t]) > num!(relative.result_check.mesh_fill) * dot3(e, e) }) {
                break;
            }
            for k in self.t[t] {
                for &n in &self.at[k as usize] {
                    let x = nearest(self.corners(n as usize), q);
                    let e = far(x, q);
                    if e < d - num!(length.lies_on.folded) {
                        (d, p, to) = (e, x, Some(n as usize));
                    }
                }
            }
            match to {
                Some(n) => t = n,
                None => break,
            }
        }
        // the normals change softly from one triangle to the next: those round the place, the near ones more
        let mut n = self.n[t].map(|x| x * 1e-9);
        for k in self.t[t] {
            let w = 1.0 / (far(self.p[k as usize], p) + num!(guard.division.mesh_bend));
            for x in &self.at[k as usize] {
                let m = self.n[*x as usize];
                n = std::array::from_fn(|i| n[i] + w * m[i]);
            }
        }
        (p, t, n.map(|x| x / len(n).max(num!(guard.division.mesh))))
    }
}

// the piece as a plane, a cylinder or a cone round Z
fn known(m: &Mesh, list: &[usize]) -> Option<Under<'static>> {
    let points: Vec<V3> = list.iter().flat_map(|t| m.triangles[*t]).map(|k| m.points[k as usize]).collect();
    let corners = |t: usize| m.triangles[t].map(|k| m.points[k as usize]);
    let area = |t: usize| { let p = corners(t); len(cross3(sub3(p[1], p[0]), sub3(p[2], p[0]))) };
    let best = list.iter().copied().max_by(|a, b| area(*a).total_cmp(&area(*b)))?;
    let (n, o) = (normal(corners(best)), corners(best)[0]);
    let size = points.iter().map(|p| far(*p, o)).fold(0.0, f64::max);
    let near = num!(length.lies_on.model_turn_round) * size + num!(length.lies_on.sheet_app);
    if points.iter().all(|p| dot3(sub3(*p, o), n).abs() < near) {
        return Some(Under::plain(Kind::Flat, 1.0, o, n));
    }
    let rho = |p: &V3| p[0].hypot(p[1]);
    let (a, b) = (points.iter().copied().min_by(|a, b| a[2].total_cmp(&b[2]))?, points.iter().copied().max_by(|a, b| a[2].total_cmp(&b[2]))?);
    let slope = if b[2] - a[2] > near { (rho(&b) - rho(&a)) / (b[2] - a[2]) } else { return None };
    if points.iter().any(|p| (rho(&a) + slope * (p[2] - a[2]) - rho(p)).abs() > near) || rho(&a).min(rho(&b)) < num!(length.smallest_size.round) {
        return None;
    }
    let c = m.triangles[best].map(|k| m.points[k as usize]);
    let out = if (0..3).map(|i| c[i][0] * n[0] + c[i][1] * n[1]).sum::<f64>() > 0.0 { 1.0 } else { -1.0 };
    if slope.abs() < num!(guard.division.mesh_bend) {
        return Some(Under::plain(Kind::Cylinder(rho(&a)), out, [0.0; 3], [0.0, 0.0, 1.0]));
    }
    let tip = a[2] - rho(&a) / slope;
    let half = slope.abs().atan();
    Some(Under::plain(Kind::Cone(half.sin(), half.cos()), out, [0.0, 0.0, tip], [0.0, 0.0, slope.signum()]))
}

/// The same body as the closed mesh `fine` with well shaped triangles. Its sharp lines (more than 20 degrees) stay, and so do the points on
/// them; `ask.chord` is the distance from `fine`, which should be made with a chord of its own that is smaller. For screws and nuts round Z
pub fn mesh_evened(fine: &Mesh, ask: &RegularAsk) -> Result<Mesh, Refusal> {
    let bad = || crate::refusal::trace(Refusal::Unsupported, file!(), line!());
    let mut m = Mesh { points: fine.points.clone(), triangles: fine.triangles.clone(), ..Mesh::default() };
    let (lo, hi) = m.points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), p| (std::array::from_fn(|i| f64::min(lo[i], p[i])), std::array::from_fn(|i| f64::max(hi[i], p[i]))));
    let size = (0..3).map(|i| hi[i] - lo[i]).fold(0.0, f64::max);
    if !(size > 0.0) {
        return Err(bad());
    }
    let edge = if ask.edge > 0.0 { ask.edge } else { size / 30.0 };
    let caps = Caps { chord: ask.chord, edge, flat: edge, floor: (1.5 * ask.chord).min(edge), long: num!(mesh.heuristic.mesh_long) };
    let slope = (num!(mesh.heuristic.mesh_regular_once) * (if ask.grade.is_finite() { ask.grade } else { 2.0 } - 1.0)).clamp(num!(mesh.heuristic.mesh_of), 1.0);
    // the pieces between sharp lines
    let walk = |t: &[u32; 3]| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])];
    let mut side: HashMap<(u32, u32), usize> = HashMap::new();
    for (i, t) in m.triangles.iter().enumerate() {
        walk(t).into_iter().for_each(|s| { side.insert(s, i); });
    }
    let n: Vec<V3> = m.triangles.iter().map(|t| normal(t.map(|k| m.points[k as usize]))).collect();
    // (the way a triangle thinner than the chord looks says nothing: it goes with the one across its longest side)
    let thin: Vec<bool> = m.triangles.iter().map(|t| {
        let p = t.map(|k| m.points[k as usize]);
        let top = far(p[0], p[1]).max(far(p[1], p[2])).max(far(p[2], p[0]));
        let high = len(cross3(sub3(p[1], p[0]), sub3(p[2], p[0]))) / top.max(num!(guard.division.mesh));
        high < num!(angle.limit.mesh_mend_3) * ask.chord || (high < num!(angle.limit.mesh_even_flats) * ask.chord && top > num!(angle.limit.mesh_mesh_evened) * high)
    }).collect();
    let mut piece = vec![usize::MAX; m.triangles.len()];
    let mut count = 0;
    for s in 0..piece.len() {
        if piece[s] != usize::MAX || thin[s] {
            continue;
        }
        piece[s] = count;
        let mut todo = vec![s];
        while let Some(t) = todo.pop() {
            for (a, b) in walk(&m.triangles[t]) {
                let o = *side.get(&(b, a)).ok_or_else(bad)?;
                if piece[o] == usize::MAX && !thin[o] && dot3(n[t], n[o]) > num!(angle.sharp_edge.mesh_mesh_evened) {
                    piece[o] = count;
                    todo.push(o);
                }
            }
        }
        count += 1;
    }
    for round in 0..int!(steps.retries.mesh_mesh_evened) {
        let mut left = false;
        for t in (0..piece.len()).filter(|t| thin[*t]) {
            if piece[t] != usize::MAX {
                continue;
            }
            let mut l = walk(&m.triangles[t]);
            l.sort_by(|x, y| far(m.points[y.0 as usize], m.points[y.1 as usize]).total_cmp(&far(m.points[x.0 as usize], m.points[x.1 as usize])));
            // (the longest side first; later any)
            let of = l.iter().take(if round < 10 { 1 } else { 3 }).map(|(a, b)| side.get(&(*b, *a)).map_or(usize::MAX, |o| piece[*o])).find(|p| *p != usize::MAX);
            match of {
                Some(p) => piece[t] = p,
                None => left = true,
            }
        }
        if !left {
            break;
        }
    }
    if piece.contains(&usize::MAX) {
        return Err(bad());
    }
    // the sharp lines, each once; the lengths wished at their points
    let mut lines: Vec<(u32, u32)> = side.iter().filter(|((a, b), t)| a < b && piece[**t] != piece[side[&(*b, *a)]]).map(|x| *x.0).collect();
    lines.sort_unstable();
    let long = |m: &Mesh, a: u32, b: u32| far(m.points[a as usize], m.points[b as usize]);
    let mut least: HashMap<u32, f64> = HashMap::new();
    for &(a, b) in &lines {
        let d = long(&m, a, b).min(edge);
        for k in [a, b] {
            let x = least.entry(k).or_insert(d);
            *x = x.min(d);
        }
    }
    // a narrow strip between two lines: its triangles have all corners on lines, their shortest side goes across
    for t in &m.triangles {
        if !t.iter().all(|k| least.contains_key(k)) {
            continue;
        }
        let Some((a, b)) = walk(t).into_iter().min_by(|x, y| long(&m, x.0, x.1).total_cmp(&long(&m, y.0, y.1))) else { continue };
        if lines.binary_search(&(a.min(b), a.max(b))).is_err() {
            let w = (2.6 * long(&m, a, b)).max(num!(mesh.heuristic.mesh_narrow) * ask.chord);
            for k in [a, b] {
                least.entry(k).and_modify(|x| *x = x.min(w));
            }
        }
    }
    let field = Field::new(least.iter().map(|(k, h)| (m.points[*k as usize], h.max(caps.floor))).collect(), slope);
    // long ones are divided
    for (a, b) in lines {
        let (p, q) = (m.points[a as usize], m.points[b as usize]);
        let d = far(p, q);
        let at = |x: f64| -> V3 { std::array::from_fn(|i| p[i] + (q[i] - p[i]) * x) };
        let steps = int!(samples.along.mesh_mesh_evened);
        let sum: Vec<f64> = (0..=steps).scan(0.0, |s, i| { if i > 0 { *s += d / steps as f64 / field.at(at((i as f64 - 0.5) / steps as f64)) } Some(*s) }).collect();
        let n = sum[steps].round() as usize;
        if n < 2 {
            continue;
        }
        let ids: Vec<u32> = (1..n).map(|i| {
            let want = sum[steps] * i as f64 / n as f64;
            m.points.push(at(sum.partition_point(|x| *x < want) as f64 / steps as f64));
            m.points.len() as u32 - 1
        }).collect();
        for (a, b, ids) in [(a, b, ids.clone()), (b, a, ids.into_iter().rev().collect())] {
            let t = side[&(a, b)];
            let v = m.triangles[t];
            let c = *v.iter().find(|k| **k != a && **k != b).ok_or_else(bad)?;
            let way: Vec<u32> = std::iter::once(a).chain(ids).chain([b]).collect();
            for (i, w) in way.windows(2).enumerate() {
                let new = [w[0], w[1], c];
                let k = if i == 0 { m.triangles[t] = new; t } else { m.triangles.push(new); piece.push(piece[t]); m.triangles.len() - 1 };
                walk(&new).into_iter().for_each(|s| { side.insert(s, k); });
            }
        }
    }
    // every piece by itself
    let mut lists = vec![Vec::new(); count];
    piece.iter().enumerate().for_each(|(t, p)| lists[*p].push(t));
    let h: HashMap<u32, f64> = {
        let mut h: HashMap<u32, f64> = HashMap::new();
        for (&(a, b), &t) in &side {
            if side.get(&(b, a)).is_some_and(|o| piece[*o] != piece[t]) {
                let d = long(&m, a, b).min(edge);
                for k in [a, b] {
                    let x = h.entry(k).or_insert(d);
                    *x = x.min(d);
                }
            }
        }
        h
    };
    let field = Field::new(h.iter().map(|(k, h)| (m.points[*k as usize], h.max(caps.floor))).collect(), slope);
    let mut points = m.points.clone();
    let mut out = Mesh::default();
    for (i, list) in lists.iter().enumerate() {
        let ground = Fine::new(&m, list);
        let u = known(&m, list).unwrap_or_else(|| Under::plain(Kind::Given(&ground), 1.0, [0.0; 3], [0.0, 0.0, 1.0]));
        // the border as closed ways
        let mut next: HashMap<u32, Vec<u32>> = HashMap::new();
        for t in list {
            for (a, b) in walk(&m.triangles[*t]) {
                if piece[side[&(b, a)]] != i {
                    next.entry(a).or_default().push(b);
                }
            }
        }
        let mut starts: Vec<u32> = next.keys().copied().collect();
        starts.sort_unstable();
        let mut rims = Vec::new();
        for s in starts {
            while let Some(b) = next.get_mut(&s).and_then(Vec::pop) {
                let mut way = vec![s, b];
                let mut at = b;
                while let Some(b) = next.get_mut(&at).and_then(Vec::pop) {
                    way.push(b);
                    at = b;
                }
                rims.push(vec![way]);
            }
        }
        // (a triangle to start the walk from, for a point of the border)
        let mut start: HashMap<u32, usize> = HashMap::new();
        for (j, t) in list.iter().enumerate() {
            m.triangles[*t].iter().for_each(|k| { start.entry(*k).or_insert(j); });
        }
        let sides: Vec<Vec<Vec<[f64; 2]>>> = rims.iter().map(|l| l.iter().map(|w: &Vec<u32>| w.iter().map(|k| u.foot(m.points[*k as usize], [start[k] as f64, 0.0]).1).collect()).collect()).collect();
        let given: Vec<[u32; 3]> = list.iter().map(|t| m.triangles[*t]).collect();
        let inner: HashMap<u32, ([f64; 2], u8)> = start.iter().map(|(k, j)| (*k, (u.foot(m.points[*k as usize], [*j as f64, 0.0]).1, crate::patch_mesh::FREE))).collect();
        let tris = shaped(&u, caps, &field, &rims, &sides, &mut points, &|_, _, _, _| Ok(First { triangles: given.clone(), known: inner.clone(), sown: false }))?;
        out.triangles.extend(tris);
        out.face_of.resize(out.triangles.len(), i as u32);
    }
    out.points = points;
    tidy(&mut out, num!(mesh.heuristic.mesh_net) * ask.chord);
    let out = packed(out);
    if !crate::clear::closed(&out) {
        return Err(bad());
    }
    Ok(out)
}
