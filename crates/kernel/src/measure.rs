// exact volume and area, and the closed-model check

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;
use std::f64::consts::PI;

/// the tip of a cone
pub(crate) fn cone_apex(origin: Vec3, axis: Vec3, radius: f64, half_angle: f64) -> Vec3 {
    let s = -radius / half_angle.tan();
    [origin[0] + s * axis[0], origin[1] + s * axis[1], origin[2] + s * axis[2]]
}

impl Body {
    /// signed volume by the divergence theorem, exact for planes and cylinders
    pub fn volume(&self) -> f64 {
        self.faces.iter().map(|f| self.face_volume(f)).sum()
    }

    pub fn area(&self) -> f64 {
        self.faces.iter().map(|f| self.face_area(f)).sum()
    }

    pub(crate) fn face_volume(&self, f: &Face) -> f64 {
        match &f.surface {
            Surface::Plane { origin, normal } => dot3(*origin, *normal) * self.plane_area(f, *normal) / 3.0,
            // a tray cylinder part cut by two mitre planes (block 10)
            Surface::Cylinder { .. } if self.mitred_part(f).is_some() => {
                let sign = if f.outward { 1.0 } else { -1.0 };
                sign * self.mitred_terms(f).map_or(f64::NAN, |t| t.0) / 3.0
            }
            // a part of a cylinder: p . n = +-(c . u + r) with u the radial direction
            Surface::Cylinder { radius, .. } if self.cylinder_part(f).is_some() => {
                let (a, len) = self.cylinder_part(f).unwrap_or((crate::arcs::Arc2::full([0.0; 2], 1.0), 0.0));
                let t1 = a.th0 + a.dth;
                let sign = if f.outward { 1.0 } else { -1.0 };
                let swing = a.c[0] * (t1.sin() - a.th0.sin()) - a.c[1] * (t1.cos() - a.th0.cos());
                sign * len * radius * (radius * a.dth + swing) / 3.0
            }
            // a drilled wall: bounded by two closed curves in planes of any direction
            Surface::Cylinder { origin, axis, radius } if self.drilled_wall(f, *axis) => {
                let sign = if f.outward { 1.0 } else { -1.0 };
                sign * self.wall_terms(f, *origin, *axis, *radius).map_or(f64::NAN, |t| t.0) / 3.0
            }
            // block 11: any other cylinder face (a groove, a half tunnel, a band cut by planes)
            Surface::Cylinder { origin, axis, radius } if !self.plain_cylinder(f) => {
                // a face the older arms do not know: the checked measure, else NaN (never 0)
                match self.cyl_general(f, *origin, *axis, *radius) {
                    Some(t) => t.0,
                    None => self.face_terms_checked(f).map_or(f64::NAN, |t| t.0 / 3.0),
                }
            }
            Surface::Cylinder { axis, radius, .. } => {
                let sign = if f.outward { 1.0 } else { -1.0 };
                sign * 2.0 / 3.0 * PI * radius * radius * self.cylinder_length(f, *axis)
            }
            // every generator passes through the apex, so (p - apex) . n = 0 on the cone and
            // the integral of p . n is apex . (vector area); the vector area of a face
            // depends only on its boundary
            Surface::Cone { origin, axis, radius, half_angle } => {
                let apex = cone_apex(*origin, *axis, *radius, *half_angle);
                dot3(apex, self.face_vector_area(f)) / 3.0
            }
            // stage 6: only the checked measure knows them
            Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spline(_) => self.face_flux_checked(f).map_or(f64::NAN, |t| t / 3.0),
            // the flux of the position through the surface (the integral is smooth and
            // taken with Gauss-Legendre panels, exact to rounding)
            Surface::Screw { gen, angle, rise } => {
                let sign = if f.outward { 1.0 } else { -1.0 };
                sign * self.screw_part(f).map_or_else(|| crate::screw::screw_flux(gen, *angle, *rise), |t| t.0) / 3.0
            }
        }
    }

    fn face_area(&self, f: &Face) -> f64 {
        match &f.surface {
            Surface::Plane { normal, .. } => self.plane_area(f, *normal),
            Surface::Cylinder { .. } if self.mitred_part(f).is_some() => self.mitred_terms(f).map_or(f64::NAN, |t| t.1),
            Surface::Cylinder { radius, .. } if self.cylinder_part(f).is_some() => {
                let (a, len) = self.cylinder_part(f).unwrap_or((crate::arcs::Arc2::full([0.0; 2], 1.0), 0.0));
                radius * a.dth * len
            }
            Surface::Cylinder { origin, axis, radius } if self.drilled_wall(f, *axis) => {
                self.wall_terms(f, *origin, *axis, *radius).map_or(f64::NAN, |t| t.1)
            }
            Surface::Cylinder { origin, axis, radius } if !self.plain_cylinder(f) => {
                match self.cyl_general(f, *origin, *axis, *radius) {
                    Some(t) => t.1,
                    None => self.face_terms_checked(f).map_or(f64::NAN, |t| t.1),
                }
            }
            Surface::Cylinder { axis, radius, .. } => 2.0 * PI * radius * self.cylinder_length(f, *axis),
            // the normal has the constant component -sin(half_angle) along the axis, so the
            // area is the axis component of the vector area over that
            Surface::Cone { axis, half_angle, .. } => dot3(self.face_vector_area(f), *axis).abs() / half_angle.sin(),
            Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spline(_) => self.face_terms_checked(f).map_or(f64::NAN, |t| t.1),
            // the area element does not depend on the turn: one integral along the generator
            Surface::Screw { gen, angle, rise } => self.screw_part(f).map_or_else(|| crate::screw::screw_area(gen, *angle, *rise), |t| t.1),
        }
    }

    fn plane_area(&self, f: &Face, n: Vec3) -> f64 {
        let mut a = self.loop_area(&f.outer, n);
        for l in &f.inner {
            a += self.loop_area(l, n);
        }
        a
    }

    // area enclosed by a loop, positive when it runs counter-clockwise about n
    fn loop_area(&self, l: &Loop, n: Vec3) -> f64 {
        dot3(self.loop_vector_area(l), n)
    }

    // vector area 1/2 closed integral of p x dp of a loop; for a planar loop it is n * area,
    // and it does not depend on the origin
    pub(crate) fn loop_vector_area(&self, l: &Loop) -> Vec3 {
        let Some(&(e0, r0)) = l.first() else { return [0.0; 3] };
        let p0 = self.pos(self.edge_ends(e0, r0).0);
        let mut acc = [0.0; 3];
        for &(e, r) in l {
            let c = self.edge_cross(e, r, p0);
            acc = [acc[0] + c[0], acc[1] + c[1], acc[2] + c[2]];
        }
        [0.5 * acc[0], 0.5 * acc[1], 0.5 * acc[2]]
    }

    // vector area of a face: all its loops, oriented with the material on the left
    pub(crate) fn face_vector_area(&self, f: &Face) -> Vec3 {
        let mut acc = [0.0; 3];
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            let v = self.loop_vector_area(l);
            acc = [acc[0] + v[0], acc[1] + v[1], acc[2] + v[2]];
        }
        acc
    }

    // integral of (p - p0) x dp along an edge walked forward or reversed
    fn edge_cross(&self, e: EdgeId, rev: bool, p0: Vec3) -> Vec3 {
        let sign = if rev { -1.0 } else { 1.0 };
        let v = match &self.edges[e.0 as usize] {
            Edge::Line { from, to } => cross3(sub3(self.pos(*from), p0), sub3(self.pos(*to), p0)),
            Edge::Circle { axis, radius, .. } => {
                let k = 2.0 * PI * radius * radius;
                [axis[0] * k, axis[1] * k, axis[2] * k]
            }
            // integral of (p - p0) x dp: (C - p0) x (q1 - q0) + r^2 sweep axis, q0 q1 the arc ends
            Edge::Arc { from, to, center, axis, radius } => {
                let sweep = self.arc_sweep(e);
                let (q0, q1) = (self.pos(*from), self.pos(*to));
                let c = cross3(sub3(*center, p0), sub3(q1, q0));
                std::array::from_fn(|i| c[i] + radius * radius * sweep * axis[i])
            }
            // closed: the integral is twice the vector area pi major x minor, whatever p0 is
            Edge::Ellipse { major, minor, .. } => {
                let c = cross3(*major, *minor);
                std::array::from_fn(|i| 2.0 * PI * c[i])
            }
            // (C - p0) x (q1 - q0) + (major x minor) sweep, q0 q1 the ends of the arc
            Edge::EllipseArc { from, to, center, major, minor } => {
                let sweep = self.ellipse_arc_range(e).map_or(f64::NAN, |r| r.1);
                let c = cross3(sub3(*center, p0), sub3(self.pos(*to), self.pos(*from)));
                let mm = cross3(*major, *minor);
                std::array::from_fn(|i| c[i] + sweep * mm[i])
            }
            Edge::Helix { from, angle, rise, .. } => crate::screw::helix_cross(self.pos(*from), *angle, *rise, p0),
            Edge::Spline { .. } => self.spline_cross(e, p0).0,
            // p = A + f t^2 X + 2 f t Y: (p - p0) x dp = (A - p0) x dp - 2 f^2 t^2 (X x Y) dt
            Edge::Parabola { apex, axis, refdir, focal, .. } => {
                let (t0, t1) = self.parabola_params(e);
                let w = cross3(*axis, *refdir);
                let f = *focal;
                let dp: Vec3 = std::array::from_fn(|i| f * (t1 * t1 - t0 * t0) * refdir[i] + 2.0 * f * (t1 - t0) * w[i]);
                let cx = cross3(sub3(*apex, p0), dp);
                let k = -2.0 * f * f * (t1 * t1 * t1 - t0 * t0 * t0) / 3.0;
                std::array::from_fn(|i| cx[i] + k * axis[i])
            }
            Edge::Hyperbola { center, axis, refdir, a, b, .. } => {
                let (t0, t1) = self.hyperbola_params(e);
                let w = cross3(*axis, *refdir);
                // p = C + a cosh t U + b sinh t V, p x p' = C x p' + a b (U x V)
                let dp: Vec3 = std::array::from_fn(|i| a * (t1.cosh() - t0.cosh()) * refdir[i] + b * (t1.sinh() - t0.sinh()) * w[i]);
                let cx = cross3(sub3(*center, p0), dp);
                std::array::from_fn(|i| cx[i] + a * b * (t1 - t0) * axis[i])
            }
        };
        [sign * v[0], sign * v[1], sign * v[2]]
    }

    /// parameters of the two end vertices of a parabola edge
    pub(crate) fn parabola_params(&self, e: EdgeId) -> (f64, f64) {
        let Edge::Parabola { from, to, apex, axis, refdir, focal } = &self.edges[e.0 as usize] else { return (0.0, 0.0) };
        let w = cross3(*axis, *refdir);
        let t = |q: VertexId| dot3(sub3(self.pos(q), *apex), w) / (2.0 * focal);
        (t(*from), t(*to))
    }

    /// parameters of the two end vertices of a hyperbola edge
    pub(crate) fn hyperbola_params(&self, e: EdgeId) -> (f64, f64) {
        let Edge::Hyperbola { from, to, center, axis, refdir, b, .. } = &self.edges[e.0 as usize] else { return (0.0, 0.0) };
        let v = cross3(*axis, *refdir);
        let t = |q: VertexId| (dot3(sub3(self.pos(q), *center), v) / b).asinh();
        (t(*from), t(*to))
    }

    /// a cylinder face that is a part of the cylinder (its loop holds two arc edges): the arc
    /// of one of them and the distance between the two arcs
    pub(crate) fn cylinder_part(&self, f: &Face) -> Option<(crate::arcs::Arc2, f64)> {
        // the older formulas read arcs from above: upright cylinder, four edges, horizontal arcs
        let upright = matches!(&f.surface, Surface::Cylinder { axis, .. } if axis[0] == 0.0 && axis[1] == 0.0)
            && f.outer.len() == 4
            && f.inner.is_empty()
            && f.outer.iter().all(|&(e, _)| match &self.edges[e.0 as usize] {
                Edge::Arc { axis, .. } => axis[0] == 0.0 && axis[1] == 0.0,
                Edge::Line { .. } => true,
                _ => false,
            });
        if !upright {
            return None;
        }
        let arcs: Vec<(EdgeId, f64)> = f
            .outer
            .iter()
            .filter_map(|&(e, _)| match &self.edges[e.0 as usize] {
                Edge::Arc { center, .. } => Some((e, center[2])),
                _ => None,
            })
            .collect();
        if arcs.len() != 2 {
            return None;
        }
        self.arc_of(arcs[0].0).map(|a| (a, (arcs[0].1 - arcs[1].1).abs()))
    }

    // the plane (unit normal, centre) of a closed Circle or Ellipse edge
    pub(crate) fn rim_plane(&self, e: EdgeId) -> Option<(Vec3, Vec3)> {
        let unit = |v: Vec3| {
            let l = dot3(v, v).sqrt();
            [v[0] / l, v[1] / l, v[2] / l]
        };
        match &self.edges[e.0 as usize] {
            Edge::Circle { center, axis, .. } => Some((unit(*axis), *center)),
            Edge::Ellipse { center, major, minor, .. } => Some((unit(cross3(*major, *minor)), *center)),
            _ => None,
        }
    }

    // a cylinder face with one closed Circle or Ellipse edge on each side that is not the
    // plain vertical wall of the older functions
    pub(crate) fn drilled_wall(&self, f: &Face, axis: Vec3) -> bool {
        let rim = |l: &Loop| if let [(e, _)] = l.as_slice() { Some(*e) } else { None };
        let (Some(a), [l]) = (rim(&f.outer), f.inner.as_slice()) else { return false };
        let Some(b) = rim(l) else { return false };
        if self.rim_plane(a).is_none() || self.rim_plane(b).is_none() {
            return false;
        }
        let ellipse = |e: EdgeId| matches!(self.edges[e.0 as usize], Edge::Ellipse { .. });
        ellipse(a) || ellipse(b) || axis != [0.0, 0.0, 1.0]
    }

    // flux of the position through a drilled wall and its area. A point of the wall is
    // o + t d + r u(phi); the rim in the plane (n, c) is at t = (n.(c - o) - r n.u) / (n.d), so
    // between the rims the length t1 - t0 is da + db.u, and the flux of p through the wall is
    // r int (o.u + r)(da + db.u) dphi = r (2 pi r da + pi o_perp.db); the area is 2 pi r da.
    pub(crate) fn wall_terms(&self, f: &Face, o: Vec3, d: Vec3, r: f64) -> Option<(f64, f64)> {
        let ea = f.outer.first()?.0;
        let eb = f.inner.first()?.first()?.0;
        let terms = |e: EdgeId| -> Option<(f64, Vec3)> {
            let (n, c) = self.rim_plane(e)?;
            let nd = dot3(n, d);
            let perp: Vec3 = std::array::from_fn(|i| n[i] - nd * d[i]);
            Some((dot3(n, sub3(c, o)) / nd, std::array::from_fn(|i| -r * perp[i] / nd)))
        };
        let ((a1, b1), (a0, b0)) = (terms(ea)?, terms(eb)?);
        let da = a1 - a0;
        let db: Vec3 = std::array::from_fn(|i| b1[i] - b0[i]);
        let od = dot3(o, d);
        let o_perp: Vec3 = std::array::from_fn(|i| o[i] - od * d[i]);
        Some((r * (2.0 * PI * r * da + PI * dot3(o_perp, db)), 2.0 * PI * r * da.abs()))
    }

    // distance between the two circle edges of a cylinder face along its axis
    fn cylinder_length(&self, f: &Face, axis: Vec3) -> f64 {
        let center = |l: &Loop| match l.first().map(|x| &self.edges[x.0 .0 as usize]) {
            Some(Edge::Circle { center, .. }) => Some(*center),
            _ => None,
        };
        match (center(&f.outer), f.inner.first().and_then(center)) {
            (Some(a), Some(b)) => dot3(sub3(a, b), axis).abs(),
            _ => 0.0,
        }
    }

    /// every edge used exactly twice (once each way), loops closed, euler characteristic sane
    pub fn check(&self) -> Result<(), Refusal> {
        let mut uses = vec![[0u32; 2]; self.edges.len()];
        let mut chi = self.vertices.len() as i64 - self.edges.len() as i64;
        for f in &self.faces {
            let all = std::iter::once(&f.outer).chain(f.inner.iter());
            let mut count = 0usize;
            for l in all {
                self.check_loop(l, &mut uses)?;
                count += 1;
            }
            chi += 2 - count as i64;
        }
        if uses.iter().any(|u| u[0] != 1 || u[1] != 1) {
            return Err(Refusal::BrokenModel);
        }
        if self.faces.is_empty() || chi > 2 * self.shell_count() as i64 || chi % 2 != 0 {
            return Err(Refusal::BrokenModel);
        }
        Ok(())
    }

    /// `check` for bodies with many faces: the same question and the same answer, the shells counted with lists in place of
    /// hash maps
    pub fn check_quick(&self) -> Result<(), Refusal> {
        let (mut uses, mut faces) = (vec![[0u32; 2]; self.edges.len()], vec![[u32::MAX; 2]; self.edges.len()]);
        let mut chi = self.vertices.len() as i64 - self.edges.len() as i64;
        for (i, f) in self.faces.iter().enumerate() {
            for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
                self.check_loop(l, &mut uses)?;
                l.iter().for_each(|&(e, r)| faces[e.0 as usize][usize::from(r)] = i as u32);
            }
            chi += 1 - f.inner.len() as i64;
        }
        if uses.iter().any(|u| *u != [1, 1]) || self.faces.is_empty() || chi % 2 != 0 {
            return Err(Refusal::BrokenModel);
        }
        // shells: faces joined over their edges
        let mut parent: Vec<u32> = (0..self.faces.len() as u32).collect();
        let root = |p: &mut Vec<u32>, mut x: u32| {
            while p[x as usize] != x {
                p[x as usize] = p[p[x as usize] as usize];
                x = p[x as usize];
            }
            x
        };
        let mut shells = self.faces.len() as i64;
        for [f, g] in faces {
            let (a, b) = (root(&mut parent, f), root(&mut parent, g));
            if a != b {
                parent[a as usize] = b;
                shells -= 1;
            }
        }
        if chi > 2 * shells {
            return Err(Refusal::BrokenModel);
        }
        Ok(())
    }

    fn check_loop(&self, l: &Loop, uses: &mut [[u32; 2]]) -> Result<(), Refusal> {
        if l.is_empty() {
            return Err(Refusal::BrokenModel);
        }
        for &(e, _) in l {
            if e.0 as usize >= self.edges.len() {
                return Err(Refusal::BrokenModel);
            }
        }
        for (k, &(e, r)) in l.iter().enumerate() {
            let (_, end) = self.edge_ends(e, r);
            let (e2, r2) = l[(k + 1) % l.len()];
            if self.edge_ends(e2, r2).0 != end {
                return Err(Refusal::BrokenModel);
            }
            uses[e.0 as usize][r as usize] += 1;
        }
        Ok(())
    }
}

impl Body {
    /// the area of one face (mm^2) by the measure of its kind, as `area` adds them up; None: there is no such face,
    /// or its form is not known to the measure
    pub fn area_of_face(&self, face: usize) -> Option<f64> {
        self.faces.get(face).map(|f| self.face_area(f).abs()).filter(|a| a.is_finite())
    }
}
