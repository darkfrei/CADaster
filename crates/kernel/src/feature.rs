// boss and pocket: a vertical extrusion standing on, or sunk into, a flat face

use crate::geom::*;
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::region::flat_of;
use crate::validate::{check_path, finite, positive};

impl Body {
    /// adds material: the outline standing on `face`, pulled `height` along its outward normal
    pub fn boss(&mut self, face: FaceId, outline: &Outline, height: f64) -> Result<FaceId, Refusal> {
        self.feature(face, outline, height, true)
    }

    /// removes material: the outline sunk `depth` into the body from `face`
    pub fn pocket(&mut self, face: FaceId, outline: &Outline, depth: f64) -> Result<FaceId, Refusal> {
        self.feature(face, outline, depth, false)
    }

    // every refusal is decided before the first push
    fn feature(&mut self, face: FaceId, o: &Outline, len: f64, add: bool) -> Result<FaceId, Refusal> {
        let f = self.faces.get(face.0 as usize).ok_or(Refusal::NoSuchFace)?;
        if !len.is_finite() || !finite(o) {
            return Err(Refusal::NotFinite);
        }
        if len <= 0.0 || !positive(o) {
            return Err(Refusal::NotPositive);
        }
        let (z0, s) = flat_of(f).ok_or(Refusal::Unsupported)?;
        check_path(o)?;
        self.check_outline(f, o)?;
        if !add {
            match self.room_ahead(z0, -s, o) {
                Some(room) if len < room - TOL => {}
                _ => return Err(Refusal::TooDeep),
            }
        }
        let z1 = if add { z0 + s * len } else { z0 - s * len };
        Ok(match o {
            Outline::Circle { center, radius } => self.build_round(face, *center, *radius, (z0, z1), s, add),
            Outline::Path(p) => self.build_path(face, p, (z0, z1), s, add),
        })
    }

    // one cylinder wall; the base circle goes into `face` as an inner loop
    fn build_round(&mut self, face: FaceId, c: [f64; 2], r: f64, z: (f64, f64), s: f64, add: bool) -> FaceId {
        let (et, eb, _) = self.add_circle_wall(c, r, z.0.min(z.1), z.0.max(z.1), !add);
        let (base, far) = if z.0 > z.1 { (et, eb) } else { (eb, et) };
        self.faces[face.0 as usize].inner.push(vec![(base, s > 0.0)]);
        self.add_end(vec![(far, s < 0.0)], z.1, s)
    }

    // one plane wall per side; outline taken counter-clockwise about the normal of `face`
    fn build_path(&mut self, face: FaceId, p: &[[f64; 2]], z: (f64, f64), s: f64, add: bool) -> FaceId {
        let mut pts = p.to_vec();
        if signed_area(&pts) * s < 0.0 {
            pts.reverse();
        }
        let n = pts.len();
        let at = |b: &mut Body, h: f64| -> Vec<VertexId> { pts.iter().map(|q| b.push_vertex([q[0], q[1], h])).collect() };
        let (vb, vt) = (at(self, z.0), at(self, z.1));
        let line = |b: &mut Body, x: VertexId, y: VertexId| b.push_edge(Edge::Line { from: x, to: y });
        let eb: Vec<EdgeId> = (0..n).map(|i| line(self, vb[i], vb[(i + 1) % n])).collect();
        let et: Vec<EdgeId> = (0..n).map(|i| line(self, vt[i], vt[(i + 1) % n])).collect();
        let ev: Vec<EdgeId> = (0..n).map(|i| line(self, vb[i], vt[i])).collect();
        // wall normals point out of a boss and into a pocket
        let k = if add { s } else { -s };
        for i in 0..n {
            let j = (i + 1) % n;
            let d = [pts[j][0] - pts[i][0], pts[j][1] - pts[i][1]];
            let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
            let mut f = plane_face([pts[i][0], pts[i][1], z.0], [k * d[1] / len, -k * d[0] / len, 0.0]);
            f.outer = vec![(eb[i], false), (ev[j], false), (et[i], true), (ev[i], true)];
            self.push_face(f);
        }
        self.faces[face.0 as usize].inner.push(eb.iter().rev().map(|&e| (e, true)).collect());
        self.add_end(et.iter().map(|&e| (e, false)).collect(), z.1, s)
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
