// block 11, part 2: the arrangement of one face with round surfaces: segments split at vertices,
// closed cycles traced in the chart of the face (the rotation of the segments round a vertex is
// the order of their directions in the chart), regions made of the cycles (also on the periodic
// surfaces, where a cycle may wind once round the axis), a sample point inside every region.

use crate::boolean_pool::{len3, seg_dist, Loc, V3};
use crate::boxes::Tree;
use crate::geom::sub3;
use crate::refusal::Refusal;
use crate::round_geo::*;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

pub struct Piece {
    pub loops: Vec<Vec<Use>>,
    pub sample: V3,
}

/// every segment cut at the pool vertices that lie on it
pub fn split_segs(geo: &Geo, segs: &[Seg]) -> Result<Vec<Seg>, Refusal> {
    split_segs_at(geo, segs, None)
}

/// as `split_segs`, only at the vertices of `at` (a pool also holds points that were looked at
/// and not used)
pub fn split_segs_at(geo: &Geo, segs: &[Seg], at: Option<&HashSet<u32>>) -> Result<Vec<Seg>, Refusal> {
    let mut out: HashSet<Seg> = HashSet::new();
    for &s in segs {
        let (lo, hi) = geo.bbox(s);
        let (t0, _) = geo.range(s);
        let cv = &geo.curves[s.curve as usize];
        let mut on: Vec<(f64, u32)> = Vec::new();
        for (i, &p) in geo.pool.pts.iter().enumerate() {
            let i = i as u32;
            if i == s.a || i == s.b || at.is_some_and(|l| !l.contains(&i)) {
                continue;
            }
            if (0..3).any(|k| p[k] < lo[k] - num!(length.margin.boolean_band) || p[k] > hi[k] + num!(length.margin.boolean_band)) {
                continue;
            }
            let d = geo.dist(s, p);
            if d <= num!(length.same_point.boolean_snap) {
                let t = geo.param_of(s.curve, i);
                let rel = cv.beyond(t, t0);
                on.push((rel, i));
            } else if d <= num!(length.contact.boolean_band) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
        }
        on.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(Ordering::Equal));
        let mut prev = s.a;
        for (_, v) in on {
            out.insert(Seg { curve: s.curve, a: prev, b: v });
            prev = v;
        }
        out.insert(Seg { curve: s.curve, a: prev, b: s.b });
    }
    let mut v: Vec<Seg> = out.into_iter().collect();
    v.sort();
    Ok(v)
}

/// `split_segs` by a tree over the vertices of the pool: only those are asked that lie in the box of the segment
pub(crate) fn split_segs_near(geo: &Geo, pool: &Tree, segs: &[Seg]) -> Result<Vec<Seg>, Refusal> {
    let mut out: HashSet<Seg> = HashSet::new();
    for &s in segs {
        let mut near: Vec<u32> = Vec::new();
        pool.any(&geo.bbox(s), 2.0 * num!(length.margin.boolean_band), |i| {
            near.push(i as u32);
            false
        });
        near.retain(|i| *i != s.a && *i != s.b);
        if near.is_empty() {
            out.insert(s);
        } else {
            // (at the vertices near by alone it does what it does at all)
            out.extend(split_segs_at(geo, &[s], Some(&near.into_iter().collect()))?);
        }
    }
    let mut v: Vec<Seg> = out.into_iter().collect();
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

fn cross2(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub struct Cyc {
    pub uses: Vec<Use>,
    pub poly: Poly,
    pub area: f64,
}

fn make_cyc(geo: &Geo, surf: &Surf, uses: Vec<Use>) -> Cyc {
    let poly = loop_poly(geo, surf, &uses);
    let area = if poly.nu == 0 { poly.area() } else { 0.0 };
    Cyc { uses, poly, area }
}

// the x values at which the loops cross the vertical line through xq (all translates)
fn crossings_at(polys: &[&Poly], period: Option<f64>, xq: f64) -> Vec<f64> {
    let mut ys = Vec::new();
    for pl in polys {
        let n = pl.pts.len();
        let shift = pl.nu as f64 * period.unwrap_or(0.0);
        for i in 0..n {
            let a = pl.pts[i];
            let mut b = pl.pts[(i + 1) % n];
            if i + 1 == n {
                b[0] += shift;
            }
            if a[0] == b[0] {
                continue;
            }
            let (xl, xh) = (a[0].min(b[0]), a[0].max(b[0]));
            let (k0, k1) = match period {
                Some(p) => (((xq - xh) / p).floor() as i64, ((xq - xl) / p).floor() as i64 + 1),
                None => (0, 0),
            };
            for k in k0..=k1 {
                let off = k as f64 * period.unwrap_or(0.0);
                if xl + off <= xq && xq < xh + off {
                    ys.push(a[1] + (xq - off - a[0]) * (b[1] - a[1]) / (b[0] - a[0]));
                }
            }
        }
    }
    ys
}

fn chart_clearance(polys: &[&Poly], period: Option<f64>, q: [f64; 2]) -> f64 {
    let mut best = f64::MAX;
    for pl in polys {
        let n = pl.pts.len();
        let shift = pl.nu as f64 * period.unwrap_or(0.0);
        for i in 0..n {
            let a = pl.pts[i];
            let mut b = pl.pts[(i + 1) % n];
            if i + 1 == n {
                b[0] += shift;
            }
            let ks: &[f64] = if period.is_some() { &[-1.0, 0.0, 1.0] } else { &[0.0] };
            for &k in ks {
                let off = k * period.unwrap_or(0.0);
                let (pa, pb) = ([a[0] + off, a[1], 0.0], [b[0] + off, b[1], 0.0]);
                best = best.min(seg_dist([q[0], q[1], 0.0], pa, pb).0);
            }
        }
    }
    best
}

/// the smallest clearance a sample point must have from the sides of its region
#[allow(dead_code)] const CLEAR: f64 = crate::numbers::DEFAULT.length.contact.round_clear;

/// a point inside the region bounded by the loops, far from all of them
pub fn interior_sample(polys: &[&Poly], period: Option<f64>) -> Option<[f64; 2]> {
    interior_sample_over(polys, period, None)
}

/// as `interior_sample`; `floor`: the height at which a region without a lower loop ends (the
/// tip of a cone)
pub fn interior_sample_over(polys: &[&Poly], period: Option<f64>, floor: Option<f64>) -> Option<[f64; 2]> {
    if polys.iter().map(|p| p.pts.len()).sum::<usize>() > int!(samples.along.round_combine_known) {
        // looked for on thinned loops, then held to the full ones by the same two conditions
        let thin = |p: &&Poly| Poly { pts: p.pts.iter().step_by((p.pts.len() / 48).max(1)).copied().collect(), nu: p.nu, span: p.span };
        let thin: Vec<Poly> = polys.iter().map(thin).collect();
        if let Some(q) = interior_sample_full(&thin.iter().collect::<Vec<_>>(), period, floor) {
            if winding(polys, period, q) == 1 && chart_clearance(polys, period, q) >= num!(length.contact.round_clear) {
                return Some(q);
            }
        }
    }
    interior_sample_full(polys, period, floor)
}

fn interior_sample_full(polys: &[&Poly], period: Option<f64>, floor: Option<f64>) -> Option<[f64; 2]> {
    let mut xs: Vec<f64> = polys.iter().flat_map(|p| p.pts.iter().map(|q| q[0])).collect();
    if xs.is_empty() {
        return None;
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let wraps = polys.iter().any(|p| p.nu != 0);
    let (x0, x1) = if wraps { (xs[0], xs[0] + period.unwrap_or(0.0)) } else { (xs[0], xs[xs.len() - 1]) };
    let mut cols: Vec<f64> = (0..int!(samples.along.round_interior_sample_full_2)).map(|k| x0 + (x1 - x0) * (k as f64 + 0.5) / 32.0).collect();
    xs.dedup_by(|a, b| (*a - *b).abs() < num!(length.same_point.model));
    if xs.len() <= int!(limit.most.round_interior_sample_full) {
        for w in xs.windows(2) {
            cols.push(0.5 * (w[0] + w[1]));
        }
    }
    let mut cands: Vec<(f64, [f64; 2])> = Vec::new();
    for xq in cols {
        let mut ys = crossings_at(polys, period, xq);
        ys.extend(floor);
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        for w in ys.windows(2) {
            let gap = w[1] - w[0];
            if gap > num!(relative.factor_on_tolerance.round_same_surf) * num!(length.contact.round_clear) {
                let q = [xq, 0.5 * (w[0] + w[1])];
                // only the gaps that are inside the region (a wide hole must not crowd out a thin ring)
                if winding(polys, period, q) == 1 {
                    cands.push((gap, q));
                }
            }
        }
    }
    cands.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));
    let mut best: Option<(f64, [f64; 2])> = None;
    for (_, q) in cands.into_iter().take(int!(samples.along.round_interior_sample_full)) {
        let c = chart_clearance(polys, period, q);
        if best.map_or(true, |b| c > b.0) {
            best = Some((c, q));
        }
    }
    best.filter(|b| b.0 >= num!(length.contact.round_clear)).map(|b| b.1)
}

/// does `interior_sample` find a point? It looks for the best of 24 places, here the first good one of the same places ends the search, and
/// only as many are tested for lying inside as that takes
pub(crate) fn has_sample(polys: &[&Poly], period: Option<f64>) -> bool {
    // (long loops are looked at with fewer points there, which is faster still)
    if polys.iter().map(|p| p.pts.len()).sum::<usize>() > int!(samples.along.round_combine_known) {
        return interior_sample(polys, period).is_some();
    }
    let mut xs: Vec<f64> = polys.iter().flat_map(|p| p.pts.iter().map(|q| q[0])).collect();
    if xs.is_empty() {
        return false;
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let wraps = polys.iter().any(|p| p.nu != 0);
    let (x0, x1) = if wraps { (xs[0], xs[0] + period.unwrap_or(0.0)) } else { (xs[0], xs[xs.len() - 1]) };
    let mut cols: Vec<f64> = (0..int!(samples.along.round_interior_sample_full_2)).map(|k| x0 + (x1 - x0) * (k as f64 + 0.5) / 32.0).collect();
    xs.dedup_by(|a, b| (*a - *b).abs() < num!(length.same_point.model));
    if xs.len() <= int!(limit.most.round_interior_sample_full) {
        cols.extend(xs.windows(2).map(|w| 0.5 * (w[0] + w[1])));
    }
    let mut cands: Vec<(f64, [f64; 2])> = Vec::new();
    for xq in cols {
        let mut ys = crossings_at(polys, period, xq);
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        cands.extend(ys.windows(2).filter(|w| w[1] - w[0] > num!(relative.factor_on_tolerance.round_same_surf) * num!(length.contact.round_clear)).map(|w| (w[1] - w[0], [xq, 0.5 * (w[0] + w[1])])));
    }
    cands.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));
    cands.into_iter().filter(|c| winding(polys, period, c.1) == 1).take(int!(samples.along.round_interior_sample_full)).any(|c| chart_clearance(polys, period, c.1) >= num!(length.contact.round_clear))
}

// a point of a loop that is not at the x of a vertex of another loop with the same sampling
fn probe(p: &Poly, i: usize) -> [f64; 2] {
    let n = p.pts.len();
    let (a, b) = (p.pts[i % n], p.pts[(i + 1) % n]);
    [a[0] + 0.371 * (b[0] - a[0]), a[1] + 0.371 * (b[1] - a[1])]
}

struct Region {
    outers: Vec<usize>,
    holes: Vec<usize>,
    area: f64,
    comp: Option<usize>,
}

fn region_polys<'a>(cycs: &'a [Cyc], r: &Region, holes_too: bool) -> Vec<&'a Poly> {
    let mut v: Vec<&Poly> = r.outers.iter().map(|&i| &cycs[i].poly).collect();
    if holes_too {
        v.extend(r.holes.iter().map(|&i| &cycs[i].poly));
    }
    v
}

// each hole cycle goes to the smallest region (other than its own component) that holds it
fn assign_holes(cycs: &[Cyc], regions: &mut [Region], holes: &[(usize, Option<usize>)], period: Option<f64>) -> Vec<usize> {
    let mut lost = Vec::new();
    for &(h, comp) in holes {
        let q = probe(&cycs[h].poly, cycs[h].poly.pts.len() / 2);
        let mut best: Option<usize> = None;
        for (ri, r) in regions.iter().enumerate() {
            if comp.is_some() && r.comp == comp {
                continue;
            }
            let polys = region_polys(cycs, r, false);
            if winding(&polys, period, q) == 1 && best.map_or(true, |b| r.area < regions[b].area) {
                best = Some(ri);
            }
        }
        match best {
            Some(b) => regions[b].holes.push(h),
            None => lost.push(h),
        }
    }
    lost
}

// vertical order of groups of wrapping cycles: lowest first. `groups[i]` holds the cycles of
// one component; the result lists the cycle indices in that order, the lower cycle of a
// component (the one that winds the other way) first
fn order_wrapping(cycs: &[Cyc], groups: &[Vec<usize>], period: Option<f64>) -> Vec<usize> {
    let top_of = |g: &Vec<usize>| -> usize { *g.iter().find(|&&c| cycs[c].poly.nu == 1).unwrap_or(&g[0]) };
    let mut rank: Vec<(usize, usize)> = Vec::new();
    for (j, gj) in groups.iter().enumerate() {
        let cj = top_of(gj);
        let mut r = 0;
        for (i, gi) in groups.iter().enumerate() {
            if i == j {
                continue;
            }
            let q = probe(&cycs[gi[0]].poly, 0);
            // q is below the top cycle of j
            if winding(&[&cycs[cj].poly], period, q) != 0 {
                r += 1;
            }
        }
        rank.push((r, j));
    }
    // r counts the groups below: the lowest group has none
    rank.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = Vec::new();
    for (_, j) in rank {
        let mut g = groups[j].clone();
        g.sort_by_key(|&c| cycs[c].poly.nu);
        out.extend(g);
    }
    out
}

/// loops in groups: cycles of a face of one surface, all boundaries of material (final faces).
/// Returns one entry per face: its loops, outer first.
pub fn faces_of_cycles(geo: &Geo, surf: &Surf, cycles: Vec<Vec<Use>>) -> Result<Vec<Vec<Vec<Use>>>, Refusal> {
    faces_of_cycles_tip(geo, surf, cycles, false)
}

/// as `faces_of_cycles`; `tip`: on a cone, the lowest loop may close a face that ends in the tip
pub fn faces_of_cycles_tip(geo: &Geo, surf: &Surf, cycles: Vec<Vec<Use>>, tip: bool) -> Result<Vec<Vec<Vec<Use>>>, Refusal> {
    let period = surf.period();
    let cycs: Vec<Cyc> = cycles.into_iter().map(|c| make_cyc(geo, surf, c)).collect();
    let mut regions: Vec<Region> = Vec::new();
    let mut holes: Vec<(usize, Option<usize>)> = Vec::new();
    let mut wrapping: Vec<usize> = Vec::new();
    for (i, c) in cycs.iter().enumerate() {
        if c.poly.nu == 0 {
            if c.area > num!(area.zero.boolean) {
                regions.push(Region { outers: vec![i], holes: vec![], area: c.area, comp: Some(i) });
            } else if c.area < -num!(area.zero.boolean) {
                holes.push((i, Some(i)));
            } else {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
        } else if c.poly.nu.abs() == 1 {
            wrapping.push(i);
        } else {
            return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
        }
    }
    if !wrapping.is_empty() {
        let groups: Vec<Vec<usize>> = wrapping.iter().map(|&i| vec![i]).collect();
        let mut order = order_wrapping(&cycs, &groups, period);
        if tip && order.len() % 2 == 1 && cycs[order[0]].poly.nu == -1 {
            regions.push(Region { outers: vec![order.remove(0)], holes: vec![], area: f64::MAX, comp: None });
        }
        if order.len() % 2 != 0 {
            return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
        }
        for pair in order.chunks(2) {
            if cycs[pair[0]].poly.nu != 1 || cycs[pair[1]].poly.nu != -1 {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
            regions.push(Region { outers: vec![pair[0], pair[1]], holes: vec![], area: f64::MAX, comp: None });
        }
    }
    let lost = assign_holes(&cycs, &mut regions, &holes, period);
    if !lost.is_empty() {
        return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
    }
    let mut out = Vec::new();
    for r in &regions {
        let mut loops: Vec<Vec<Use>> = r.outers.iter().map(|&i| cycs[i].uses.clone()).collect();
        loops.extend(r.holes.iter().map(|&i| cycs[i].uses.clone()));
        out.push(loops);
    }
    Ok(out)
}

/// two curvatures (1/mm) closer than this are not told apart
#[allow(dead_code)] const MIN_BEND: f64 = crate::numbers::DEFAULT.length.smallest_size.round_min_bend;

// how much a segment turns to the left where it leaves its start (or, walked backward, its end):
// the signed curvature, on flat faces and for lines, circles and ellipses only
fn bend(geo: &Geo, surf: &Surf, (s, back): (Seg, bool)) -> Option<f64> {
    if surf.kind != Kind::Plane {
        return None;
    }
    match &geo.curves[s.curve as usize] {
        Curve::Line { .. } => Some(0.0),
        Curve::Conic { c, .. } => {
            let (p, t) = if back { (geo.p(s.b), geo.tan_end(s)) } else { (geo.p(s.a), geo.tan_start(s)) };
            let (d, w) = (surf.dir(p, t), surf.dir(p, sub3(*c, p)));
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            let k = cross2(d, w) / (l * l * l);
            Some(if back { -k } else { k })
        }
        Curve::Free(_) => None,
    }
}

/// the pieces into which the segments cut the face; pieces outside the face are dropped
pub fn arrange(geo: &Geo, f: &RFace, segs: &[Seg]) -> Result<Vec<Piece>, Refusal> {
    let surf = &f.surf;
    let period = surf.period();
    // the face as it is: no new segment
    let own: HashSet<Seg> = f.segs().collect();
    if segs.len() == own.len() && segs.iter().all(|s| own.contains(s)) {
        let polys: Vec<&Poly> = f.polys.iter().collect();
        let Some(q) = interior_sample(&polys, period) else { return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())) };
        return Ok(vec![Piece { loops: f.loops.clone(), sample: surf.unchart(q) }]);
    }
    let mut alive: HashSet<Seg> = segs.iter().copied().collect();
    type He = (Seg, bool);
    let build = |alive: &HashSet<Seg>| -> HashMap<u32, Vec<He>> {
        let mut at: HashMap<u32, Vec<He>> = HashMap::new();
        for &s in alive.iter() {
            at.entry(s.a).or_default().push((s, false));
            at.entry(s.b).or_default().push((s, true));
        }
        at
    };
    // dangling segments cut nothing
    loop {
        let at = build(&alive);
        let leaf = at.iter().find(|(_, l)| l.len() <= 1).map(|(&v, _)| v);
        let Some(v) = leaf else { break };
        for (s, _) in at.get(&v).cloned().unwrap_or_default() {
            alive.remove(&s);
        }
    }
    let mut at = build(&alive);
    for (&v, l) in at.iter_mut() {
        let p = geo.p(v);
        let dir = |h: &He| -> [f64; 2] {
            let t = if !h.1 { geo.tan_start(h.0) } else { let e = geo.tan_end(h.0); [-e[0], -e[1], -e[2]] };
            surf.dir(p, t)
        };
        l.sort_by(|x, y| {
            let (dx, dy) = (dir(x), dir(y));
            let (hx, hy) = (half(dx), half(dy));
            if hx != hy {
                return hx.cmp(&hy);
            }
            cross2(dx, dy).partial_cmp(&0.0).unwrap_or(Ordering::Equal).reverse()
        });
        let n = l.len();
        // the pair before was put in order by its curvatures
        let (mut bent, mut first_bent) = (false, false);
        for i in 0..n {
            if n < 2 {
                break;
            }
            let j = (i + 1) % n;
            let (da, db) = (dir(&l[i]), dir(&l[j]));
            let (la, lb) = ((da[0] * da[0] + da[1] * da[1]).sqrt(), (db[0] * db[0] + db[1] * db[1]).sqrt());
            if la < num!(length.zero_edge.solids_way) || lb < num!(length.zero_edge.solids_way) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
            // (with two segments only, a cusp of the outline: no order to decide)
            let same = cross2(da, db).abs() < num!(angle.parallel.fillet) * la * lb && da[0] * db[0] + da[1] * db[1] > 0.0;
            if same && (n > 2 || !f.eased) {
                // two that leave the vertex the same way (a cut along the touch line of a round): the
                // one that turns more to the left comes later. Three such are not put in order
                match (bend(geo, surf, l[i]), bend(geo, surf, l[j])) {
                    (Some(a), Some(b)) if n > 2 && !bent && (a - b).abs() > num!(length.smallest_size.round_min_bend) && !(j == 0 && first_bent) => {
                        if a > b {
                            l.swap(i, j);
                        }
                    }
                    _ => return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())),
                }
            }
            bent = same;
            first_bent |= i == 0 && same;
        }
    }
    // trace, the face on the left
    let mut seen: HashSet<He> = HashSet::new();
    let mut starts: Vec<He> = at.values().flatten().copied().collect();
    starts.sort();
    let limit = starts.len() + 2;
    let mut raw: Vec<Vec<Use>> = Vec::new();
    for s0 in starts {
        if seen.contains(&s0) {
            continue;
        }
        let mut cyc: Vec<Use> = Vec::new();
        let mut h = s0;
        loop {
            seen.insert(h);
            cyc.push(h);
            if cyc.len() > limit {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
            let w = if !h.1 { h.0.b } else { h.0.a };
            let Some(l) = at.get(&w) else { return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())) };
            let twin = (h.0, !h.1);
            let Some(idx) = l.iter().position(|&x| x == twin) else { return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())) };
            h = l[(idx + l.len() - 1) % l.len()];
            if h == s0 {
                break;
            }
            if seen.contains(&h) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
        }
        raw.push(cyc);
    }
    // components of the graph
    let mut parent: HashMap<u32, u32> = at.keys().map(|&v| (v, v)).collect();
    fn root(p: &mut HashMap<u32, u32>, mut v: u32) -> u32 {
        while let Some(&q) = p.get(&v) {
            if q == v {
                break;
            }
            v = q;
        }
        v
    }
    for s in alive.iter() {
        let (ra, rb) = (root(&mut parent, s.a), root(&mut parent, s.b));
        if ra != rb {
            parent.insert(ra, rb);
        }
    }
    let cycs: Vec<Cyc> = raw.into_iter().map(|c| make_cyc(geo, surf, c)).collect();
    let comp_of = |parent: &mut HashMap<u32, u32>, c: &Cyc| -> usize { root(parent, c.uses[0].0.a) as usize };
    let comps: Vec<usize> = cycs.iter().map(|c| comp_of(&mut parent, c)).collect();
    let mut regions: Vec<Region> = Vec::new();
    let mut holes: Vec<(usize, Option<usize>)> = Vec::new();
    let mut wrap_by_comp: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut cw_count: HashMap<usize, u32> = HashMap::new();
    for (i, c) in cycs.iter().enumerate() {
        match c.poly.nu {
            0 => {
                if c.area > num!(area.zero.boolean) {
                    regions.push(Region { outers: vec![i], holes: vec![], area: c.area, comp: Some(comps[i]) });
                } else if c.area < -num!(area.zero.boolean) {
                    holes.push((i, Some(comps[i])));
                    *cw_count.entry(comps[i]).or_default() += 1;
                } else {
                    return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
                }
            }
            1 | -1 => wrap_by_comp.entry(comps[i]).or_default().push(i),
            _ => return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())),
        }
    }
    for (c, l) in &wrap_by_comp {
        let ups = l.iter().filter(|&&i| cycs[i].poly.nu == 1).count();
        if l.len() != 2 || ups != 1 || cw_count.get(c).copied().unwrap_or(0) != 0 {
            return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
        }
    }
    let all_comps: HashSet<usize> = comps.iter().copied().collect();
    for c in &all_comps {
        if !wrap_by_comp.contains_key(c) && cw_count.get(c).copied().unwrap_or(0) != 1 {
            return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
        }
    }
    if !wrap_by_comp.is_empty() {
        let mut keys: Vec<usize> = wrap_by_comp.keys().copied().collect();
        keys.sort();
        let groups: Vec<Vec<usize>> = keys.iter().map(|k| wrap_by_comp[k].clone()).collect();
        let order = order_wrapping(&cycs, &groups, period);
        let mut i = 0;
        if f.tip && cycs[order[0]].poly.nu == -1 {
            regions.push(Region { outers: vec![order[0]], holes: vec![], area: f64::MAX, comp: None });
            i = 1;
        }
        while i + 1 < order.len() {
            if cycs[order[i]].poly.nu == 1 && cycs[order[i + 1]].poly.nu == -1 {
                regions.push(Region { outers: vec![order[i], order[i + 1]], holes: vec![], area: f64::MAX, comp: None });
                i += 2;
            } else {
                i += 1;
            }
        }
    }
    let _ = assign_holes(&cycs, &mut regions, &holes, period);
    let mut out = Vec::new();
    for r in &regions {
        let outer_polys = region_polys(&cycs, r, true);
        let floor = (f.tip && r.outers.len() == 1 && cycs[r.outers[0]].poly.nu != 0).then_some(0.0);
        let Some(q) = interior_sample_over(&outer_polys, period, floor) else { return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())) };
        let sample = surf.unchart(q);
        match f.locate_sample(geo, sample)? {
            Loc::In => {}
            Loc::Out => continue,
            Loc::On => return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())),
        }
        let mut loops: Vec<Vec<Use>> = r.outers.iter().map(|&i| cycs[i].uses.clone()).collect();
        loops.extend(r.holes.iter().map(|&i| cycs[i].uses.clone()));
        out.push(Piece { loops, sample });
    }
    let _ = (len3, sub3);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sample_is_there_when_the_search_for_the_best_one_finds_one() {
        let mut k = 11u64;
        let mut draw = move || {
            k = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (k >> 11) as f64 / (1u64 << 53) as f64
        };
        let poly = |pts: Vec<[f64; 2]>| {
            let side = |f: fn(f64, f64) -> f64, i: usize, from: f64| pts.iter().map(|p| p[i]).fold(from, f);
            let span = [side(f64::min, 0, f64::MAX), side(f64::max, 0, f64::MIN), side(f64::min, 1, f64::MAX), side(f64::max, 1, f64::MIN)];
            Poly { pts, nu: 0, span }
        };
        let (mut yes, mut no) = (0, 0);
        for round in 0..1500 {
            // a star, pressed flat to as little as nothing, with a hole that leaves a ring of any width; now and then of many points
            let n = if round % 40 == 0 { 450 } else { 3 + (draw() * 30.0) as usize };
            let flat = [1.0, 1e-2, 1e-3, 1e-4, 3e-5][(draw() * 5.0) as usize];
            let way: Vec<f64> = (0..n).map(|_| 0.4 + draw()).collect();
            let ring = |scale: f64, back: bool| {
                let mut p: Vec<[f64; 2]> = (0..n).map(|i| { let a = i as f64 / n as f64 * std::f64::consts::TAU; [scale * way[i] * a.cos(), flat * scale * way[i] * a.sin()] }).collect();
                if back {
                    p.reverse();
                }
                p
            };
            let mut polys = vec![poly(ring(1.0, false))];
            if draw() < 0.5 {
                polys.push(poly(ring([0.5, 0.99, 0.9999][(draw() * 3.0) as usize], true)));
            }
            let polys: Vec<&Poly> = polys.iter().collect();
            let want = interior_sample(&polys, None).is_some();
            assert_eq!(has_sample(&polys, None), want, "round {round}: {n} points, pressed to {flat}");
            if want { yes += 1 } else { no += 1 }
        }
        assert!(yes > 100 && no > 100, "{yes} {no}");
    }
}
