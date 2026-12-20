// shared helpers for the integration tests
#![allow(dead_code)]

use cadaster_kernel::{Body, Mesh, Outline};
use std::collections::HashMap;
use std::f64::consts::PI;

pub fn rect(w: f64, h: f64) -> Outline {
    Outline::Path(vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]])
}

pub fn circle(x: f64, y: f64, r: f64) -> Outline {
    Outline::Circle { center: [x, y], radius: r }
}

pub fn square(x: f64, y: f64, s: f64) -> Outline {
    Outline::Path(vec![[x, y], [x + s, y], [x + s, y + s], [x, y + s]])
}

pub fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

pub fn disc(r: f64) -> f64 {
    PI * r * r
}

// every undirected edge twice, and every directed edge once with its reverse once
pub fn assert_closed(m: &Mesh) {
    let mut und: HashMap<(u32, u32), u32> = HashMap::new();
    let mut dir: HashMap<(u32, u32), u32> = HashMap::new();
    for t in &m.triangles {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            *und.entry((a.min(b), a.max(b))).or_default() += 1;
            *dir.entry((a, b)).or_default() += 1;
        }
    }
    assert!(und.values().all(|&c| c == 2), "an edge is not used exactly twice");
    assert!(dir.values().all(|&c| c == 1), "a directed edge repeats");
    assert_eq!(m.face_of.len(), m.triangles.len());
}

pub fn mesh_volume(m: &Mesh) -> f64 {
    let mut v = 0.0;
    for t in &m.triangles {
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        v += a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
    }
    v / 6.0
}

pub fn mesh_area(m: &Mesh) -> f64 {
    let mut s = 0.0;
    for t in &m.triangles {
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        s += 0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    }
    s
}

pub fn counts(b: &Body) -> (usize, usize, usize) {
    (b.vertices.len(), b.edges.len(), b.faces.len())
}

// small seeded generator (xorshift64*)
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let x = self.0.wrapping_mul(0x2545F4914F6CDD1D);
        (x >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}
