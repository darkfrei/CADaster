// block 12: the flat blank (`develop`): the plate stays where it is, every bend becomes a strip
// of the flat sheet, the piece after it follows the strip. The outline is the union of all
// pieces: the edges shared by two pieces (the joints) cancel, the rest is the outline.

use crate::folded::*;
use crate::folded_clear::triangles_of;
use crate::geom::{dist, signed_area};
use crate::refusal::Refusal;
use std::collections::HashMap;

#[allow(dead_code)] const POOL_TOL: f64 = crate::numbers::DEFAULT.length.same_point.folded_flat_pool_tol;
#[allow(dead_code)] const CELL: f64 = crate::numbers::DEFAULT.samples.grid.folded_cell;

struct Pool2 {
    pts: Vec<[f64; 2]>,
    grid: HashMap<(i64, i64), Vec<u32>>,
}

impl Pool2 {
    fn id(&mut self, p: [f64; 2]) -> u32 {
        let k = ((p[0] / num!(samples.grid.folded_cell)).floor() as i64, (p[1] / num!(samples.grid.folded_cell)).floor() as i64);
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(v) = self.grid.get(&(k.0 + dx, k.1 + dy)) {
                    for &i in v {
                        if dist(self.pts[i as usize], p) <= num!(length.same_point.folded_flat_pool_tol) {
                            return i;
                        }
                    }
                }
            }
        }
        self.pts.push(p);
        let id = self.pts.len() as u32 - 1;
        self.grid.entry(k).or_default().push(id);
        id
    }
}

fn separated(a: &[[f64; 2]], b: &[[f64; 2]], eps: f64) -> bool {
    for poly in [a, b] {
        let n = poly.len();
        for i in 0..n {
            let (p, q) = (poly[i], poly[(i + 1) % n]);
            let l = dist(p, q);
            if l < num!(guard.direction.solids) {
                continue;
            }
            let ax = [(q[1] - p[1]) / l, -(q[0] - p[0]) / l];
            let span = |c: &[[f64; 2]]| {
                let mut lo = f64::MAX;
                let mut hi = f64::MIN;
                for v in c {
                    let d = v[0] * ax[0] + v[1] * ax[1];
                    lo = lo.min(d);
                    hi = hi.max(d);
                }
                (lo, hi)
            };
            let (al, ah) = span(a);
            let (bl, bh) = span(b);
            if bl - ah >= eps || al - bh >= eps {
                return true;
            }
        }
    }
    false
}

pub(crate) fn develop(tree: &Tree, t: f64, k: f64) -> Result<Blank, Refusal> {
    let nn = tree.nodes.len();
    let mut lay: Vec<Vec<[f64; 2]>> = Vec::with_capacity(nn);
    lay.push(tree.nodes[0].pts.clone());
    let mut strips: Vec<[[f64; 2]; 4]> = Vec::new();
    let mut bends_out: Vec<([f64; 2], [f64; 2], f64)> = Vec::new();
    for b in &tree.bends {
        let p = &lay[b.parent];
        let m = p.len();
        let (a, bb) = (p[b.side], p[(b.side + 1) % m]);
        let l = dist(a, bb);
        let e = [(bb[0] - a[0]) / l, (bb[1] - a[1]) / l];
        let o = if signed_area(p) > 0.0 { [e[1], -e[0]] } else { [-e[1], e[0]] };
        let ls = b.alpha.abs() * (b.radius + k * t);
        let at = |s: f64, w: f64| [a[0] + e[0] * s + o[0] * w, a[1] + e[1] * s + o[1] * w];
        strips.push([at(b.from, 0.0), at(b.to, 0.0), at(b.to, ls), at(b.from, ls)]);
        bends_out.push((at(b.from, 0.5 * ls), at(b.to, 0.5 * ls), b.deg));
        let child: Vec<[f64; 2]> = tree.nodes[b.child].pts.iter().map(|q| at(q[0], ls + q[1])).collect();
        lay.push(child);
    }
    // overlap in the flat state
    let mut parts: Vec<Vec<Vec<[f64; 2]>>> = Vec::new();
    for poly in &lay {
        let tris = triangles_of(poly).ok_or(Refusal::Unsupported)?;
        parts.push(tris.iter().map(|tr| tr.iter().map(|&i| poly[i]).collect()).collect());
    }
    for s in &strips {
        parts.push(vec![s.to_vec()]);
    }
    let joined = |i: usize, j: usize| -> bool {
        let (lo, hi) = (i.min(j), i.max(j));
        if lo < nn && hi >= nn {
            let b = &tree.bends[hi - nn];
            return b.parent == lo || b.child == lo;
        }
        false
    };
    for i in 0..parts.len() {
        for j in i + 1..parts.len() {
            if joined(i, j) {
                continue;
            }
            for a in &parts[i] {
                for b in &parts[j] {
                    if !separated(a, b, num!(length.contact.folded_clear)) {
                        return Err(Refusal::SelfOverlap);
                    }
                }
            }
        }
    }
    // the union: boundary edges of every piece, the shared ones cancel
    let mut pool = Pool2 { pts: Vec::new(), grid: HashMap::new() };
    let mut edges: HashMap<(u32, u32), ()> = HashMap::new();
    let mut order: Vec<(u32, u32)> = Vec::new();
    let mut polys: Vec<Vec<[f64; 2]>> = Vec::new();
    for (i, poly) in lay.iter().enumerate() {
        // points of the polygon with the cut points of its bends
        let m = poly.len();
        let mut pts: Vec<[f64; 2]> = Vec::new();
        for s in 0..m {
            let (a, b) = (poly[s], poly[(s + 1) % m]);
            let l = dist(a, b);
            let is_joint = tree.nodes[i].bend.is_some() && s == tree.nodes[i].joint;
            let cuts = if is_joint { vec![0.0, l] } else { tree.cuts(i, s) };
            for &c in &cuts[..cuts.len() - 1] {
                pts.push(if c <= 0.0 { a } else { [a[0] + (b[0] - a[0]) * (c / l), a[1] + (b[1] - a[1]) * (c / l)] });
            }
        }
        polys.push(pts);
    }
    for s in &strips {
        polys.push(s.to_vec());
    }
    for mut pts in polys {
        if signed_area(&pts) < 0.0 {
            pts.reverse();
        }
        let ids: Vec<u32> = pts.iter().map(|&p| pool.id(p)).collect();
        let n = ids.len();
        for i in 0..n {
            let (a, b) = (ids[i], ids[(i + 1) % n]);
            if a == b {
                return Err(Refusal::Unsupported);
            }
            if edges.remove(&(b, a)).is_some() {
                order.retain(|&e| e != (b, a));
            } else if edges.insert((a, b), ()).is_some() {
                return Err(Refusal::Unsupported);
            } else {
                order.push((a, b));
            }
        }
    }
    if order.len() < 3 {
        return Err(Refusal::Unsupported);
    }
    let mut next: HashMap<u32, u32> = HashMap::new();
    for &(a, b) in &order {
        if next.insert(a, b).is_some() {
            return Err(Refusal::Unsupported);
        }
    }
    let start = order[0].0;
    let mut ring: Vec<u32> = vec![start];
    let mut cur = start;
    loop {
        let Some(&nx) = next.get(&cur) else { return Err(Refusal::Unsupported) };
        if nx == start {
            break;
        }
        ring.push(nx);
        cur = nx;
        if ring.len() > order.len() {
            return Err(Refusal::Unsupported);
        }
    }
    // one piece without holes: the ring uses every edge
    if ring.len() != order.len() {
        return Err(Refusal::Unsupported);
    }
    let mut outline: Vec<[f64; 2]> = ring.iter().map(|&i| pool.pts[i as usize]).collect();
    if signed_area(&outline) <= 0.0 {
        return Err(Refusal::Unsupported);
    }
    // drop the points that lie on the line of their neighbours
    loop {
        let n = outline.len();
        if n <= 3 {
            break;
        }
        let mut drop = None;
        for i in 0..n {
            let (p, c, q) = (outline[(i + n - 1) % n], outline[i], outline[(i + 1) % n]);
            let (u, v) = ([c[0] - p[0], c[1] - p[1]], [q[0] - c[0], q[1] - c[1]]);
            let (lu, lv) = ((u[0] * u[0] + u[1] * u[1]).sqrt(), (v[0] * v[0] + v[1] * v[1]).sqrt());
            let cr = u[0] * v[1] - u[1] * v[0];
            if cr.abs() <= num!(angle.parallel.model) * lu * lv && u[0] * v[0] + u[1] * v[1] > 0.0 {
                drop = Some(i);
                break;
            }
        }
        match drop {
            Some(i) => {
                outline.remove(i);
            }
            None => break,
        }
    }
    Ok(Blank { outline, bends: bends_out })
}
