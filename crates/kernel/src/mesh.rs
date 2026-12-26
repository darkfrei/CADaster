// watertight triangle mesh: edges are sampled once, faces share the samples

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::triangulate::triangulate;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub points: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    pub face_of: Vec<u32>,
    pub edges: Vec<Vec<u32>>,
}

impl Body {
    /// `chord` is the largest distance between a circle and its polygon
    pub fn mesh(&self, chord: f64) -> Mesh {
        let m = self.mesh_known(chord);
        // faces of a form that this mesher does not know leave the mesh open: the general one
        if !self.has_curved() && !self.has_screw() && !crate::clear::closed(&m) {
            return self.mesh_checked(chord).unwrap_or(m);
        }
        m
    }

    fn mesh_known(&self, chord: f64) -> Mesh {
        // spheres and tori: only the general mesher knows them (no triangles when it refuses)
        if self.has_curved() {
            return self.mesh_checked(chord).unwrap_or_default();
        }
        let mut m = Mesh { points: self.vertices.clone(), ..Mesh::default() };
        // every helix of the body is cut into the same number of pieces, so that the grids of
        // the screw faces fit together along their shared helices
        let steps = self.helix_steps(chord);
        let mut cuts = self.rim_cuts(chord, steps);
        // The circles of a round hole that are joined by a cone or a flat ring (the stations of
        // a bore) get the same number of pieces, from the same start angle: the polygons are
        // then nested copies of each other, the strips between them stay simple even where
        // they are narrower than the chord error, and the triangles keep their sense.
        let mut parent: Vec<usize> = (0..self.edges.len()).collect();
        fn root(p: &mut Vec<usize>, mut x: usize) -> usize {
            while p[x] != x {
                p[x] = p[p[x]];
                x = p[x];
            }
            x
        }
        let mut joined = false;
        for f in &self.faces {
            if !matches!(f.surface, Surface::Plane { .. } | Surface::Cone { .. } | Surface::Cylinder { .. }) || f.outer.len() != 1 || f.inner.len() != 1 || f.inner[0].len() != 1 {
                continue;
            }
            let (a, b) = (f.outer[0].0 .0 as usize, f.inner[0][0].0 .0 as usize);
            if let (Edge::Circle { center: c0, axis: x0, .. }, Edge::Circle { center: c1, axis: x1, .. }) = (&self.edges[a], &self.edges[b]) {
                // a ring has both circles in one plane about one centre; a cone, one axis
                let same_axis = (0..3).all(|i| (x0[i] - x1[i]).abs() < num!(angle.parallel.solids));
                let on_line = {
                    let dc = sub3(*c1, *c0);
                    let al = dot3(dc, *x0);
                    (0..3).all(|i| (dc[i] - al * x0[i]).abs() < num!(length.same_geometry.solids))
                };
                if same_axis && on_line {
                    let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
                    parent[ra] = rb;
                    joined = true;
                }
            }
        }
        if joined {
            let mut best: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
            for (k, e) in self.edges.iter().enumerate() {
                if let Edge::Circle { radius, .. } = e {
                    let r = root(&mut parent, k);
                    let n = circle_segments(*radius, chord);
                    let slot = best.entry(r).or_insert(0);
                    *slot = (*slot).max(n);
                }
            }
            for (k, e) in self.edges.iter().enumerate() {
                if matches!(e, Edge::Circle { .. }) {
                    let r = root(&mut parent, k);
                    if parent[k] != k || best.get(&r).is_some() {
                        cuts[k] = cuts[k].max(best[&r]);
                    }
                }
            }
        }
        for (k, e) in self.edges.iter().enumerate() {
            let poly = self.sample_edge(EdgeId(k as u32), e, chord, (steps, cuts[k]), &mut m.points);
            m.edges.push(poly);
        }
        for (i, f) in self.faces.iter().enumerate() {
            match &f.surface {
                Surface::Plane { normal, .. } => self.mesh_plane(f, *normal, &m.edges, &m.points, &mut m.triangles),
                Surface::Cylinder { .. } if self.mitred_part(f).is_some() => self.mesh_mitred(f, &m.edges, &m.points, &mut m.triangles),
                Surface::Cylinder { .. } if self.cylinder_part(f).is_some() => self.mesh_cylinder_part(f, &m.edges, &m.points, &mut m.triangles),
                Surface::Cylinder { origin, axis, .. } if self.drilled_wall(f, *axis) || (self.plain_cylinder(f) && !self.rims_aligned(f, *origin, *axis)) => {
                    self.mesh_wall(f, (*origin, *axis), &m.edges, &m.points, &mut m.triangles)
                }
                Surface::Cylinder { origin, axis, radius } if !self.plain_cylinder(f) => {
                    self.mesh_cyl_general(f, (*origin, *axis, *radius), &m.edges, &m.points, &mut m.triangles)
                }
                Surface::Cylinder { axis, .. } => self.mesh_cylinder(f, *axis, &m.edges, &mut m.triangles),
                // not reached: `mesh` hands such bodies to the general mesher
                Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spline(_) => {}
                Surface::Screw { .. } => self.mesh_screw(f, &m.edges, &mut m.points, &mut m.triangles),
                Surface::Cone { origin, axis, radius, half_angle } => {
                    self.mesh_cone(f, (*origin, *axis, *radius, *half_angle), &m.edges, &mut m.points, &mut m.triangles)
                }
            }
            m.face_of.resize(m.triangles.len(), i as u32);
        }
        m
    }

    pub(crate) fn sample_edge(&self, id: EdgeId, e: &Edge, chord: f64, cut: (usize, usize), points: &mut Vec<[f64; 3]>) -> Vec<u32> {
        let (steps, cuts) = cut;
        match e {
            Edge::Helix { from, to, angle, rise } => {
                let p0 = self.pos(*from);
                let mut ids = vec![from.0];
                for k in 1..steps {
                    ids.push(points.len() as u32);
                    points.push(crate::screw::helix_at(p0, *angle, *rise, k as f64 / steps as f64));
                }
                ids.push(to.0);
                ids
            }
            Edge::Line { from, to } => {
                // a rim of a screw face may be cut so that the twisted quads stay thin
                let (a, b) = (self.pos(*from), self.pos(*to));
                let mut ids = vec![from.0];
                for k in 1..cuts {
                    ids.push(points.len() as u32);
                    points.push(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k as f64 / cuts as f64));
                }
                ids.push(to.0);
                ids
            }
            Edge::Hyperbola { from, to, center, axis, refdir, a, b } => {
                let (t0, t1) = self.hyperbola_params(id);
                let w = cross3(*axis, *refdir);
                let at = |t: f64| -> [f64; 3] {
                    std::array::from_fn(|i| center[i] + a * t.cosh() * refdir[i] + b * t.sinh() * w[i])
                };
                // length of the arc (fine polyline) and the smallest radius of curvature b^2/a
                let len: f64 = (0..int!(samples.along.mesh_sample_edge)).map(|k| {
                    let (p, q) = (at(t0 + (t1 - t0) * k as f64 / 64.0), at(t0 + (t1 - t0) * (k + 1) as f64 / 64.0));
                    dot3(sub3(q, p), sub3(q, p)).sqrt()
                }).sum();
                let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.mesh_sample_edge) };
                let step = 2.0 * (2.0 * (b * b / a) * chord).sqrt();
                let n = ((len / step).ceil() as usize).clamp(2, 20_000);
                let mut ids = vec![from.0];
                for k in 1..n {
                    ids.push(points.len() as u32);
                    points.push(at(t0 + (t1 - t0) * k as f64 / n as f64));
                }
                ids.push(to.0);
                ids
            }
            Edge::Spline { from, to, curve, range, .. } => {
                let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.mesh_sample_edge) };
                let mut ts = curve.polyline(range[0], range[1], chord);
                if from == to && ts.len() < 4 {
                    ts = curve.steps(range[0], range[1], 4);
                }
                let mut ids = vec![from.0];
                for t in &ts[1..ts.len() - 1] {
                    ids.push(points.len() as u32);
                    points.push(curve.point(*t));
                }
                ids.push(to.0);
                ids
            }
            Edge::Parabola { from, to, apex, axis, refdir, focal } => {
                let (t0, t1) = self.parabola_params(id);
                let w = cross3(*axis, *refdir);
                let at = |t: f64| -> [f64; 3] { std::array::from_fn(|i| apex[i] + focal * t * t * refdir[i] + 2.0 * focal * t * w[i]) };
                // the smallest radius of curvature is 2 focal, at the apex
                let len: f64 = (0..int!(samples.along.mesh_sample_edge))
                    .map(|k| {
                        let (p, q) = (at(t0 + (t1 - t0) * k as f64 / 64.0), at(t0 + (t1 - t0) * (k + 1) as f64 / 64.0));
                        dot3(sub3(q, p), sub3(q, p)).sqrt()
                    })
                    .sum();
                let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.mesh_sample_edge) };
                let step = 2.0 * (2.0 * (2.0 * focal) * chord).sqrt();
                let n = ((len / step).ceil() as usize).max(cuts).clamp(2, 20_000);
                let mut ids = vec![from.0];
                for k in 1..n {
                    ids.push(points.len() as u32);
                    points.push(at(t0 + (t1 - t0) * k as f64 / n as f64));
                }
                ids.push(to.0);
                ids
            }
            Edge::Arc { from, to, center, axis, radius } => {
                let sweep = self.arc_sweep(id);
                let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.mesh_sample_edge) };
                let step = 2.0 * (1.0 - chord / radius).clamp(-1.0, 1.0).acos();
                let n = ((((sweep / step) - num!(mesh.segments.mesh_sample_edge)).ceil() as usize).max(cuts)).clamp(2, 200_000);
                let u = sub3(self.pos(*from), *center);
                let w = cross3(*axis, u);
                let mut ids = vec![from.0];
                for k in 1..n {
                    let (s, c) = (sweep * k as f64 / n as f64).sin_cos();
                    ids.push(points.len() as u32);
                    points.push(std::array::from_fn(|i| center[i] + u[i] * c + w[i] * s));
                }
                ids.push(to.0);
                ids
            }
            Edge::Ellipse { center, major, minor, vertex } => {
                // an affine image (scale <= 1) of the circle of the major radius: its chord
                // error is not larger than that circle's
                let a = dot3(*major, *major).sqrt();
                let n = circle_segments(a, chord).max(cuts);
                // the parameter of the vertex: 0 for the ellipses the kernel builds, anywhere
                // for one read from a file
                let d = sub3(self.pos(*vertex), *center);
                let tv = (dot3(d, *minor) / dot3(*minor, *minor)).atan2(dot3(d, *major) / dot3(*major, *major));
                let tv = if tv.abs() < num!(length.zero_edge.solids) { 0.0 } else { tv };
                let mut ids = vec![vertex.0];
                for k in 1..n {
                    let (s, c) = (tv + std::f64::consts::TAU * k as f64 / n as f64).sin_cos();
                    ids.push(points.len() as u32);
                    points.push(std::array::from_fn(|i| center[i] + major[i] * c + minor[i] * s));
                }
                ids.push(vertex.0);
                ids
            }
            Edge::EllipseArc { from, to, center, major, minor } => {
                // an affine image (scale <= 1) of the circle of the major radius: the chord
                // error of its pieces is not larger than that circle's
                let (t0, sweep) = self.ellipse_arc_range(id).unwrap_or((0.0, 1.0));
                let a = dot3(*major, *major).sqrt();
                let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.mesh_sample_edge) };
                let step = 2.0 * (1.0 - chord / a).clamp(-1.0, 1.0).acos();
                let n = ((((sweep / step) - num!(mesh.segments.mesh_sample_edge)).ceil() as usize).max(cuts)).clamp(2, 200_000);
                let mut ids = vec![from.0];
                for k in 1..n {
                    let (s, c) = (t0 + sweep * k as f64 / n as f64).sin_cos();
                    ids.push(points.len() as u32);
                    points.push(std::array::from_fn(|i| center[i] + major[i] * c + minor[i] * s));
                }
                ids.push(to.0);
                ids
            }
            Edge::Circle { center, axis, radius, vertex } => {
                let n = circle_segments(*radius, chord).max(cuts);
                let u = sub3(self.pos(*vertex), *center);
                let w = cross3(*axis, u);
                let mut ids = vec![vertex.0];
                for k in 1..n {
                    let t = std::f64::consts::TAU * k as f64 / n as f64;
                    let (s, c) = t.sin_cos();
                    ids.push(points.len() as u32);
                    points.push([
                        center[0] + u[0] * c + w[0] * s,
                        center[1] + u[1] * c + w[1] * s,
                        center[2] + u[2] * c + w[2] * s,
                    ]);
                }
                ids.push(vertex.0);
                ids
            }
        }
    }

    // the points of a loop in walking order, the closing point left out
    pub(crate) fn loop_points(&self, l: &Loop, edges: &[Vec<u32>]) -> Vec<u32> {
        let mut ids = Vec::new();
        for &(e, rev) in l {
            let poly = &edges[e.0 as usize];
            if rev {
                ids.extend(poly[1..].iter().rev());
            } else {
                ids.extend(&poly[..poly.len() - 1]);
            }
        }
        ids
    }

    fn mesh_plane(&self, f: &Face, n: Vec3, edges: &[Vec<u32>], points: &[[f64; 3]], tris: &mut Vec<[u32; 3]>) {
        let (u, v) = plane_basis(n);
        let mut ids: Vec<u32> = Vec::new();
        let mut local: Vec<[f64; 2]> = Vec::new();
        let mut starts = Vec::new();
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            starts.push(local.len());
            for id in self.loop_points(l, edges) {
                let p = points[id as usize];
                local.push([dot3(p, u), dot3(p, v)]);
                ids.push(id);
            }
        }
        for t in triangulate(&local, &starts) {
            tris.push([ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize]]);
        }
    }

    // a part of a cylinder: a strip between the sampled lower and upper arc; every triangle
    // is turned to face along the wanted normal
    fn mesh_cylinder_part(&self, f: &Face, edges: &[Vec<u32>], points: &[[f64; 3]], tris: &mut Vec<[u32; 3]>) {
        let Some((arc, _)) = self.cylinder_part(f) else { return };
        let mut arcs: Vec<(f64, EdgeId)> = f
            .outer
            .iter()
            .filter_map(|&(e, _)| match &self.edges[e.0 as usize] {
                Edge::Arc { center, .. } => Some((center[2], e)),
                _ => None,
            })
            .collect();
        arcs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let low = &edges[arcs[0].1 .0 as usize];
        let mut high = edges[arcs[1].1 .0 as usize].clone();
        // both arcs of a wall run the same way, but do not rely on it
        let (p, q) = (points[low[0] as usize], points[high[0] as usize]);
        if (p[0] - q[0]).abs() + (p[1] - q[1]).abs() > num!(length.same_point.model) {
            high.reverse();
        }
        let n = low.len().min(high.len()) - 1;
        for i in 0..n {
            for t in [[low[i], low[i + 1], high[i + 1]], [low[i], high[i + 1], high[i]]] {
                let (a, b, c) = (points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]);
                let nt = cross3(sub3(b, a), sub3(c, a));
                let g = [(a[0] + b[0] + c[0]) / 3.0 - arc.c[0], (a[1] + b[1] + c[1]) / 3.0 - arc.c[1], 0.0];
                let d = if f.outward { dot3(nt, g) } else { -dot3(nt, g) };
                tris.push(if d >= 0.0 { t } else { [t[0], t[2], t[1]] });
            }
        }
    }

    // a drilled wall: a strip between the two sampled rims (each runs once round the axis,
    // the samples of the two need not match), every triangle turned to face along the normal
    fn mesh_wall(&self, f: &Face, cyl: (Vec3, Vec3), edges: &[Vec<u32>], points: &[[f64; 3]], tris: &mut Vec<[u32; 3]>) {
        let (origin, axis) = cyl;
        let (u, v) = plane_basis(axis);
        let ang = |id: u32| {
            let r = sub3(points[id as usize], origin);
            dot3(r, v).atan2(dot3(r, u))
        };
        let tau = std::f64::consts::TAU;
        let pi = std::f64::consts::PI;
        let mut seqs: Vec<Vec<u32>> = Vec::new();
        for l in [Some(&f.outer), f.inner.first()].into_iter().flatten() {
            let mut ids = self.loop_points(l, edges);
            let n = ids.len();
            let turn: f64 = (0..n).map(|i| ((ang(ids[(i + 1) % n]) - ang(ids[i]) + pi).rem_euclid(tau)) - pi).sum();
            if turn < 0.0 {
                ids.reverse();
            }
            seqs.push(ids);
        }
        if seqs.len() != 2 {
            return;
        }
        let mut out = Vec::new();
        strip(&seqs[0], &seqs[1], &ang, &mut out);
        for t in out {
            let (a, b, c) = (points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]);
            let nt = cross3(sub3(b, a), sub3(c, a));
            let g: Vec3 = std::array::from_fn(|i| (a[i] + b[i] + c[i]) / 3.0 - origin[i]);
            let along = dot3(g, axis);
            let rad: Vec3 = std::array::from_fn(|i| g[i] - along * axis[i]);
            let want = if f.outward { dot3(nt, rad) } else { -dot3(nt, rad) };
            tris.push(if want >= 0.0 { t } else { [t[0], t[2], t[1]] });
        }
    }

    fn mesh_cylinder(&self, f: &Face, axis: Vec3, edges: &[Vec<u32>], tris: &mut Vec<[u32; 3]>) {
        let (Some(a), Some(b)) = (f.outer.first(), f.inner.first().and_then(|l| l.first())) else { return };
        let (ra, rb) = (&edges[a.0 .0 as usize], &edges[b.0 .0 as usize]);
        let height = |e: EdgeId| match &self.edges[e.0 as usize] {
            Edge::Circle { center, .. } => dot3(*center, axis),
            _ => 0.0,
        };
        let (low, high) = if height(a.0) < height(b.0) { (ra, rb) } else { (rb, ra) };
        // block 11: the circles of a mirrored body run clockwise about the cylinder axis
        let clockwise = matches!(&self.edges[a.0 .0 as usize], Edge::Circle { axis: ca, .. } if dot3(*ca, axis) < 0.0);
        let n = low.len().min(high.len()) - 1;
        for i in 0..n {
            let j = (i + 1) % n;
            let (b0, b1, t0, t1) = (low[i], low[j], high[i], high[j]);
            if f.outward != clockwise {
                tris.push([b0, b1, t1]);
                tris.push([b0, t1, t0]);
            } else {
                tris.push([b0, t1, b1]);
                tris.push([b0, t0, t1]);
            }
        }
    }
}

impl Body {
    // a cone face: a fan to the tip for one bound, a strip between two bounds that wind once
    // around the axis, else a planar triangulation of the view along the axis
    fn mesh_cone(
        &self,
        f: &Face,
        cone: (Vec3, Vec3, f64, f64),
        edges: &[Vec<u32>],
        points: &mut Vec<[f64; 3]>,
        tris: &mut Vec<[u32; 3]>,
    ) {
        let (origin, axis, radius, half) = cone;
        let (u, v) = plane_basis(axis);
        let loops: Vec<Vec<u32>> = std::iter::once(&f.outer).chain(f.inner.iter()).map(|l| self.loop_points(l, edges)).collect();
        let angle = |points: &[[f64; 3]], id: u32| {
            let r = sub3(points[id as usize], origin);
            dot3(r, v).atan2(dot3(r, u))
        };
        let mut out: Vec<[u32; 3]> = Vec::new();
        if loops.len() == 1 {
            let tip = crate::measure::cone_apex(origin, axis, radius, half);
            let t = points.len() as u32;
            points.push(tip);
            let l = &loops[0];
            for i in 0..l.len() {
                out.push([l[i], l[(i + 1) % l.len()], t]);
            }
        } else {
            let mut seqs: Vec<Vec<u32>> = Vec::new();
            for l in &loops {
                let th: Vec<f64> = l.iter().map(|&id| angle(points, id)).collect();
                let wrap = |d: f64| (d + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
                let diffs: Vec<f64> = (0..th.len()).map(|i| wrap(th[(i + 1) % th.len()] - th[i])).collect();
                if diffs.iter().all(|&d| d > 0.0) {
                    seqs.push(l.clone());
                } else if diffs.iter().all(|&d| d < 0.0) {
                    seqs.push(l.iter().rev().copied().collect());
                } else {
                    seqs.clear();
                    break;
                }
            }
            if seqs.len() == 2 {
                let ang = |id: u32| angle(points, id);
                strip(&seqs[0], &seqs[1], &ang, &mut out);
            } else {
                // planar fallback: project along the axis, largest loop is the outer one
                let mut local: Vec<[f64; 2]> = Vec::new();
                let mut ids: Vec<u32> = Vec::new();
                let mut starts = Vec::new();
                let proj = |id: u32| {
                    let r = sub3(points[id as usize], origin);
                    [dot3(r, u), dot3(r, v)]
                };
                let mut order: Vec<(f64, Vec<u32>)> = loops
                    .iter()
                    .map(|l| {
                        let q: Vec<[f64; 2]> = l.iter().map(|&i| proj(i)).collect();
                        (crate::geom::signed_area(&q), l.clone())
                    })
                    .collect();
                order.sort_by(|a, b| b.0.abs().partial_cmp(&a.0.abs()).unwrap());
                for (k, (area, l)) in order.iter().enumerate() {
                    let mut l = l.clone();
                    if (*area > 0.0) != (k == 0) {
                        l.reverse();
                    }
                    starts.push(local.len());
                    for id in l {
                        local.push(proj(id));
                        ids.push(id);
                    }
                }
                for t in triangulate(&local, &starts) {
                    out.push([ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize]]);
                }
            }
        }
        // turn every triangle so that it faces along the cone normal (away from the axis)
        let (sh, ch) = half.sin_cos();
        for t in out {
            let (a, b, c) = (points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]);
            let nt = cross3(sub3(b, a), sub3(c, a));
            let g: Vec3 = std::array::from_fn(|i| (a[i] + b[i] + c[i]) / 3.0 - origin[i]);
            let along = dot3(g, axis);
            let rad: Vec3 = std::array::from_fn(|i| g[i] - along * axis[i]);
            let rl = dot3(rad, rad).sqrt().max(num!(guard.division.mesh));
            let nd: Vec3 = std::array::from_fn(|i| ch * rad[i] / rl - sh * axis[i]);
            let want = if f.outward { dot3(nt, nd) } else { -dot3(nt, nd) };
            tris.push(if want >= 0.0 { t } else { [t[0], t[2], t[1]] });
        }
    }
}

// merge two closed sequences that both run counter-clockwise about the axis (angles
// increasing) into a strip of triangles
pub(crate) fn strip(a: &[u32], b: &[u32], ang: &dyn Fn(u32) -> f64, out: &mut Vec<[u32; 3]>) {
    let tau = std::f64::consts::TAU;
    let a0 = ang(a[0]);
    let ra: Vec<f64> = a.iter().map(|&i| (ang(i) - a0).rem_euclid(tau)).collect();
    let rb0: Vec<f64> = b.iter().map(|&i| (ang(i) - a0).rem_euclid(tau)).collect();
    let k0 = (0..b.len()).min_by(|&i, &j| rb0[i].partial_cmp(&rb0[j]).unwrap()).unwrap_or(0);
    let bs: Vec<u32> = (0..b.len()).map(|k| b[(k0 + k) % b.len()]).collect();
    let rb: Vec<f64> = (0..b.len()).map(|k| rb0[(k0 + k) % b.len()]).collect();
    let (n, m) = (a.len(), b.len());
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        let next_a = if i + 1 < n { ra[i + 1] } else { tau };
        let next_b = if j + 1 < m { rb[j + 1] } else { tau + rb[0] };
        let take_a = j >= m || (i < n && next_a <= next_b);
        let (ai, bj) = (a[i % n], bs[j % m]);
        if take_a {
            out.push([ai, bj, a[(i + 1) % n]]);
            i += 1;
        } else {
            out.push([ai, bj, bs[(j + 1) % m]]);
            j += 1;
        }
    }
}

fn circle_segments(radius: f64, chord: f64) -> usize {
    let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.mesh_sample_edge) };
    let ratio = (1.0 - chord / radius).clamp(-1.0, 1.0);
    let n = (std::f64::consts::PI / ratio.acos()).ceil();
    (n as usize).clamp(int!(mesh.segments.mesh_circle_segments), 200_000)
}

// two unit vectors u, v with u x v = n
pub(crate) fn plane_basis(n: Vec3) -> (Vec3, Vec3) {
    let helper = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let c = cross3(helper, n);
    let l = dot3(c, c).sqrt();
    let u = [c[0] / l, c[1] / l, c[2] / l];
    (u, cross3(n, u))
}
