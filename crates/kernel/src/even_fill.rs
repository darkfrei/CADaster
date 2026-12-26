// even triangles in a flat region whose border is given: constrained Delaunay with new points inside, never on the border.
// Used for the flat ends of a vase (vase_mesh.rs) and for the flat faces of any mesh that is written for printing (even_flats).

use crate::cdt::{Cdt, P2};
use crate::geom::{cross3, dot3, sub3};
use crate::mesh::{plane_basis, Mesh};
use std::collections::HashMap;

/// how well shaped the triangles of a mesh are. Aspect: longest side by height on it, 1 for three equal sides
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    pub triangles: usize,
    /// every edge is walked once each way
    pub closed: bool,
    pub aspect_median: f64,
    pub aspect_p99: f64,
    pub aspect_max: f64,
    pub edge_min: f64,
    pub edge_max: f64,
    /// most triangles at one point
    pub most_at_a_point: usize,
    /// smallest area, and the volume inside
    pub area_min: f64,
    pub volume: f64,
}

/// longest side of a triangle by its height on that side, 1 for three equal sides
pub(crate) fn aspect(p: [[f64; 3]; 3]) -> f64 {
    let [a, b, c] = [sub3(p[1], p[0]), sub3(p[2], p[1]), sub3(p[0], p[2])];
    let n = cross3(a, b);
    let long = dot3(a, a).max(dot3(b, b)).max(dot3(c, c));
    long * num!(guard.division.mesh_aspect).sqrt() / dot3(n, n).sqrt().max(num!(guard.division.mesh))
}

/// the shape of these triangles (all, or those whose number `take` accepts)
pub fn shape_of(points: &[[f64; 3]], triangles: &[[u32; 3]], take: &dyn Fn(usize) -> bool) -> Shape {
    let mut out = Shape { edge_min: f64::INFINITY, area_min: f64::INFINITY, closed: true, ..Shape::default() };
    let (mut all, mut at) = (Vec::new(), vec![0usize; points.len()]);
    let mut edges: HashMap<(u32, u32), [u32; 2]> = HashMap::new();
    for (i, t) in triangles.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            edges.entry((a.min(b), a.max(b))).or_default()[usize::from(a > b)] += 1;
        }
        let p = t.map(|k| points[k as usize]);
        let n = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
        out.volume += dot3(p[0], cross3(p[1], p[2])) / 6.0;
        if !take(i) {
            continue;
        }
        out.triangles += 1;
        out.area_min = out.area_min.min(0.5 * dot3(n, n).sqrt());
        all.push(aspect(p));
        for k in 0..3 {
            at[t[k] as usize] += 1;
            let d = sub3(p[k], p[(k + 1) % 3]);
            let l = dot3(d, d).sqrt();
            (out.edge_min, out.edge_max) = (out.edge_min.min(l), out.edge_max.max(l));
        }
    }
    out.closed = !edges.is_empty() && edges.values().all(|e| *e == [1, 1]);
    all.sort_by(f64::total_cmp);
    if let Some(last) = all.last() {
        out.aspect_max = *last;
        out.aspect_median = all[all.len() / 2];
        out.aspect_p99 = all[((all.len() - 1) as f64 * 0.99) as usize];
    }
    out.most_at_a_point = at.into_iter().max().unwrap_or(0);
    out
}

/// what `fill` made: new points (numbered behind the given ones) and triangles, counter-clockwise
pub(crate) struct Filled {
    pub added: Vec<P2>,
    pub triangles: Vec<[u32; 3]>,
}

/// what is to be filled
pub(crate) struct Region<'a> {
    pub points: &'a [P2],
    /// the border, each piece once, the region on its left
    pub border: &'a [[u32; 2]],
    /// lines inside the region that must become edges
    pub ridges: &'a [[u32; 2]],
    /// good places for new points; those too near to something are left out
    pub seeds: &'a [P2],
    /// the longest side wished
    pub most: f64,
    /// how much longer a side may be per mm away from a shorter one
    pub grow: f64,
}

// the triangulation of the given points with the border and the ridges in it. Its point i is the given point i - 3
fn laid(r: &Region) -> Option<Cdt> {
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in r.points {
        for i in 0..2 {
            (lo[i], hi[i]) = (lo[i].min(p[i]), hi[i].max(p[i]));
        }
    }
    let mut c = Cdt::new(lo, hi);
    for (i, p) in r.points.iter().enumerate() {
        if c.insert(*p)? != i + 3 {
            return None;
        }
    }
    for e in r.border {
        if !c.constrain(e[0] as usize + 3, e[1] as usize + 3) {
            return None;
        }
    }
    c.classify();
    // (after the parity was counted: a ridge is no border)
    for e in r.ridges {
        if !c.constrain(e[0] as usize + 3, e[1] as usize + 3) {
            return None;
        }
    }
    Some(c)
}

/// fills a region with even triangles. The border is kept as it is, point by point. None: it is no region (its lines cross, a
/// point lies on a line or stands twice)
pub(crate) fn fill(r: &Region) -> Option<Filled> {
    if r.points.len() < 3 || r.points.iter().flatten().any(|x| !x.is_finite()) {
        return None;
    }
    let far = |a: P2, b: P2| (a[0] - b[0]).hypot(a[1] - b[1]);
    // the length of the sides wished at every given point: that of the lines there
    let mut size = vec![(0.0, 0.0); r.points.len() + 3];
    for e in r.border.iter().chain(r.ridges) {
        let l = far(r.points[e[0] as usize], r.points[e[1] as usize]);
        for k in e {
            let s = &mut size[*k as usize + 3];
            *s = (s.0 + l, s.1 + 1.0);
        }
    }
    let mut size: Vec<f64> = size.iter().map(|s| if s.1 > 0.0 { (s.0 / s.1).min(r.most) } else { r.most }).collect();
    let wished = |c: &Cdt, size: &[f64], v: [usize; 3], q: P2| v.iter().map(|&k| size[k] + r.grow * far(c.pts[k], q)).fold(r.most, f64::min);
    let mut c = laid(r)?;
    for q in r.seeds {
        // the corners of the triangle around it know the size
        let Some(p) = c.insert_inside(*q, 0.0) else { continue };
        size.push(r.most);
        debug_assert_eq!(p + 1, size.len());
    }
    if !r.seeds.is_empty() {
        // the seeds again, now with the sizes the border asks for: far from it first
        let fixed = r.points.len() + 3;
        let border: Vec<P2> = c.pts[3..fixed].to_vec();
        let mut cells: HashMap<[i64; 2], Vec<usize>> = HashMap::new();
        let cell = |p: P2| [(p[0] / r.most).floor() as i64, (p[1] / r.most).floor() as i64];
        for (i, p) in border.iter().enumerate() {
            cells.entry(cell(*p)).or_default().push(i);
        }
        let kept: Vec<P2> = c.pts[fixed..].iter().copied().filter(|q| {
            let at = cell(*q);
            (-1..=1).all(|i| (-1..=1).all(|j| cells.get(&[at[0] + i, at[1] + j]).is_none_or(|l| l.iter().all(|&k| {
                let d = far(border[k], *q);
                // where the border is finer than the seeds, a belt is left for the refinement
                d > num!(relative.factor_on_tolerance.mesh_fill_3) * size[k + 3] && (r.grow <= 0.0 || size[k + 3] + r.grow * d > num!(relative.factor_on_tolerance.mesh_fill) * r.most)
            }))))
        }).collect();
        c = laid(r)?;
        size.truncate(fixed);
        for q in kept {
            if c.insert_inside(q, 0.5 * r.most).is_some() {
                size.push(r.most);
            }
        }
    }
    // new points at the middles of the circles round triangles that are too large or too slender, the worst first
    for _ in 0..int!(steps.newton.mesh_fill) {
        let mut bad: Vec<(f64, usize, [usize; 3], P2, f64, f64)> = Vec::new();
        for t in (0..c.tri.len()).filter(|&t| c.inside[t]) {
            let v = c.tri[t];
            let [p, q, s] = v.map(|k| c.pts[k]);
            let (a, b) = ([q[0] - p[0], q[1] - p[1]], [s[0] - p[0], s[1] - p[1]]);
            let (d, a2, b2) = (2.0 * (a[0] * b[1] - a[1] * b[0]), a[0] * a[0] + a[1] * a[1], b[0] * b[0] + b[1] * b[1]);
            if !(d > 0.0) {
                continue;
            }
            let o = [(b[1] * a2 - a[1] * b2) / d, (a[0] * b2 - b[0] * a2) / d];
            let (round, m) = (o[0].hypot(o[1]), [p[0] + o[0], p[1] + o[1]]);
            let least = far(p, q).min(far(q, s)).min(far(s, p));
            let want = wished(&c, &size, v, m);
            let over = (round / (0.577 * 1.25 * want)).max(round / (1.35 * least));
            if over > 1.0 {
                bad.push((over, t, v, m, round, want));
            }
        }
        bad.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
        let mut any = false;
        for (_, t, v, m, round, want) in bad {
            if c.tri[t] != v {
                continue;
            }
            if c.insert_inside(m, num!(relative.factor_on_tolerance.mesh_fill) * round.min(want)).is_some() {
                size.push(want);
                any = true;
            }
        }
        if !any || c.tri.len() > int!(limit.most.mesh_fill) {
            break;
        }
    }
    // the new points move to the middle of their neighbours, then the diagonals are chosen anew
    let fixed = r.points.len() + 3;
    for _ in 0..4 {
        if c.pts.len() == fixed {
            break;
        }
        let mut round: Vec<Vec<usize>> = vec![Vec::new(); c.pts.len()];
        for t in (0..c.tri.len()).filter(|&t| c.inside[t]) {
            for k in c.tri[t] {
                if k >= fixed {
                    round[k].push(t);
                }
            }
        }
        for k in fixed..c.pts.len() {
            let mut sum = [0.0; 3];
            for &t in &round[k] {
                for i in c.tri[t].into_iter().filter(|&i| i != k) {
                    sum = [sum[0] + c.pts[i][0], sum[1] + c.pts[i][1], sum[2] + 1.0];
                }
            }
            if sum[2] == 0.0 {
                continue;
            }
            let was = c.pts[k];
            c.pts[k] = [sum[0] / sum[2], sum[1] / sum[2]];
            if round[k].iter().any(|&t| c.area2(t) <= num!(relative.result_check.mesh_fill) * size[k] * size[k]) {
                c.pts[k] = was;
            }
        }
        let free: Vec<P2> = c.pts[fixed..].to_vec();
        c = laid(r)?;
        // (a point the move brought too near to something is dropped, with its size)
        let sizes: Vec<f64> = size[fixed..].to_vec();
        size.truncate(fixed);
        for (q, s) in free.into_iter().zip(sizes) {
            if c.insert_inside(q, num!(relative.factor_on_tolerance.mesh_fill_2) * s).is_some() {
                size.push(s);
            }
        }
    }
    let mut triangles = Vec::new();
    for t in (0..c.tri.len()).filter(|&t| c.inside[t]) {
        if c.tri[t].iter().any(|&k| k < 3) || !(c.area2(t) > 0.0) {
            return None;
        }
        triangles.push(c.tri[t].map(|k| k as u32 - 3));
    }
    // the border of the triangles is the border given, piece by piece
    let mut open: HashMap<(u32, u32), i32> = HashMap::new();
    for t in &triangles {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if open.remove(&(b, a)).is_none() && open.insert((a, b), 1).is_some() {
                return None;
            }
        }
    }
    if open.len() != r.border.len() || r.border.iter().any(|e| !open.contains_key(&(e[0], e[1]))) {
        return None;
    }
    Some(Filled { added: c.pts[fixed..].to_vec(), triangles })
}

/// a grid of points with three equal sides `step` over the box of these points, its middle line through `middle`
pub(crate) fn lattice(points: &[P2], middle: P2, step: f64) -> Vec<P2> {
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in points {
        for i in 0..2 {
            (lo[i], hi[i]) = (lo[i].min(p[i] - middle[i]), hi[i].max(p[i] - middle[i]));
        }
    }
    let high = step * 0.75f64.sqrt();
    if !(step > 0.0) || (hi[0] - lo[0]) / step * ((hi[1] - lo[1]) / high) > num!(samples.grid.mesh_lattice) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for j in (lo[1] / high).ceil() as i64..=(hi[1] / high).floor() as i64 {
        let shift = if j.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
        for i in (lo[0] / step - shift).ceil() as i64..=(hi[0] / step - shift).floor() as i64 {
            out.push([middle[0] + (i as f64 + shift) * step, middle[1] + j as f64 * high]);
        }
    }
    out
}

/// The flat faces of a mesh filled anew with even triangles and points inside. `flat[f]`: the unit normal of face f where it is
/// flat, else None; faces that are not flat, every border between two faces and so the body itself stay as they are. A
/// face is left alone when its triangles are good already or when it is not made better. Returns the faces that were filled.
pub fn even_flats(m: &mut Mesh, flat: &[Option<[f64; 3]>]) -> usize {
    let mut of: Vec<Vec<usize>> = vec![Vec::new(); flat.len()];
    for (t, f) in m.face_of.iter().enumerate() {
        if flat.get(*f as usize).is_some_and(Option::is_some) {
            of[*f as usize].push(t);
        }
    }
    let mut gone = vec![false; m.triangles.len()];
    let (mut tris, mut faces, mut done) = (Vec::new(), Vec::new(), 0);
    for (f, list) in of.iter().enumerate() {
        let Some(n) = flat[f] else { continue };
        let worst = |t: &[[u32; 3]], p: &[[f64; 3]]| t.iter().map(|t| aspect(t.map(|k| p[k as usize]))).fold(0.0, f64::max);
        let old: Vec<[u32; 3]> = list.iter().map(|&t| m.triangles[t]).collect();
        if old.len() < 3 || worst(&old, &m.points) < num!(angle.limit.mesh_even_flats) {
            continue;
        }
        let mut own: HashMap<u32, u32> = HashMap::new();
        let mut ids: Vec<u32> = Vec::new();
        let mut open: HashMap<(u32, u32), ()> = HashMap::new();
        for t in &old {
            let t = t.map(|k| *own.entry(k).or_insert_with(|| { ids.push(k); ids.len() as u32 - 1 }));
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if open.remove(&(b, a)).is_none() {
                    open.insert((a, b), ());
                }
            }
        }
        let mut border: Vec<[u32; 2]> = open.keys().map(|e| [e.0, e.1]).collect();
        border.sort();
        // only the points of the border are kept
        let mut used = vec![u32::MAX; ids.len()];
        let mut keep: Vec<u32> = Vec::new();
        for e in &mut border {
            for k in e {
                if used[*k as usize] == u32::MAX {
                    used[*k as usize] = keep.len() as u32;
                    keep.push(ids[*k as usize]);
                }
                *k = used[*k as usize];
            }
        }
        let Some(&first) = keep.first() else { continue };
        let o = m.points[first as usize];
        let (u, v) = plane_basis(n);
        let v = if dot3(cross3(u, v), n) < 0.0 { v.map(|x| -x) } else { v };
        let down = |p: [f64; 3]| { let d = sub3(p, o); [dot3(d, u), dot3(d, v)] };
        let points: Vec<P2> = keep.iter().map(|&k| down(m.points[k as usize])).collect();
        let reach = points.iter().fold(0.0f64, |r, p| r.max(p[0].hypot(p[1])));
        if keep.iter().any(|&k| dot3(sub3(m.points[k as usize], o), n).abs() > num!(length.lies_on.sheet_app) * reach.max(num!(guard.division.mesh_even_flats)) + num!(length.lies_on.model_turn_round)) {
            continue;
        }
        let Some(made) = fill(&Region { points: &points, border: &border, ridges: &[], seeds: &[], most: reach.max(num!(length.smallest_size.solids)), grow: 0.6 }) else { continue };
        let at = m.points.len() as u32;
        let new: Vec<[f64; 3]> = made.added.iter().map(|q| std::array::from_fn(|i| o[i] + q[0] * u[i] + q[1] * v[i])).collect();
        let number = |k: u32| keep.get(k as usize).copied().unwrap_or_else(|| at + k - keep.len() as u32);
        let laid: Vec<[u32; 3]> = made.triangles.iter().map(|t| t.map(number)).collect();
        m.points.extend(new);
        let mean = |t: &[[u32; 3]]| t.iter().map(|t| aspect(t.map(|k| m.points[k as usize]))).sum::<f64>() / t.len() as f64;
        if !(mean(&laid) < mean(&old)) {
            m.points.truncate(at as usize);
            continue;
        }
        list.iter().for_each(|&t| gone[t] = true);
        faces.extend(std::iter::repeat(f as u32).take(laid.len()));
        tris.extend(laid);
        done += 1;
    }
    let mut i = 0;
    m.triangles.retain(|_| { i += 1; !gone[i - 1] });
    i = 0;
    m.face_of.retain(|_| { i += 1; !gone[i - 1] });
    m.triangles.extend(tris);
    m.face_of.extend(faces);
    done
}
