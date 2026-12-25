// where an outline may stand on a flat face, and how far a pocket may sink

use crate::geom::*;
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;

// z and normal sign of a plane face whose normal is +z or -z
pub(crate) fn flat_of(f: &Face) -> Option<(f64, f64)> {
    match &f.surface {
        Surface::Plane { origin, normal }
            if normal[0].abs() < num!(angle.parallel.solids) && normal[1].abs() < num!(angle.parallel.solids) && (normal[2].abs() - 1.0).abs() < num!(angle.parallel.solids) =>
        {
            Some((origin[2], normal[2].signum()))
        }
        _ => None,
    }
}

// the pieces of a Bent outline with their boxes, made once for many loops
pub(crate) struct BentPre {
    prims: Vec<crate::arcs::Prim>,
    boxes: Vec<[f64; 4]>,
    all: [f64; 4],
}

impl BentPre {
    pub(crate) fn new(o: &Outline) -> BentPre {
        let prims = o.prims();
        let boxes: Vec<[f64; 4]> = prims.iter().map(|q| q.bbox()).collect();
        BentPre { prims, boxes, all: o.bbox() }
    }
}

impl Body {
    // The result is only compared with TOL: pieces whose boxes are further apart than that
    // are skipped, so a larger answer means "clear", not a distance.
    pub(crate) fn bent_loop_gap(&self, l: &Loop, pre: &BentPre) -> f64 {
        let near = |a: &[f64; 4], b: &[f64; 4]| !(a[0] > b[2] + num!(length.margin.geom_tol) || b[0] > a[2] + num!(length.margin.geom_tol) || a[1] > b[3] + num!(length.margin.geom_tol) || b[1] > a[3] + num!(length.margin.geom_tol));
        let mut best = f64::MAX;
        for &(e, _) in l {
            if self.bends_in_plan(e) {
                let g = self.plan_gap(e, &|a, b| pre.prims.iter().map(|q| crate::arcs::prim_gap(&crate::arcs::Prim::Seg(a, b), q)).fold(f64::MAX, f64::min));
                best = best.min(g);
                if best <= num!(length.contact.geom_tol) {
                    return best;
                }
                continue;
            }
            let pe = self.edge_prim(e);
            let eb = pe.bbox();
            if !near(&eb, &pre.all) {
                continue;
            }
            for (q, qb) in pre.prims.iter().zip(&pre.boxes) {
                if near(&eb, qb) {
                    best = best.min(crate::arcs::prim_gap(&pe, q));
                    if best <= num!(length.contact.geom_tol) {
                        return best;
                    }
                }
            }
        }
        best
    }

    // smallest distance between an outline and the curve of a loop, 0 when they cross
    pub(crate) fn outline_loop_gap(&self, l: &Loop, o: &Outline) -> f64 {
        let c = match o {
            Outline::Circle { center, radius } => return self.loop_gap(l, *center, *radius),
            Outline::Path(p) => p,
            Outline::Bent { .. } => return self.bent_loop_gap(l, &BentPre::new(o)),
        };
        let n = c.len();
        let mut best = f64::MAX;
        for &(e, _) in l {
            if self.bends_in_plan(e) {
                best = best.min(self.plan_gap(e, &|a, b| (0..n).map(|i| seg_seg_dist(c[i], c[(i + 1) % n], a, b)).fold(f64::MAX, f64::min)));
                if best <= num!(length.contact.geom_tol) {
                    return best;
                }
                continue;
            }
            for i in 0..n {
                let (a, b) = (c[i], c[(i + 1) % n]);
                let g = match &self.edges[e.0 as usize] {
                    Edge::Line { from, to } | Edge::Hyperbola { from, to, .. } | Edge::Parabola { from, to, .. } | Edge::Spline { from, to, .. } => seg_seg_dist(a, b, self.xy(*from), self.xy(*to)),
                    Edge::Helix { from, .. } => seg_point_dist(a, b, self.xy(*from)),
                    // never reached: faces with an elliptic loop are refused before
                    Edge::Ellipse { vertex, .. } => seg_point_dist(a, b, self.xy(*vertex)),
                    Edge::Circle { center, radius, .. } => circle_seg_gap([center[0], center[1]], *radius, a, b),
                    Edge::Arc { .. } => self.arc_of(e).map_or(f64::MAX, |x| crate::arcs::seg_arc_gap(a, b, &x)),
                    Edge::EllipseArc { .. } => self.plan_poly(e).windows(2).map(|w| seg_seg_dist(a, b, w[0], w[1])).fold(f64::MAX, f64::min),
                };
                best = best.min(g);
                if best <= num!(length.contact.geom_tol) {
                    return best;
                }
            }
        }
        best
    }

    /// the outline must lie inside the outer loop, outside every inner loop, gap above TOL
    pub(crate) fn check_outline(&self, face: &Face, o: &Outline) -> Result<(), Refusal> {
        let rep = o.rep();
        let mut bad = false;
        let pre = matches!(o, Outline::Bent { .. }).then(|| BentPre::new(o));
        for (k, l) in std::iter::once(&face.outer).chain(face.inner.iter()).enumerate() {
            let gap = match &pre {
                Some(p) => self.bent_loop_gap(l, p),
                None => self.outline_loop_gap(l, o),
            };
            if gap <= num!(length.contact.geom_tol) {
                return Err(Refusal::TooCloseToEdge);
            }
            let swallowed = self.loop_start(l).map_or(false, |p| o.contains(p));
            bad |= swallowed || self.loop_contains(l, rep) != (k == 0);
        }
        if bad {
            return Err(Refusal::NotInsideFace);
        }
        Ok(())
    }

    // do the outline and the area enclosed by a loop share any area (over-estimated)
    fn overlaps_loop(&self, l: &Loop, o: &Outline) -> bool {
        self.outline_loop_gap(l, o) <= num!(length.contact.geom_tol)
            || self.loop_contains(l, o.rep())
            || self.loop_start(l).map_or(false, |p| o.contains(p))
    }

    /// distance along `dir` (+1 or -1) from z0 to the nearest flat face whose outer loop
    /// overlaps the outline; None when there is none. a safe under-estimate of the material.
    pub(crate) fn room_ahead(&self, z0: f64, dir: f64, o: &Outline) -> Option<f64> {
        let mut best = f64::INFINITY;
        for f in &self.faces {
            let Some((z, _)) = flat_of(f) else { continue };
            let dz = dir * (z - z0);
            if dz > num!(length.lies_on.geom_tol) && dz < best && self.overlaps_loop(&f.outer, o) {
                best = dz;
            }
        }
        best.is_finite().then_some(best)
    }
}
