// round chamfer: a cone cuts away everything of the body outside it, at a flat face

use crate::geom::*;
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::region::flat_of;
use std::f64::consts::FRAC_PI_2;

// a vertex of the outer loop of the chamfered face and how far the cone cuts it down
struct Corner {
    vertex: VertexId,
    depth: f64,
}

impl Body {
    /// removes everything outside a cone, see the specification. Returns the cone face.
    pub fn round_chamfer(&mut self, face: FaceId, center: [f64; 2], diameter: f64, angle_deg: f64) -> Result<FaceId, Refusal> {
        let fi = face.0 as usize;
        let f = self.faces.get(fi).ok_or(Refusal::NoSuchFace)?;
        if self.has_screw() || self.face_has_ellipse(f) {
            return Err(Refusal::Unsupported);
        }
        if !(center[0].is_finite() && center[1].is_finite() && diameter.is_finite() && angle_deg.is_finite()) {
            return Err(Refusal::NotFinite);
        }
        if diameter <= 0.0 || angle_deg <= 0.0 || angle_deg >= 90.0 {
            return Err(Refusal::NotPositive);
        }
        let (z0, s) = flat_of(f).ok_or(Refusal::Unsupported)?;
        let r0 = diameter / 2.0;
        self.check_chamfer_circle(f, center, r0)?;
        // depth of the cone below the face at distance rho from the axis: (rho - r0) * tan_a
        let tan_a = angle_deg.to_radians().tan();
        let outer = f.outer.clone();
        let polygon = match outer.as_slice() {
            [(e, _)] if matches!(self.edges[e.0 as usize], Edge::Circle { .. }) => false,
            _ => true,
        };
        let plan = if polygon { self.plan_polygon(&outer, center, r0, tan_a, z0, s)? } else { self.plan_shaft(&outer, center, r0, tan_a, z0, s)? };
        self.check_zone_free(fi, &outer, center, r0, tan_a, z0, s, &plan)?;
        // from here on nothing refuses
        let r_c = s < 0.0;
        for c in &plan {
            self.vertices[c.vertex.0 as usize][2] = z0 - s * c.depth;
        }
        if polygon {
            for &(e, _) in &outer {
                self.make_hyperbola(e, center, r0, tan_a, z0, s);
            }
        } else if let Edge::Circle { center: ec, .. } = &mut self.edges[outer[0].0 .0 as usize] {
            ec[2] = z0 - s * plan[0].depth;
        }
        let seam = self.push_vertex([center[0] + r0, center[1], z0]);
        let circle = self.push_edge(Edge::Circle { center: [center[0], center[1], z0], axis: [0.0, 0.0, 1.0], radius: r0, vertex: seam });
        self.faces[fi].outer = vec![(circle, r_c)];
        let surface = Surface::Cone { origin: [center[0], center[1], z0], axis: [0.0, 0.0, -s], radius: r0, half_angle: FRAC_PI_2 - angle_deg.to_radians() };
        let cone = Face { surface, outward: true, outer, inner: vec![vec![(circle, !r_c)]] };
        Ok(self.push_face(cone))
    }

    // the circle must lie strictly inside the outer loop and strictly around every inner loop
    fn check_chamfer_circle(&self, f: &Face, c: [f64; 2], r: f64) -> Result<(), Refusal> {
        let o = Outline::Circle { center: c, radius: r };
        let rep = o.rep();
        let mut bad = false;
        for (k, l) in std::iter::once(&f.outer).chain(f.inner.iter()).enumerate() {
            if self.outline_loop_gap(l, &o) <= num!(length.contact.geom_tol) {
                return Err(Refusal::TooCloseToEdge);
            }
            if k == 0 {
                bad |= !self.loop_contains(l, rep);
            } else {
                bad |= !self.loop_start(l).map_or(false, |p| o.contains(p));
            }
        }
        if bad {
            return Err(Refusal::NotInsideFace);
        }
        Ok(())
    }

    // the face on the other side of the directed use (e, rev), not counting face `skip`
    fn neighbour(&self, e: EdgeId, rev: bool, skip: usize) -> Option<usize> {
        (0..self.faces.len()).filter(|&i| i != skip).find(|&i| {
            let f = &self.faces[i];
            std::iter::once(&f.outer).chain(f.inner.iter()).any(|l| l.contains(&(e, !rev)))
        })
    }

    fn edge_count_at(&self, v: VertexId) -> usize {
        (0..self.edges.len()).filter(|&i| {
            let (a, b) = self.edge_ends(EdgeId(i as u32), false);
            a == v || b == v
        }).count()
    }

    // case 2: the outer loop is a circle on the axis, the wall below a cylinder
    fn plan_shaft(&self, outer: &Loop, c: [f64; 2], r0: f64, tan_a: f64, z0: f64, s: f64) -> Result<Vec<Corner>, Refusal> {
        let (e, rev) = outer[0];
        let Edge::Circle { center, axis, radius, vertex } = &self.edges[e.0 as usize] else { return Err(Refusal::Unsupported) };
        if dist([center[0], center[1]], c) > num!(length.same_geometry.geom_tol) || axis[0].abs() > num!(angle.parallel.solids) || axis[1].abs() > num!(angle.parallel.solids) {
            return Err(Refusal::Unsupported);
        }
        let w = self.neighbour(e, rev, usize::MAX).ok_or(Refusal::Unsupported)?;
        let wf = &self.faces[w];
        let other = match &wf.surface {
            Surface::Cylinder { radius: cr, .. } if wf.outward && (cr - radius).abs() <= num!(length.same_geometry.geom_tol) => {
                // the other circle of the cylinder
                std::iter::once(&wf.outer).chain(wf.inner.iter()).flat_map(|l| l.iter()).find(|&&(x, _)| x != e).map(|&(x, _)| x)
            }
            _ => None,
        };
        let Some(Edge::Circle { center: oc, .. }) = other.map(|x| &self.edges[x.0 as usize]) else { return Err(Refusal::Unsupported) };
        let length = s * (z0 - oc[2]);
        if length <= num!(length.zero_edge.geom_tol) {
            return Err(Refusal::Unsupported);
        }
        let depth = (radius - r0) * tan_a;
        if depth >= length - num!(length.lies_on.geom_tol) {
            return Err(Refusal::TooDeep);
        }
        Ok(vec![Corner { vertex: *vertex, depth }])
    }

    // case 1: the outer loop is a closed chain of horizontal lines, each with a vertical
    // wall plane below it that ends in two vertical edges
    fn plan_polygon(&self, outer: &Loop, c: [f64; 2], r0: f64, tan_a: f64, z0: f64, s: f64) -> Result<Vec<Corner>, Refusal> {
        let mut corners = Vec::new();
        let mut room = Vec::new();
        for &(e, rev) in outer {
            let Edge::Line { from, to } = &self.edges[e.0 as usize] else { return Err(Refusal::Unsupported) };
            let (pa, pb) = (self.pos(*from), self.pos(*to));
            if (pa[2] - z0).abs() > num!(length.lies_on.geom_tol) || (pb[2] - z0).abs() > num!(length.lies_on.geom_tol) {
                return Err(Refusal::Unsupported);
            }
            if segment_line_dist(self.xy(*from), self.xy(*to), c) <= num!(length.lies_on.geom_tol) {
                return Err(Refusal::Unsupported);
            }
            let w = self.neighbour(e, rev, usize::MAX).ok_or(Refusal::Unsupported)?;
            let wf = &self.faces[w];
            match &wf.surface {
                Surface::Plane { normal, .. } if normal[2].abs() <= num!(angle.square.round) => {}
                _ => return Err(Refusal::Unsupported),
            }
            if wf.outer.len() != 4 || !wf.inner.is_empty() {
                return Err(Refusal::Unsupported);
            }
            let k = wf.outer.iter().position(|&u| u == (e, !rev)).ok_or(Refusal::Unsupported)?;
            // the two entries next to the top edge are its vertical edges
            for off in [1usize, 3] {
                let (ve, vr) = wf.outer[(k + off) % 4];
                let Edge::Line { from: vf, to: vt } = &self.edges[ve.0 as usize] else { return Err(Refusal::Unsupported) };
                let _ = vr;
                let (top, low) = if *vf == *from || *vf == *to { (*vf, *vt) } else { (*vt, *vf) };
                if top != *from && top != *to {
                    return Err(Refusal::Unsupported);
                }
                let (pt, pl) = (self.pos(top), self.pos(low));
                if dist([pt[0], pt[1]], [pl[0], pl[1]]) > num!(length.same_point.geom_tol) {
                    return Err(Refusal::Unsupported);
                }
                let down = s * (pt[2] - pl[2]);
                if down <= num!(length.zero_edge.geom_tol) {
                    return Err(Refusal::Unsupported);
                }
                room.push((top, down));
            }
        }
        for &(e, rev) in outer {
            let (v, _) = self.edge_ends(e, rev);
            if self.edge_count_at(v) != 3 {
                return Err(Refusal::Unsupported);
            }
            let p = self.xy(v);
            let depth = (dist(p, c) - r0) * tan_a;
            corners.push(Corner { vertex: v, depth });
        }
        // the vertical edges must be longer than the cone is deep at their top
        for &(v, len) in &room {
            let d = corners.iter().find(|k| k.vertex == v).map(|k| k.depth).ok_or(Refusal::Unsupported)?;
            if d >= len - num!(length.same_point.geom_tol) {
                return Err(Refusal::TooDeep);
            }
        }
        Ok(corners)
    }

    // nothing but the faces we change may lie in the removed zone above the cone
    #[allow(clippy::too_many_arguments)]
    fn check_zone_free(&self, fi: usize, outer: &Loop, c: [f64; 2], r0: f64, tan_a: f64, z0: f64, s: f64, plan: &[Corner]) -> Result<(), Refusal> {
        let inside = |p: [f64; 2]| self.loop_contains(outer, p) || self.loop_dist_xy(outer, p) <= num!(length.lies_on.geom_tol);
        let in_zone = |depth: f64, rho: f64| depth >= -num!(length.lies_on.geom_tol) && rho > r0 && depth < (rho - r0) * tan_a + num!(length.lies_on.geom_tol);
        for (i, p) in self.vertices.iter().enumerate() {
            if plan.iter().any(|k| k.vertex.0 as usize == i) {
                continue;
            }
            if inside([p[0], p[1]]) && in_zone(s * (z0 - p[2]), dist([p[0], p[1]], c)) {
                return Err(Refusal::Unsupported);
            }
        }
        // on flat faces, cylinders and cones the point deepest in the zone lies on an edge; on
        // other faces it can lie anywhere
        if self.has_curved() {
            return Err(Refusal::Unsupported);
        }
        // edges that bend between their vertices: points along them, with what may lie between
        for (i, e) in self.edges.iter().enumerate() {
            if !matches!(e, Edge::Arc { .. } | Edge::EllipseArc { .. } | Edge::Parabola { .. } | Edge::Spline { .. }) {
                continue;
            }
            let Some(curve) = self.edge_curve(EdgeId(i as u32)) else { continue };
            let p = curve.samples(24);
            let bow = p.windows(3).map(|w| (0..3).map(|k| (w[1][k] - 0.5 * (w[0][k] + w[2][k])).powi(2)).sum::<f64>().sqrt()).fold(0.0, f64::max);
            if p.iter().any(|q| inside([q[0], q[1]]) && in_zone((s * (z0 - q[2]) - bow).max(0.0), dist([q[0], q[1]], c) + bow)) {
                return Err(Refusal::Unsupported);
            }
        }
        for (i, e) in self.edges.iter().enumerate() {
            if let Edge::Circle { center, radius, .. } = e {
                if outer.iter().any(|&(x, _)| x.0 as usize == i) {
                    continue;
                }
                let cc = [center[0], center[1]];
                if inside(cc) && in_zone(s * (z0 - center[2]), dist(cc, c) + radius) {
                    return Err(Refusal::Unsupported);
                }
            }
        }
        // the rims of tilted drill holes: depth and distance over-estimated by the major axis
        for e in &self.edges {
            if let Edge::Ellipse { center, major, minor, .. } = e {
                let ext = (dot3_(major) + dot3_(minor)).sqrt();
                let cc = [center[0], center[1]];
                let rho = dist(cc, c) + ext;
                let depth = s * (z0 - center[2]);
                if inside(cc) && rho > r0 && depth + ext >= -num!(length.lies_on.geom_tol) && depth - ext < (rho - r0) * tan_a + num!(length.lies_on.geom_tol) {
                    return Err(Refusal::Unsupported);
                }
            }
        }
        // a sideways hole may run through the zone: its box against the box of the face
        let mut lo = [f64::MAX; 2];
        let mut hi = [f64::MIN; 2];
        for &(e, rev) in outer {
            let pts: Vec<[f64; 2]> = match &self.edges[e.0 as usize] {
                Edge::Circle { center, radius, .. } => vec![[center[0] - radius, center[1] - radius], [center[0] + radius, center[1] + radius]],
                _ => vec![self.xy(self.edge_ends(e, rev).0), self.xy(self.edge_ends(e, rev).1)],
            };
            for p in pts {
                for i in 0..2 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
        }
        let far = [[lo[0], lo[1]], [lo[0], hi[1]], [hi[0], lo[1]], [hi[0], hi[1]]].iter().map(|p| dist(*p, c)).fold(0.0, f64::max);
        let deep = (far - r0).max(0.0) * tan_a + num!(length.margin.geom_tol);
        if self.drill_walls_in_box([lo[0], lo[1], hi[0], hi[1]], z0, z0 - s * deep) {
            return Err(Refusal::Unsupported);
        }
        let _ = fi;
        Ok(())
    }

    // turn the line edge e (a top edge of the chamfered face) into its hyperbola. Its end
    // vertices have been moved onto the cone already.
    fn make_hyperbola(&mut self, e: EdgeId, c: [f64; 2], r0: f64, tan_a: f64, z0: f64, s: f64) {
        let Edge::Line { from, to } = self.edges[e.0 as usize].clone() else { return };
        let (a, b) = (self.xy(from), self.xy(to));
        let len = dist(a, b);
        let t = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        let along = (c[0] - a[0]) * t[0] + (c[1] - a[1]) * t[1];
        let foot = [a[0] + along * t[0], a[1] + along * t[1]];
        let d = dist(foot, c);
        // apex of the cone on the axis; the real axis of the hyperbola runs along z, away
        // from the apex into the body
        let apex_z = z0 + s * r0 * tan_a;
        self.edges[e.0 as usize] = Edge::Hyperbola {
            from,
            to,
            center: [foot[0], foot[1], apex_z],
            axis: [s * t[1], -s * t[0], 0.0],
            refdir: [0.0, 0.0, -s],
            a: d * tan_a,
            b: d,
        };
    }

    fn loop_dist_xy(&self, l: &Loop, q: [f64; 2]) -> f64 {
        let mut best = f64::MAX;
        for &(e, _) in l {
            let d = match &self.edges[e.0 as usize] {
                _ if self.bends_in_plan(e) => self.plan_gap(e, &|a, b| seg_point_dist(a, b, q)),
                Edge::Line { from, to } | Edge::Hyperbola { from, to, .. } | Edge::Parabola { from, to, .. } | Edge::Spline { from, to, .. } => seg_point_dist(self.xy(*from), self.xy(*to), q),
                Edge::Helix { from, .. } => dist(self.xy(*from), q),
                Edge::Ellipse { center, major, minor, .. } => crate::drill::plan_ellipse_dist(*center, *major, *minor, q),
                Edge::Circle { center, radius, .. } => (dist([center[0], center[1]], q) - radius).abs(),
                Edge::Arc { .. } => self.arc_of(e).map_or(f64::MAX, |a| a.point_dist(q)),
                Edge::EllipseArc { .. } => self.plan_poly(e).windows(2).map(|w| seg_point_dist(w[0], w[1], q)).fold(f64::MAX, f64::min),
            };
            best = best.min(d);
        }
        best
    }
}

// distance from p to the infinite line through a and b
fn segment_line_dist(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    ((p[0] - a[0]) * d[1] - (p[1] - a[1]) * d[0]).abs() / (d[0] * d[0] + d[1] * d[1]).sqrt()
}

fn dot3_(v: &[f64; 3]) -> f64 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}
