// is the room free? The older feature code looks for obstacles only among the faces and edges
// that the kernel's own builders make (flat faces square to Z, upright walls, drilled holes).
// Parts read from STEP files have others: sloped and round faces anywhere, arcs of ellipses,
// parabolas, splines. Here is what the features ask on such bodies.

use crate::arcs::{prim_gap, Prim};
use crate::geom::*;
use crate::mesh::Mesh;
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use std::collections::HashMap;

/// how far a sampled edge may lie off its curve in the plan view
const SAG: f64 = 1e-4;
/// chord of the mesh in which obstacles are looked for
const CHORD: f64 = 0.01;

impl Body {
    /// nothing but flat faces square to Z or upright, upright cylinders, and lines, circles and
    /// arcs as edges: for such a body the flat faces alone tell where a column is free
    pub(crate) fn upright(&self) -> bool {
        self.faces.iter().all(|f| match &f.surface {
            Surface::Plane { normal, .. } => normal[2].abs() < 1e-12 || (normal[2].abs() - 1.0).abs() < 1e-12,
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
            Edge::Hyperbola { refdir, .. } => refdir[0].abs() > 1e-9 || refdir[1].abs() > 1e-9,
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
                if (off <= 0.5 * SAG && depth >= 2) || depth >= 14 {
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
        (g - SAG).max(0.0)
    }

    /// is the column over the outline, from the plane z0 (left out) to z1 (counted in), free of
    /// every face of the body? The face `skip` is not looked at. Round faces must stay clear by
    /// what their mesh may be off.
    pub(crate) fn column_free(&self, skip: usize, o: &Outline, z0: f64, z1: f64) -> Result<bool, Refusal> {
        let m = self.sure_mesh(CHORD)?;
        let s = if z1 > z0 { 1.0 } else { -1.0 };
        // heights along the column: from just off the first plane to just past the last
        let (h0, h1) = (TOL, s * (z1 - z0) + TOL);
        let prims = o.prims();
        let b = o.bbox();
        for (t, &fi) in m.triangles.iter().zip(&m.face_of) {
            if fi as usize == skip {
                continue;
            }
            let margin = if matches!(self.faces[fi as usize].surface, Surface::Plane { .. }) { TOL } else { 2.0 * CHORD };
            let p = t.map(|i| m.points[i as usize]).map(|p| [p[0], p[1], s * (p[2] - z0)]);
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
                return Ok(false);
            }
        }
        Ok(true)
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
