// the general mesher on spheres and tori (stage 6 of the STEP reader). These surfaces cannot be
// unrolled, so the flat chart may stretch: the refinement measures the true distance. The charts
// (chart.rs) are chosen so that no face has to be cut open:
// - sphere: seen from a point q of the sphere outside the face (stereographic projection). The
//   face is then a bounded region of the plane, whatever poles it holds, and Delaunay triangles
//   of the plane are Delaunay on the sphere.
// - torus, loops round the axis or round the tube: a ring in the plane, the turning parameter as
//   the angle, the other one as the logarithm of the distance. No loop goes round: (u, v) flat.
//   A face of an apple or lemon that holds a tip: the tip in the middle, u as the angle.
// - a whole ring torus is cut open by its two seams. A whole sphere, apple or lemon falls into
//   two halves along a circle through a point of its seam; the seam runs into each half as a slit.

use crate::cdt::P2;
use crate::chart::{Chart, TorusFlat};
use crate::geom::{cross3, dot3, sub3};
use crate::mesh_any::Fill;
use crate::model::*;
use crate::refusal::Refusal;
use crate::sphere_torus::{frame, spread, tip_angle, unit, wrap};
use std::f64::consts::{PI, TAU};

macro_rules! bad {
    () => {
        return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()))
    };
}

// signed area of a closed polygon
fn area(p: &[P2]) -> f64 {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>() / 2.0
}

fn inside(p: &[P2], q: P2) -> bool {
    let n = p.len();
    (0..n).filter(|&i| crate::geom::crosses_ray(p[i], p[(i + 1) % n], q)).count() % 2 == 1
}

// the turn that a chord allows on a circle of radius r
fn step(r: f64, chord: f64) -> f64 {
    (2.0 * (1.0 - chord / r).clamp(-1.0, 1.0).acos()).clamp(num!(angle.mesh_step.mesh_step), PI / 4.0)
}

fn middle(v: impl Iterator<Item = f64>) -> (f64, f64) {
    let (lo, hi) = v.fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(x), h.max(x)));
    ((lo + hi) / 2.0, hi - lo)
}

impl Body {
    /// a face on a sphere or a torus; `f.outward`, `edges`, `points`, `tris` as for the others
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn mesh_face_curved(&self, f: &Face, chord: f64, scale: f64, edges: &[Vec<u32>], points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>, how: Fill) -> Result<(), Refusal> {
        let loops: Vec<Vec<u32>> = std::iter::once(&f.outer).chain(f.inner.iter()).map(|l| self.loop_points(l, edges)).collect();
        if loops.iter().any(|l| l.len() < 2) {
            bad!();
        }
        let side = if f.outward { 1.0 } else { -1.0 };
        match &f.surface {
            Surface::Sphere { origin, radius, .. } => {
                if self.only_seams(f) {
                    let chain = slit(&loops[0]).filter(|_| loops.len() == 1);
                    let Some(chain) = chain else { bad!() };
                    // the seam's ends are the poles
                    let (a, b) = (points[chain[0] as usize], points[chain[chain.len() - 1] as usize]);
                    let mid: Vec3 = std::array::from_fn(|i| (a[i] + b[i]) / 2.0 - origin[i]);
                    if dot3(mid, mid).sqrt() > num!(length.lies_on.model) * radius {
                        bad!();
                    }
                    return self.two_halves(f, (*origin, unit(sub3(b, a)), 0.0, *radius), &chain, chord, scale, points, tris, how);
                }
                let dir = |p: Vec3| unit(sub3(p, *origin));
                let on: Vec<Vec<Vec3>> = loops.iter().map(|l| l.iter().map(|&i| dir(points[i as usize])).collect()).collect();
                // where to look from: the direction farthest from the loops that lies outside the
                // face. Then the face is bounded in the plane and its loops enclose a positive area
                let mut from = spread(400);
                for l in &on {
                    let s = l.iter().fold([0.0; 3], |s, d| [s[0] + d[0], s[1] + d[1], s[2] + d[2]]);
                    let n = (0..l.len()).map(|i| cross3(l[i], l[(i + 1) % l.len()])).fold([0.0; 3], |s, d| [s[0] + d[0], s[1] + d[1], s[2] + d[2]]);
                    for v in [s, n] {
                        if dot3(v, v) > num!(guard.direction.mesh) {
                            from.extend([unit(v), unit([-v[0], -v[1], -v[2]])]);
                        }
                    }
                    // and beside every piece of the loop, on the side away from the face
                    for i in 0..l.len() {
                        let (a, b) = (l[i], l[(i + 1) % l.len()]);
                        let m = cross3(a, b);
                        let k = side * 0.5;
                        from.push(unit(std::array::from_fn(|c| (a[c] + b[c]) / 2.0 - k * m[c])));
                    }
                }
                let mut rated: Vec<(f64, Vec3)> = from
                    .into_iter()
                    .filter(|q| q[0].is_finite())
                    .map(|q| (on.iter().flatten().map(|d| dot3(sub3(*d, q), sub3(*d, q))).fold(4.0, f64::min), q))
                    .collect();
                rated.sort_by(|a, b| b.0.total_cmp(&a.0));
                for (room, q) in rated {
                    if room < num!(area.zero.mesh_mesh_face_curved) {
                        break;
                    }
                    let (x, y) = frame(q);
                    let chart = Chart::Sphere { o: *origin, x, y, z: q, r: *radius };
                    let flat: Vec<Vec<P2>> = loops.iter().map(|l| l.iter().map(|&i| chart.flat(chart.param(points[i as usize]))).collect()).collect();
                    if side * flat.iter().map(|p| area(p)).sum::<f64>() > 0.0 {
                        // corners in the bulk of the face from the start: a ball with a small hole has
                        // all its given points close together
                        let mut free = Vec::new();
                        for d in spread(32) {
                            let clear = on.iter().flatten().all(|e| dot3(sub3(*e, d), sub3(*e, d)) > num!(length.contact.solids_nut_mesh));
                            let p: Vec3 = std::array::from_fn(|i| origin[i] + radius * d[i]);
                            let at = chart.flat(chart.param(p));
                            if clear && flat.iter().filter(|l| inside(l, at)).count() % 2 == 1 {
                                points.push(p);
                                free.push((points.len() as u32 - 1, at));
                            }
                        }
                        return self.fill_flat(f, &chart, &loops, &flat, &free, chord, scale, points, tris, how);
                    }
                }
                bad!()
            }
            Surface::Torus { origin, axis, major, minor } => {
                let geo = (*origin, unit(*axis), *major, *minor);
                let tips = tip_angle(*major, *minor);
                if tips.is_some() && self.only_seams(f) {
                    let Some(chain) = slit(&loops[0]).filter(|_| loops.len() == 1) else { bad!() };
                    return self.two_halves(f, geo, &chain, chord, scale, points, tris, how);
                }
                let base = Chart::torus(geo, TorusFlat::Net { a: 1.0, b: 1.0 });
                // the loops in (u, v), carried on without jumps, their turns, and the tips met
                let mut held = [false; 2];
                let mut lift: Vec<Vec<P2>> = Vec::new();
                let mut turns: Vec<[i64; 2]> = Vec::new();
                for l in &loops {
                    let raw: Vec<P2> = l.iter().map(|&i| base.param(points[i as usize])).collect();
                    let tip: Vec<bool> = l.iter().map(|&i| tips.is_some() && base.tip_near(points[i as usize])).collect();
                    let mut out: Vec<P2> = Vec::with_capacity(raw.len());
                    let mut at = raw[0];
                    for k in 0..=raw.len() {
                        let i = k % raw.len();
                        if tip[i] {
                            held[(raw[i][1] > 0.0) as usize] = true;
                        }
                        if k > 0 {
                            at = [at[0] + wrap(raw[i][0] - at[0]), at[1] + wrap(raw[i][1] - at[1])];
                        }
                        if k < raw.len() {
                            out.push(at);
                        }
                    }
                    turns.push([((at[0] - raw[0][0]) / TAU).round() as i64, ((at[1] - raw[0][1]) / TAU).round() as i64]);
                    lift.push(out);
                }
                let wide = step(major + minor, chord);
                let round = step(*minor, chord);
                let wound: Vec<usize> = (0..loops.len()).filter(|&k| turns[k] != [0, 0]).collect();
                // a face of an apple or lemon with a tip in it or on its rim
                if let Some(v) = tips {
                    let w: i64 = turns.iter().map(|t| side as i64 * t[0]).sum();
                    let open = held == [false; 2];
                    if held == [true; 2] || turns.iter().any(|t| t[1] != 0) || (open && w.abs() > 1) {
                        bad!();
                    }
                    if !open || w != 0 {
                        // the tip lies to the left of the loop that goes round it
                        let top = if open { w > 0 } else { held[1] };
                        let chart = Chart::torus(geo, TorusFlat::Tip { v, top });
                        let flat: Vec<Vec<P2>> = loops
                            .iter()
                            .map(|l| l.iter().map(|&i| if base.tip_near(points[i as usize]) { [0.0; 2] } else { chart.flat(chart.param(points[i as usize])) }).collect())
                            .collect();
                        let mut free = Vec::new();
                        if open {
                            let h = minor * v.sin() * if top { 1.0 } else { -1.0 };
                            points.push(std::array::from_fn(|i| origin[i] + h * geo.1[i]));
                            free.push((points.len() as u32 - 1, [0.0; 2]));
                        }
                        return self.fill_flat(f, &chart, &loops, &flat, &free, chord, scale, points, tris, how);
                    }
                }
                let chart = match wound.as_slice() {
                    [] => {
                        // the outline is the loop enclosing most; the others are brought into it
                        // by whole turns
                        let k = (0..lift.len()).max_by(|&i, &j| area(&lift[i]).abs().total_cmp(&area(&lift[j]).abs())).unwrap_or(0);
                        // running the other way it would bound everything but a disc
                        if side * area(&lift[k]) <= 0.0 {
                            bad!();
                        }
                        let outline = lift[k].clone();
                        for (i, l) in lift.iter_mut().enumerate() {
                            if i == k {
                                continue;
                            }
                            let moves = (0..int!(samples.along.mesh_mesh_face_curved)).map(|m| [TAU * (m % 5 - 2) as f64, if tips.is_some() { 0.0 } else { TAU * (m / 5 - 2) as f64 }]);
                            let Some(t) = moves.into_iter().find(|t| inside(&outline, [l[0][0] + t[0], l[0][1] + t[1]])) else { bad!() };
                            l.iter_mut().for_each(|p| *p = [p[0] + t[0], p[1] + t[1]]);
                        }
                        Chart::torus(geo, TorusFlat::Net { a: 1.0 / wide, b: 1.0 / round })
                    }
                    [i, j] => {
                        // a band: `t` the parameter that goes round, `s` the one across
                        let (i, j) = (*i, *j);
                        let t = if turns[i][0] != 0 { 0 } else { 1 };
                        let s = 1 - t;
                        if turns[i][s] != 0 || turns[j][s] != 0 || turns[i][t].abs() != 1 || turns[i][t] + turns[j][t] != 0 {
                            bad!();
                        }
                        // the area between the two, from the loops: known up to a whole torus. The
                        // second loop is moved across until it is between nothing and that
                        let sweep = |l: &[P2], turn: i64| -> f64 {
                            let n = l.len();
                            (0..n)
                                .map(|k| {
                                    let (a, mut b) = (l[k], l[(k + 1) % n]);
                                    if k + 1 == n {
                                        b[t] += turn as f64 * TAU;
                                    }
                                    (a[s] + b[s]) / 2.0 * (b[t] - a[t])
                                })
                                .sum()
                        };
                        let sign = if t == 0 { -side } else { side };
                        let d = sign * (sweep(&lift[i], turns[i][t]) + sweep(&lift[j], turns[j][t]));
                        let all = TAU * TAU;
                        let moved = (d.rem_euclid(all) - d) / (sign * turns[j][t] as f64 * TAU);
                        if tips.is_some() && moved.abs() > num!(param.inside.mesh_places) {
                            bad!();
                        }
                        lift[j].iter_mut().for_each(|p| p[s] += moved);
                        let (mid, range) = middle(lift[i].iter().chain(lift[j].iter()).map(|p| p[s]));
                        let k = if t == 0 { wide / round } else { round / wide };
                        let chart = Chart::torus(geo, TorusFlat::Ring { about: t, k: k.min(num!(angle.limit.mesh_mesh_face_curved) / range.max(num!(guard.division.mesh_bend))), mid });
                        // the holes: moved across until they lie between the two
                        let ring: Vec<Vec<P2>> = [i, j].iter().map(|&k| lift[k].iter().map(|p| chart.flat(*p)).collect()).collect();
                        for (m, l) in lift.iter_mut().enumerate() {
                            if m == i || m == j {
                                continue;
                            }
                            let moves = [0.0, TAU, -TAU, 2.0 * TAU, -2.0 * TAU];
                            let fits = |x: &f64| {
                                let mut p = l[0];
                                p[s] += x;
                                inside(&ring[0], chart.flat(p)) != inside(&ring[1], chart.flat(p))
                            };
                            let Some(x) = moves.into_iter().find(fits) else { bad!() };
                            l.iter_mut().for_each(|p| p[s] += x);
                        }
                        chart
                    }
                    _ => bad!(),
                };
                let flat: Vec<Vec<P2>> = lift.iter().map(|l| l.iter().map(|p| chart.flat(*p)).collect()).collect();
                self.fill_flat(f, &chart, &loops, &flat, &[], chord, scale, points, tris, how)
            }
            _ => bad!(),
        }
    }

    // a whole sphere (major 0), apple or lemon whose only edge is the seam `chain` from tip to tip
    #[allow(clippy::too_many_arguments)]
    fn two_halves(&self, f: &Face, geo: (Vec3, Vec3, f64, f64), chain: &[u32], chord: f64, scale: f64, points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>, how: Fill) -> Result<(), Refusal> {
        let Some(v) = tip_angle(geo.2, geo.3) else { bad!() };
        let of = |top: bool| Chart::torus(geo, TorusFlat::Tip { v, top });
        let prm: Vec<P2> = chain.iter().map(|&i| of(true).param(points[i as usize])).collect();
        let n = chain.len();
        if n < 3 || ![0, n - 1].iter().all(|&i| of(true).tip_near(points[chain[i] as usize])) || prm[0][1] * prm[n - 1][1] >= 0.0 {
            bad!();
        }
        // the circle through the seam's point nearest to the middle
        let Some(j) = (1..n - 1).min_by(|&a, &b| prm[a][1].abs().total_cmp(&prm[b][1].abs())) else { bad!() };
        let rho = geo.2 + geo.3 * prm[j][1].cos();
        if !(rho > 0.0) {
            bad!();
        }
        let m = ((TAU / step(rho, chord)).ceil() as usize).max(int!(mesh.segments.mesh_circle_segments));
        let mut rim = vec![(chain[j], prm[j])];
        for k in 1..m {
            let q = [prm[j][0] + TAU * k as f64 / m as f64, prm[j][1]];
            points.push(of(true).torus_point(q));
            rim.push((points.len() as u32 - 1, q));
        }
        for top in [true, false] {
            let chart = of(top);
            let upper = prm[n - 1][1] > 0.0;
            // the seam from the circle to this half's tip, there and back
            let way: Vec<usize> = if top == upper { (j..n).collect() } else { (0..=j).rev().collect() };
            let mut poly: Vec<(u32, P2)> = rim.iter().map(|(i, q)| (*i, chart.flat(*q))).collect();
            let along: Vec<(u32, P2)> = way.iter().map(|&k| (chain[k], if k == 0 || k == n - 1 { [0.0; 2] } else { chart.flat(prm[k]) })).collect();
            poly.extend(along.iter().copied());
            poly.extend(along[1..along.len() - 1].iter().rev().copied());
            let ids = vec![poly.iter().map(|p| p.0).collect::<Vec<u32>>()];
            let flat = vec![poly.iter().map(|p| p.1).collect::<Vec<P2>>()];
            self.fill_flat(f, &chart, &ids, &flat, &[], chord, scale, points, tris, how)?;
        }
        Ok(())
    }
}

// a loop that walks a chain there and back: the chain, from one turning point to the other
fn slit(l: &[u32]) -> Option<Vec<u32>> {
    let n = l.len();
    let turn = (0..n).find(|&i| l[(i + n - 1) % n] == l[(i + 1) % n])?;
    if n % 2 != 0 {
        return None;
    }
    let at = |k: usize| l[(turn + k) % n];
    (0..=n / 2).all(|k| at(k) == at((n - k) % n)).then(|| (0..=n / 2).map(at).collect())
}
