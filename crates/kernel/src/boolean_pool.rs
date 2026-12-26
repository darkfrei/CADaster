// block 9: the vertex pool with one fixed snap length, small vector helpers, and the flat
// face record (plane, loops of pool ids, bounding box, 2D frame) used by the boolean

use crate::geom::{cross3, dot3, sub3};
use crate::refusal::Refusal;
use std::collections::HashMap;

pub type V3 = [f64; 3];

/// two points nearer than this are one vertex
#[allow(dead_code)] pub const SNAP: f64 = crate::numbers::DEFAULT.length.same_point.boolean_snap;
/// contacts between SNAP and BAND are neither "on" nor "apart": refused as Touching
#[allow(dead_code)] pub const BAND: f64 = crate::numbers::DEFAULT.length.contact.boolean_band;
#[allow(dead_code)] const CELL: f64 = crate::numbers::DEFAULT.samples.grid.boolean_cell;

pub fn add3(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale3(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn len3(a: V3) -> f64 {
    dot3(a, a).sqrt()
}
pub fn mid3(a: V3, b: V3) -> V3 {
    scale3(add3(a, b), 0.5)
}
pub fn unit3(a: V3) -> Option<V3> {
    let l = len3(a);
    if l.is_finite() && l > 0.0 {
        Some(scale3(a, 1.0 / l))
    } else {
        None
    }
}

/// distance of p from the segment a-b, and the unclamped fraction along it
pub fn seg_dist(p: V3, a: V3, b: V3) -> (f64, f64) {
    let d = sub3(b, a);
    let l2 = dot3(d, d);
    if l2 <= 0.0 {
        return (len3(sub3(p, a)), 0.0);
    }
    let t = dot3(sub3(p, a), d) / l2;
    let tc = t.clamp(0.0, 1.0);
    let q = add3(a, scale3(d, tc));
    (len3(sub3(p, q)), t)
}

pub struct Pool {
    pub pts: Vec<V3>,
    grid: HashMap<[i64; 3], Vec<u32>>,
}

impl Pool {
    pub fn new() -> Pool {
        Pool { pts: Vec::new(), grid: HashMap::new() }
    }

    fn cell(p: V3) -> [i64; 3] {
        [(p[0] / num!(samples.grid.boolean_cell)).floor() as i64, (p[1] / num!(samples.grid.boolean_cell)).floor() as i64, (p[2] / num!(samples.grid.boolean_cell)).floor() as i64]
    }

    /// the pool vertex within SNAP of p; Touching when the nearest one is in the band
    pub fn find(&self, p: V3) -> Result<Option<u32>, Refusal> {
        let c = Pool::cell(p);
        let mut best: Option<(f64, u32)> = None;
        for dx in -1..=1i64 {
            for dy in -1..=1i64 {
                for dz in -1..=1i64 {
                    let key = [c[0].saturating_add(dx), c[1].saturating_add(dy), c[2].saturating_add(dz)];
                    if let Some(list) = self.grid.get(&key) {
                        for &i in list {
                            let d = len3(sub3(self.pts[i as usize], p));
                            if best.map_or(true, |b| d < b.0) {
                                best = Some((d, i));
                            }
                        }
                    }
                }
            }
        }
        match best {
            Some((d, i)) if d <= num!(length.same_point.boolean_snap) => {
                crate::zero::join(d);
                Ok(Some(i))
            }
            Some((d, _)) if d <= num!(length.contact.boolean_band) => Err(Refusal::Touching),
            _ => Ok(None),
        }
    }

    pub fn add(&mut self, p: V3) -> Result<u32, Refusal> {
        if !p.iter().all(|v| v.is_finite()) {
            return Err(Refusal::NotFinite);
        }
        if let Some(i) = self.find(p)? {
            return Ok(i);
        }
        let id = self.pts.len() as u32;
        self.pts.push(p);
        self.grid.entry(Pool::cell(p)).or_default().push(id);
        Ok(id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loc {
    In,
    On,
    Out,
}

/// an orthonormal frame (e1, e2) of the plane with unit normal n, e1 x e2 = n
pub fn frame(n: V3) -> (V3, V3) {
    let k = if n[0].abs() <= n[1].abs() && n[0].abs() <= n[2].abs() {
        0
    } else if n[1].abs() <= n[2].abs() {
        1
    } else {
        2
    };
    let mut h = [0.0; 3];
    h[k] = 1.0;
    let e1 = unit3(cross3(n, h)).unwrap_or([1.0, 0.0, 0.0]);
    let e2 = cross3(n, e1);
    (e1, e2)
}

#[derive(Clone, Debug)]
pub struct PFace {
    pub n: V3,
    pub d: f64,
    /// outer loop (counter-clockwise about n) first, then holes (clockwise); pool ids
    pub loops: Vec<Vec<u32>>,
    pub lo: V3,
    pub hi: V3,
    pub e1: V3,
    pub e2: V3,
}

impl PFace {
    pub fn new(n: V3, d: f64, loops: Vec<Vec<u32>>, pts: &[V3]) -> PFace {
        let mut lo = [f64::MAX; 3];
        let mut hi = [f64::MIN; 3];
        for l in &loops {
            for &v in l {
                let p = pts[v as usize];
                for k in 0..3 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
        }
        let (e1, e2) = frame(n);
        PFace { n, d, loops, lo, hi, e1, e2 }
    }

    pub fn uv(&self, p: V3) -> [f64; 2] {
        [dot3(p, self.e1), dot3(p, self.e2)]
    }

    pub fn edges(&self) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        for l in &self.loops {
            for i in 0..l.len() {
                out.push((l[i], l[(i + 1) % l.len()]));
            }
        }
        out
    }

    /// where a point of the plane lies against the face: On within `snap` of a loop, an
    /// error (Touching) between `snap` and `band`, else even-odd inside / outside
    pub fn locate(&self, pts: &[V3], p: V3, snap: f64, band: f64) -> Result<Loc, Refusal> {
        let mut best = f64::MAX;
        for (a, b) in self.edges() {
            best = best.min(seg_dist(p, pts[a as usize], pts[b as usize]).0);
        }
        if best <= snap {
            return Ok(Loc::On);
        }
        if best <= band {
            return Err(Refusal::Touching);
        }
        let q = self.uv(p);
        let mut inside = false;
        for (a, b) in self.edges() {
            let (pa, pb) = (self.uv(pts[a as usize]), self.uv(pts[b as usize]));
            if (pa[1] > q[1]) != (pb[1] > q[1]) && q[0] < pa[0] + (q[1] - pa[1]) * (pb[0] - pa[0]) / (pb[1] - pa[1]) {
                inside = !inside;
            }
        }
        Ok(if inside { Loc::In } else { Loc::Out })
    }
}
