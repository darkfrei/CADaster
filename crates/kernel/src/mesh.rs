// watertight triangle mesh: edges are sampled once, faces share the samples

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::triangulate::triangulate;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub points: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    pub face_of: Vec<u32>,
    pub edges: Vec<Vec<u32>>,
}

impl Body {
    /// `chord` is the largest distance between a circle and its polygon
    pub fn mesh(&self, chord: f64) -> Mesh {
        let mut m = Mesh { points: self.vertices.clone(), ..Mesh::default() };
        for e in &self.edges {
            let poly = self.sample_edge(e, chord, &mut m.points);
            m.edges.push(poly);
        }
        for (i, f) in self.faces.iter().enumerate() {
            match &f.surface {
                Surface::Plane { normal, .. } => self.mesh_plane(f, *normal, &m.edges, &m.points, &mut m.triangles),
                Surface::Cylinder { axis, .. } => self.mesh_cylinder(f, *axis, &m.edges, &mut m.triangles),
            }
            m.face_of.resize(m.triangles.len(), i as u32);
        }
        m
    }

    fn sample_edge(&self, e: &Edge, chord: f64, points: &mut Vec<[f64; 3]>) -> Vec<u32> {
        match e {
            Edge::Line { from, to } => vec![from.0, to.0],
            Edge::Circle { center, axis, radius, vertex } => {
                let n = circle_segments(*radius, chord);
                let u = sub3(self.pos(*vertex), *center);
                let w = cross3(*axis, u);
                let mut ids = vec![vertex.0];
                for k in 1..n {
                    let t = std::f64::consts::TAU * k as f64 / n as f64;
                    let (s, c) = t.sin_cos();
                    ids.push(points.len() as u32);
                    points.push([
                        center[0] + u[0] * c + w[0] * s,
                        center[1] + u[1] * c + w[1] * s,
                        center[2] + u[2] * c + w[2] * s,
                    ]);
                }
                ids.push(vertex.0);
                ids
            }
        }
    }

    // the points of a loop in walking order, the closing point left out
    fn loop_points(&self, l: &Loop, edges: &[Vec<u32>]) -> Vec<u32> {
        let mut ids = Vec::new();
        for &(e, rev) in l {
            let poly = &edges[e.0 as usize];
            if rev {
                ids.extend(poly[1..].iter().rev());
            } else {
                ids.extend(&poly[..poly.len() - 1]);
            }
        }
        ids
    }

    fn mesh_plane(&self, f: &Face, n: Vec3, edges: &[Vec<u32>], points: &[[f64; 3]], tris: &mut Vec<[u32; 3]>) {
        let (u, v) = plane_basis(n);
        let mut ids: Vec<u32> = Vec::new();
        let mut local: Vec<[f64; 2]> = Vec::new();
        let mut starts = Vec::new();
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            starts.push(local.len());
            for id in self.loop_points(l, edges) {
                let p = points[id as usize];
                local.push([dot3(p, u), dot3(p, v)]);
                ids.push(id);
            }
        }
        for t in triangulate(&local, &starts) {
            tris.push([ids[t[0] as usize], ids[t[1] as usize], ids[t[2] as usize]]);
        }
    }

    fn mesh_cylinder(&self, f: &Face, axis: Vec3, edges: &[Vec<u32>], tris: &mut Vec<[u32; 3]>) {
        let (Some(a), Some(b)) = (f.outer.first(), f.inner.first().and_then(|l| l.first())) else { return };
        let (ra, rb) = (&edges[a.0 .0 as usize], &edges[b.0 .0 as usize]);
        let height = |e: EdgeId| match &self.edges[e.0 as usize] {
            Edge::Circle { center, .. } => dot3(*center, axis),
            _ => 0.0,
        };
        let (low, high) = if height(a.0) < height(b.0) { (ra, rb) } else { (rb, ra) };
        let n = low.len().min(high.len()) - 1;
        for i in 0..n {
            let j = (i + 1) % n;
            let (b0, b1, t0, t1) = (low[i], low[j], high[i], high[j]);
            if f.outward {
                tris.push([b0, b1, t1]);
                tris.push([b0, t1, t0]);
            } else {
                tris.push([b0, t1, b1]);
                tris.push([b0, t0, t1]);
            }
        }
    }
}

fn circle_segments(radius: f64, chord: f64) -> usize {
    let chord = if chord.is_finite() && chord > 0.0 { chord } else { 0.05 };
    let ratio = (1.0 - chord / radius).clamp(-1.0, 1.0);
    let n = (std::f64::consts::PI / ratio.acos()).ceil();
    (n as usize).clamp(8, 200_000)
}

// two unit vectors u, v with u x v = n
fn plane_basis(n: Vec3) -> (Vec3, Vec3) {
    let helper = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let c = cross3(helper, n);
    let l = dot3(c, c).sqrt();
    let u = [c[0] / l, c[1] / l, c[2] / l];
    (u, cross3(n, u))
}
