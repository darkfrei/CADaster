// through holes: touches only the top and the bottom plane of a cap pair

use crate::geom::*;
use crate::model::*;
use crate::refusal::Refusal;

impl Body {
    /// a round hole along z through the whole body at (x, y); see the specification
    pub fn through_hole(&mut self, center: [f64; 2], radius: f64) -> Result<FaceId, Refusal> {
        if !(center[0].is_finite() && center[1].is_finite() && radius.is_finite()) {
            return Err(Refusal::NotFinite);
        }
        if radius <= 0.0 {
            return Err(Refusal::NotPositive);
        }
        if self.has_screw() {
            return Err(Refusal::Unsupported);
        }
        // a sideways hole inside the body would cross the new vertical one
        if self.drill_walls_in_box([center[0] - radius, center[1] - radius, center[0] + radius, center[1] + radius], f64::MIN, f64::MAX) {
            return Err(Refusal::Unsupported);
        }
        let mut first_error = Refusal::NoSuchFace;
        for k in 0..self.caps.len() {
            let (top, bottom) = self.caps[k];
            let checked = self.check_region(top, center, radius).and_then(|_| self.check_region(bottom, center, radius));
            match checked {
                Ok(()) => return Ok(self.insert_hole(top, bottom, center, radius)),
                Err(e) if k == 0 => first_error = e,
                Err(_) => {}
            }
        }
        Err(first_error)
    }

    fn insert_hole(&mut self, top: FaceId, bottom: FaceId, c: [f64; 2], r: f64) -> FaceId {
        let (zt, zb) = (self.plane_z(top), self.plane_z(bottom));
        let (et, eb, f) = self.add_circle_wall(c, r, zb, zt, true);
        self.faces[top.0 as usize].inner.push(vec![(et, true)]);
        self.faces[bottom.0 as usize].inner.push(vec![(eb, false)]);
        f
    }

    fn plane_z(&self, f: FaceId) -> f64 {
        match &self.faces[f.0 as usize].surface {
            Surface::Plane { origin, .. } => origin[2],
            Surface::Cylinder { origin, .. } | Surface::Cone { origin, .. } | Surface::Sphere { origin, .. } | Surface::Torus { origin, .. } => origin[2],
            Surface::Screw { .. } | Surface::Spline(_) => 0.0,
        }
    }

    // the circle must lie strictly inside the material region of one planar face
    fn check_region(&self, face: FaceId, c: [f64; 2], r: f64) -> Result<(), Refusal> {
        let f = &self.faces[face.0 as usize];
        if self.face_has_ellipse(f) {
            return Err(Refusal::Unsupported);
        }
        let mut bad = false;
        for (k, l) in std::iter::once(&f.outer).chain(f.inner.iter()).enumerate() {
            if self.loop_gap(l, c, r) <= num!(length.contact.geom_tol) {
                return Err(Refusal::TooCloseToEdge);
            }
            let inside = self.loop_contains(l, c);
            let swallowed = self.loop_start(l).map_or(false, |p| dist(p, c) < r);
            bad |= swallowed || inside != (k == 0);
        }
        if bad {
            return Err(Refusal::NotInsideFace);
        }
        Ok(())
    }

    pub(crate) fn xy(&self, v: VertexId) -> [f64; 2] {
        let p = self.pos(v);
        [p[0], p[1]]
    }

    pub(crate) fn loop_start(&self, l: &Loop) -> Option<[f64; 2]> {
        l.first().map(|&(e, r)| self.xy(self.edge_ends(e, r).0))
    }

    pub(crate) fn loop_gap(&self, l: &Loop, c: [f64; 2], r: f64) -> f64 {
        let mut best = f64::MAX;
        for &(e, _) in l {
            let g = match &self.edges[e.0 as usize] {
                _ if self.bends_in_plan(e) => self.plan_gap(e, &|a, b| circle_seg_gap(c, r, a, b)),
                Edge::Line { from, to } | Edge::Hyperbola { from, to, .. } | Edge::Parabola { from, to, .. } | Edge::Spline { from, to, .. } => circle_seg_gap(c, r, self.xy(*from), self.xy(*to)),
                Edge::Helix { from, .. } => dist(c, self.xy(*from)),
                // never reached: a face with an elliptic loop is refused before
                Edge::Ellipse { vertex, .. } => dist(c, self.xy(*vertex)),
                Edge::Circle { center, radius, .. } => circle_circle_gap(c, r, [center[0], center[1]], *radius),
                Edge::Arc { .. } => self.arc_of(e).map_or(f64::MAX, |a| crate::arcs::arc_arc_gap(&crate::arcs::Arc2::full(c, r), &a)),
                Edge::EllipseArc { .. } => self.plan_poly(e).windows(2).map(|w| circle_seg_gap(c, r, w[0], w[1])).fold(f64::MAX, f64::min),
            };
            best = best.min(g);
            if best <= num!(length.contact.geom_tol) {
                break;
            }
        }
        best
    }

    pub(crate) fn loop_contains(&self, l: &Loop, c: [f64; 2]) -> bool {
        if let [(e, _)] = l.as_slice() {
            if let Edge::Circle { center, radius, .. } = &self.edges[e.0 as usize] {
                return dist([center[0], center[1]], c) < *radius;
            }
            if let Edge::Ellipse { center, major, minor, .. } = &self.edges[e.0 as usize] {
                return crate::drill::plan_ellipse_contains(*center, *major, *minor, c);
            }
        }
        let mut inside = false;
        for &(e, r) in l {
            if let Some(arc) = self.arc_of(e) {
                if arc.crossed_by_ray(c) {
                    inside = !inside;
                }
                continue;
            }
            if self.bends_in_plan(e) {
                inside ^= self.plan_line(e).windows(2).filter(|w| crosses_ray(w[0], w[1], c)).count() % 2 == 1;
                continue;
            }
            let (a, b) = self.edge_ends(e, r);
            if crosses_ray(self.xy(a), self.xy(b), c) {
                inside = !inside;
            }
        }
        inside
    }
}
