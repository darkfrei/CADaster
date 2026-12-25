// boss and pocket: a vertical extrusion standing on, or sunk into, a flat face

use crate::bent;
use crate::fillet::Look;
use crate::geom::*;
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::region::flat_of;
use crate::taper::{check_draft, far_outline, leaning_walls, shift};
use crate::validate::{check_path, finite, positive};

impl Body {
    /// adds material: the outline standing on `face`, pulled `height` along its outward normal
    pub fn boss(&mut self, face: FaceId, outline: &Outline, height: f64) -> Result<FaceId, Refusal> {
        self.feature(Look::Near, face, outline, height, 0.0, true)
    }

    /// removes material: the outline sunk `depth` into the body from `face`
    pub fn pocket(&mut self, face: FaceId, outline: &Outline, depth: f64) -> Result<FaceId, Refusal> {
        self.feature(Look::Near, face, outline, depth, 0.0, false)
    }

    /// boss with leaning walls: positive draft narrows towards the cap
    pub fn boss_tapered(&mut self, face: FaceId, outline: &Outline, height: f64, draft_deg: f64) -> Result<FaceId, Refusal> {
        self.feature(Look::Near, face, outline, height, draft_deg, true)
    }

    /// pocket with leaning walls: positive draft narrows towards the floor
    pub fn pocket_tapered(&mut self, face: FaceId, outline: &Outline, depth: f64, draft_deg: f64) -> Result<FaceId, Refusal> {
        self.feature(Look::Near, face, outline, depth, draft_deg, false)
    }

    // the direct code first; what it refuses for the form of the part goes to the local boolean
    pub(crate) fn feature(&mut self, look: Look, face: FaceId, o: &Outline, len: f64, draft_deg: f64, add: bool) -> Result<FaceId, Refusal> {
        match self.feature_direct(look, face, o, len, draft_deg, add) {
            Err(r @ (Refusal::Unsupported | Refusal::TooDeep)) => self.feature_local(look, face, o, len, draft_deg, add).map_err(|_| r),
            r => r,
        }
    }

    // every refusal is decided before the first push
    fn feature_direct(&mut self, look: Look, face: FaceId, o: &Outline, len: f64, draft_deg: f64, add: bool) -> Result<FaceId, Refusal> {
        let f = self.faces.get(face.0 as usize).ok_or(Refusal::NoSuchFace)?;
        // a hole or boss on a screw body would cut the twisting walls somewhere in the middle
        if self.has_screw() {
            return Err(Refusal::Unsupported);
        }
        // a face with an elliptic hole (cut by a tilted drill): not looked at
        if self.face_has_ellipse(f) {
            return Err(Refusal::Unsupported);
        }
        if !len.is_finite() || !finite(o) || !draft_deg.is_finite() {
            return Err(Refusal::NotFinite);
        }
        if len <= 0.0 || !positive(o) {
            return Err(Refusal::NotPositive);
        }
        check_draft(draft_deg)?;
        let (z0, s) = flat_of(f).ok_or(Refusal::Unsupported)?;
        check_path(o)?;
        self.check_outline(f, o)?;
        // the far end: the outline moved inward (outward for a negative draft)
        let delta = shift(len, draft_deg);
        let far = if delta == 0.0 { o.clone() } else { far_outline(o, delta)? };
        if delta < 0.0 {
            self.check_wide_end(f, &far, z0, s, add)?;
        }
        if !add {
            // a sideways drilled hole under the face may run through the column that is cut
            let (b0, b1) = (o.bbox(), far.bbox());
            let bx = [b0[0].min(b1[0]), b0[1].min(b1[1]), b0[2].max(b1[2]), b0[3].max(b1[3])];
            if self.drill_walls_in_box(bx, z0, z0 - s * len) {
                return Err(Refusal::Unsupported);
            }
            // the wider of the two outlines must have room
            let wide = if delta < 0.0 { &far } else { o };
            match self.room_ahead(z0, -s, wide) {
                Some(room) if len < room - num!(length.contact.geom_tol) => {}
                // no flat face ahead at all: the sloped or round one is found below
                None if !self.upright() => {}
                _ => return Err(Refusal::TooDeep),
            }
        }
        // sloped and round faces are not seen by the test above; a boss was never tested
        // against what stands in its way
        let z1 = if add { z0 + s * len } else { z0 - s * len };
        let wide = if delta < 0.0 { &far } else { o };
        let doubt = !self.upright() || (add && self.room_ahead(z0, s, wide).map_or(false, |room| len >= room - num!(length.contact.geom_tol)));
        if doubt && !(if look == Look::Whole { self.column_free(face.0 as usize, wide, z0, z1) } else { self.column_free_near(face.0 as usize, wide, z0, z1) })? {
            return Err(Refusal::Unsupported);
        }
        Ok(match (o, &far) {
            (Outline::Circle { center, radius }, Outline::Circle { radius: r1, .. }) => {
                self.build_round(face, *center, (*radius, *r1), (z0, z1), s, add)
            }
            (Outline::Path(p), Outline::Path(q)) => self.build_path(face, p, q, (z0, z1), s, add),
            (Outline::Bent { start, sides }, Outline::Bent { .. }) => self.build_bent(face, &bent::segs(*start, sides), (z0, z1), s, add),
            _ => return Err(Refusal::Unsupported),
        })
    }

    // a draft that widens the far end: the wide end must provably stay clear of the body
    // (boss) or inside the material (pocket); otherwise Unsupported
    fn check_wide_end(&self, face: &Face, wide: &Outline, z0: f64, s: f64, add: bool) -> Result<(), Refusal> {
        if add {
            // nothing of the body may lie beyond the base plane, in the growth direction
            if self.vertices.iter().any(|v| s * (v[2] - z0) > num!(length.lies_on.geom_tol)) {
                return Err(Refusal::Unsupported);
            }
            return Ok(());
        }
        // a pocket: the material under the face must be a straight column. no leaning wall
        // anywhere, and the wide end inside the face region
        let leaning = self.faces.iter().any(|f| match &f.surface {
            Surface::Plane { normal, .. } => normal[2].abs() > num!(angle.parallel.solids) && (normal[2].abs() - 1.0).abs() > num!(angle.parallel.solids),
            Surface::Cylinder { axis, .. } => axis[0] != 0.0 || axis[1] != 0.0,
            Surface::Cone { .. } | Surface::Screw { .. } | Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spline(_) => true,
        });
        if leaning || self.check_outline(face, wide).is_err() {
            return Err(Refusal::Unsupported);
        }
        Ok(())
    }

    // one wall, cylinder or cone; the base circle goes into `face` as an inner loop. `r` is
    // the radius at the base and at the far end
    fn build_round(&mut self, face: FaceId, c: [f64; 2], r: (f64, f64), z: (f64, f64), s: f64, add: bool) -> FaceId {
        let (et, eb, _) = if r.0 == r.1 {
            self.add_circle_wall(c, r.0, z.0.min(z.1), z.0.max(z.1), !add)
        } else {
            let radii = if z.0 < z.1 { r } else { (r.1, r.0) };
            self.add_cone_wall(c, radii, (z.0.min(z.1), z.0.max(z.1)), !add)
        };
        let (base, far) = if z.0 > z.1 { (et, eb) } else { (eb, et) };
        self.faces[face.0 as usize].inner.push(vec![(base, s > 0.0)]);
        self.add_end(vec![(far, s < 0.0)], z.1, s)
    }

    // one plane wall per side; outline taken counter-clockwise about the normal of `face`;
    // `q` is the far outline in the same point order as `p`
    fn build_path(&mut self, face: FaceId, p: &[[f64; 2]], q: &[[f64; 2]], z: (f64, f64), s: f64, add: bool) -> FaceId {
        let (mut p, mut q) = (p.to_vec(), q.to_vec());
        if signed_area(&p) * s < 0.0 {
            p.reverse();
            q.reverse();
        }
        let (far, base) = leaning_walls(self, &p, &q, z, s, add);
        self.faces[face.0 as usize].inner.push(base);
        self.add_end(far, z.1, s)
    }

    // as build_path for lines and arcs; the walls stand to the right of the travel for a boss
    // on an upward face (and for a pocket on a downward one)
    fn build_bent(&mut self, face: FaceId, g: &[bent::Seg], z: (f64, f64), s: f64, add: bool) -> FaceId {
        let g = if bent::area(g) * s < 0.0 { bent::reverse(g) } else { g.to_vec() };
        let k = if add { s } else { -s };
        let (far, base) = bent::add_walls(self, &g, z, k > 0.0);
        self.faces[face.0 as usize].inner.push(base);
        self.add_end(far, z.1, s)
    }

    // the cap of a boss or the floor of a pocket: normal as `face`, at height z
    fn add_end(&mut self, outer: Loop, z: f64, s: f64) -> FaceId {
        let mut f = plane_face([0.0, 0.0, z], [0.0, 0.0, s]);
        f.outer = outer;
        self.push_face(f)
    }
}

fn plane_face(origin: Vec3, normal: Vec3) -> Face {
    Face { surface: Surface::Plane { origin, normal }, outward: true, outer: Vec::new(), inner: Vec::new() }
}
