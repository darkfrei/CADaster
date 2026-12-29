// face_at: which flat face (normal +z or -z) holds a point

use crate::geom::*;
use crate::model::*;
use crate::region::flat_of;

impl Body {
    /// the flat face that holds this point: on its plane (1e-7), inside its outer loop and
    /// outside its inner loops; a point on a loop counts as inside the face. only faces with
    /// a normal +z or -z are looked at, so a point on a side wall gives None.
    pub fn face_at(&self, point: [f64; 3]) -> Option<FaceId> {
        if !point.iter().all(|v| v.is_finite()) {
            return None;
        }
        let q = [point[0], point[1]];
        for (i, f) in self.faces.iter().enumerate() {
            let Some((z, _)) = flat_of(f) else { continue };
            if (point[2] - z).abs() > num!(length.lies_on.geom_tol) || !self.holds(&f.outer, q, true) {
                continue;
            }
            if f.inner.iter().all(|l| self.holds(l, q, false)) {
                return Some(FaceId(i as u32));
            }
        }
        None
    }

    // outer loop: on or inside; inner loop: on or outside (`want_inside` false)
    fn holds(&self, l: &Loop, q: [f64; 2], want_inside: bool) -> bool {
        self.loop_dist(l, q) <= num!(length.lies_on.geom_tol) || self.loop_contains(l, q) == want_inside
    }

    pub(crate) fn loop_dist(&self, l: &Loop, q: [f64; 2]) -> f64 {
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
