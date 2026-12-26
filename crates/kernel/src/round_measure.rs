// block 11, part 2: volume, area and mesh of cylinder faces with any loops (the older code knows
// a plain wall between two circles, a drilled wall between two round rims, an upright arc part,
// and the mitred part of a tray), and the sweep of an arc about its own axis.

use crate::geom::{cross3, dot3, sub3};
use crate::mesh::plane_basis;
use crate::model::*;
use crate::triangulate::triangulate;
use std::f64::consts::TAU;

fn unit(v: Vec3) -> Vec3 {
    let l = dot3(v, v).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

impl Body {
    /// the angle (0, 2 pi) that an `Arc` edge turns about its own axis
    pub(crate) fn arc_sweep(&self, e: EdgeId) -> f64 {
        let Edge::Arc { from, to, center, axis, .. } = &self.edges[e.0 as usize] else { return 0.0 };
        let (u, w) = (sub3(self.pos(*from), *center), sub3(self.pos(*to), *center));
        let n = unit(*axis);
        dot3(cross3(u, w), n).atan2(dot3(u, w)).rem_euclid(TAU)
    }

    /// the wall between two full circles (the older code knows it)
    pub(crate) fn plain_cylinder(&self, f: &Face) -> bool {
        let circle = |l: &Loop| matches!(l.as_slice(), [(e, _)] if matches!(self.edges[e.0 as usize], Edge::Circle { .. }));
        f.inner.len() == 1 && circle(&f.outer) && circle(&f.inner[0])
    }

    /// do the two circles of a plain cylinder wall start at the same angle round the axis
    /// (the older strip pairs their samples one by one)
    pub(crate) fn rims_aligned(&self, f: &Face, origin: Vec3, axis: Vec3) -> bool {
        let a = unit(axis);
        let (u0, v0) = plane_basis(a);
        let ang = |l: &Loop| -> f64 {
            match &self.edges[l[0].0 .0 as usize] {
                Edge::Circle { vertex, .. } => {
                    let q = sub3(self.pos(*vertex), origin);
                    dot3(q, v0).atan2(dot3(q, u0))
                }
                _ => 0.0,
            }
        };
        let (Some(i0), true) = (f.inner.first(), f.outer.len() == 1) else { return true };
        let d = (ang(&f.outer) - ang(i0)).rem_euclid(TAU);
        d < num!(angle.full_turn.solids) || d > TAU - num!(angle.full_turn.solids)
    }

    // the integral of h dphi along an edge walked forward (h along the axis from `o`, phi the
    // angle about the axis `a`); None for an edge that does not lie on the cylinder this way
    fn h_dphi(&self, e: EdgeId, o: Vec3, a: Vec3, r: f64) -> Option<f64> {
        let h_of = |p: Vec3| dot3(sub3(p, o), a);
        match &self.edges[e.0 as usize] {
            Edge::Line { from, to } => {
                let d = unit(sub3(self.pos(*to), self.pos(*from)));
                (cross3(d, a).iter().map(|v| v * v).sum::<f64>().sqrt() < num!(angle.parallel.model)).then_some(0.0)
            }
            Edge::Circle { center, axis, .. } => {
                let n = unit(*axis);
                (cross3(n, a).iter().map(|v| v * v).sum::<f64>().sqrt() < num!(angle.parallel.model)).then(|| h_of(*center) * TAU * dot3(n, a).signum())
            }
            Edge::Arc { center, axis, .. } => {
                let n = unit(*axis);
                (cross3(n, a).iter().map(|v| v * v).sum::<f64>().sqrt() < num!(angle.parallel.model))
                    .then(|| h_of(*center) * self.arc_sweep(e) * dot3(n, a).signum())
            }
            Edge::Ellipse { center, major, minor, .. } | Edge::EllipseArc { center, major, minor, .. } => {
                let perp = |v: Vec3| -> Vec3 {
                    let k = dot3(v, a);
                    std::array::from_fn(|i| v[i] - k * a[i])
                };
                let (pm, pn) = (perp(*major), perp(*minor));
                let ok = |x: f64, y: f64| (x - y).abs() <= num!(relative.result_check.round_h_dphi) * y.max(num!(relative.result_check.round_h_dphi_2));
                let (lm, ln) = (dot3(pm, pm).sqrt(), dot3(pn, pn).sqrt());
                if !(ok(lm, r) && ok(ln, r) && dot3(pm, pn).abs() <= num!(relative.result_check.round_h_dphi) * r * r) {
                    return None;
                }
                let s = dot3(cross3(pm, pn), a).signum();
                let (t0, t1) = match &self.edges[e.0 as usize] {
                    Edge::Ellipse { .. } => (0.0, TAU),
                    _ => {
                        let (t0, sw) = self.ellipse_arc_range(e)?;
                        (t0, t0 + sw)
                    }
                };
                let (ch, aa, bb) = (h_of(*center), dot3(*major, a), dot3(*minor, a));
                Some(s * (ch * (t1 - t0) + aa * (t1.sin() - t0.sin()) - bb * (t1.cos() - t0.cos())))
            }
            Edge::Hyperbola { .. } | Edge::Parabola { .. } | Edge::Spline { .. } | Edge::Helix { .. } => None,
        }
    }

    /// (integral of p.n over the face, area) of a cylinder face with any loops of lines
    /// along the axis, circles and arcs square to it, ellipses and elliptic arcs (the cuts of
    /// other planes). The area is the boundary integral of -r h dphi (a form that is single
    /// valued round the axis), the flux of the position follows from the vector area.
    pub(crate) fn cyl_general(&self, f: &Face, o: Vec3, axis: Vec3, r: f64) -> Option<(f64, f64)> {
        let a = unit(axis);
        let eps = if f.outward { 1.0 } else { -1.0 };
        let mut s = 0.0;
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            for &(e, rev) in l {
                let i = self.h_dphi(e, o, a, r)?;
                s += if rev { -i } else { i };
            }
        }
        let area = -eps * r * s;
        let va = self.face_vector_area(f);
        Some(((dot3(o, va) + eps * r * area) / 3.0, area))
    }

    /// triangles of a cylinder face with any loops: the face is cut open in the chart (angle
    /// times radius, height); a band between two loops that wind round the axis gets one
    /// bridge between a point of each, used on both sides so that the mesh stays closed
    pub(crate) fn mesh_cyl_general(&self, f: &Face, cyl: (Vec3, Vec3, f64), edges: &[Vec<u32>], points: &[[f64; 3]], tris: &mut Vec<[u32; 3]>) {
        let (o, axis, r) = cyl;
        let a = unit(axis);
        let (u0, v0) = plane_basis(a);
        let eps = if f.outward { 1.0 } else { -1.0 };
        let period = TAU * r;
        struct L {
            ids: Vec<u32>,
            xy: Vec<[f64; 2]>,
            nu: i32,
        }
        let mut loops: Vec<L> = Vec::new();
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            let ids = self.loop_points(l, edges);
            let mut xy: Vec<[f64; 2]> = Vec::new();
            let mut first = 0.0;
            for (k, &id) in ids.iter().enumerate() {
                let q = sub3(points[id as usize], o);
                let phi = dot3(q, v0).atan2(dot3(q, u0));
                let mut x = eps * r * phi;
                if let Some(p) = xy.last() {
                    x += period * ((p[0] - x) / period).round();
                } else {
                    first = x;
                }
                let _ = k;
                xy.push([x, dot3(q, a)]);
            }
            let nu = match xy.last() {
                Some(last) => {
                    let close = first + period * ((last[0] - first) / period).round();
                    ((close - first) / period).round() as i32
                }
                None => 0,
            };
            loops.push(L { ids, xy, nu });
        }
        let area = |xy: &[[f64; 2]]| -> f64 {
            let n = xy.len();
            0.5 * (0..n).map(|i| xy[i][0] * xy[(i + 1) % n][1] - xy[(i + 1) % n][0] * xy[i][1]).sum::<f64>()
        };
        let emit_polygon = |local: &Vec<[f64; 2]>, ids: &Vec<u32>, starts: &Vec<usize>| -> Option<Vec<[u32; 3]>> {
        let n_loc = local.len();
        let mut loop_end: Vec<usize> = vec![n_loc; n_loc];
        for (k, &st) in starts.iter().enumerate() {
            let en = starts.get(k + 1).copied().unwrap_or(n_loc);
            for i in st..en {
                loop_end[i] = en;
            }
        }
        let loop_start = |i: usize| -> usize { starts.iter().copied().filter(|&st| st <= i).max().unwrap_or(0) };
        let is_next = |i: usize, j: usize| -> bool {
            let st = loop_start(i);
            let en = loop_end[i];
            (if i + 1 < en { i + 1 } else { st }) == j
        };
        // the triangulation gives counterclockwise triangles in the chart, except for those with
        // three collinear corners: those follow the direction of the loops where they can
        let process = |raw_tris: &[[u32; 3]]| -> Option<Vec<[u32; 3]>> {
        let mut tris_loc: Vec<[usize; 3]> = Vec::new();
        for t in raw_tris.iter() {
            let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let (pa, pb, pc) = (local[a], local[b], local[c]);
            let o = (pb[0] - pa[0]) * (pc[1] - pa[1]) - (pb[1] - pa[1]) * (pc[0] - pa[0]);
            let big = [(pb[0] - pa[0]).abs(), (pb[1] - pa[1]).abs(), (pc[0] - pa[0]).abs(), (pc[1] - pa[1]).abs()].iter().fold(0.0f64, |m, v| m.max(*v));
            if o.abs() > num!(area.zero.sheet_app) * big * big {
                tris_loc.push(if o > 0.0 { [a, b, c] } else { [a, c, b] });
                continue;
            }
            let score = |x: usize, y: usize, z: usize| -> u32 { is_next(x, y) as u32 + is_next(y, z) as u32 + is_next(z, x) as u32 };
            tris_loc.push(if score(a, c, b) > score(a, b, c) { [a, c, b] } else { [a, b, c] });
        }
        // one global turn: which way round do the chart's counterclockwise triangles face
        let mut vote = 0.0;
        for t in &tris_loc {
            let tri = [ids[t[0]], ids[t[1]], ids[t[2]]];
            if tri[0] == tri[1] || tri[1] == tri[2] || tri[0] == tri[2] {
                continue;
            }
            let (p, q, s) = (points[tri[0] as usize], points[tri[1] as usize], points[tri[2] as usize]);
            let nt = cross3(sub3(q, p), sub3(s, p));
            let g: Vec3 = std::array::from_fn(|i| (p[i] + q[i] + s[i]) / 3.0 - o[i]);
            let along = dot3(g, a);
            let rad: Vec3 = std::array::from_fn(|i| g[i] - along * a[i]);
            vote += if f.outward { dot3(nt, rad) } else { -dot3(nt, rad) };
        }
        if tris_loc.is_empty() {
            return None;
        }
        let mut out: Vec<[u32; 3]> = Vec::new();
        let mut seen: std::collections::HashSet<(u32, u32)> = std::collections::HashSet::new();
        for t in &tris_loc {
            let tri = [ids[t[0]], ids[t[1]], ids[t[2]]];
            if tri[0] == tri[1] || tri[1] == tri[2] || tri[0] == tri[2] {
                continue;
            }
            let tri = if vote >= 0.0 { tri } else { [tri[0], tri[2], tri[1]] };
            // a directed edge may be used once: two triangles on one chord are no surface
            for k in 0..3 {
                if !seen.insert((tri[k], tri[(k + 1) % 3])) {
                    return None;
                }
            }
            out.push(tri);
        }
        Some(out)
        };
        robust_triangulate(local, starts, &process)
    };
        let mut local: Vec<[f64; 2]> = Vec::new();
        let mut ids: Vec<u32> = Vec::new();
        let mut starts: Vec<usize> = Vec::new();
        let wrapping: Vec<usize> = (0..loops.len()).filter(|&i| loops[i].nu != 0).collect();
        let holes_idx: Vec<usize> = (0..loops.len()).filter(|&i| loops[i].nu == 0).collect();
        if wrapping.is_empty() {
            // an ordinary region: the first loop is the outer one
            let Some(&o_i) = holes_idx.first() else { return };
            let mut order: Vec<usize> = vec![o_i];
            order.extend(holes_idx.iter().copied().skip(1));
            let cx = loops[o_i].xy.iter().map(|p| p[0]).sum::<f64>() / loops[o_i].xy.len() as f64;
            for (k, &i) in order.iter().enumerate() {
                let mut xy = loops[i].xy.clone();
                let mut id = loops[i].ids.clone();
                if k > 0 {
                    let mx = xy.iter().map(|p| p[0]).sum::<f64>() / xy.len() as f64;
                    let sh = period * ((cx - mx) / period).round();
                    for p in xy.iter_mut() {
                        p[0] += sh;
                    }
                }
                if (area(&xy) > 0.0) != (k == 0) {
                    xy.reverse();
                    id.reverse();
                }
                starts.push(local.len());
                local.extend(xy);
                ids.extend(id);
            }
            if let Some(t) = emit_polygon(&local, &ids, &starts) {
                tris.extend(t);
            }
        } else if wrapping.len() == 2 {
            let (fl, ce) = if loops[wrapping[0]].nu > 0 { (wrapping[0], wrapping[1]) } else { (wrapping[1], wrapping[0]) };
            let (fxy, fid) = (&loops[fl].xy, &loops[fl].ids);
            let (cxy, cid) = (&loops[ce].xy, &loops[ce].ids);
            if fxy.len() < 2 || cxy.len() < 2 {
                return;
            }
            let (nf, m) = (fxy.len(), cxy.len());
            // A piece of the band between two bridges: the floor from floor point ja to jb (the
            // same point twice: once round), a bridge up to ceiling point kb, the ceiling on to ka
            // (towards smaller x), a bridge back down. Returns the points, ids, and the number of
            // floor points.
            let piece = |jr: usize, ja: usize, jb: usize, kb: usize, ka: usize| -> (Vec<[f64; 2]>, Vec<u32>, usize) {
                let nfl = if ja == jb { nf + 1 } else { (jb + nf - ja) % nf + 1 };
                let nce = if kb == ka { m + 1 } else { (ka + m - kb) % m + 1 };
                let mut pts: Vec<[f64; 2]> = Vec::new();
                let mut idv: Vec<u32> = Vec::new();
                let mut passed = false;
                for t in 0..nfl {
                    let i = (ja + t) % nf;
                    // x measured from the first bridge; once the walk is back at that bridge, one period on
                    if t > 0 && i == jr {
                        passed = true;
                    }
                    let x = fxy[i][0] + if i < jr { period } else { 0.0 } + if passed { period } else { 0.0 };
                    pts.push([x, fxy[i][1]]);
                    idv.push(fid[i]);
                }
                let xe = pts[nfl - 1][0];
                let sh = period * ((xe - cxy[kb][0]) / period).round();
                let base = pts.len();
                for t in 0..nce {
                    let i = (kb + t) % m;
                    let mut x = cxy[i][0] + sh;
                    if t > 0 {
                        let prev = pts[base + t - 1][0];
                        x += period * ((prev - x) / period).round();
                    }
                    pts.push([x, cxy[i][1]]);
                    idv.push(cid[i]);
                }
                (pts, idv, nfl)
            };
            // a bridge must not touch the rest of the polygon or a hole
            let clear = |pts: &Vec<[f64; 2]>, n1: usize, hole_pts: &Vec<Vec<[f64; 2]>>| -> bool {
                let n = pts.len();
                let bridges = [(n1 - 1, n1), (n - 1, 0)];
                let orient = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                let crosses = |a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]| -> bool {
                    let blen = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
                    let clen = ((d[0] - c[0]).powi(2) + (d[1] - c[1]).powi(2)).sqrt();
                    let t = num!(relative.factor_on_tolerance.round_mesh_cyl_general) * blen * clen.max(blen);
                    let (o1, o2, o3, o4) = (orient(a, b, c), orient(a, b, d), orient(c, d, a), orient(c, d, b));
                    let sep = |x: f64, y: f64| (x > t && y > t) || (x < -t && y < -t);
                    !(sep(o1, o2) || sep(o3, o4))
                };
                for &(i0, i1) in &bridges {
                    let (a, b) = (pts[i0], pts[i1]);
                    let blen = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
                    if blen == 0.0 {
                        return false;
                    }
                    for e in 0..n {
                        let e1 = (e + 1) % n;
                        if e == i0 && e1 == i1 {
                            continue;
                        }
                        let (c, d) = (pts[e], pts[e1]);
                        if e == i0 || e1 == i0 || e == i1 || e1 == i1 {
                            // an edge sharing an end with the bridge: only a doubling back is bad
                            let shared = if e == i0 || e1 == i0 { a } else { b };
                            let other = if c == shared { d } else { c };
                            let ol = ((other[0] - shared[0]).powi(2) + (other[1] - shared[1]).powi(2)).sqrt();
                            if ol > 0.0 && orient(a, b, other).abs() < num!(relative.factor_on_tolerance.round_mesh_cyl_general) * blen * ol {
                                let dot = (b[0] - a[0]) * (other[0] - shared[0]) + (b[1] - a[1]) * (other[1] - shared[1]);
                                if (shared == a && dot > 0.0) || (shared == b && dot < 0.0) {
                                    return false;
                                }
                            }
                            continue;
                        }
                        if crosses(a, b, c, d) {
                            return false;
                        }
                    }
                    for h in hole_pts {
                        for e in 0..h.len() {
                            if crosses(a, b, h[e], h[(e + 1) % h.len()]) {
                                return false;
                            }
                        }
                    }
                }
                true
            };
            // candidates for a bridge: a ceiling point whose two sides are not vertical, with the
            // floor point nearest to it in x
            let vertical = |a: f64, b: f64| -> bool {
                let d = a - b;
                (d - period * (d / period).round()).abs() < num!(param.range_end.solids)
            };
            let mut cand: Vec<(f64, usize, usize)> = Vec::new();
            for k in 0..m {
                if vertical(cxy[(k + m - 1) % m][0], cxy[k][0]) || vertical(cxy[(k + 1) % m][0], cxy[k][0]) {
                    continue;
                }
                let mut best = (f64::MAX, 0usize);
                for j in 0..nf {
                    let d = cxy[k][0] - fxy[j][0];
                    let d = (d - period * (d / period).round()).abs();
                    if d < best.0 {
                        best = (d, j);
                    }
                }
                cand.push((best.0, best.1, k));
            }
            cand.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
            // the holes, clockwise, as loops of unwrapped points (not yet placed)
            let mut hole_loops: Vec<(Vec<[f64; 2]>, Vec<u32>)> = Vec::new();
            for &i in &holes_idx {
                let mut xy = loops[i].xy.clone();
                let mut id = loops[i].ids.clone();
                if area(&xy) > 0.0 {
                    xy.reverse();
                    id.reverse();
                }
                hole_loops.push((xy, id));
            }
            let hole_range = |xy: &Vec<[f64; 2]>| -> (f64, f64) { (xy.iter().fold(f64::MAX, |m, p| m.min(p[0])), xy.iter().fold(f64::MIN, |m, p| m.max(p[0]))) };
            // a hole moved by whole periods so that its middle is nearest to x
            let moved = |xy: &Vec<[f64; 2]>, x: f64| -> Vec<[f64; 2]> {
                let mx = xy.iter().map(|p| p[0]).sum::<f64>() / xy.len() as f64;
                let sh = period * ((x - mx) / period).round();
                xy.iter().map(|p| [p[0] + sh, p[1]]).collect()
            };
            let assemble = |pts: Vec<[f64; 2]>, idv: Vec<u32>, holes: Vec<(Vec<[f64; 2]>, Vec<u32>)>| -> (Vec<[f64; 2]>, Vec<u32>, Vec<usize>) {
                let mut lc = pts;
                let mut ic = idv;
                let mut sc = vec![0usize];
                for (xy, id) in holes {
                    sc.push(lc.len());
                    lc.extend(xy);
                    ic.extend(id);
                }
                (lc, ic, sc)
            };
            if hole_loops.is_empty() {
                for &(_, j, k) in cand.iter().take(int!(samples.along.round_mesh_cyl_general_3)) {
                    let (pts, idv, n1) = piece(j, j, j, k, k);
                    if !clear(&pts, n1, &vec![]) {
                        continue;
                    }
                    let (lc, ic, sc) = assemble(pts, idv, vec![]);
                    if let Some(t) = emit_polygon(&lc, &ic, &sc) {
                        tris.extend(t);
                        return;
                    }
                }
                return;
            }
            // holes: two bridges, the holes between them in one piece and the others in the second
            for &(_, j, k) in cand.iter().take(int!(samples.along.round_mesh_cyl_general_2)) {
                let x0 = fxy[j][0];
                let placed: Vec<Vec<[f64; 2]>> = hole_loops.iter().map(|h| moved(&h.0, x0 + 0.5 * period)).collect();
                // every hole must lie clear of the first bridge (and so inside one period)
                if placed.iter().any(|h| { let (lo, hi) = hole_range(h); lo <= x0 + num!(param.inside.round_mesh_cyl_general) || hi >= x0 + period - num!(param.inside.round_mesh_cyl_general) }) {
                    continue;
                }
                let mut second: Vec<(f64, usize, usize, f64)> = Vec::new();
                for &(_, j2, k2) in cand.iter() {
                    if j2 == j || k2 == k {
                        continue;
                    }
                    let x2 = fxy[j2][0] + if j2 < j { period } else { 0.0 };
                    if x2 <= x0 + num!(param.inside.round_mesh_cyl_general) || x2 >= x0 + period - num!(param.inside.round_mesh_cyl_general) {
                        continue;
                    }
                    if placed.iter().any(|h| { let (lo, hi) = hole_range(h); lo - num!(param.inside.round_mesh_cyl_general) <= x2 && x2 <= hi + num!(param.inside.round_mesh_cyl_general) }) {
                        continue;
                    }
                    second.push(((x2 - (x0 + 0.5 * period)).abs(), j2, k2, x2));
                }
                second.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
                for &(_, j2, k2, x2) in second.iter().take(int!(samples.along.round_mesh_cyl_general)) {
                    let (p1, i1, n1) = piece(j, j, j2, k2, k);
                    let (p2, i2, n2) = piece(j, j2, j, k, k2);
                    let mut h1 = Vec::new();
                    let mut h2 = Vec::new();
                    for (h, (_, id)) in placed.iter().zip(hole_loops.iter()) {
                        let (lo, _) = hole_range(h);
                        if lo > x2 {
                            h2.push((h.clone(), id.clone()));
                        } else {
                            h1.push((h.clone(), id.clone()));
                        }
                    }
                    let (hp1, hp2): (Vec<Vec<[f64; 2]>>, Vec<Vec<[f64; 2]>>) = (h1.iter().map(|h| h.0.clone()).collect(), h2.iter().map(|h| h.0.clone()).collect());
                    if !clear(&p1, n1, &hp1) || !clear(&p2, n2, &hp2) {
                        continue;
                    }
                    let (l1, d1, s1) = assemble(p1, i1, h1);
                    let (l2, d2, s2) = assemble(p2, i2, h2);
                    if let (Some(t1), Some(t2)) = (emit_polygon(&l1, &d1, &s1), emit_polygon(&l2, &d2, &s2)) {
                        // the two pieces together must not use a directed edge twice
                        let mut seen: std::collections::HashSet<(u32, u32)> = std::collections::HashSet::new();
                        let all_ok = t1.iter().chain(t2.iter()).all(|tr| (0..3).all(|q| seen.insert((tr[q], tr[(q + 1) % 3]))));
                        if all_ok {
                            tris.extend(t1);
                            tris.extend(t2);
                            return;
                        }
                    }
                }
            }
        } else {
            return;
        }
    }
}

/// the triangulation of a chart polygon (loops of `local` start at `starts`): the sweep of the
/// plain triangulator goes along y, so the polygon is tried turned and slightly sheared until the
/// triangles are as many as they must be and cover exactly the area of the polygon
fn robust_triangulate(local: &[[f64; 2]], starts: &[usize], accept: &dyn Fn(&[[u32; 3]]) -> Option<Vec<[u32; 3]>>) -> Option<Vec<[u32; 3]>> {
    let n = local.len();
    let want = (n + 2 * starts.len()).saturating_sub(4);
    let shoelace = |pts: &[[f64; 2]], s: usize, e: usize| -> f64 { 0.5 * (s..e).map(|i| { let j = if i + 1 < e { i + 1 } else { s }; pts[i][0] * pts[j][1] - pts[j][0] * pts[i][1] }).sum::<f64>() };
    let mut area = 0.0;
    for (k, &st) in starts.iter().enumerate() {
        area += shoelace(local, st, starts.get(k + 1).copied().unwrap_or(n));
    }
    let scale = local.iter().fold(0.0f64, |m, p| m.max(p[0].abs()).max(p[1].abs())).max(num!(guard.division.mesh));
    for rot in [true, false] {
        for shear in [0.0, num!(march.nudge.round_robust_triangulate), -num!(march.nudge.round_robust_triangulate), num!(march.nudge.round_robust_triangulate_2), -num!(march.nudge.round_robust_triangulate_2), num!(march.nudge.round_robust_triangulate_3)] {
            let pts: Vec<[f64; 2]> = local.iter().map(|p| { let q = if rot { [-p[1], p[0]] } else { *p }; [q[0] + shear * q[1], q[1]] }).collect();
            // the chart of a round face: points in one line of the chart lie on a curve in
            // space, so every one of them must stay a corner of the triangles next to it
            // (the plain triangulation; the wrapper of block 12 is for flat faces)
            let t = crate::triangulate::triangulate_core(&pts, starts);
            if t.len() != want {
                continue;
            }
            let mut sum = 0.0;
            let mut bad = false;
            for tr in &t {
                let (a, b, c) = (pts[tr[0] as usize], pts[tr[1] as usize], pts[tr[2] as usize]);
                let o = 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]));
                if o < -num!(relative.result_check.round_robust_triangulate) * scale * scale {
                    bad = true;
                    break;
                }
                sum += o;
            }
            if !bad && (sum - area).abs() <= num!(relative.result_check.round_robust_triangulate) * scale * scale + num!(relative.result_check.round_robust_triangulate) * area.abs() {
                if let Some(r) = accept(&t) {
                    return Some(r);
                }
            }
        }
    }
    None
}
