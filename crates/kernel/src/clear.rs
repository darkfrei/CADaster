// is the room free? The older feature code looks for obstacles only among the faces and edges
// that the kernel's own builders make (flat faces square to Z, upright walls, drilled holes).
// Parts read from STEP files have others: sloped and round faces anywhere, arcs of ellipses,
// parabolas, splines. Here is what the features ask on such bodies.

use crate::arcs::{prim_gap, Prim};
use crate::fillet_chain::Around;
use crate::geom::*;
use crate::mesh::Mesh;
use crate::mesh_any::Fill;
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use std::collections::HashMap;

/// how far a sampled edge may lie off its curve in the plan view
#[allow(dead_code)] const SAG: f64 = crate::numbers::DEFAULT.mesh.chord.solids_sag;
/// chord of the mesh in which obstacles are looked for
#[allow(dead_code)] const CHORD: f64 = crate::numbers::DEFAULT.mesh.chord.solids_chord;

impl Body {
    /// nothing but flat faces square to Z or upright, upright cylinders, and lines, circles and
    /// arcs as edges: for such a body the flat faces alone tell where a column is free
    pub(crate) fn upright(&self) -> bool {
        self.faces.iter().all(|f| match &f.surface {
            Surface::Plane { normal, .. } => normal[2].abs() < num!(angle.parallel.solids) || (normal[2].abs() - 1.0).abs() < num!(angle.parallel.solids),
            Surface::Cylinder { axis, .. } => axis[0] == 0.0 && axis[1] == 0.0,
            _ => false,
        }) && self.edges.iter().all(|e| matches!(e, Edge::Line { .. } | Edge::Circle { .. } | Edge::Arc { .. }))
    }

    /// a mesh that can be trusted to show every face: the kernel's own mesher where its result is
    /// closed and has the volume of the body (always so for the kernel's own bodies), else the
    /// general one; refused when neither can
    pub(crate) fn sure_mesh(&self, chord: f64) -> Result<Mesh, Refusal> {
        let m = self.mesh(chord);
        if self.has_screw() {
            return if m.triangles.is_empty() { Err(Refusal::Unsupported) } else { Ok(m) };
        }
        let shown = {
            let mut f: Vec<bool> = vec![false; self.faces.len()];
            m.face_of.iter().for_each(|&k| f[k as usize] = true);
            f.iter().all(|x| *x)
        };
        if shown && closed(&m) {
            if let Ok(v) = self.volume_checked() {
                let r = self.area_checked().unwrap_or(f64::INFINITY);
                if (mesh_volume(&m) - v).abs() <= chord * r {
                    return Ok(m);
                }
            }
        }
        self.mesh_checked(chord)
    }

    /// does the edge need `plan_line` in the plan view (its chord or its vertex is not enough)
    pub(crate) fn bends_in_plan(&self, e: EdgeId) -> bool {
        match &self.edges[e.0 as usize] {
            // in an upright plane, opening along Z: seen from above it is its chord
            Edge::Hyperbola { refdir, .. } => refdir[0].abs() > num!(guard.direction.boolean) || refdir[1].abs() > num!(guard.direction.boolean),
            Edge::Parabola { .. } | Edge::Spline { .. } | Edge::Ellipse { .. } | Edge::EllipseArc { .. } => true,
            _ => false,
        }
    }

    /// a curved edge seen from above as a chain of points within `SAG` of it
    pub(crate) fn plan_line(&self, e: EdgeId) -> Vec<[f64; 2]> {
        let Some(c) = self.edge_curve(e) else { return Vec::new() };
        let at = |t: f64| {
            let p = (c.at)(t).0;
            [p[0], p[1]]
        };
        let mut out = vec![at(c.cuts[0])];
        for w in c.cuts.windows(2) {
            let mut todo = vec![(w[0], w[1], 0)];
            while let Some((a, b, depth)) = todo.pop() {
                let (pa, pb) = (at(a), at(b));
                let off = [0.25, 0.5, 0.75].iter().map(|k| seg_point_dist(pa, pb, at(a + (b - a) * k))).fold(0.0, f64::max);
                if (off <= num!(mesh.chord.solids_plan_line) * num!(mesh.chord.solids_sag) && depth >= 2) || depth >= int!(limit.most.solids_plan_line) {
                    out.push(pb);
                } else {
                    let m = 0.5 * (a + b);
                    todo.push((m, b, depth + 1));
                    todo.push((a, m, depth + 1));
                }
            }
        }
        out
    }

    /// the smallest value of `f` over the straight pieces of a curved edge seen from above, less
    /// what the pieces may be off
    pub(crate) fn plan_gap(&self, e: EdgeId, f: &dyn Fn([f64; 2], [f64; 2]) -> f64) -> f64 {
        let g = self.plan_line(e).windows(2).map(|w| f(w[0], w[1])).fold(f64::MAX, f64::min);
        (g - num!(mesh.chord.solids_sag)).max(0.0)
    }

    /// is the column over the outline, from the plane z0 (left out) to z1 (counted in), free of
    /// every face of the body? The face `skip` is not looked at. Round faces must stay clear by
    /// what their mesh may be off.
    pub(crate) fn column_free(&self, skip: usize, o: &Outline, z0: f64, z1: f64) -> Result<bool, Refusal> {
        let m = self.sure_mesh(num!(mesh.chord.solids_chord))?;
        let tris = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize]));
        Ok(self.misses_column(tris.zip(m.face_of.iter().copied()), skip, o, z0, z1))
    }

    /// `column_free`, with only the faces meshed that come near the box of the column: the others are farther from it than the
    /// margin of the test. (With a screw face, which is known to the older mesher alone, as there)
    pub(crate) fn column_free_near(&self, skip: usize, o: &Outline, z0: f64, z1: f64) -> Result<bool, Refusal> {
        if self.has_screw() {
            return self.column_free(skip, o, z0, z1);
        }
        let b = o.bbox();
        let column = ([b[0], b[1], z0.min(z1)], [b[2], b[3], z0.max(z1)]);
        let boxes = crate::boxes::face_boxes(self);
        let near: Vec<FaceId> = (0..boxes.len()).filter(|f| *f != skip && !crate::boxes::apart(&boxes[*f], &column, 3.0 * num!(mesh.chord.solids_chord))).map(|f| FaceId(f as u32)).collect();
        if near.is_empty() {
            return Ok(true);
        }
        let Ok(m) = self.mesh_part(num!(mesh.chord.solids_chord), &near) else { return self.column_free(skip, o, z0, z1) };
        let tris = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize]));
        Ok(self.misses_column(tris.zip(m.face_of.iter().copied()), skip, o, z0, z1))
    }

    // no triangle, each with its face, comes into the column
    fn misses_column(&self, tris: impl Iterator<Item = ([Vec3; 3], u32)>, skip: usize, o: &Outline, z0: f64, z1: f64) -> bool {
        let s = if z1 > z0 { 1.0 } else { -1.0 };
        // heights along the column: from just off the first plane to just past the last
        let (h0, h1) = (num!(length.margin.geom_tol), s * (z1 - z0) + num!(length.margin.geom_tol));
        let prims = o.prims();
        let b = o.bbox();
        for (t, fi) in tris {
            if fi as usize == skip {
                continue;
            }
            let margin = if matches!(self.faces[fi as usize].surface, Surface::Plane { .. }) { num!(length.margin.geom_tol) } else { 2.0 * num!(mesh.chord.solids_chord) };
            let p = t.map(|p| [p[0], p[1], s * (p[2] - z0)]);
            let off = (0..2).any(|i| p.iter().all(|q| q[i] < b[i] - margin) || p.iter().all(|q| q[i] > b[i + 2] + margin));
            if off || p.iter().all(|q| q[2] < h0) || p.iter().all(|q| q[2] > h1) {
                continue;
            }
            // the part of the triangle between the two heights
            let cut = clip(&clip(&p, |q| q[2] - h0), |q| h1 - q[2]);
            let flat: Vec<[f64; 2]> = cut.iter().map(|q| [q[0], q[1]]).collect();
            let n = flat.len();
            if n == 0 {
                continue;
            }
            let hit = flat.iter().any(|q| o.contains(*q))
                || point_in_poly(&flat, o.rep())
                || (0..n).any(|i| prims.iter().any(|q| prim_gap(&Prim::Seg(flat[i], flat[(i + 1) % n]), q) <= margin));
            if hit {
                return false;
            }
        }
        true
    }
}

// the part of a polygon where g >= 0
fn clip(p: &[Vec3], g: impl Fn(&Vec3) -> f64) -> Vec<Vec3> {
    let mut out = Vec::new();
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let (x, y) = (g(&a), g(&b));
        if x >= 0.0 {
            out.push(a);
        }
        if (x > 0.0 && y < 0.0) || (x < 0.0 && y > 0.0) {
            let k = x / (x - y);
            out.push(std::array::from_fn(|i| a[i] + k * (b[i] - a[i])));
        }
    }
    out
}

/// every directed edge of the mesh once, and its reverse once
pub(crate) fn closed(m: &Mesh) -> bool {
    let mut dir: HashMap<(u32, u32), u32> = HashMap::new();
    for t in &m.triangles {
        for k in 0..3 {
            *dir.entry((t[k], t[(k + 1) % 3])).or_default() += 1;
        }
    }
    !dir.is_empty() && dir.iter().all(|(&(a, b), &c)| c == 1 && dir.get(&(b, a)) == Some(&1))
}

/// Is the mesh of some faces alone (`Body::mesh_part`) closed but for its border? As `closed`, where the faces beyond the
/// border are given to walk their side of it: every edge that only one of these faces uses is used by one other face the
/// other way (that is `Body::check`), and the mesh of that face has the same pieces of the edge, each once, as an edge is
/// cut once for both its faces. So with `check` this says: the mesh of the whole body is closed as far as it has sides of
/// these faces, but for a side that such a face and one beyond the border both have inside (`Body::sharers` finds those).
/// For all faces of a body it is `closed`
pub(crate) fn closed_inside(b: &Body, m: &Mesh, faces: &[FaceId]) -> bool {
    let key = |a: u32, z: u32| u64::from(a) << 32 | u64::from(z);
    let mut sides: Vec<u64> = m.triangles.iter().flat_map(|t| [key(t[0], t[1]), key(t[1], t[2]), key(t[2], t[0])]).collect();
    if sides.is_empty() {
        return false;
    }
    let mut used = vec![0u8; b.edges.len()];
    for f in faces.iter().map(|f| &b.faces[f.0 as usize]) {
        std::iter::once(&f.outer).chain(f.inner.iter()).flatten().for_each(|&(e, back)| used[e.0 as usize] |= 1 << u8::from(back));
    }
    for (p, u) in m.edges.iter().zip(&used) {
        match u {
            // walked forward here, so backward beyond the border
            1 => sides.extend(p.windows(2).map(|w| key(w[1], w[0]))),
            2 => sides.extend(p.windows(2).map(|w| key(w[0], w[1]))),
            _ => {}
        }
    }
    sides.sort_unstable();
    let mut back: Vec<u64> = sides.iter().map(|s| s.rotate_left(32)).collect();
    back.sort_unstable();
    sides.windows(2).all(|w| w[0] != w[1]) && sides == back
}

/// The faces outside of `faces` that have both ends of a side which lies INSIDE a triangulated face of the part on their own
/// edges. Only such a face can have the same side inside, so that the two together use it twice each way; every other one
/// shares nothing with the part but the pieces of common edges. `m`: the mesh of the part
fn sharers(at: &Around, m: &Mesh, faces: &[FaceId]) -> Vec<FaceId> {
    let b = at.body;
    // the edge that a point of the mesh was made for (none: a vertex, or a point inside a face)
    let first = b.vertices.len();
    let mut on = vec![u32::MAX; m.points.len() - first];
    for (e, p) in m.edges.iter().enumerate().filter(|(_, p)| p.len() > 2) {
        p[1..p.len() - 1].iter().for_each(|i| on[*i as usize - first] = e as u32);
    }
    let edge_of = |i: u32| (i as usize).checked_sub(first).map(|k| on[k]);
    let users = |i: u32| -> Vec<FaceId> {
        match edge_of(i) {
            Some(e) => at.uses[e as usize].into_iter().flatten().collect(),
            None => at.at[i as usize].iter().flat_map(|e| at.uses[e.0 as usize]).flatten().collect(),
        }
    };
    // a piece of an edge: its two points follow each other on it
    let piece = |a: u32, z: u32| {
        let ends = |e: u32, i: u32, v: u32| { let p = &m.edges[e as usize]; (p[0] == v && p[1] == i) || (p[p.len() - 1] == v && p[p.len() - 2] == i) };
        match (edge_of(a), edge_of(z)) {
            (Some(e), Some(f)) => e == f && a.abs_diff(z) == 1,
            (Some(e), None) => ends(e, a, z),
            (None, Some(e)) => ends(e, z, a),
            (None, None) => at.at[a as usize].iter().any(|e| { let p = &m.edges[e.0 as usize]; p.len() == 2 && (p[0] == z || p[1] == z) }),
        }
    };
    let mut out: Vec<FaceId> = Vec::new();
    for t in &m.triangles {
        for (a, z) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            // (a side inside is walked both ways: once is enough)
            if a > z || edge_of(a) == Some(u32::MAX) || edge_of(z) == Some(u32::MAX) || piece(a, z) {
                continue;
            }
            let far = users(z);
            out.extend(users(a).into_iter().filter(|f| far.contains(f) && !faces.contains(f)));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Would the mesh of the whole body at this chord close, as far as these faces have a part in it? Asked of the faces that a
/// change made or altered, with the faces that could spoil it (`sharers`); the rest of the mesh is, triangle by triangle, that of the
/// body before. As there: where a face cannot be meshed (or, in a body with spline faces, the mesh does not close), a quarter of the chord
pub(crate) fn part_closes(at: &Around, faces: &[FaceId], chord: f64) -> bool {
    let b = at.body;
    let close = |c: f64, how: Fill| -> Option<bool> {
        let m = b.mesh_part_once(c, faces, how).ok()?;
        let more = sharers(at, &m, faces);
        if more.is_empty() {
            return Some(closed_inside(b, &m, faces));
        }
        let mut all = [faces, &more].concat();
        all.sort();
        Some(closed_inside(b, &b.mesh_part_once(c, &all, how).ok()?, &all))
    };
    // (from the outlines alone first: where that closes the filled faces do, see `Fill`)
    if close(chord, Fill::Outline) == Some(true) {
        return true;
    }
    let again = |c: Option<bool>| c.is_none() || (c == Some(false) && b.faces.iter().any(|f| matches!(f.surface, Surface::Spline(_))));
    let first = close(chord, Fill::Fine);
    if again(first) { close(chord / 4.0, Fill::Fine) == Some(true) } else { first == Some(true) }
}

/// The first versions mesh the whole body and refuse where any face, however far, cannot be meshed. In all the files we have it is only
/// ever a spline face with a long outline that cannot (one of some 300 bodies has such a face, for a chord under 1e-3): these are asked here, by their outlines
/// alone, so that a body that was refused still is. Patches with four edges or fewer in one loop are taken for good
pub(crate) fn splines_mesh(b: &Body, chord: f64) -> bool {
    let some: Vec<FaceId> = (0..b.faces.len()).filter(|i| { let f = &b.faces[*i]; matches!(f.surface, Surface::Spline(_)) && (f.outer.len() > 4 || !f.inner.is_empty()) }).map(|i| FaceId(i as u32)).collect();
    some.is_empty() || [chord, chord / 4.0].into_iter().any(|c| b.mesh_part_once(c, &some, Fill::Outline).is_ok())
}

/// `part_closes` for a mesh of the faces that is there; `mesh`: makes one of other faces
pub(crate) fn part_closed(at: &Around, m: &Mesh, faces: &[FaceId], mesh: &dyn Fn(&[FaceId]) -> Result<Mesh, Refusal>) -> bool {
    let more = sharers(at, m, faces);
    if more.is_empty() {
        return closed_inside(at.body, m, faces);
    }
    let mut all = [faces, &more].concat();
    all.sort();
    mesh(&all).is_ok_and(|m| closed_inside(at.body, &m, &all))
}

pub(crate) fn mesh_volume(m: &Mesh) -> f64 {
    let c = m.points.first().copied().unwrap_or([0.0; 3]);
    m.triangles
        .iter()
        .map(|t| {
            let [p, q, r] = t.map(|i| sub3(m.points[i as usize], c));
            dot3(p, cross3(q, r)) / 6.0
        })
        .sum()
}
