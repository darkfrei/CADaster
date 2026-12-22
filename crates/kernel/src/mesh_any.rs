// the general mesher (stage 4b of the STEP reader): plane, cylinder and cone faces with any
// loops (spheres and tori: mesh_curved.rs, which ends in `fill_flat` here). Every edge is sampled once, so the faces that share it share its points; every
// face is cut open in its flat chart (chart.rs), triangulated there with its loops as
// constraints (cdt.rs), refined until every triangle is within the chord of the surface,
// and the new points are put back on the surface.

use crate::cdt::{Cdt, P2};
use crate::chart::Chart;
use crate::geom::{cross3, dot3, sub3};
use crate::mesh::Mesh;
use crate::model::*;
use crate::refusal::Refusal;
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};

fn wrap(a: f64) -> f64 {
    let mut x = a % TAU;
    if x > PI {
        x -= TAU;
    } else if x <= -PI {
        x += TAU;
    }
    x
}

fn dist(a: Vec3, b: Vec3) -> f64 {
    let d = sub3(a, b);
    dot3(d, d).sqrt()
}

// one corner of a cut-open face: parameters (angle unwrapped), mesh point, and whether its
// angle means nothing (the tip of a cone)
#[derive(Clone, Copy)]
struct Corner {
    prm: [f64; 2],
    id: u32,
}

// the radius of a round chart at the second parameter s
fn chart_radius(c: &Chart, s: f64) -> f64 {
    match c {
        Chart::Plane { .. } => 0.0,
        Chart::Cylinder { r, .. } => *r,
        Chart::Cone { sin_a, .. } => s * sin_a,
        // no cuts there
        Chart::Sphere { .. } | Chart::Torus { .. } => 0.0,
    }
}

// do two segments of the parameter plane cross or touch
fn touches(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let o = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    o(a, b, c) * o(a, b, d) <= 0.0 && o(c, d, a) * o(c, d, b) <= 0.0
}

// do the segments a-b and c-d lie on one line (up to rounding) and overlap
fn along(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let (l, m) = (u[0] * u[0] + u[1] * u[1], v[0] * v[0] + v[1] * v[1]);
    if (u[0] * v[1] - u[1] * v[0]).abs() > 1e-9 * (l * m).sqrt() {
        return false;
    }
    let at = |p: [f64; 2]| ((p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]) / l;
    let off = |p: [f64; 2]| ((p[0] - a[0]) * u[1] - (p[1] - a[1]) * u[0]).abs() / l.sqrt();
    let (s, t) = (at(c).min(at(d)), at(c).max(at(d)));
    off(c).max(off(d)) <= 1e-9 * l.sqrt().max(1e-3) && s < 1.0 - 1e-9 && t > 1e-9
}

fn inside(poly: &[Corner], q: [f64; 2]) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i].prm, poly[(i + 1) % n].prm);
        if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) {
            c = !c;
        }
    }
    c
}

fn area(poly: &[Corner]) -> f64 {
    let n = poly.len();
    (0..n).map(|i| poly[i].prm[0] * poly[(i + 1) % n].prm[1] - poly[(i + 1) % n].prm[0] * poly[i].prm[1]).sum::<f64>() / 2.0
}

fn shifted(l: &[Corner], k: i64) -> Vec<Corner> {
    l.iter().map(|c| Corner { prm: [c.prm[0] + k as f64 * TAU, c.prm[1]], id: c.id }).collect()
}

/// the default for `mesh_checked_rel`: the largest value at which every file of the owner's
/// corpus up to stage 5 has a mesh volume within 0.2 % of the exact one at the app's chord
pub const MESH_REL: f64 = 0.0015;

// how far the volume of a mesh of `mesh_checked_rel` may be from the exact one
const MESH_VOLUME: f64 = 0.002;

impl Body {
    /// a closed triangle mesh of the body with any faces on planes, cylinders, cones, spheres and
    /// tori (the faces read from STEP files too); `chord` is the largest distance between the mesh and
    /// the surface. Refused (Unsupported) for a face it cannot lay flat (a screw face, a cone
    /// face whose seam runs to the tip, an apple or lemon face that holds both tips but is not the
    /// whole surface, loops it cannot cut open); the body is untouched.
    pub fn mesh_checked(&self, chord: f64) -> Result<Mesh, Refusal> {
        self.mesh_checked_rel(chord, f64::INFINITY)
    }

    /// as `mesh_checked`, but the chord of a round face is also at most `rel` times its own
    /// radius (a torus: the radius of its tube; a cone: its smallest radius on the face, a tip face: its rim radius; never below
    /// a twentieth of `chord`), so a small hole in a large part stays round. An edge takes the
    /// finest chord of the faces it bounds (it is still sampled once). Flat faces cost nothing
    /// more.
    /// With a finite `rel` the mesh volume is also held within 0.2 % of the exact one: a thin round
    /// wall may need a finer mesh than its radius asks for; then all chords shrink together.
    pub fn mesh_checked_rel(&self, chord: f64, rel: f64) -> Result<Mesh, Refusal> {
        let chord = if chord.is_finite() && chord > 0.0 { chord } else { 0.05 };
        let rel = if rel > 0.0 { rel } else { f64::INFINITY };
        let m = self.mesh_with(chord, rel)?;
        if rel.is_finite() {
            if let Ok(exact) = self.volume_checked() {
                let c = self.vertices.first().copied().unwrap_or([0.0; 3]);
                let six: f64 = m.triangles.iter().map(|t| {
                    let [p, q, r] = t.map(|i| sub3(m.points[i as usize], c));
                    dot3(p, cross3(q, r))
                }).sum();
                let off = (six / 6.0 / exact - 1.0).abs();
                // the error falls with the chord; a mesh far off is not of that kind
                if off > MESH_VOLUME && off < 0.1 {
                    let k = 0.75 * MESH_VOLUME / off;
                    return self.mesh_with(k * chord, k * rel);
                }
            }
        }
        Ok(m)
    }

    // the mesh with the chord `chord`, on round faces at most `rel` of their radius
    fn mesh_with(&self, chord: f64, rel: f64) -> Result<Mesh, Refusal> {
        // the chord of every face
        let mut face_chord = vec![chord; self.faces.len()];
        if rel.is_finite() {
            // the smallest radius of a face about its axis, from a first sampling
            let mut probe: Vec<Vec3> = self.vertices.clone();
            let probe_edges: Vec<Vec<u32>> = (0..self.edges.len()).map(|k| self.sample_edge(EdgeId(k as u32), &self.edges[k], chord, (1, 1), &mut probe)).collect();
            for (fi, f) in self.faces.iter().enumerate() {
                let rho = match &f.surface {
                    Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } | Surface::Torus { minor: radius, .. } => *radius,
                    Surface::Cone { origin, axis, .. } => {
                        let mut m = f64::INFINITY;
                        let mut tip_rim = 0.0f64;
                        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
                            for &(e, _) in l {
                                for &id in &probe_edges[e.0 as usize] {
                                    let d = sub3(probe[id as usize], *origin);
                                    let h = dot3(d, *axis);
                                    let r = (dot3(d, d) - h * h).max(0.0).sqrt();
                                    m = m.min(r);
                                    tip_rim = tip_rim.max(r);
                                }
                            }
                        }
                        // a face that ends in its tip: its rim decides
                        if f.inner.is_empty() && f.outer.len() == 1 && matches!(self.edges[f.outer[0].0 .0 as usize], Edge::Circle { .. }) {
                            tip_rim
                        } else {
                            m
                        }
                    }
                    _ => continue,
                };
                face_chord[fi] = chord.min((rel * rho).max(chord / 20.0));
            }
        }
        // every edge with the finest chord of its faces
        let mut edge_chord = vec![chord; self.edges.len()];
        for (fi, f) in self.faces.iter().enumerate() {
            for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
                for &(e, _) in l {
                    let c = &mut edge_chord[e.0 as usize];
                    *c = c.min(face_chord[fi]);
                }
            }
        }
        let mut m = Mesh { points: self.vertices.clone(), ..Mesh::default() };
        for (k, e) in self.edges.iter().enumerate() {
            let ids = self.sample_edge(EdgeId(k as u32), e, edge_chord[k], (1, 1), &mut m.points);
            m.edges.push(ids);
        }
        let edges = std::mem::take(&mut m.edges);
        for (fi, f) in self.faces.iter().enumerate() {
            let before = m.triangles.len();
            if let Surface::Sphere { .. } | Surface::Torus { .. } = &f.surface {
                self.mesh_face_curved(f, face_chord[fi], &edges, &mut m.points, &mut m.triangles)?;
            } else {
                self.mesh_face_any(f, face_chord[fi], &edges, &mut m.points, &mut m.triangles)?;
            }
            m.face_of.extend(std::iter::repeat(fi as u32).take(m.triangles.len() - before));
        }
        m.edges = edges;
        Ok(m)
    }

    fn mesh_face_any(&self, f: &Face, chord: f64, edges: &[Vec<u32>], points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>) -> Result<(), Refusal> {
        macro_rules! bad {
            () => {
                Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()))
            };
        }
        let Some(mut chart) = Chart::of(&f.surface) else { return bad!() };
        let periodic = chart.periodic();
        let scale = self.vertices.iter().fold(0.0f64, |m, p| m.max(p[0].abs()).max(p[1].abs()).max(p[2].abs())).max(1.0);
        // the loops as corners with unwrapped angles, and their turns round the axis
        let mut loops: Vec<(Vec<Corner>, i64)> = Vec::new();
        let mut tip_id: Option<u32> = None;
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            let ids = self.loop_points(l, edges);
            if ids.len() < 2 {
                return bad!();
            }
            let mut cs: Vec<Corner> = Vec::with_capacity(ids.len());
            let mut has_tip = false;
            for &id in &ids {
                let mut prm = chart.param(points[id as usize]);
                if periodic {
                    if chart.at_tip(prm, scale) {
                        has_tip = true;
                        tip_id = Some(id);
                        prm[0] = cs.last().map_or(0.0, |c| c.prm[0]);
                    } else if let Some(c) = cs.last() {
                        prm[0] = c.prm[0] + wrap(prm[0] - c.prm[0]);
                    }
                }
                cs.push(Corner { prm, id });
            }
            let mut turns = 0;
            if periodic {
                let first = cs[0].prm[0];
                let last = cs[cs.len() - 1].prm[0];
                let total = last + wrap(chart.param(points[ids[0] as usize])[0] - last) - first;
                turns = (total / TAU).round() as i64;
                if has_tip && turns != 0 {
                    return bad!();
                }
            }
            loops.push((cs, turns));
        }
        let winding: Vec<usize> = (0..loops.len()).filter(|&k| loops[k].1 != 0).collect();
        // the cut-open outline (one polygon) and the holes in it, in parameters, plus the
        // points of the cuts (new points of this face)
        let mut polys: Vec<Vec<Corner>> = Vec::new();
        let mut new_points: Vec<(u32, [f64; 2])> = Vec::new();
        // spacing of the boundary samples (3D), for the points along a cut
        let spacing = {
            let mut d: Vec<f64> = Vec::new();
            for (cs, _) in &loops {
                for i in 0..cs.len() {
                    let l = dist(points[cs[i].id as usize], points[cs[(i + 1) % cs.len()].id as usize]);
                    if l > 0.0 {
                        d.push(l);
                    }
                }
            }
            d.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            d.get(d.len() / 2).copied().unwrap_or(1.0)
        };
        // a cut from parameters a to b (both ends excluded): new points shared by both sides
        let cut = |a: [f64; 2], b: [f64; 2], points: &mut Vec<Vec3>, new_points: &mut Vec<(u32, [f64; 2])>| -> Vec<(u32, [f64; 2])> {
            // only the turn about the axis needs points between (the other way is straight)
            let turn = (b[0] - a[0]).abs() * chart_radius(&chart, a[1].max(b[1]));
            let n = ((turn / spacing).ceil() as usize).max(1);
            let mut out = Vec::new();
            for k in 1..n {
                let t = k as f64 / n as f64;
                let prm = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                points.push([0.0; 3]);
                let id = points.len() as u32 - 1;
                new_points.push((id, prm));
                out.push((id, prm));
            }
            out
        };
        match winding.len() {
            0 => {
                // the outline: the loop enclosing the most; the others moved by whole turns to
                // lie in it
                let k = (0..loops.len()).max_by(|&a, &b| area(&loops[a].0).abs().partial_cmp(&area(&loops[b].0).abs()).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0);
                let outer = loops[k].0.clone();
                for (i, (cs, _)) in loops.iter().enumerate() {
                    if i == k {
                        continue;
                    }
                    let mut placed = None;
                    for s in [0i64, -1, 1, -2, 2] {
                        let c = if periodic { shifted(cs, s) } else { cs.clone() };
                        if inside(&outer, c[0].prm) || !periodic {
                            placed = Some(c);
                            break;
                        }
                    }
                    match placed {
                        Some(c) => polys.push(c),
                        None => return bad!(),
                    }
                }
                polys.insert(0, outer);
            }
            2 => {
                // a band: cut it open along a straight cut between its two winding loops
                let (ia, ib) = (winding[0], winding[1]);
                let (wa, ta) = (&loops[ia].0, loops[ia].1);
                let (wb, tb) = (&loops[ib].0, loops[ib].1);
                if ta + tb != 0 || ta.abs() != 1 {
                    return bad!();
                }
                let others: Vec<&Vec<Corner>> = (0..loops.len()).filter(|k| *k != ia && *k != ib).map(|k| &loops[k].0).collect();
                // candidate pairs, nearest first
                // for points spread along loop A (at most 256) the nearest point of loop B
                let mut cand: Vec<(f64, usize, usize)> = Vec::new();
                let stride = (wa.len() / 256).max(1);
                for i in (0..wa.len()).step_by(stride) {
                    let a = points[wa[i].id as usize];
                    let mut best = (f64::MAX, 0usize);
                    for (j, b) in wb.iter().enumerate() {
                        let d = dist(a, points[b.id as usize]);
                        if d < best.0 {
                            best = (d, j);
                        }
                    }
                    cand.push((best.0, i, best.1));
                }
                cand.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                let mut chosen = None;
                'pairs: for &(_, i, j) in cand.iter() {
                    let pa = wa[i].prm;
                    let mut pb = wb[j].prm;
                    pb[0] += TAU * ((pa[0] - pb[0]) / TAU).round();
                    for s in -1i64..=1 {
                        for l in std::iter::once(wa).chain(std::iter::once(wb)).chain(others.iter().copied()) {
                            let l = shifted(l, s);
                            for k in 0..l.len() {
                                let (c, d) = (l[k], l[(k + 1) % l.len()]);
                                if [c.id, d.id].contains(&wa[i].id) || [c.id, d.id].contains(&wb[j].id) {
                                    // a side that starts where the cut does must not run along it
                                    if (d.prm[0] - c.prm[0]).abs() <= PI && along(pa, pb, c.prm, d.prm) {
                                        continue 'pairs;
                                    }
                                    continue;
                                }
                                if (d.prm[0] - c.prm[0]).abs() <= PI && (touches(pa, pb, c.prm, d.prm) || along(pa, pb, c.prm, d.prm)) {
                                    continue 'pairs;
                                }
                            }
                        }
                    }
                    chosen = Some((i, j, pb));
                    break;
                }
                let Some((i, j, pb)) = chosen else { return bad!() };
                let pa = wa[i].prm;
                let seam = cut(pa, pb, points, &mut new_points);
                let turn = ta as f64 * TAU;
                let mut poly: Vec<Corner> = Vec::new();
                // loop A from pa round to pa + one turn
                let na = wa.len();
                let base_a = wa[i].prm[0];
                let mut prev = base_a;
                for k in 0..na {
                    let c = wa[(i + k) % na];
                    let mut prm = c.prm;
                    prm[0] = prev + wrap(prm[0] - prev);
                    if k == 0 {
                        prm[0] = base_a;
                    }
                    prev = prm[0];
                    poly.push(Corner { prm, id: c.id });
                }
                poly.push(Corner { prm: [pa[0] + turn, pa[1]], id: wa[i].id });
                // the cut, one turn on
                for &(id, prm) in &seam {
                    poly.push(Corner { prm: [prm[0] + turn, prm[1]], id });
                }
                // loop B from pb + one turn round back to pb
                let nb = wb.len();
                let mut prev = pb[0] + turn;
                for k in 0..nb {
                    let c = wb[(j + k) % nb];
                    let mut prm = c.prm;
                    prm[0] = prev + wrap(prm[0] - prev);
                    if k == 0 {
                        prm[0] = pb[0] + turn;
                    }
                    prev = prm[0];
                    poly.push(Corner { prm, id: c.id });
                }
                poly.push(Corner { prm: pb, id: wb[j].id });
                // the cut back
                for &(id, prm) in seam.iter().rev() {
                    poly.push(Corner { prm, id });
                }
                // the closing corner of B and the cut back must have come round exactly
                if (prev + wrap(wb[j].prm[0] - prev) - pb[0]).abs() > 1e-6 {
                    return bad!();
                }
                for (k, (cs, _)) in loops.iter().enumerate() {
                    if k == ia || k == ib {
                        continue;
                    }
                    let mut placed = None;
                    for s in [0i64, -1, 1, -2, 2] {
                        let c = shifted(cs, s);
                        if inside(&poly, c[0].prm) {
                            placed = Some(c);
                            break;
                        }
                    }
                    match placed {
                        Some(c) => polys.push(c),
                        None => return bad!(),
                    }
                }
                polys.insert(0, poly);
            }
            1 if matches!(chart, Chart::Cone { .. }) => {
                // a cone face that ends in its tip: cut from a point of the loop to the tip
                let ia = winding[0];
                let (wa, ta) = (&loops[ia].0, loops[ia].1);
                // the loop points, nearest to the tip first; the cut must cross no loop
                let mut order: Vec<usize> = (0..wa.len()).collect();
                order.sort_by(|&a, &b| wa[a].prm[1].total_cmp(&wa[b].prm[1]));
                let free = |i: usize| -> bool {
                    let (pa, pt) = (wa[i].prm, [wa[i].prm[0], 0.0]);
                    (-2i64..=2).all(|s| {
                        loops.iter().all(|(l, _)| {
                            let l = shifted(l, s);
                            (0..l.len()).all(|k| {
                                let (c, d) = (l[k], l[(k + 1) % l.len()]);
                                // the closing side of a loop that goes round is no side here
                                c.id == wa[i].id || d.id == wa[i].id || (d.prm[0] - c.prm[0]).abs() > PI || !(touches(pa, pt, c.prm, d.prm) || along(pa, pt, c.prm, d.prm))
                            })
                        })
                    })
                };
                let Some(i) = order.into_iter().find(|&i| free(i)) else { return bad!() };
                let pa = wa[i].prm;
                let tip = [pa[0], 0.0];
                let apex = chart.point([0.0, 0.0]);
                points.push(apex);
                let tip_point = points.len() as u32 - 1;
                let seam = cut(pa, tip, points, &mut new_points);
                let turn = ta as f64 * TAU;
                let mut poly: Vec<Corner> = Vec::new();
                let na = wa.len();
                let mut prev = pa[0];
                for k in 0..na {
                    let c = wa[(i + k) % na];
                    let mut prm = c.prm;
                    prm[0] = if k == 0 { pa[0] } else { prev + wrap(prm[0] - prev) };
                    prev = prm[0];
                    poly.push(Corner { prm, id: c.id });
                }
                poly.push(Corner { prm: [pa[0] + turn, pa[1]], id: wa[i].id });
                for &(id, prm) in &seam {
                    poly.push(Corner { prm: [prm[0] + turn, prm[1]], id });
                }
                poly.push(Corner { prm: [pa[0] + turn, 0.0], id: tip_point });
                // the tip once more from the other side (one point when laid flat)
                poly.push(Corner { prm: tip, id: tip_point });
                for &(id, prm) in seam.iter().rev() {
                    poly.push(Corner { prm, id });
                }
                for (k, (cs, _)) in loops.iter().enumerate() {
                    if k == ia {
                        continue;
                    }
                    let mut placed = None;
                    for s in [0i64, -1, 1, -2, 2] {
                        let c = shifted(cs, s);
                        if inside(&poly, c[0].prm) {
                            placed = Some(c);
                            break;
                        }
                    }
                    match placed {
                        Some(c) => polys.push(c),
                        None => return bad!(),
                    }
                }
                polys.insert(0, poly);
            }
            _ => return bad!(),
        }
        let _ = tip_id;
        // lay flat: a cone's chart is turned so that the face lies round angle 0
        if periodic {
            let (mut lo, mut hi) = (f64::MAX, f64::MIN);
            for c in polys.iter().flatten() {
                lo = lo.min(c.prm[0]);
                hi = hi.max(c.prm[0]);
            }
            chart.center_on((lo + hi) / 2.0);
            let (mut slo, mut shi) = (f64::MAX, f64::MIN);
            for c in polys.iter().flatten() {
                slo = slo.min(c.prm[1]);
                shi = shi.max(c.prm[1]);
            }
            let tip = slo <= 1e-9 * scale;
            chart.press(slo, shi, chord, tip);
        }
        for &(id, prm) in &new_points {
            points[id as usize] = chart.point(chart.flat(prm));
        }
        let flat: Vec<Vec<P2>> = polys.iter().map(|p| p.iter().map(|c| chart.flat(c.prm)).collect()).collect();
        let ids: Vec<Vec<u32>> = polys.iter().map(|p| p.iter().map(|c| c.id).collect()).collect();
        self.fill_flat(f, &chart, &ids, &flat, &[], chord, points, tris)
    }

    /// the triangles of a face laid flat: `ids` the mesh points of its closed polygons, `flat`
    /// their flat positions (a polygon may walk a slit there and back), `free` points inside
    /// that must be corners. New points go to `points`, the triangles, facing out of the body,
    /// to `tris`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fill_flat(&self, f: &Face, chart: &Chart, ids: &[Vec<u32>], flat: &[Vec<P2>], free: &[(u32, P2)], chord: f64, points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>) -> Result<(), Refusal> {
        macro_rules! bad {
            () => {
                Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()))
            };
        }
        let scale = self.vertices.iter().fold(0.0f64, |m, p| m.max(p[0].abs()).max(p[1].abs()).max(p[2].abs())).max(1.0);
        // flat charts that stretch have their own lengths: no smallest triangle there
        let stretched = matches!(chart, Chart::Torus { .. } | Chart::Sphere { .. });
        let least = if stretched { 0.0 } else { 1e-18 * scale * scale };
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for q in flat.iter().flatten() {
            lo = [lo[0].min(q[0]), lo[1].min(q[1])];
            hi = [hi[0].max(q[0]), hi[1].max(q[1])];
        }
        let mut cdt = Cdt::new(lo, hi);
        let mut id_of: Vec<u32> = vec![u32::MAX; 3];
        let mut at: HashMap<[u64; 2], usize> = HashMap::new();
        let mut index: Vec<Vec<usize>> = Vec::new();
        for (p, fl) in ids.iter().zip(flat.iter()) {
            let mut ix = Vec::with_capacity(p.len());
            for (c, q) in p.iter().zip(fl.iter()) {
                let key = [(q[0] + 0.0).to_bits(), (q[1] + 0.0).to_bits()];
                let k = match at.get(&key) {
                    Some(&k) => {
                        if id_of[k] != *c {
                            return bad!();
                        }
                        k
                    }
                    None => {
                        let Some(k) = cdt.insert(*q) else {
                            if std::env::var_os("CADASTER_TRACE").is_some() {
                                let same: Vec<(usize, [f64; 2])> = cdt.pts.iter().enumerate().filter(|(_, p)| (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9).map(|(i, p)| (i, *p)).collect();
                                if let Some(path) = std::env::var_os("CADASTER_DUMP_FACE") {
                                    let text: Vec<String> = flat.iter().map(|l| format!("[{}]", l.iter().map(|q| format!("[{:?},{:?}]", q[0], q[1])).collect::<Vec<_>>().join(","))).collect();
                                    let _ = std::fs::write(path, format!("[{}]", text.join(",")));
                                }
                                eprintln!("insert failed at {:?} (id {}), close points {:?}, ids {:?}", q, c, same, same.iter().map(|x| id_of.get(x.0)).collect::<Vec<_>>());
                            }
                            return bad!();
                        };
                        at.insert(key, k);
                        if id_of.len() <= k {
                            id_of.resize(k + 1, u32::MAX);
                        }
                        id_of[k] = *c;
                        k
                    }
                };
                ix.push(k);
            }
            index.push(ix);
        }
        for &(id, q) in free {
            let Some(k) = cdt.insert(q) else { return bad!() };
            id_of.resize(k + 1, u32::MAX);
            id_of[k] = id;
        }
        for ix in &index {
            for k in 0..ix.len() {
                let (a, b) = (ix[k], ix[(k + 1) % ix.len()]);
                if a != b && !cdt.constrain(a, b) {
                    if std::env::var_os("CADASTER_TRACE").is_some() {
                        let (pa, pb) = (cdt.pts[a], cdt.pts[b]);
                        let near: Vec<(usize, f64)> = (3..cdt.pts.len())
                            .filter(|&k| k != a && k != b)
                            .map(|k| {
                                let q = cdt.pts[k];
                                let d = [pb[0] - pa[0], pb[1] - pa[1]];
                                let ll = d[0] * d[0] + d[1] * d[1];
                                let t = (((q[0] - pa[0]) * d[0] + (q[1] - pa[1]) * d[1]) / ll).clamp(0.0, 1.0);
                                (k, ((q[0] - pa[0] - t * d[0]).powi(2) + (q[1] - pa[1] - t * d[1]).powi(2)).sqrt())
                            })
                            .filter(|x| x.1 < 1e-6 * ((pb[0] - pa[0]).powi(2) + (pb[1] - pa[1]).powi(2)).sqrt().max(1e-12))
                            .collect();
                        if let Some(path) = std::env::var_os("CADASTER_DUMP_FACE") {
                            let text: Vec<String> = flat.iter().map(|l| format!("[{}]", l.iter().map(|q| format!("[{:?},{:?}]", q[0], q[1])).collect::<Vec<_>>().join(","))).collect();
                            let _ = std::fs::write(path, format!("[{}]", text.join(",")));
                        }
                        eprintln!("constrain failed: {:?} {:?} -> {:?} {:?}, len {:e}, points on it: {:?}, surface {:?}", a, b, pa, pb, ((pb[0] - pa[0]).powi(2) + (pb[1] - pa[1]).powi(2)).sqrt(), near, f.surface);
                    }
                    return bad!();
                }
            }
        }
        cdt.classify();
        // refine: a triangle farther than the chord from the surface gets a point at its
        // centroid, put on the surface
        let pos = |cdt: &Cdt, id_of: &[u32], points: &[Vec3], k: usize| -> Vec3 {
            match id_of.get(k) {
                Some(&id) if id != u32::MAX => points[id as usize],
                _ => chart.point(cdt.pts[k]),
            }
        };
        if !matches!(chart, Chart::Plane { .. }) {
            let mut added = 0usize;
            // the corners a triangle had when it was found good: it is not measured again
            let mut good: Vec<[usize; 3]> = Vec::new();
            loop {
                let mut changed = false;
                let n = cdt.tri.len();
                for t in 0..n {
                    if !cdt.inside[t] {
                        continue;
                    }
                    let v = cdt.tri[t];
                    if good.get(t) == Some(&v) {
                        continue;
                    }
                    let p3 = [pos(&cdt, &id_of, points, v[0]), pos(&cdt, &id_of, points, v[1]), pos(&cdt, &id_of, points, v[2])];
                    let q = [cdt.pts[v[0]], cdt.pts[v[1]], cdt.pts[v[2]]];
                    // the true distance of the flat triangle from the surface, at the middles of
                    // its sides and its centroid; a side that is a boundary piece is as good as
                    // its sampling, a new point inside the face cannot better it
                    let mut err: f64 = 0.0;
                    for (a, b, o) in [(0usize, 1usize, 2usize), (1, 2, 0), (2, 0, 1)] {
                        if cdt.constrained(t, o) {
                            continue;
                        }
                        err = err.max(chart.gap(std::array::from_fn(|i| (p3[a][i] + p3[b][i]) / 2.0)));
                        // two points a long way round from each other can look close
                        if chart.turn(q[a], q[b]) > PI / 2.0 {
                            err = f64::INFINITY;
                        }
                    }
                    err = err.max(chart.gap(std::array::from_fn(|i| (p3[0][i] + p3[1][i] + p3[2][i]) / 3.0)));
                    // corners near each other with the bulk of the surface between them (a small hole in
                    // a ball): the middle of the flat triangle shows it
                    if stretched {
                        let mid = [(q[0][0] + q[1][0] + q[2][0]) / 3.0, (q[0][1] + q[1][1] + q[2][1]) / 3.0];
                        if q.iter().any(|c| chart.turn(*c, mid) > PI / 2.0) {
                            err = f64::INFINITY;
                        }
                    }
                    // the corners may lie off the surface themselves (within the file's
                    // uncertainty): no new point can better that
                    let own = p3.iter().map(|p| chart.gap(*p)).fold(0.0, f64::max);
                    if err > chord + own && cdt.area2(t) > least {
                        if let Some(k) = cdt.insert_centroid(t) {
                            let p = chart.point(cdt.pts[k]);
                            points.push(p);
                            if id_of.len() <= k {
                                id_of.resize(k + 1, u32::MAX);
                            }
                            id_of[k] = points.len() as u32 - 1;
                            added += 1;
                            changed = true;
                        }
                    } else {
                        if good.len() <= t {
                            good.resize(cdt.tri.len(), [usize::MAX; 3]);
                        }
                        good[t] = v;
                    }
                }
                if !changed {
                    break;
                }
                if added > 2_000_000 {
                    return bad!();
                }
            }
        }
        // the triangles, turned so that they face out of the body
        let side = if f.outward { 1.0 } else { -1.0 };
        let mut out: Vec<[u32; 3]> = Vec::new();
        let mut agree = 0.0;
        for t in 0..cdt.tri.len() {
            if !cdt.inside[t] {
                continue;
            }
            let v = cdt.tri[t];
            let ids = [id_of[v[0]], id_of[v[1]], id_of[v[2]]];
            if ids.contains(&u32::MAX) {
                return bad!();
            }
            if ids[0] == ids[1] || ids[1] == ids[2] || ids[0] == ids[2] {
                // a triangle that folds onto itself (both sides of a cut meet): none in a
                // proper cut, refused rather than kept
                return bad!();
            }
            let (a, b, c) = (points[ids[0] as usize], points[ids[1] as usize], points[ids[2] as usize]);
            let n = cross3(sub3(b, a), sub3(c, a));
            let g: Vec3 = std::array::from_fn(|i| (a[i] + b[i] + c[i]) / 3.0);
            agree += side * dot3(n, chart.normal(g));
            out.push(ids);
        }
        if out.is_empty() {
            return bad!();
        }
        if agree < 0.0 {
            for t in out.iter_mut() {
                t.swap(1, 2);
            }
        }
        tris.extend(out);
        Ok(())
    }
}
