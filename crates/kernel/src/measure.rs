// exact volume and area, and the closed-model check

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;
use std::f64::consts::PI;

impl Body {
    /// signed volume by the divergence theorem, exact for planes and cylinders
    pub fn volume(&self) -> f64 {
        self.faces.iter().map(|f| self.face_volume(f)).sum()
    }

    pub fn area(&self) -> f64 {
        self.faces.iter().map(|f| self.face_area(f)).sum()
    }

    fn face_volume(&self, f: &Face) -> f64 {
        match &f.surface {
            Surface::Plane { origin, normal } => dot3(*origin, *normal) * self.plane_area(f, *normal) / 3.0,
            Surface::Cylinder { axis, radius, .. } => {
                let sign = if f.outward { 1.0 } else { -1.0 };
                sign * 2.0 / 3.0 * PI * radius * radius * self.cylinder_length(f, *axis)
            }
        }
    }

    fn face_area(&self, f: &Face) -> f64 {
        match &f.surface {
            Surface::Plane { normal, .. } => self.plane_area(f, *normal),
            Surface::Cylinder { axis, radius, .. } => 2.0 * PI * radius * self.cylinder_length(f, *axis),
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
        if l.len() == 1 {
            if let Edge::Circle { radius, axis, .. } = &self.edges[l[0].0 .0 as usize] {
                let sign = if l[0].1 { -1.0 } else { 1.0 };
                return sign * PI * radius * radius * dot3(*axis, n);
            }
        }
        let Some(&(e0, r0)) = l.first() else { return 0.0 };
        let p0 = self.pos(self.edge_ends(e0, r0).0);
        let mut acc = [0.0; 3];
        for &(e, r) in l {
            let (a, b) = self.edge_ends(e, r);
            let c = cross3(sub3(self.pos(a), p0), sub3(self.pos(b), p0));
            acc = [acc[0] + c[0], acc[1] + c[1], acc[2] + c[2]];
        }
        0.5 * dot3(acc, n)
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
        if self.faces.is_empty() || chi > 2 || chi % 2 != 0 {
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
