// the general mesher (stage 4b of the STEP reader): plane, cylinder and cone faces with any
// loops (spheres and tori: mesh_curved.rs, which ends in `fill_flat` here). Every edge is sampled once, so the faces that share it share its points; every
// face is cut open in its flat chart (chart.rs), triangulated there with its loops as
// constraints (cdt.rs), refined until every triangle is within the chord of the surface,
// and the new points are put back on the surface.

use crate::cdt::{Cdt, P2};
use crate::chart::{Chart, Laid, Outlined};
use crate::geom::{cross3, dot3, sub3};
use crate::measure_checked::{Measured, Notes};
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
    if (u[0] * v[1] - u[1] * v[0]).abs() > num!(angle.parallel.model) * (l * m).sqrt() {
        return false;
    }
    let at = |p: [f64; 2]| ((p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]) / l;
    let off = |p: [f64; 2]| ((p[0] - a[0]) * u[1] - (p[1] - a[1]) * u[0]).abs() / l.sqrt();
    let (s, t) = (at(c).min(at(d)), at(c).max(at(d)));
    off(c).max(off(d)) <= num!(angle.parallel.model) * l.sqrt().max(num!(length.lies_on.chamfer)) && s < 1.0 - num!(param.range_end.solids) && t > num!(param.range_end.solids)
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

// the polygons with every corner (but the point of a cusp) moved out of the face by `part` of the way to
// its nearer neighbour
fn opened(flat: &[Vec<P2>], part: f64) -> Vec<Vec<P2>> {
    let sum: f64 = flat.iter().map(|p| crate::spline_face::shoelace(p)).sum();
    flat.iter()
        .map(|l| {
            let n = l.len();
            (0..n)
                .map(|k| {
                    let (a, b, c) = (l[(k + n - 1) % n], l[k], l[(k + 1) % n]);
                    let (d, e, g) = ([c[0] - a[0], c[1] - a[1]], (b[0] - a[0]).hypot(b[1] - a[1]), (c[0] - b[0]).hypot(c[1] - b[1]));
                    let l = d[0].hypot(d[1]);
                    if l < num!(march.step.mesh_opened) * (e + g) || l == 0.0 {
                        return b;
                    }
                    let h = part * e.min(g) * sum.signum() / l;
                    [b[0] + h * d[1], b[1] - h * d[0]]
                })
                .collect()
        })
        .collect()
}

// polygons whose sides cross or lie on each other within a few steps: the points between are taken out
// (the side that remains joins the points before and after) and given back as polygons of their own
#[allow(clippy::type_complexity)]
fn snipped(ids: &[Vec<u32>], flat: &[Vec<P2>]) -> (Vec<Vec<u32>>, Vec<Vec<P2>>, Vec<Vec<u32>>) {
    let mut knots = Vec::new();
    let (mut out_ids, mut out_flat) = (Vec::new(), Vec::new());
    for (l, q) in ids.iter().zip(flat) {
        // one corner per mesh point in a row
        let mut p: Vec<(u32, P2)> = Vec::with_capacity(l.len());
        for (i, q) in l.iter().zip(q) {
            if p.last().map_or(true, |x| x.0 != *i) {
                p.push((*i, *q));
            }
        }
        while p.len() > 3 && p[0].0 == p[p.len() - 1].0 {
            p.pop();
        }
        for _ in 0..int!(steps.retries.mesh_snipped) {
            let n = p.len();
            if n < 8 {
                break;
            }
            let at = |i: usize| p[i % n].1;
            // does the side behind i + k meet the side behind i
            let meets = |i: usize, k: usize| {
                let (a, b, c, d) = (at(i), at(i + 1), at(i + k), at(i + k + 1));
                if k == 1 {
                    // turning back on itself
                    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - b[0], d[1] - b[1]]);
                    let (x, y) = (u[0] * v[1] - u[1] * v[0], u[0] * v[0] + u[1] * v[1]);
                    return y < 0.0 && x.abs() < num!(angle.parallel.boolean) * y.abs();
                }
                crate::geom::seg_seg_dist(a, b, c, d) == 0.0
            };
            let Some((i, k)) = (1..=(n / 4).clamp(2, 24)).find_map(|k| (0..n).find(|&i| meets(i, k)).map(|i| (i, k))) else { break };
            // the points i + 1 .. i + k go
            knots.push((i..=i + k + 1).map(|j| p[j % n].0).collect());
            p.rotate_left((i + 1) % n);
            p.drain(..k);
        }
        out_ids.push(p.iter().map(|x| x.0).collect());
        out_flat.push(p.iter().map(|x| x.1).collect());
    }
    (out_ids, out_flat, knots)
}

/// the polygon through these mesh points filled with triangles between its own corners, of the smallest
/// total area (tried from the shortest pieces up); None when it is long or uses a point twice
pub(crate) fn least_area(ids: &[u32], points: &[Vec3]) -> Option<Vec<[u32; 3]>> {
    let n = ids.len();
    let mut once = ids.to_vec();
    once.sort_unstable();
    once.dedup();
    if !(3..=int!(limit.most.mesh_least_area)).contains(&n) || once.len() != n {
        return None;
    }
    let p: Vec<Vec3> = ids.iter().map(|&i| points[i as usize]).collect();
    let area = |i: usize, j: usize, k: usize| {
        let c = cross3(sub3(p[j], p[i]), sub3(p[k], p[i]));
        dot3(c, c).sqrt()
    };
    // cost[i][j]: the piece of the polygon from i to j closed by the straight line back
    let mut cost = vec![vec![0.0f64; n]; n];
    let mut via = vec![vec![0usize; n]; n];
    for w in 2..n {
        for i in 0..n - w {
            let j = i + w;
            let (c, k) = (i + 1..j).map(|k| (cost[i][k] + cost[k][j] + area(i, k, j), k)).min_by(|a, b| a.0.total_cmp(&b.0))?;
            (cost[i][j], via[i][j]) = (c, k);
        }
    }
    let mut out = Vec::new();
    let mut todo = vec![(0, n - 1)];
    while let Some((i, j)) = todo.pop() {
        if j >= i + 2 {
            let k = via[i][j];
            // the loop runs with the material on its left seen from outside: so does the triangle
            out.push([ids[i], ids[k], ids[j]]);
            todo.extend([(i, k), (k, j)]);
        }
    }
    Some(out)
}

// the triangles `fill` of the small polygon `ids` with a point of its own in the middle of every inner
// side: the face beside it may join the same two boundary points, and a side must not be used four times
fn own_diagonals(ids: &[u32], fill: &[[u32; 3]], points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>) {
    let n = ids.len();
    let outer = |a: u32, b: u32| (0..n).any(|i| (ids[i], ids[(i + 1) % n]) == (a, b) || (ids[i], ids[(i + 1) % n]) == (b, a));
    let mut middle: HashMap<(u32, u32), u32> = HashMap::new();
    for t in fill {
        let mut ring = Vec::with_capacity(6);
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            ring.push(a);
            if !outer(a, b) {
                ring.push(*middle.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    let (p, q) = (points[a as usize], points[b as usize]);
                    points.push(std::array::from_fn(|i| (p[i] + q[i]) / 2.0));
                    points.len() as u32 - 1
                }));
            }
        }
        let c = points.len() as u32;
        let [p, q, r] = t.map(|i| points[i as usize]);
        points.push(std::array::from_fn(|i| (p[i] + q[i] + r[i]) / 3.0));
        tris.extend((0..ring.len()).map(|i| [ring[i], ring[(i + 1) % ring.len()], c]));
    }
}

impl Mesh {
    /// is every side of a triangle used once by it and once, the other way, by another
    pub fn is_closed(&self) -> bool {
        let mut sides: Vec<(u32, u32)> = self.triangles.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).collect();
        sides.sort_unstable();
        !sides.is_empty() && sides.windows(2).all(|w| w[0] != w[1]) && sides.iter().all(|s| sides.binary_search(&(s.1, s.0)).is_ok())
    }
}

// two triangles with the same corners, one the back of the other, are nothing: both go (they come from the
// triangles beside a side drawn together to a point)
fn drop_doubles(tris: &mut Vec<[u32; 3]>) {
    let key = |t: &[u32; 3]| {
        let mut k = *t;
        k.sort_unstable();
        k
    };
    let mut seen: HashMap<[u32; 3], Vec<usize>> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        seen.entry(key(t)).or_default().push(i);
    }
    let mut gone = vec![false; tris.len()];
    for v in seen.values().filter(|v| v.len() == 2) {
        (gone[v[0]], gone[v[1]]) = (true, true);
    }
    let mut i = 0;
    tris.retain(|_| {
        i += 1;
        !gone[i - 1]
    });
}

/// the default for `mesh_checked_rel`: the largest value at which every file of the owner's
/// corpus up to stage 5 has a mesh volume within 0.2 % of the exact one at the app's chord
#[allow(dead_code)] pub const MESH_REL: f64 = crate::numbers::DEFAULT.mesh.heuristic.mesh_mesh_rel;

/// a value for `mesh_checked_coarse`: a tube or ball then has about 14 pieces round
#[allow(dead_code)] pub const MESH_BULGE_COARSE: f64 = 0.025;

// how far the volume of a mesh of `mesh_checked_rel` may be from the exact one
#[allow(dead_code)] const MESH_VOLUME: f64 = crate::numbers::DEFAULT.relative.result_check.mesh_mesh_volume;

/// how a face laid flat is filled
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fill {
    /// with points inside, until every triangle is within the chord of the surface
    Fine,
    /// from its outline alone, to see whether it closes. The points that are put inside afterwards divide triangles and turn over
    /// sides that are no part of the outline, and every side made then ends in a new point: so where this closes, the fine one does,
    /// and it has no side between two points of the outline that is not here, too. That holds where every mesh point has one place;
    /// an outline with a point at two places (a seam, a side drawn together) is refused
    Outline,
}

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
        let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.mesh_sample_edge) };
        let rel = if rel > 0.0 { rel } else { f64::INFINITY };
        self.mesh_noted(chord, rel, &if rel.is_finite() { Notes::new(self, false) } else { Notes::none() })
    }

    /// `mesh_checked_rel` with `volume_measured` and `area_measured`: the same mesh and the same numbers, but the edges of a spline face
    /// are followed on its surface once for all three, not seven times (that costs more than all the rest). For a body that was just read
    pub fn mesh_and_measures(&self, chord: f64, rel: f64) -> Result<(Mesh, Result<Measured, Refusal>, Result<Measured, Refusal>), Refusal> {
        let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.mesh_sample_edge) };
        let rel = if rel > 0.0 { rel } else { f64::INFINITY };
        let notes = Notes::new(self, true);
        let m = self.mesh_noted(chord, rel, &notes)?;
        Ok((m, self.volume_noted(&notes), self.area_noted(&notes)))
    }

    fn mesh_noted(&self, chord: f64, rel: f64, notes: &Notes) -> Result<Mesh, Refusal> {
        let m = self.mesh_tried(chord, rel, rel, notes)?;
        if rel.is_finite() {
            if let Some(exact) = self.volume_noted(notes).ok().filter(|m| m.error <= num!(relative.result_check.mesh_mesh_noted) * m.value.abs()).map(|m| m.value) {
                let c = self.vertices.first().copied().unwrap_or([0.0; 3]);
                let six: f64 = m.triangles.iter().map(|t| {
                    let [p, q, r] = t.map(|i| sub3(m.points[i as usize], c));
                    dot3(p, cross3(q, r))
                }).sum();
                let off = (six / 6.0 / exact - 1.0).abs();
                // the error falls with the chord; a mesh far off is not of that kind
                if off > num!(relative.result_check.mesh_mesh_volume) && off < num!(relative.result_check.mesh_mesh_noted_2) {
                    let k = num!(relative.result_check.mesh_mesh_noted_3) * num!(relative.result_check.mesh_mesh_volume) / off;
                    return self.mesh_tried(k * chord, k * rel, k * rel, notes);
                }
            }
        }
        Ok(m)
    }

    /// a lighter mesh for a moving picture: as `mesh_checked_rel`, but on faces that are round both
    /// ways (spheres, tori, spline surfaces) the chord follows `bulge` x their radius (`MESH_BULGE_COARSE`
    /// is a good value), and the volume is not held to 0.2 %. Closed like the others; `face_of` and
    /// `edges` as there.
    pub fn mesh_checked_coarse(&self, chord: f64, rel: f64, bulge: f64) -> Result<Mesh, Refusal> {
        let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.mesh_sample_edge) };
        let some = |x: f64| if x > 0.0 { x } else { f64::INFINITY };
        self.mesh_tried(chord, some(rel), some(bulge), &Notes::none())
    }

    // where two loops of a face run closer together than the chord their polygons can cross: then a
    // finer chord
    fn mesh_tried(&self, chord: f64, rel: f64, bulge: f64, notes: &Notes) -> Result<Mesh, Refusal> {
        self.mesh_with(chord, rel, bulge, notes)
            .or_else(|_| self.mesh_with(chord / 4.0, rel / 4.0, bulge / 4.0, notes))
    }

    // the mesh with the chord `chord`, on round faces at most `rel` of their radius, on faces round
    // both ways `bulge` of it
    fn mesh_with(&self, chord: f64, rel: f64, bulge: f64, notes: &Notes) -> Result<Mesh, Refusal> {
        // the chord of every face
        let mut face_chord = vec![chord; self.faces.len()];
        if rel.is_finite() || bulge.is_finite() {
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
                    Surface::Spline(s) => self.spline_radius(s),
                    _ => continue,
                };
                let part = if matches!(f.surface, Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spline(_)) { bulge } else { rel };
                face_chord[fi] = chord.min((part * rho).max(chord / 20.0));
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
        // the largest coordinate of the body (1 at least)
        let scale = self.vertices.iter().fold(0.0f64, |m, p| m.max(p[0].abs()).max(p[1].abs()).max(p[2].abs())).max(1.0);
        for (fi, f) in self.faces.iter().enumerate() {
            let before = m.triangles.len();
            let done = if let Surface::Spline(s) = &f.surface {
                self.mesh_face_spline_kept(f, s, face_chord[fi], scale, &edges, &mut m.points, &mut m.triangles, Fill::Fine, &|t| notes.take(fi, f, t))
            } else if let Surface::Sphere { .. } | Surface::Torus { .. } = &f.surface {
                self.mesh_face_curved(f, face_chord[fi], scale, &edges, &mut m.points, &mut m.triangles, Fill::Fine)
            } else {
                self.mesh_face_any(f, face_chord[fi], scale, &edges, &mut m.points, &mut m.triangles, Fill::Fine)
            };
            if done.is_err() && std::env::var_os("CADASTER_TRACE").is_some() {
                eprintln!("face {} at chord {:e}: edges with their mesh points", fi, face_chord[fi]);
                for &(e, rev) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
                    let ids = &edges[e.0 as usize];
                    eprintln!("  {:?} rev {} points {} .. {} ({}), {:.60}", e, rev, ids.get(1).unwrap_or(&0), ids[ids.len() - 1], ids.len(), format!("{:?}", self.edges[e.0 as usize]));
                }
            }
            done?;
            m.face_of.extend(std::iter::repeat(fi as u32).take(m.triangles.len() - before));
        }
        m.edges = edges;
        // sides drawn together and seams of spline surfaces go through special cases: what comes out of
        // them is looked at once more
        if self.faces.iter().any(|f| matches!(f.surface, Surface::Spline(_))) && !m.is_closed() {
            return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
        }
        Ok(m)
    }

    /// the triangles of some faces alone, the same ones in the same order as `mesh_checked(chord)` gives these faces in the
    /// mesh of the whole body (only the numbers of the points differ): an edge is cut into the same pieces whoever asks, and
    /// a face is filled from the pieces of its edges and its surface alone. Refused where one of these faces cannot be
    /// meshed; what the others do is not asked. `edges`: those of the faces, the others are empty
    pub(crate) fn mesh_part(&self, chord: f64, faces: &[FaceId]) -> Result<Mesh, Refusal> {
        self.mesh_part_once(chord, faces, Fill::Fine).or_else(|_| self.mesh_part_once(chord / 4.0, faces, Fill::Fine))
    }

    /// `mesh_part` as `mesh_checked_rel` would mesh these faces before it looks at the volume of the whole: round faces, and the edges of round
    /// faces, with a chord of `rel` of their radius where that is finer
    pub(crate) fn mesh_part_rel(&self, at: &crate::fillet_chain::Around, chord: f64, rel: f64, faces: &[FaceId]) -> Result<Mesh, Refusal> {
        let once = |chord: f64, rel: f64| {
            let own = std::cell::RefCell::new(vec![f64::NAN; self.faces.len()]);
            let of = |f: FaceId| {
                let known = own.borrow()[f.0 as usize];
                if known.is_nan() { let c = self.chord_of(&self.faces[f.0 as usize], chord, rel); own.borrow_mut()[f.0 as usize] = c; c } else { known }
            };
            // (an edge has the finest chord of its faces, also of the one that is not asked for)
            let along = |e: EdgeId| at.uses[e.0 as usize].iter().flatten().map(|f| of(*f)).fold(chord, f64::min);
            self.mesh_part_by(&along, &of, faces, Fill::Fine)
        };
        once(chord, rel).or_else(|_| once(chord / 4.0, rel / 4.0))
    }

    /// the chord that `mesh_with(chord, rel, rel)` gives a face
    fn chord_of(&self, f: &Face, chord: f64, rel: f64) -> f64 {
        let rho = match &f.surface {
            Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } | Surface::Torus { minor: radius, .. } => *radius,
            Surface::Cone { origin, axis, .. } => {
                let (mut least, mut most) = (f64::INFINITY, 0.0f64);
                for &(e, _) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
                    // (the numbers of the points on the edge, behind the vertices, are not asked for)
                    let (from, to) = self.edge_ends(e, false);
                    let mut points = Vec::new();
                    self.sample_edge(e, &self.edges[e.0 as usize], chord, (1, 1), &mut points);
                    for p in points.iter().copied().chain([self.pos(from), self.pos(to)]) {
                        let d = sub3(p, *origin);
                        let h = dot3(d, *axis);
                        let r = (dot3(d, d) - h * h).max(0.0).sqrt();
                        (least, most) = (least.min(r), most.max(r));
                    }
                }
                // a face that ends in its tip: its rim decides
                if f.inner.is_empty() && f.outer.len() == 1 && matches!(self.edges[f.outer[0].0 .0 as usize], Edge::Circle { .. }) { most } else { least }
            }
            Surface::Spline(s) => self.spline_radius(s),
            _ => return chord,
        };
        chord.min((rel * rho).max(chord / 20.0))
    }

    /// The mesh of a body that was made of `old` by a change in place (a fillet, a chamfer, a hole, a pocket: what stays keeps its number, what
    /// is new stands behind), out of the mesh of `old`: the faces that did not change keep their triangles, only the others are
    /// filled anew, up to the same pieces of the edges between the two. So a fillet on a body of ten thousand faces is drawn as fast as on one of ten.
    /// `chord` and `rel` as for `mesh_checked_rel` (`rel` infinite: `mesh_checked`), whose result this gives where most faces changed, where `mesh` is not
    /// a mesh of `old`, or where the new part does not close. Only the hold of the volume at 0.2 % is that of the old mesh, not looked at again
    pub fn mesh_again(&self, old: &Body, mesh: &Mesh, chord: f64, rel: f64) -> Result<Mesh, Refusal> {
        let whole = || self.mesh_checked_rel(chord, rel);
        let [now, _] = self.changed_ids(old);
        let fits = mesh.edges.len() == old.edges.len() && mesh.points.starts_with(&old.vertices) && self.vertices.len() >= old.vertices.len();
        if 2 * now.len() > self.faces.len() || !fits || self.has_screw() {
            return whole();
        }
        let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.mesh_sample_edge) };
        let mut stays = vec![true; self.faces.len()];
        now.iter().for_each(|f| stays[f.0 as usize] = false);
        // the points that stay: the vertices under their numbers, the others in the order in which they are met
        let mut points = self.vertices.clone();
        let mut put: Vec<u32> = (0..mesh.points.len() as u32).map(|i| if (i as usize) < old.vertices.len() { i } else { u32::MAX }).collect();
        let mut take = |i: u32| {
            let at = &mut put[i as usize];
            if *at == u32::MAX {
                *at = points.len() as u32;
                points.push(mesh.points[i as usize]);
            }
            *at
        };
        let mut edges = vec![Vec::new(); self.edges.len()];
        for (f, _) in self.faces.iter().zip(&stays).filter(|x| *x.1) {
            for &(e, _) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
                if edges[e.0 as usize].is_empty() {
                    edges[e.0 as usize] = mesh.edges[e.0 as usize].iter().map(|i| take(*i)).collect();
                }
            }
        }
        let mut kept: Vec<([u32; 3], u32)> = Vec::with_capacity(mesh.triangles.len());
        for (t, f) in mesh.triangles.iter().zip(&mesh.face_of).filter(|(_, f)| stays.get(**f as usize) == Some(&true)) {
            kept.push((t.map(&mut take), *f));
        }
        // the changed faces between them
        let at = crate::fillet_chain::Around::new(self);
        let rel = if rel > 0.0 { rel } else { f64::INFINITY };
        let over = |f: FaceId| if rel.is_finite() { self.chord_of(&self.faces[f.0 as usize], chord, rel) } else { chord };
        let along = |e: EdgeId| at.uses[e.0 as usize].iter().flatten().map(|f| over(*f)).fold(chord, f64::min);
        let start = self.edges_onto(Mesh { points, edges, ..Mesh::default() }, &along, &now);
        let Ok(new) = self.fill_part(start, &over, &now, Fill::Fine) else { return whole() };
        let closes = now.is_empty() || crate::clear::part_closed(&at, &new, &now, &|_| Err(Refusal::Unsupported));
        let mut all: Vec<([u32; 3], u32)> = new.triangles.iter().copied().zip(new.face_of.iter().copied()).chain(kept).collect();
        all.sort_by_key(|x| x.1);
        let m = Mesh { triangles: all.iter().map(|x| x.0).collect(), face_of: all.iter().map(|x| x.1).collect(), ..new };
        // (where a face beyond the border may share a side with the new part, the whole mesh tells)
        if closes || crate::clear::closed(&m) { Ok(m) } else { whole() }
    }

    /// the edges of some faces cut into pieces as in a mesh, without triangles; the lists of the other edges are empty
    pub(crate) fn mesh_edges(&self, chord: f64, faces: &[FaceId]) -> Mesh {
        self.edges_by(&|_| chord, faces)
    }

    fn edges_by(&self, along: &dyn Fn(EdgeId) -> f64, faces: &[FaceId]) -> Mesh {
        self.edges_onto(Mesh { points: self.vertices.clone(), edges: vec![Vec::new(); self.edges.len()], ..Mesh::default() }, along, faces)
    }

    // the edges of the faces that `m` does not have yet
    fn edges_onto(&self, mut m: Mesh, along: &dyn Fn(EdgeId) -> f64, faces: &[FaceId]) -> Mesh {
        for &(e, _) in faces.iter().map(|f| &self.faces[f.0 as usize]).flat_map(|f| std::iter::once(&f.outer).chain(f.inner.iter()).flatten()) {
            let k = e.0 as usize;
            if m.edges[k].is_empty() {
                m.edges[k] = self.sample_edge(e, &self.edges[k], along(e), (1, 1), &mut m.points);
            }
        }
        m
    }

    /// `mesh_part` at this chord only; with `Fill::Outline` the faces are filled so where that says something
    pub(crate) fn mesh_part_once(&self, chord: f64, faces: &[FaceId], how: Fill) -> Result<Mesh, Refusal> {
        self.mesh_part_by(&|_| chord, &|_| chord, faces, how)
    }

    // with a chord for every edge and for every face
    fn mesh_part_by(&self, along: &dyn Fn(EdgeId) -> f64, over: &dyn Fn(FaceId) -> f64, faces: &[FaceId], how: Fill) -> Result<Mesh, Refusal> {
        self.fill_part(self.edges_by(along, faces), over, faces, how)
    }

    // the faces filled between the edges that `m` has
    fn fill_part(&self, mut m: Mesh, over: &dyn Fn(FaceId) -> f64, faces: &[FaceId], how: Fill) -> Result<Mesh, Refusal> {
        let part = || faces.iter().map(|f| (f.0, &self.faces[f.0 as usize]));
        let edges = std::mem::take(&mut m.edges);
        let scale = self.vertices.iter().fold(0.0f64, |m, p| m.max(p[0].abs()).max(p[1].abs()).max(p[2].abs())).max(1.0);
        for (i, f) in part() {
            let chord = over(FaceId(i));
            let fill = |m: &mut Mesh, how: Fill| match &f.surface {
                Surface::Spline(s) => self.mesh_face_spline_kept(f, s, chord, scale, &edges, &mut m.points, &mut m.triangles, how, &|_| {}),
                Surface::Sphere { .. } | Surface::Torus { .. } => self.mesh_face_curved(f, chord, scale, &edges, &mut m.points, &mut m.triangles, how),
                _ => self.mesh_face_any(f, chord, scale, &edges, &mut m.points, &mut m.triangles, how),
            };
            let (np, nt) = (m.points.len(), m.triangles.len());
            if how == Fill::Fine || fill(&mut m, Fill::Outline).is_err() {
                m.points.truncate(np);
                m.triangles.truncate(nt);
                fill(&mut m, Fill::Fine)?;
            }
            m.face_of.resize(m.triangles.len(), i);
        }
        m.edges = edges;
        // (the special cases of spline faces are looked at once more, as in the whole mesh)
        if part().any(|(_, f)| matches!(f.surface, Surface::Spline(_))) && !crate::clear::closed_inside(self, &m, faces) {
            return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
        }
        Ok(m)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn mesh_face_any(&self, f: &Face, chord: f64, scale: f64, edges: &[Vec<u32>], points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>, how: Fill) -> Result<(), Refusal> {
        macro_rules! bad {
            () => {
                Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()))
            };
        }
        let Some(mut chart) = Chart::of(&f.surface) else { return bad!() };
        let periodic = chart.periodic();
        // the loops as corners with unwrapped angles, and their turns round the axis
        let mut loops: Vec<(Vec<Corner>, i64)> = Vec::new();
        let mut tip_id: Option<u32> = None;
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            let mut ids = self.loop_points(l, edges);
            if ids.len() < 2 {
                return bad!();
            }
            // a loop through a cone's tip starts behind it: the angle means nothing there, and the loop goes
            // on at any other one
            if let Some(k) = ids.iter().position(|&i| periodic && chart.at_tip(chart.param(points[i as usize]), scale)) {
                ids.rotate_left(k + 1);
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
                // (nor does a loop through the tip go round it)
                if has_tip {
                    turns = 0;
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
                // when every shortest cut is barred: any other pairs, spread over both loops
                let near = cand.len();
                for i in (0..wa.len()).step_by((wa.len() / 48).max(1)) {
                    for j in (0..wb.len()).step_by((wb.len() / 48).max(1)) {
                        cand.push((dist(points[wa[i].id as usize], points[wb[j].id as usize]), i, j));
                    }
                }
                cand[near..].sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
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
                if (prev + wrap(wb[j].prm[0] - prev) - pb[0]).abs() > num!(param.inside.mesh_places) {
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
            let tip = slo <= num!(length.smallest_size.solids) * scale;
            chart.press(slo, shi, chord, tip);
        }
        for &(id, prm) in &new_points {
            points[id as usize] = chart.point(chart.flat(prm));
        }
        let flat: Vec<Vec<P2>> = polys.iter().map(|p| p.iter().map(|c| chart.flat(c.prm)).collect()).collect();
        let ids: Vec<Vec<u32>> = polys.iter().map(|p| p.iter().map(|c| c.id).collect()).collect();
        self.fill_flat(f, &chart, &ids, &flat, &[], chord, scale, points, tris, how)
    }

    /// the triangles of a face laid flat: `ids` the mesh points of its closed polygons, `flat`
    /// their flat positions (a polygon may walk a slit there and back), `free` points inside
    /// that must be corners. New points go to `points`, the triangles, facing out of the body,
    /// to `tris`.
    ///
    /// The polygons stand for curves, so two edges of a cusp, or both sides of a sliver narrower than
    /// the chord, can cross as polygons. Then the flat positions (not the mesh points) are moved a
    /// little out of the face, by a part of the distance to their neighbours, until they do not.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fill_flat(&self, f: &Face, chart: &dyn Laid, ids: &[Vec<u32>], flat: &[Vec<P2>], free: &[(u32, P2)], chord: f64, scale: f64, points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>, how: Fill) -> Result<(), Refusal> {
        let outlined = Outlined(chart);
        let chart = if how == Fill::Fine { chart } else { &outlined };
        if how == Fill::Outline {
            let mut place: HashMap<u32, P2> = HashMap::new();
            if ids.iter().flatten().zip(flat.iter().flatten()).any(|(i, q)| place.insert(*i, *q).is_some_and(|p| p != *q)) {
                return Err(Refusal::Unsupported);
            }
        }
        let (np, nt) = (points.len(), tris.len());
        let first = self.fill_once(f, chart, ids, flat, free, chord, scale, points, tris);
        if first.is_ok() {
            return first;
        }
        for part in [num!(mesh.heuristic.mesh_fill_flat_2), num!(mesh.heuristic.mesh_fill_flat_3), num!(mesh.heuristic.mesh_fill_flat)] {
            points.truncate(np);
            tris.truncate(nt);
            if self.fill_once(f, chart, ids, &opened(flat, part), free, chord, scale, points, tris).is_ok() {
                return Ok(());
            }
        }
        // still crossed: tangles of a few points (mostly at a corner, where an edge begins beside its
        // vertex) are cut off and filled for themselves
        let (ids, flat, knots) = snipped(ids, flat);
        if !knots.is_empty() {
            let extra: Option<Vec<Vec<[u32; 3]>>> = knots.iter().map(|l| least_area(l, points)).collect();
            if let Some(extra) = extra {
                for part in [0.0, num!(mesh.heuristic.mesh_fill_flat_2), num!(mesh.heuristic.mesh_fill_flat_3), num!(mesh.heuristic.mesh_fill_flat)] {
                    points.truncate(np);
                    tris.truncate(nt);
                    let open = if part > 0.0 { opened(&flat, part) } else { flat.clone() };
                    if self.fill_once(f, chart, &ids, &open, free, chord, scale, points, tris).is_ok() {
                        for (l, t) in knots.iter().zip(&extra) {
                            own_diagonals(l, t, points, tris);
                        }
                        return Ok(());
                    }
                }
            }
        }
        points.truncate(np);
        tris.truncate(nt);
        first
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_once(&self, f: &Face, chart: &dyn Laid, ids: &[Vec<u32>], flat: &[Vec<P2>], free: &[(u32, P2)], chord: f64, scale: f64, points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>) -> Result<(), Refusal> {
        macro_rules! bad {
            () => {
                Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()))
            };
        }
        // flat charts that stretch have their own lengths: no smallest triangle there
        let stretched = chart.stretched();
        let least = if stretched { 0.0 } else { num!(area.zero.mesh) * scale * scale };
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for q in flat.iter().flatten() {
            lo = [lo[0].min(q[0]), lo[1].min(q[1])];
            hi = [hi[0].max(q[0]), hi[1].max(q[1])];
        }
        let mut cdt = Cdt::new(lo, hi);
        let mut id_of: Vec<u32> = vec![u32::MAX; 3];
        let mut at: HashMap<[u64; 2], usize> = HashMap::new();
        // the points of one place are one point; put in a scattered order (along the loops, in the order of
        // the loops, every new one would overturn all the triangles made so far)
        let mut all: Vec<(P2, u32)> = Vec::new();
        for (c, q) in ids.iter().flatten().zip(flat.iter().flatten()) {
            let key = [(q[0] + 0.0).to_bits(), (q[1] + 0.0).to_bits()];
            match at.get(&key) {
                Some(&k) if all[k].1 != *c => return bad!(),
                Some(_) => {}
                None => {
                    at.insert(key, all.len());
                    all.push((*q, *c));
                }
            }
        }
        let mut place = vec![usize::MAX; all.len()];
        // steps of a number without a common factor walk through all of them
        let n = all.len();
        let gcd = |mut a: usize, mut b: usize| {
            while b != 0 {
                (a, b) = (b, a % b);
            }
            a
        };
        let mut stride = (n as f64 * 0.618_033_988_75) as usize + 1;
        while gcd(stride, n) != 1 {
            stride += 1;
        }
        for i in 0..n {
            let k = i * stride % n;
            let (q, id) = all[k];
            let Some(p) = cdt.insert(q) else {
                if std::env::var_os("CADASTER_TRACE").is_some() {
                    eprintln!("insert failed at {:?} (mesh point {})", q, id);
                }
                return bad!();
            };
            place[k] = p;
            if id_of.len() <= p {
                id_of.resize(p + 1, u32::MAX);
            }
            id_of[p] = id;
        }
        let index: Vec<Vec<usize>> = flat.iter().map(|l| l.iter().map(|q| place[at[&[(q[0] + 0.0).to_bits(), (q[1] + 0.0).to_bits()]]]).collect()).collect();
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
                            .filter(|x| x.1 < num!(length.margin.mesh_fill_once) * ((pb[0] - pa[0]).powi(2) + (pb[1] - pa[1]).powi(2)).sqrt().max(num!(length.zero_edge.solids_way)))
                            .collect();
                        if let Some(path) = std::env::var_os("CADASTER_DUMP_FACE") {
                            let text: Vec<String> = flat.iter().map(|l| format!("[{}]", l.iter().map(|q| format!("[{:?},{:?}]", q[0], q[1])).collect::<Vec<_>>().join(","))).collect();
                            let _ = std::fs::write(path, format!("[{}]", text.join(",")));
                        }
                        eprintln!("constrain failed: {:?} {:?} -> {:?} {:?}, len {:e}, points on it: {:?}, surface {:.60}", a, b, pa, pb, ((pb[0] - pa[0]).powi(2) + (pb[1] - pa[1]).powi(2)).sqrt(), near, format!("{:?}", f.surface));
                    }
                    if std::env::var_os("CADASTER_TRACE").is_some() {
                        let id = |k: usize| id_of.get(k).copied().unwrap_or(u32::MAX);
                        let over: Vec<[u32; 2]> = index
                            .iter()
                            .flat_map(|l| (0..l.len()).map(move |i| (l[i], l[(i + 1) % l.len()])))
                            .filter(|&(c, d)| ![c, d].contains(&a) && ![c, d].contains(&b) && crate::geom::seg_seg_dist(cdt.pts[a], cdt.pts[b], cdt.pts[c], cdt.pts[d]) == 0.0)
                            .map(|(c, d)| [id(c), id(d)])
                            .collect();
                        eprintln!("mesh points {} {}, crossed by {:?}", id(a), id(b), over);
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
        if !chart.is_plane() {
            let mut added = 0usize;
            // the corners a triangle had when it was found good: it is not measured again
            let mut good: Vec<[usize; 3]> = Vec::new();
            // the surface normals at the corners, for faces that are round both ways
            let mut views: Vec<Option<Option<Vec3>>> = Vec::new();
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
                    // two corners that are one mesh point: a side drawn together (a boundary piece)
                    // has nothing to refine; else the two places of a seam, which must be parted
                    let mut wrapped = false;
                    if chart.faces_up() {
                        let id = |k: usize| id_of.get(v[k]).copied().unwrap_or(u32::MAX);
                        let one = (0..3).find(|&k| id(k) != u32::MAX && id(k) == id((k + 1) % 3));
                        if let Some(k) = one {
                            if cdt.constrained(t, (k + 2) % 3) {
                                continue;
                            }
                            wrapped = true;
                        }
                    }
                    let p3 = [pos(&cdt, &id_of, points, v[0]), pos(&cdt, &id_of, points, v[1]), pos(&cdt, &id_of, points, v[2])];
                    let q = [cdt.pts[v[0]], cdt.pts[v[1]], cdt.pts[v[2]]];
                    // the true distance of the flat triangle from the surface, at the middles of
                    // its sides and its centroid; a side that is a boundary piece is as good as
                    // its sampling, a new point inside the face cannot better it
                    let mut err: f64 = if wrapped { f64::INFINITY } else { 0.0 };
                    let mid = [(q[0][0] + q[1][0] + q[2][0]) / 3.0, (q[0][1] + q[1][1] + q[2][1]) / 3.0];
                    err = err.max(chart.gap(std::array::from_fn(|i| (p3[0][i] + p3[1][i] + p3[2][i]) / 3.0), mid, chord));
                    let sides = [(0usize, 1usize, 2usize), (1, 2, 0), (2, 0, 1)];
                    for (a, b, o) in sides {
                        if err <= chord && !cdt.constrained(t, o) {
                            err = err.max(chart.gap(std::array::from_fn(|i| (p3[a][i] + p3[b][i]) / 2.0), [(q[a][0] + q[b][0]) / 2.0, (q[a][1] + q[b][1]) / 2.0], chord));
                        }
                    }
                    // the corners may lie off the surface themselves (within the file's
                    // uncertainty): no new point can better that
                    let own = if err > chord { p3.iter().zip(&q).map(|(p, c)| chart.gap(*p, *c, 0.0)).fold(0.0, f64::max) } else { 0.0 };
                    if err <= chord + own {
                        // two points a long way round from each other can look close
                        let far = if stretched {
                            views.resize(cdt.pts.len(), None);
                            let n = [0, 1, 2].map(|k| *views[v[k]].get_or_insert_with(|| chart.view(q[k])));
                            // corners near each other with the bulk of the surface between them (a small
                            // hole in a ball): the middle of the flat triangle shows it
                            let m = chart.view(mid);
                            let away = |a: Option<Vec3>, b: Option<Vec3>| matches!((a, b), (Some(a), Some(b)) if dot3(a, b) < 0.0);
                            sides.iter().any(|&(a, b, o)| !cdt.constrained(t, o) && away(n[a], n[b])) || n.iter().any(|a| away(*a, m))
                        } else {
                            sides.iter().any(|&(a, b, o)| !cdt.constrained(t, o) && chart.turn(q[a], q[b]) > PI / 2.0)
                        };
                        // (a triangle smaller than the chord is good whatever its normals do: beside a
                        // point drawn together they turn within no distance at all)
                        let tiny = !wrapped && sides.iter().all(|&(a, b, _)| dist(p3[a], p3[b]) <= chord);
                        if far && !tiny {
                            err = f64::INFINITY;
                        }
                    }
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
                if added > int!(limit.most.mesh_fill) {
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
                // a side drawn together: a triangle on it has no width, its two long sides are one
                if chart.faces_up() && (0..3).any(|k| ids[k] == ids[(k + 1) % 3] && cdt.constrained(t, (k + 2) % 3)) {
                    continue;
                }
                // a triangle that folds onto itself (both sides of a cut meet): none in a
                // proper cut, refused rather than kept
                return bad!();
            }
            let (a, b, c) = (points[ids[0] as usize], points[ids[1] as usize], points[ids[2] as usize]);
            let n = cross3(sub3(b, a), sub3(c, a));
            let g: Vec3 = std::array::from_fn(|i| (a[i] + b[i] + c[i]) / 3.0);
            agree += if chart.faces_up() { side } else { side * dot3(n, chart.normal(g)) };
            out.push(ids);
        }
        if chart.faces_up() {
            drop_doubles(&mut out);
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
