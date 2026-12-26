// bore and walls: a round hole whose radius follows a profile along its axis (PASSPORT.md, block 7).
// `drill` is a bore with the profile [from, r] [to, r].

use crate::boxes::{apart, Box3};
use crate::drill::{
    add3, norm3, perp3, point_in_mesh, scale3, seg_axis_dist, seg_tri_dist, square_to, unit3, 
    
};
use crate::fillet::{bulk, Look};
use crate::fillet_chain::Around;
use crate::fillet_clear::{point_in_body, Fine};
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;
use std::f64::consts::PI;

// radii that differ by less than this are the same radius
#[allow(dead_code)] const RSNAP: f64 = crate::numbers::DEFAULT.length.same_geometry.solids_rsnap;

// one piece of the profile with a length: radius r0 at t0, r1 at t1 (t0 < t1)
#[derive(Clone, Copy)]
struct Seg {
    t0: f64,
    r0: f64,
    t1: f64,
    r1: f64,
}

impl Seg {
    fn rmax(&self) -> f64 {
        self.r0.max(self.r1)
    }
    fn r_at(&self, t: f64) -> f64 {
        self.r0 + (self.r1 - self.r0) * ((t - self.t0) / (self.t1 - self.t0)).clamp(0.0, 1.0)
    }
}

// a crossing of the axis with a flat face
struct Crossing {
    face: usize,
    normal: Vec3,
    t: f64,
    // the axis leaves the material here (normal . d > 0)
    exit: bool,
    // the face is not square to the axis: the cut is an ellipse of a cylinder part
    tilted: bool,
    // radius of the profile at the crossing
    r: f64,
}

// where one end of a wall lies: a flat floor (t, r) or a crossing
#[derive(Clone, Copy)]
enum End {
    Floor(f64, f64),
    Cross(usize),
}

struct Plan {
    d: Vec3,
    pts: Vec<[f64; 2]>,
    crossings: Vec<Crossing>,
    walls: Vec<(End, End)>,
}

// a place along the axis where the hole has a rim; `lower` is the radius of the piece below
// (smaller t), `upper` of the piece above. They differ at a step.
struct Station {
    t: f64,
    lower: f64,
    upper: f64,
}

// the checked and tidied profile: no steps at the ends, no equal-radius splits, no tiny pieces
pub(crate) fn normalize(profile: &[[f64; 2]]) -> Result<Vec<[f64; 2]>, Refusal> {
    let mut out: Vec<[f64; 2]> = Vec::with_capacity(profile.len());
    for &p in profile {
        let mut p = p;
        if let Some(&last) = out.last() {
            if p[0] == last[0] {
                if (p[1] - last[1]).abs() <= num!(length.same_geometry.solids_rsnap) {
                    continue;
                }
            } else if (p[1] - last[1]).abs() <= num!(length.same_geometry.solids_rsnap) {
                p[1] = last[1];
            }
        }
        out.push(p);
    }
    if out.len() >= 2 && out[0][0] == out[1][0] {
        out.remove(0);
    }
    let n = out.len();
    if n >= 2 && out[n - 1][0] == out[n - 2][0] {
        out.pop();
    }
    if out.len() < 2 || out[out.len() - 1][0] <= out[0][0] {
        return Err(Refusal::NotPositive);
    }
    // a cylinder split into two pieces is one cylinder
    let mut i = 1;
    while i + 1 < out.len() {
        if out[i - 1][1] == out[i][1] && out[i][1] == out[i + 1][1] && out[i - 1][0] < out[i][0] && out[i][0] < out[i + 1][0] {
            out.remove(i);
        } else {
            i += 1;
        }
    }
    if out.windows(2).any(|w| w[1][0] > w[0][0] && w[1][0] - w[0][0] <= num!(length.zero_edge.geom_tol)) {
        return Err(Refusal::Unsupported);
    }
    Ok(out)
}

impl Body {
    /// like `drill`, but the radius follows a profile along the axis. `profile` is a list of
    /// points [t, r]: t in mm along `dir` from `origin`, r the radius there. t never goes
    /// back; between two points the radius changes evenly (same r: a cylinder, different r:
    /// a cone); two points with the same t are a step (a flat ring square to the axis). The
    /// negative body is this profile turned around the axis, closed by flat discs at its
    /// first and last point. Everything of the body inside it is removed. Answers the number
    /// of walls cut (0: nothing met, body unchanged). On a refusal the body is unchanged.
    ///
    /// Through a flat face square to the axis any part of the profile may cross (a crossing
    /// within 1e-7 of a profile point snaps to it); through a tilted face only a cylinder
    /// part (the whole ellipse inside one cylinder piece, clear of its ends); a cone or a
    /// step there is Unsupported. Elsewhere as `drill`: clear of every other face and edge,
    /// measured piece by piece with the larger radius of the piece.
    pub fn bore(&mut self, origin: Vec3, dir: Vec3, profile: &[[f64; 2]]) -> Result<usize, Refusal> {
        self.bore_by(Look::Near, origin, dir, profile)
    }

    pub(crate) fn bore_by(&mut self, look: Look, origin: Vec3, dir: Vec3, profile: &[[f64; 2]]) -> Result<usize, Refusal> {
        // the direct code first; what it refuses goes to the local boolean
        match self.bore_direct(look, origin, dir, profile) {
            Err(r @ (Refusal::Unsupported | Refusal::TooCloseToEdge | Refusal::NotInsideFace)) => {
                let Ok(pts) = normalize(profile) else { return Err(r) };
                // too near an edge where the hole begins is a mistake of the caller; further on
                // it may meet what it meets
                if r != Refusal::Unsupported && !self.begins_well(look, origin, dir, &pts) {
                    return Err(r);
                }
                self.bore_local(look, origin, dir, &pts).map_err(|_| r)
            }
            r => r,
        }
    }

    // does the hole go into the body through the inside of one flat face, clear of its edges
    fn begins_well(&self, look: Look, origin: Vec3, dir: Vec3, pts: &[[f64; 2]]) -> bool {
        let big = dir.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let d = unit3(scale3(dir, 1.0 / big));
        let r = pts.iter().fold(0.0f64, |m, p| m.max(p[1]));
        let (from, to) = (pts[0][0] - num!(length.margin.geom_tol), pts[pts.len() - 1][0]);
        let hit = |t: &[Vec3; 3], f: usize| crate::drill::ray_tri(origin, d, t).filter(|t| *t >= from && *t <= to).map(|t| (t, f));
        let first = |hits: &mut dyn Iterator<Item = (f64, usize)>| hits.min_by(|a, b| a.0.total_cmp(&b.0));
        let (first, m) = if look == Look::Whole || self.has_screw() {
            let Ok(m) = self.sure_mesh(num!(mesh.chord.solids_chord)) else { return false };
            (first(&mut m.triangles.iter().zip(&m.face_of).filter_map(|(t, f)| hit(&t.map(|i| m.points[i as usize]), *f as usize))), m)
        } else {
            // the faces that the stretch of the axis may meet, and then the edges of the first one
            let way = crate::boxes::box_of(&[from, to].map(|t| add3(origin, scale3(d, t))));
            let map = Around::new(self);
            let some: Vec<FaceId> = (0..self.faces.len()).filter(|f| !apart(&map.boxes()[*f], &way, num!(length.margin.geom_tol))).map(|f| FaceId(f as u32)).collect();
            let Ok(m) = self.mesh_part(num!(mesh.chord.solids_chord), &some) else { return self.begins_well(Look::Whole, origin, dir, pts) };
            let first = first(&mut m.triangles.iter().zip(&m.face_of).filter_map(|(t, f)| hit(&t.map(|i| m.points[i as usize]), *f as usize)));
            (first, m)
        };
        let Some((_, f)) = first else { return false };
        let f = &self.faces[f];
        matches!(&f.surface, Surface::Plane { normal, .. } if dot3(*normal, d) < 0.0)
            && std::iter::once(&f.outer).chain(f.inner.iter()).flatten().all(|&(e, _)| {
                let l = &m.edges[e.0 as usize];
                l.windows(2).all(|w| seg_axis_dist(m.points[w[0] as usize], m.points[w[1] as usize], origin, d, -num!(limit.largest_size.solids_limit), num!(limit.largest_size.solids_limit)) > r + num!(relative.factor_on_tolerance.solids_margin_factor) * num!(mesh.chord.solids_chord))
            })
    }

    fn bore_direct(&mut self, look: Look, origin: Vec3, dir: Vec3, profile: &[[f64; 2]]) -> Result<usize, Refusal> {
        let plan = self.plan(look, origin, dir, profile)?;
        if plan.walls.is_empty() {
            return Ok(0);
        }
        let d = plan.d;
        let at = |t: f64| add3(origin, scale3(d, t));
        let mut work = self.clone();
        let before = if look == Look::Whole { self.volume() } else { 0.0 };
        let mut lost = 0.0;
        let e1 = square_to(d);
        for &(s, e) in &plan.walls {
            let (ta, ra) = Self::end_at(&plan, s);
            let (tb, rb) = Self::end_at(&plan, e);
            // the stations of this wall: both ends and every profile point between them
            let mut st = vec![Station { t: ta, lower: ra, upper: ra }];
            let mut j = 0;
            while j < plan.pts.len() {
                let t = plan.pts[j][0];
                let mut k = j;
                while k + 1 < plan.pts.len() && plan.pts[k + 1][0] == t {
                    k += 1;
                }
                if t > ta + num!(length.same_point.geom_tol) && t < tb - num!(length.same_point.geom_tol) {
                    st.push(Station { t, lower: plan.pts[j][1], upper: plan.pts[k][1] });
                }
                j = k + 1;
            }
            st.push(Station { t: tb, lower: rb, upper: rb });
            let n = st.len() - 1;
            // rims: below[k] bounds the piece under station k, above[k] the piece over it
            let mut below: Vec<Option<EdgeId>> = vec![None; n + 1];
            let mut above: Vec<Option<EdgeId>> = vec![None; n + 1];
            for k in 0..=n {
                let tilted_end = |x: End| match x {
                    End::Cross(c) => plan.crossings[c].tilted.then(|| (plan.crossings[c].normal, plan.crossings[c].t)),
                    End::Floor(..) => None,
                };
                let tilted = if k == 0 {
                    tilted_end(s)
                } else if k == n {
                    tilted_end(e)
                } else {
                    None
                };
                let mk = |work: &mut Body, r: f64| match tilted {
                    Some((nrm, tc)) => work.ellipse_rim(origin, d, nrm, tc, r),
                    None => work.circle_rim(at(st[k].t), d, e1, r),
                };
                if k > 0 && k < n && st[k].lower != st[k].upper {
                    below[k] = Some(mk(&mut work, st[k].lower));
                    above[k] = Some(mk(&mut work, st[k].upper));
                } else {
                    let r = if k == 0 { st[0].upper } else { st[k].lower };
                    let id = mk(&mut work, r);
                    below[k] = Some(id);
                    above[k] = Some(id);
                }
            }
            let rim = |v: &Vec<Option<EdgeId>>, k: usize| v[k].unwrap_or(EdgeId(0));
            // the walls between the stations
            for k in 0..n {
                let (t0, t1) = (st[k].t, st[k + 1].t);
                let (r0, r1) = (st[k].upper, st[k + 1].lower);
                lost += PI * (t1 - t0) * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0;
                let surface = if (r1 - r0).abs() <= num!(length.same_geometry.solids_rsnap) {
                    Surface::Cylinder { origin: at(t0), axis: d, radius: r0 }
                } else {
                    let half_angle = ((r1 - r0).abs() / (t1 - t0)).atan();
                    if r1 > r0 {
                        Surface::Cone { origin: at(t1), axis: d, radius: r1, half_angle }
                    } else {
                        Surface::Cone { origin: at(t0), axis: scale3(d, -1.0), radius: r0, half_angle }
                    }
                };
                work.push_face(Face {
                    surface,
                    outward: false,
                    outer: vec![(rim(&below, k + 1), false)],
                    inner: vec![vec![(rim(&above, k), true)]],
                });
            }
            // the flat rings at the steps
            for k in 1..n {
                let (a, b) = (st[k].lower, st[k].upper);
                if a == b {
                    continue;
                }
                let (ra_, rb_) = (rim(&below, k), rim(&above, k));
                let (normal, outer, inner) = if b < a {
                    (scale3(d, -1.0), (ra_, true), (rb_, false))
                } else {
                    (d, (rb_, false), (ra_, true))
                };
                work.push_face(Face {
                    surface: Surface::Plane { origin: at(st[k].t), normal },
                    outward: true,
                    outer: vec![outer],
                    inner: vec![vec![inner]],
                });
            }
            // the two ends: a floor, or a loop in the face that was crossed
            for (x, start) in [(s, true), (e, false)] {
                let r = if start { rim(&above, 0) } else { rim(&below, n) };
                match x {
                    End::Floor(t, _) => {
                        let normal = if start { d } else { scale3(d, -1.0) };
                        work.push_face(Face {
                            surface: Surface::Plane { origin: at(t), normal },
                            outward: true,
                            outer: vec![(r, !start)],
                            inner: Vec::new(),
                        });
                    }
                    End::Cross(c) => {
                        let c = &plan.crossings[c];
                        work.faces[c.face].inner.push(vec![(r, c.exit)]);
                    }
                }
            }
        }
        if look == Look::Near {
            // the volume of a body is the sum over its faces: only the crossed ones, which got a loop more, and the new ones make a
            // difference, and it is measured from the hole. Every edge is looked at by the check
            let changed = work.changed_ids(self);
            let m = work.volume_change_of(self, &changed, at(0.5 * (plan.pts[0][0] + plan.pts[plan.pts.len() - 1][0])))?;
            if work.check_quick().is_err() || (m.value + lost).abs() > num!(relative.result_check.solids_bore_direct) * lost.max(num!(relative.result_check.solids_bore_direct_3)) + num!(relative.result_check.solids_bore_direct_2) * bulk(self) + m.error {
                return Err(Refusal::Unsupported);
            }
            *self = work;
            return Ok(plan.walls.len());
        }
        let after = work.volume();
        let expect = before - lost;
        if work.check().is_err() || !after.is_finite() || (after - expect).abs() > num!(relative.result_check.solids_bore_direct) * before.abs().max(num!(relative.result_check.solids_bore_direct_3)) {
            return Err(Refusal::Unsupported);
        }
        *self = work;
        Ok(plan.walls.len())
    }

    /// asks without cutting: where would `drill(origin, dir, radius, from, to)` go through
    /// material? One pair per wall: the distances along `dir` from `origin` where the AXIS
    /// enters and leaves the wall (for a blind end: the end of the stretch). The same
    /// refusals as `drill`; the body is never changed.
    pub fn walls(&self, origin: Vec3, dir: Vec3, radius: f64, from: f64, to: f64) -> Result<Vec<[f64; 2]>, Refusal> {
        Self::drill_args(origin, dir, radius, from, to)?;
        let plan = self.plan(Look::Near, origin, dir, &[[from, radius], [to, radius]])?;
        Ok(plan.walls.iter().map(|&(s, e)| [Self::end_at(&plan, s).0, Self::end_at(&plan, e).0]).collect())
    }

    /// cuts a round hole: all material inside the cylinder of `radius` around the line
    /// through `origin` along `dir` (any length, any direction), between the two planes
    /// square to `dir` at the distances `from` and `to` from `origin` (mm along `dir`,
    /// from < to), is removed. Answers how many separate walls were cut (0: the cylinder
    /// meets no material, the body is unchanged). On a refusal the body is unchanged.
    ///
    /// A wall is a stretch of the axis inside material. Wherever the cylinder goes into or
    /// out of the material it must do so through the inside of one flat face (the whole cut
    /// circle or ellipse strictly inside it, clear of its edges and holes by 1e-7), and the
    /// cylinder must stay clear of every edge and every round, conical or screw face. A
    /// stretch end inside material gives a flat round floor (a blind hole). A stretch that
    /// starts and ends inside the same material, with no face crossed, would be a closed
    /// cavity, not a hole: it is refused (Unsupported). It is `bore` with the profile
    /// [from, radius] [to, radius].
    pub fn drill(&mut self, origin: Vec3, dir: Vec3, radius: f64, from: f64, to: f64) -> Result<usize, Refusal> {
        Self::drill_args(origin, dir, radius, from, to)?;
        self.bore(origin, dir, &[[from, radius], [to, radius]])
    }

    // the checks of drill, in the old order
    fn drill_args(origin: Vec3, dir: Vec3, radius: f64, from: f64, to: f64) -> Result<(), Refusal> {
        let all = [origin[0], origin[1], origin[2], dir[0], dir[1], dir[2], radius, from, to];
        if !all.iter().all(|v| v.is_finite()) {
            return Err(Refusal::NotFinite);
        }
        let big = dir[0].abs().max(dir[1].abs()).max(dir[2].abs());
        if radius <= 0.0 || big == 0.0 || from >= to {
            return Err(Refusal::NotPositive);
        }
        Ok(())
    }

    fn end_at(plan: &Plan, x: End) -> (f64, f64) {
        match x {
            End::Floor(t, r) => (t, r),
            End::Cross(k) => (plan.crossings[k].t, plan.crossings[k].r),
        }
    }

    fn segs_of(pts: &[[f64; 2]]) -> Vec<Seg> {
        pts.windows(2)
            .filter(|w| w[1][0] > w[0][0])
            .map(|w| Seg { t0: w[0][0], r0: w[0][1], t1: w[1][0], r1: w[1][1] })
            .collect()
    }

    // a circle round the axis at the station t
    fn circle_rim(&mut self, center: Vec3, d: Vec3, e1: Vec3, r: f64) -> EdgeId {
        let vertex = self.push_vertex(add3(center, scale3(e1, r)));
        self.push_edge(Edge::Circle { center, axis: d, radius: r, vertex })
    }

    // the cut of the cylinder of radius r with the plane (normal n) that the axis meets at t:
    // an ellipse running counter-clockwise about +d
    fn ellipse_rim(&mut self, o: Vec3, d: Vec3, n: Vec3, t: f64, r: f64) -> EdgeId {
        let center = add3(o, scale3(d, t));
        let np = perp3(n, d);
        let len = norm3(np);
        let c = dot3(n, d);
        let u0 = scale3(np, 1.0 / len);
        // the major semi-axis: r u0 - (r |n_perp| / c) d, of length r / |c|
        let major = sub3(scale3(u0, r), scale3(d, r * len / c));
        let minor = scale3(cross3(d, u0), r);
        let vertex = self.push_vertex(add3(center, major));
        self.push_edge(Edge::Ellipse { center, major, minor, vertex })
    }

    // all checks; what is cut and where, without building anything
    fn plan(&self, look: Look, origin: Vec3, dir: Vec3, profile: &[[f64; 2]]) -> Result<Plan, Refusal> {
        if !origin.iter().chain(dir.iter()).chain(profile.iter().flatten()).all(|v| v.is_finite()) {
            return Err(Refusal::NotFinite);
        }
        let big = dir[0].abs().max(dir[1].abs()).max(dir[2].abs());
        if big == 0.0 || profile.len() < 2 || profile.iter().any(|p| p[1] <= 0.0) {
            return Err(Refusal::NotPositive);
        }
        if profile.windows(2).any(|w| w[1][0] < w[0][0]) || profile.windows(3).any(|w| w[0][0] == w[1][0] && w[1][0] == w[2][0]) {
            return Err(Refusal::BadProfile);
        }
        if profile[profile.len() - 1][0] == profile[0][0] {
            return Err(Refusal::NotPositive);
        }
        if origin.iter().chain(profile.iter().flatten()).any(|v| v.abs() > num!(limit.largest_size.solids_limit)) {
            return Err(Refusal::Unsupported);
        }
        let pts = normalize(profile)?;
        let d = unit3(scale3(dir, 1.0 / big));
        let (tf, tl) = (pts[0][0], pts[pts.len() - 1][0]);
        let segs = Self::segs_of(&pts);
        let steps: Vec<f64> = pts.windows(2).filter(|w| w[0][0] == w[1][0]).map(|w| w[0][0]).collect();
        let r_at = |t: f64| -> f64 {
            for s in &segs {
                if t <= s.t1 {
                    return s.r_at(t);
                }
            }
            pts[pts.len() - 1][1]
        };
        // (a screw face is known to the older mesher only)
        let look = if self.has_screw() { Look::Whole } else { look };
        let whole = if look == Look::Whole { Some(self.sure_mesh(num!(mesh.chord.solids_chord))?) } else { None };
        if whole.as_ref().is_some_and(|m| m.triangles.is_empty()) {
            // a body the mesher cannot take cannot be told clear of the hole
            return Err(Refusal::Unsupported);
        }
        let margin = num!(length.margin.geom_tol) + num!(relative.factor_on_tolerance.solids_margin_factor) * num!(mesh.chord.solids_chord);
        let at = |t: f64| add3(origin, scale3(d, t));

        // 1. round, conical and screw faces: the capsule round the axis, piece by piece, must
        //    miss every triangle of their mesh by more than the mesh may be off
        let caps: Vec<(Vec3, Vec3, f64, Vec3, Vec3)> = segs
            .iter()
            .map(|s| {
                let (a, b) = (at(s.t0 - num!(length.margin.geom_tol)), at(s.t1 + num!(length.margin.geom_tol)));
                let reach = s.rmax() + margin;
                let lo: Vec3 = std::array::from_fn(|i| a[i].min(b[i]) - reach);
                let hi: Vec3 = std::array::from_fn(|i| a[i].max(b[i]) + reach);
                (a, b, reach, lo, hi)
            })
            .collect();
        // Near: a face whose box is apart from all these boxes has no triangle and no edge in reach, and no point of the
        // axis or of the cut in it: every question below is asked of points in these boxes
        let map = Around::new(self);
        let fine = Fine::new(&map, &[num!(mesh.chord.solids_chord)]);
        let near: Vec<bool> = match look {
            Look::Whole => vec![true; self.faces.len()],
            Look::Near => map.boxes().iter().map(|b: &Box3| caps.iter().any(|c| !apart(b, &(c.3, c.4), num!(length.margin.geom_tol)))).collect(),
        };
        let some: Vec<FaceId> = (0..near.len()).filter(|f| near[*f]).map(|f| FaceId(f as u32)).collect();
        let round: Vec<FaceId> = some.iter().copied().filter(|f| !matches!(self.faces[f.0 as usize].surface, Surface::Plane { .. })).collect();
        let mut tris: Vec<[Vec3; 3]> = Vec::new();
        let m = match whole {
            Some(m) => {
                tris.extend(m.triangles.iter().zip(&m.face_of).filter(|(_, f)| !matches!(self.faces[**f as usize].surface, Surface::Plane { .. })).map(|(t, _)| t.map(|i| m.points[i as usize])));
                m
            }
            None => {
                for f in &round {
                    // (what the general mesher cannot do alone the older one, which the first version begins with, may do)
                    let Ok(m) = fine.face(*f) else { return self.plan(Look::Whole, origin, dir, profile) };
                    tris.extend(m.0.triangles());
                }
                self.mesh_edges(num!(mesh.chord.solids_chord), &some)
            }
        };
        for tri in tris {
            for &(a, b, reach, qlo, qhi) in &caps {
                let off = (0..3).any(|i| {
                    let (tl_, th) = (tri[0][i].min(tri[1][i]).min(tri[2][i]), tri[0][i].max(tri[1][i]).max(tri[2][i]));
                    th < qlo[i] || tl_ > qhi[i]
                });
                if !off && seg_tri_dist(a, b, &tri) <= reach {
                    return Err(Refusal::Unsupported);
                }
            }
        }

        // 2. edges: no edge may come into the cylinder (an edge outside the slab does not)
        let mut offending = Vec::new();
        for (k, e) in self.edges.iter().enumerate() {
            let line = matches!(e, Edge::Line { .. });
            let poly = &m.edges[k];
            let near = segs.iter().any(|s| {
                let need = s.rmax() + num!(length.margin.geom_tol) + if line { 0.0 } else { num!(relative.factor_on_tolerance.solids_margin_factor) * num!(mesh.chord.solids_chord) };
                poly.windows(2).any(|w| {
                    seg_axis_dist(m.points[w[0] as usize], m.points[w[1] as usize], origin, d, s.t0 - num!(length.margin.geom_tol), s.t1 + num!(length.margin.geom_tol)) <= need
                })
            });
            if near {
                offending.push(k);
            }
        }
        let plane_of = |f: &Face| match &f.surface {
            Surface::Plane { origin, normal } => Some((*origin, unit3(*normal))),
            _ => None,
        };
        let meets = |p: Vec3, n: Vec3| -> Option<f64> {
            let c = dot3(n, d);
            (c.abs() >= num!(angle.parallel.solids_parallel)).then(|| dot3(n, sub3(p, origin)) / c)
        };
        if !offending.is_empty() {
            for &k in &offending {
                for f in self.faces.iter() {
                    let uses = std::iter::once(&f.outer).chain(f.inner.iter()).any(|l| l.iter().any(|&(e, _)| e.0 as usize == k));
                    let Some((p, n)) = plane_of(f) else { continue };
                    if !uses {
                        continue;
                    }
                    if let Some(t) = meets(p, n) {
                        return Err(if self.face_has_point(&m, f, n, at(t)) { Refusal::TooCloseToEdge } else { Refusal::NotInsideFace });
                    }
                }
            }
            return Err(Refusal::Unsupported);
        }

        // 3. flat faces: where is the cylinder inside a face?
        let mut crossings: Vec<Crossing> = Vec::new();
        for (fi, f) in self.faces.iter().enumerate().filter(|(i, _)| near[*i]) {
            let Some((p, n)) = plane_of(f) else { continue };
            let c = dot3(n, d);
            if c.abs() < num!(angle.parallel.solids_parallel) {
                // the axis runs along the plane: a face that the cylinder meets is not supported
                let dist = dot3(n, sub3(origin, p));
                for s in &segs {
                    if dist.abs() > s.rmax() + num!(length.margin.geom_tol) {
                        continue;
                    }
                    let tp = if s.r0 == s.r1 {
                        0.5 * (s.t0 + s.t1)
                    } else if s.r0 > s.r1 {
                        s.t0
                    } else {
                        s.t1
                    };
                    let probe = sub3(at(tp), scale3(n, dist));
                    if self.face_has_point(&m, f, n, probe) {
                        return Err(Refusal::Unsupported);
                    }
                }
                continue;
            }
            let tc = dot3(n, sub3(p, origin)) / c;
            let np = norm3(perp3(n, d));
            let exit = c > 0.0;
            if np < num!(angle.square.solids_square) {
                if tc < tf - num!(length.lies_on.geom_tol) || tc > tl + num!(length.lies_on.geom_tol) {
                    continue;
                }
                if !self.face_has_point(&m, f, n, at(tc)) {
                    continue;
                }
                // the profile ends on the face: from the material side nothing is cut
                if (tc - tf).abs() <= num!(length.lies_on.geom_tol) && exit {
                    continue;
                }
                if (tc - tl).abs() <= num!(length.lies_on.geom_tol) && !exit {
                    continue;
                }
                if steps.iter().any(|&ts| (ts - tc).abs() <= num!(length.lies_on.geom_tol)) {
                    return Err(Refusal::Unsupported);
                }
                crossings.push(Crossing { face: fi, normal: n, t: tc, exit, tilted: false, r: r_at(tc) });
            } else {
                // the cut is an ellipse; u(t) > 0 where the cut of the plane reaches the
                // profile (a length along the axis), concave on every piece
                let cabs = c.abs();
                let mut touching: Vec<(usize, f64)> = Vec::new();
                for (i, s) in segs.iter().enumerate() {
                    let u = |t: f64| np * s.r_at(t) / cabs - (t - tc).abs();
                    let mut best = (u(s.t0), s.t0);
                    for t in [s.t1, tc] {
                        if t >= s.t0 && t <= s.t1 && u(t) > best.0 {
                            best = (u(t), t);
                        }
                    }
                    if best.0 >= -num!(length.lies_on.geom_tol) {
                        touching.push((i, best.1));
                    }
                }
                if touching.is_empty() {
                    continue;
                }
                let u0 = scale3(perp3(n, d), 1.0 / np);
                let inside = touching.iter().any(|&(_, ts)| {
                    let probe = add3(at(ts), scale3(u0, (tc - ts) * c / np));
                    self.face_has_point(&m, f, n, probe)
                });
                if !inside {
                    continue;
                }
                // only a cylinder piece may cross, the whole cut inside it, clear of its ends
                let ok = touching.len() == 1 && {
                    let s = &segs[touching[0].0];
                    let w = np * s.r0 / cabs;
                    s.r0 == s.r1 && tc - w > s.t0 + num!(length.contact.geom_tol) && tc + w < s.t1 - num!(length.contact.geom_tol)
                };
                if !ok {
                    return Err(Refusal::Unsupported);
                }
                crossings.push(Crossing { face: fi, normal: n, t: tc, exit, tilted: true, r: segs[touching[0].0].r0 });
            }
        }
        crossings.sort_by(|x, y| x.t.partial_cmp(&y.t).unwrap_or(std::cmp::Ordering::Equal));
        if crossings.windows(2).any(|w| w[1].t - w[0].t <= num!(length.same_point.geom_tol)) {
            return Err(Refusal::Unsupported);
        }

        // 4. the walls
        let mut inside = match crossings.first() {
            Some(c) => c.exit,
            None => {
                let p = at(0.5 * (tf + tl));
                if if look == Look::Whole { point_in_mesh(&m, p) } else if let Ok(is) = point_in_body(&fine, p) { is } else { return self.plan(Look::Whole, origin, dir, profile) } {
                    // inside material from end to end, no face crossed: a closed cavity
                    return Err(Refusal::Unsupported);
                }
                return Ok(Plan { d, pts, crossings, walls: Vec::new() });
            }
        };
        let mut walls: Vec<(End, End)> = Vec::new();
        let mut open = if inside { Some(End::Floor(tf, pts[0][1])) } else { None };
        for (k, c) in crossings.iter().enumerate() {
            if c.exit != inside {
                return Err(Refusal::Unsupported);
            }
            if inside {
                walls.push((open.take().unwrap_or(End::Floor(tf, pts[0][1])), End::Cross(k)));
            } else {
                open = Some(End::Cross(k));
            }
            inside = !inside;
        }
        if inside {
            walls.push((open.take().unwrap_or(End::Floor(tl, pts[pts.len() - 1][1])), End::Floor(tl, pts[pts.len() - 1][1])));
        }
        Ok(Plan { d, pts, crossings, walls })
    }
}
