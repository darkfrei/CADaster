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

/// the volume of a profile [t, r] turned about the line o + t d that lies in the boxes, by a sum
/// over points (good to about 1 % of the turned body)
#[allow(dead_code)]
pub fn turned_in_boxes(boxes: &[([f64; 3], [f64; 3])], o: [f64; 3], d: [f64; 3], profile: &[[f64; 2]]) -> f64 {
    turned_on_grid(boxes, o, d, profile, (240, 24, 48))
}

fn turned_on_grid(boxes: &[([f64; 3], [f64; 3])], o: [f64; 3], d: [f64; 3], profile: &[[f64; 2]], grid: (usize, usize, usize)) -> f64 {
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let d = d.map(|x| x / l);
    let s = if d[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let u = cross(s, d);
    let k = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
    let u = u.map(|x| x / k);
    let v = cross(d, u);
    let (nt, nr, na) = grid;
    let mut sum = 0.0;
    for w in profile.windows(2) {
        let (h, r0, r1) = (w[1][0] - w[0][0], w[0][1], w[1][1]);
        for i in 0..nt {
            let q = (i as f64 + 0.5) / nt as f64;
            let (t, big) = (w[0][0] + h * q, r0 + (r1 - r0) * q);
            for j in 0..nr {
                let r = big * (j as f64 + 0.5) / nr as f64;
                let part = h / nt as f64 * big / nr as f64 * r * std::f64::consts::TAU / na as f64;
                for a in 0..na {
                    let (s, c) = (std::f64::consts::TAU * (a as f64 + 0.31) / na as f64).sin_cos();
                    let p: [f64; 3] = std::array::from_fn(|i| o[i] + t * d[i] + r * (c * u[i] + s * v[i]));
                    if boxes.iter().any(|(lo, hi)| (0..3).all(|i| p[i] > lo[i] && p[i] < hi[i])) {
                        sum += part;
                    }
                }
            }
        }
    }
    sum
}

/// a hole that the direct code refused and the local boolean made: is what is gone what the sum
/// over points says (the formula of the axis does not hold where the hole crosses an edge)
#[allow(dead_code)]
pub fn hole_fits(lost: f64, boxes: &[([f64; 3], [f64; 3])], o: [f64; 3], d: [f64; 3], profile: &[[f64; 2]]) -> bool {
    let whole: f64 = profile.windows(2).map(|w| std::f64::consts::PI * (w[1][0] - w[0][0]) * w[0][1].max(w[1][1]).powi(2)).sum();
    (lost - turned_in_boxes(boxes, o, d, profile)).abs() < 0.01 * whole.min(20.0 * lost) + 1e-3
        // a sliver: the coarse grid does not see it
        || (lost < 0.02 * whole && (lost - turned_on_grid(boxes, o, d, profile, (400, 400, 400))).abs() < 0.05 * lost + 1e-4)
}

/// a hole that was "not supported yet" before the local boolean: refused with the body untouched,
/// or right by the sum over points. The body is as before afterwards.
#[allow(dead_code)]
pub fn bore_or_refuse(b: &mut Body, boxes: &[([f64; 3], [f64; 3])], o: [f64; 3], d: [f64; 3], profile: &[[f64; 2]]) {
    let c = b.clone();
    match b.bore(o, d, profile) {
        Err(e) => {
            assert_eq!(e, cadaster_kernel::Refusal::Unsupported);
            assert_eq!(*b, c);
        }
        Ok(_) => {
            b.check().unwrap();
            assert_closed(&b.mesh(0.05));
            assert!(rel(mesh_volume(&b.mesh(0.01)), b.volume()) < 1e-2);
            let lost = c.volume() - b.volume();
            assert!(hole_fits(lost, boxes, o, d, profile), "{lost} {}", turned_in_boxes(boxes, o, d, profile));
            *b = c;
        }
    }
}

/// cut, common and fuse of a pair that was refused before the local boolean: sound, and the
/// volumes add up
#[allow(dead_code)]
pub fn sums_hold(a: &Body, b: &Body) {
    use cadaster_kernel::{combine, Combine, Refusal};
    let v = [Combine::Cut, Combine::Common, Combine::Fuse].map(|h| match combine(a, b, h) {
        Ok(r) => {
            r.check().unwrap();
            assert_closed(&r.mesh(0.05));
            Some(r.volume())
        }
        Err(e) => {
            assert!(matches!(e, Refusal::Unsupported | Refusal::Pieces | Refusal::Empty | Refusal::Touching), "{e:?}");
            None
        }
    });
    let (va, vb) = (a.volume(), b.volume());
    if let [cut, Some(common), fuse] = v {
        assert!(cut.map_or(true, |c| rel(c + common, va) < 1e-7), "{v:?} {va}");
        assert!(fuse.map_or(true, |f| rel(f + common, va + vb) < 1e-7), "{v:?} {va} {vb}");
    }
}
