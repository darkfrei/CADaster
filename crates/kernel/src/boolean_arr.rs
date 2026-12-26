// block 9: the arrangement of one flat face: crossing points of its segments, splitting
// of segments at pool vertices, tracing of closed loops in the plane of the face

use crate::boolean_pool::*;
use crate::geom::{cross3, dot3, sub3};
use crate::refusal::Refusal;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

pub struct Piece {
    /// outer loop counter-clockwise about the face normal first, then holes clockwise
    pub loops: Vec<Vec<u32>>,
    /// a point well inside the piece
    pub sample: V3,
}

pub fn norm(a: u32, b: u32) -> (u32, u32) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

fn cross2(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// crossing points of the segments of one face (both proper crossings go into the pool);
/// touching contacts are left to the vertex-on-segment split, contacts in the band refused
pub fn cross_points(pool: &mut Pool, f: &PFace, segs: &[(u32, u32)]) -> Result<(), Refusal> {
    let mut found: Vec<V3> = Vec::new();
    let pts = &pool.pts;
    for i in 0..segs.len() {
        let (a, b) = segs[i];
        let (pa, pb) = (pts[a as usize], pts[b as usize]);
        for &(c, d) in &segs[i + 1..] {
            if a == c || a == d || b == c || b == d {
                continue;
            }
            let (pc, pd) = (pts[c as usize], pts[d as usize]);
            if (0..3).any(|k| pa[k].min(pb[k]) > pc[k].max(pd[k]) + num!(length.margin.boolean_band) || pc[k].min(pd[k]) > pa[k].max(pb[k]) + num!(length.margin.boolean_band)) {
                continue;
            }
            let ends = [seg_dist(pa, pc, pd).0, seg_dist(pb, pc, pd).0, seg_dist(pc, pa, pb).0, seg_dist(pd, pa, pb).0];
            if ends.iter().any(|&x| x > num!(length.same_point.boolean_snap) && x <= num!(length.contact.boolean_band)) {
                return Err(Refusal::Touching);
            }
            if ends.iter().any(|&x| x <= num!(length.same_point.boolean_snap)) {
                continue;
            }
            let (ua, ub, uc, ud) = (f.uv(pa), f.uv(pb), f.uv(pc), f.uv(pd));
            let r = [ub[0] - ua[0], ub[1] - ua[1]];
            let s = [ud[0] - uc[0], ud[1] - uc[1]];
            let o1 = cross2(r, [uc[0] - ua[0], uc[1] - ua[1]]);
            let o2 = cross2(r, [ud[0] - ua[0], ud[1] - ua[1]]);
            let o3 = cross2(s, [ua[0] - uc[0], ua[1] - uc[1]]);
            let o4 = cross2(s, [ub[0] - uc[0], ub[1] - uc[1]]);
            if !(o1 * o2 < 0.0 && o3 * o4 < 0.0) {
                continue;
            }
            let rxs = cross2(r, s);
            let lr = (r[0] * r[0] + r[1] * r[1]).sqrt();
            let ls = (s[0] * s[0] + s[1] * s[1]).sqrt();
            if rxs.abs() < num!(angle.parallel.boolean) * lr * ls {
                return Err(Refusal::Touching);
            }
            let t = cross2([uc[0] - ua[0], uc[1] - ua[1]], s) / rxs;
            found.push(add3(pa, scale3(sub3(pb, pa), t)));
        }
    }
    for p in found {
        pool.add(p)?;
    }
    Ok(())
}

/// every segment cut at the pool vertices that lie on it
pub fn split_all(pts: &[V3], segs: &[(u32, u32)]) -> Result<Vec<(u32, u32)>, Refusal> {
    let mut out: HashSet<(u32, u32)> = HashSet::new();
    for &(a, b) in segs {
        let (pa, pb) = (pts[a as usize], pts[b as usize]);
        let mut on: Vec<(f64, u32)> = Vec::new();
        for (i, &p) in pts.iter().enumerate() {
            let i = i as u32;
            if i == a || i == b {
                continue;
            }
            if (0..3).any(|k| p[k] < pa[k].min(pb[k]) - num!(length.margin.boolean_band) || p[k] > pa[k].max(pb[k]) + num!(length.margin.boolean_band)) {
                continue;
            }
            let (d, t) = seg_dist(p, pa, pb);
            if d <= num!(length.same_point.boolean_snap) {
                on.push((t, i));
            } else if d <= num!(length.contact.boolean_band) {
                return Err(Refusal::Touching);
            }
        }
        on.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(Ordering::Equal));
        let mut prev = a;
        for (_, v) in on {
            if v != prev {
                out.insert(norm(prev, v));
                prev = v;
            }
        }
        if prev != b {
            out.insert(norm(prev, b));
        }
    }
    let mut v: Vec<(u32, u32)> = out.into_iter().collect();
    v.sort();
    Ok(v)
}

fn half(d: [f64; 2]) -> u8 {
    if d[1] > 0.0 || (d[1] == 0.0 && d[0] > 0.0) {
        0
    } else {
        1
    }
}

fn area2(poly: &[[f64; 2]]) -> f64 {
    let n = poly.len();
    let mut s = 0.0;
    for i in 0..n {
        s += cross2(poly[i], poly[(i + 1) % n]);
    }
    0.5 * s
}

fn in_poly(poly: &[[f64; 2]], q: [f64; 2]) -> bool {
    let n = poly.len();
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) {
            inside = !inside;
        }
    }
    inside
}

fn dist2seg(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let q = [a[0] + t * d[0], a[1] + t * d[1]];
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt()
}

/// a point inside the polygon with holes (the first loop is the outer one), with a clearance
/// from every side of at least 2 BAND; None for slivers
fn interior_point(loops: &[Vec<[f64; 2]>]) -> Option<[f64; 2]> {
    let mut ys: Vec<f64> = loops.iter().flatten().map(|p| p[1]).collect();
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    ys.dedup_by(|a, b| (*a - *b).abs() <= num!(length.contact.boolean_sample));
    let mut cands: Vec<(f64, [f64; 2])> = Vec::new();
    for w in ys.windows(2) {
        let gap = w[1] - w[0];
        if gap <= num!(relative.factor_on_tolerance.boolean_curves) * num!(length.contact.boolean_sample) {
            continue;
        }
        let y = 0.5 * (w[0] + w[1]);
        let mut xs: Vec<f64> = Vec::new();
        for l in loops {
            for i in 0..l.len() {
                let (a, b) = (l[i], l[(i + 1) % l.len()]);
                if (a[1] > y) != (b[1] > y) {
                    xs.push(a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
                }
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        for pair in xs.chunks(2) {
            if pair.len() == 2 {
                let w2 = pair[1] - pair[0];
                cands.push((w2.min(gap), [0.5 * (pair[0] + pair[1]), y]));
            }
        }
    }
    cands.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));
    for (_, p) in cands.into_iter().take(int!(samples.along.boolean_curves)) {
        let mut clear = f64::MAX;
        for l in loops {
            for i in 0..l.len() {
                clear = clear.min(dist2seg(p, l[i], l[(i + 1) % l.len()]));
            }
        }
        if clear >= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.contact.boolean_sample) {
            return Some(p);
        }
    }
    None
}

/// the pieces into which the edges cut the face; pieces outside the face are dropped
pub fn arrange(f: &PFace, pts: &[V3], edges: &[(u32, u32)]) -> Result<Vec<Piece>, Refusal> {
    let mut nb: HashMap<u32, Vec<u32>> = HashMap::new();
    for &(a, b) in edges {
        nb.entry(a).or_default().push(b);
        nb.entry(b).or_default().push(a);
    }
    // dangling edges (a contact that closes no loop) do not cut anything
    loop {
        let leaf = nb.iter().find(|(_, l)| l.len() <= 1).map(|(&v, _)| v);
        let Some(v) = leaf else { break };
        if let Some(l) = nb.remove(&v) {
            for w in l {
                if let Some(m) = nb.get_mut(&w) {
                    m.retain(|&x| x != v);
                }
            }
        }
    }
    let uv = |v: u32| f.uv(pts[v as usize]);
    for (&v, l) in nb.iter_mut() {
        let o = uv(v);
        let dir = |w: u32| {
            let q = uv(w);
            [q[0] - o[0], q[1] - o[1]]
        };
        l.sort_by(|&x, &y| {
            let (dx, dy) = (dir(x), dir(y));
            let (hx, hy) = (half(dx), half(dy));
            if hx != hy {
                return hx.cmp(&hy);
            }
            cross2(dx, dy).partial_cmp(&0.0).unwrap_or(Ordering::Equal).reverse()
        });
        let n = l.len();
        for i in 0..n {
            let (da, db) = (dir(l[i]), dir(l[(i + 1) % n]));
            let (la, lb) = ((da[0] * da[0] + da[1] * da[1]).sqrt(), (db[0] * db[0] + db[1] * db[1]).sqrt());
            if n > 1 && cross2(da, db).abs() < num!(angle.parallel.model) * la * lb && da[0] * db[0] + da[1] * db[1] > 0.0 {
                return Err(Refusal::Touching);
            }
        }
    }
    // trace: with the face on the left, at the end of u->v take the first edge clockwise
    // from v->u
    let mut seen: HashSet<(u32, u32)> = HashSet::new();
    let mut cycles: Vec<Vec<u32>> = Vec::new();
    let mut starts: Vec<(u32, u32)> = Vec::new();
    for (&v, l) in &nb {
        for &w in l {
            starts.push((v, w));
        }
    }
    starts.sort();
    let limit = starts.len() + 2;
    for (s0, s1) in starts {
        if seen.contains(&(s0, s1)) {
            continue;
        }
        let mut cyc = Vec::new();
        let (mut u, mut v) = (s0, s1);
        loop {
            seen.insert((u, v));
            cyc.push(u);
            if cyc.len() > limit {
                return Err(Refusal::Touching);
            }
            let Some(l) = nb.get(&v) else { return Err(Refusal::Touching) };
            let Some(idx) = l.iter().position(|&x| x == u) else { return Err(Refusal::Touching) };
            let w = l[(idx + l.len() - 1) % l.len()];
            u = v;
            v = w;
            if (u, v) == (s0, s1) {
                break;
            }
            if seen.contains(&(u, v)) {
                return Err(Refusal::Touching);
            }
        }
        cycles.push(cyc);
    }
    // each cycle must be a simple loop that does not walk an edge both ways
    for c in &cycles {
        let set: HashSet<u32> = c.iter().copied().collect();
        if set.len() != c.len() || c.len() < 3 {
            return Err(Refusal::Touching);
        }
    }
    let mut comp: HashMap<u32, u32> = HashMap::new();
    for &v in nb.keys() {
        comp.insert(v, v);
    }
    fn root(comp: &mut HashMap<u32, u32>, mut v: u32) -> u32 {
        while let Some(&p) = comp.get(&v) {
            if p == v {
                break;
            }
            v = p;
        }
        v
    }
    for &(a, b) in edges {
        if nb.contains_key(&a) && nb.contains_key(&b) {
            let (ra, rb) = (root(&mut comp, a), root(&mut comp, b));
            if ra != rb {
                comp.insert(ra, rb);
            }
        }
    }
    let polys: Vec<Vec<[f64; 2]>> = cycles.iter().map(|c| c.iter().map(|&v| uv(v)).collect()).collect();
    let areas: Vec<f64> = polys.iter().map(|p| area2(p)).collect();
    let cyc_comp: Vec<u32> = cycles.iter().map(|c| root(&mut comp, c[0])).collect();
    if areas.iter().any(|a| a.abs() < num!(area.zero.boolean)) {
        return Err(Refusal::Touching);
    }
    let outers: Vec<usize> = (0..cycles.len()).filter(|&i| areas[i] > 0.0).collect();
    let mut holes_of: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut cw_per_comp: HashMap<u32, u32> = HashMap::new();
    for i in 0..cycles.len() {
        if areas[i] < 0.0 {
            *cw_per_comp.entry(cyc_comp[i]).or_default() += 1;
            let q = polys[i][0];
            let mut best: Option<usize> = None;
            for &o in &outers {
                if cyc_comp[o] == cyc_comp[i] {
                    continue;
                }
                if in_poly(&polys[o], q) && best.map_or(true, |b| areas[o] < areas[b]) {
                    best = Some(o);
                }
            }
            if let Some(o) = best {
                holes_of.entry(o).or_default().push(i);
            }
        }
    }
    if cw_per_comp.values().any(|&c| c != 1) {
        return Err(Refusal::Touching);
    }
    let mut out = Vec::new();
    for &o in &outers {
        let mut ids = vec![o];
        if let Some(h) = holes_of.get(&o) {
            ids.extend(h.iter().copied());
        }
        let flat: Vec<Vec<[f64; 2]>> = ids.iter().map(|&i| polys[i].clone()).collect();
        let Some(q) = interior_point(&flat) else { return Err(Refusal::Touching) };
        let sample = add3(add3(scale3(f.e1, q[0]), scale3(f.e2, q[1])), scale3(f.n, f.d));
        match f.locate(pts, sample, num!(length.same_point.boolean_sample), num!(length.contact.boolean_sample))? {
            Loc::In => {}
            Loc::Out => continue,
            Loc::On => return Err(Refusal::Touching),
        }
        out.push(Piece { loops: ids.iter().map(|&i| cycles[i].clone()).collect(), sample });
    }
    let _ = (cross3, dot3);
    Ok(out)
}
