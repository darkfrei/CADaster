// the general mesher on spline surfaces (stage 7 of the STEP reader): the face is triangulated in the
// parameters (u, v) of its surface, each stretched so that a step the chord allows has length 1 both
// ways. The distance of a triangle is measured to the surface itself.

use crate::cdt::P2;
use crate::chart::Laid;
use crate::geom::{dot3, sub3};
use crate::mesh_any::Fill;
use crate::model::*;
use crate::refusal::Refusal;
use crate::spline_face::Trimmed;
use crate::spline_surface::{Patch, SplineSurface};
use crate::{plane, space};

/// a spline surface laid flat: (a u, b v)
pub(crate) struct Net<'a> {
    pub patch: Patch<'a>,
    pub a: [f64; 2],
}

impl Net<'_> {
    fn back(&self, f: P2) -> P2 {
        [f[0] / self.a[0], f[1] / self.a[1]]
    }
}

impl Laid for Net<'_> {
    fn point(&self, f: P2) -> Vec3 {
        self.patch.spot(self.back(f))
    }
    fn gap(&self, p: Vec3, near: P2, limit: f64) -> f64 {
        // the part of the difference along the normal: right when the place is; else its true foot
        let q = self.back(near);
        let j = self.patch.first(q);
        let (n, d) = (j.cross(), sub3(p, j.p));
        let l = space::len(n);
        if l > num!(angle.parallel.model) * self.patch.unit_area() && dot3(d, n).abs() <= limit * l {
            return dot3(d, n).abs() / l;
        }
        self.patch.foot(p, q, None).2
    }
    fn turn(&self, _: P2, _: P2) -> f64 {
        0.0
    }
    fn view(&self, f: P2) -> Option<Vec3> {
        Some(self.patch.normal(self.back(f)))
    }
    fn normal(&self, _: Vec3) -> Vec3 {
        [0.0; 3]
    }
    fn is_plane(&self) -> bool {
        false
    }
    fn stretched(&self) -> bool {
        true
    }
    fn faces_up(&self) -> bool {
        true
    }
}

impl SplineSurface {
    /// the curvature along u and along v (1/mm), most of the patch being less bent, and the length of
    /// one unit of u and v
    pub(crate) fn bends(&self, patch: &Patch) -> ([f64; 2], [f64; 2]) {
        let mut k: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
        for i in 0..int!(samples.along.mesh_bends) {
            for j in 0..int!(samples.along.mesh_bends) {
                let q = [0, 1].map(|k| patch.lo[k] + (patch.hi[k] - patch.lo[k]) * ([i, j][k] as f64 + 0.5) / 9.0);
                let (e, n) = (patch.jet(q), patch.normal(q));
                for (list, (d, dd)) in k.iter_mut().zip([(e.u, e.uu), (e.v, e.vv)]) {
                    let l = dot3(d, d);
                    if l > 0.0 {
                        list.push((dot3(dd, n) / l).abs());
                    }
                }
            }
        }
        let high = k.map(|mut l| {
            l.sort_by(f64::total_cmp);
            l.get(l.len() * 9 / 10).copied().unwrap_or(0.0)
        });
        (high, [0, 1].map(|k| patch.size[k] / (patch.hi[k] - patch.lo[k])))
    }
}

impl Body {
    /// the radius that a spline face's chord follows (infinite when it is flat)
    pub(crate) fn spline_radius(&self, s: &SplineSurface) -> f64 {
        let (k, _) = s.bends(&Patch::new(s));
        1.0 / k[0].max(k[1])
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn mesh_face_spline(&self, f: &Face, s: &SplineSurface, chord: f64, scale: f64, edges: &[Vec<u32>], points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>, how: Fill, seen: &dyn Fn(&Trimmed)) -> Result<(), Refusal> {
        macro_rules! bad {
            () => {
                return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()))
            };
        }
        // (the reader has checked the edges against the file's own uncertainty)
        let Ok(t) = self.trimmed_kept(f, s, num!(length.contact.spline_far)) else { bad!() };
        seen(&t);
        let (bend, unit) = s.bends(&t.patch);
        let a = [0, 1].map(|k| {
            let range = (t.patch.hi[k] - t.patch.lo[k]).max(num!(guard.division.mesh));
            let steps = (range * unit[k] * (bend[k] / (8.0 * chord)).sqrt()).clamp(num!(mesh.segments.mesh_mesh_face_spline), num!(mesh.segments.mesh_mesh_face_spline_2));
            steps / range
        });
        let (mut ids, mut flat): (Vec<Vec<u32>>, Vec<Vec<P2>>) = (Vec::new(), Vec::new());
        for l in &t.loops {
            let (mut li, mut lf) = (Vec::new(), Vec::new());
            for (i, side) in l.iter().enumerate() {
                let poly = &edges[side.edge.0 as usize];
                let at: Vec<Vec3> = poly.iter().map(|&k| points[k as usize]).collect();
                let mut uv = side.follow(&t.patch, &at);
                let mut id = poly.clone();
                if side.rev {
                    uv.reverse();
                    id.reverse();
                }
                let n = l.len();
                let next = &l[(i + 1) % n];
                // one vertex, one place: that of the edge that starts there; two at a point drawn together
                let last = uv.len() - 1;
                let shared = same_place(&t.patch, side, next);
                // the end is written by the next edge, unless it starts elsewhere on the surface
                let upto = if shared { last } else { last + 1 };
                // an edge inside the patch may run into a corner beside another one, nearer to it than numbers
                // tell (a cusp): all of it but its ends is set a hair's breadth out of the face, which opens the cusp
                let mut lay: Vec<P2> = uv.iter().map(|q| [q[0] * a[0], q[1] * a[1]]).collect();
                if side.fix.is_none() {
                    let hair = if f.outward { -num!(march.nudge.mesh_mesh_face_spline) } else { num!(march.nudge.mesh_mesh_face_spline) };
                    let was = lay.clone();
                    for k in 1..last {
                        let d = [was[k + 1][0] - was[k - 1][0], was[k + 1][1] - was[k - 1][1]];
                        let l = plane::len(d);
                        if l > 0.0 {
                            lay[k] = [was[k][0] - hair * d[1] / l, was[k][1] + hair * d[0] / l];
                        }
                    }
                }
                li.extend_from_slice(&id[..upto]);
                lf.extend_from_slice(&lay[..upto]);
            }
            ids.push(li);
            flat.push(lf);
        }
        let net = Net { patch: Patch::new(s), a };
        let mut done = self.fill_flat(f, &net, &ids, &flat, &[], chord, scale, points, tris, how);
        if done.is_err() && how == Fill::Fine && ids.len() == 1 {
            // a sliver, or an outline that doubles back on itself within the file's uncertainty: no order in
            // (u, v) to go by
            let wide = t.widest().0;
            if let Some(out) = zipped(&ids[0], points, &t.patch, num!(mesh.heuristic.mesh_mesh_face_spline) * chord + 2.0 * wide) {
                tris.extend(out);
                done = Ok(());
            }
        }
        if done.is_err() && std::env::var_os("CADASTER_TRACE").is_some() {
            eprintln!("spline face: range {:?} {:?} size {:?}", t.patch.lo, t.patch.hi, t.patch.size);
            for side in t.loops.iter().flatten() {
                eprintln!("  edge {:?} rev {} from {:?} to {:?} held {:?} gap {:.2e}", side.edge, side.rev, side.ends().0, side.ends().1, side.fix, side.gap);
            }
        }
        done
    }
}

// the polygon filled between its own corners; None when that cannot be or a triangle is farther than `most`
// from the surface
fn zipped(ids: &[u32], points: &[Vec3], patch: &Patch, most: f64) -> Option<Vec<[u32; 3]>> {
    let mut l = ids.to_vec();
    l.dedup();
    if l.first() == l.last() {
        l.pop();
    }
    let out = crate::mesh_any::least_area(&l, points)?;
    let near = |t: &[u32; 3]| {
        let mid: Vec3 = std::array::from_fn(|c| t.iter().map(|&i| points[i as usize][c]).sum::<f64>() / 3.0);
        patch.feet_soon(mid, 0.0).first().is_some_and(|x| x.1 <= most)
    };
    out.iter().all(near).then_some(out)
}

// do two edges of a loop meet at one place in (u, v); not so at a point drawn together, which they reach at
// two places
fn same_place(patch: &Patch, a: &crate::spline_face::Side, b: &crate::spline_face::Side) -> bool {
    let (p, q) = (a.ends().1, b.ends().0);
    (0..2).all(|k| (p[k] - q[k]).abs() <= num!(param.inside.mesh_same_place) * (patch.hi[k] - patch.lo[k]))
}
