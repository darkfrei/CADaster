// 2d outlines on the plane z = 0

use crate::geom::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Outline {
    Path(Vec<[f64; 2]>),
    Circle { center: [f64; 2], radius: f64 },
}

impl Outline {
    /// [min x, min y, max x, max y]
    pub(crate) fn bbox(&self) -> [f64; 4] {
        match self {
            Outline::Circle { center, radius } => {
                [center[0] - radius, center[1] - radius, center[0] + radius, center[1] + radius]
            }
            Outline::Path(p) => {
                let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
                for q in p {
                    b = [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])];
                }
                b
            }
        }
    }

    /// a point on the boundary
    pub(crate) fn rep(&self) -> [f64; 2] {
        match self {
            Outline::Circle { center, radius } => [center[0] + radius, center[1]],
            Outline::Path(p) => p[0],
        }
    }

    pub(crate) fn contains(&self, q: [f64; 2]) -> bool {
        match self {
            Outline::Circle { center, radius } => dist(*center, q) < *radius,
            Outline::Path(p) => point_in_poly(p, q),
        }
    }

    /// smallest distance between the two boundary lines, 0 when they cross
    pub(crate) fn gap(&self, other: &Outline) -> f64 {
        match (self, other) {
            (Outline::Circle { center: c1, radius: r1 }, Outline::Circle { center: c2, radius: r2 }) => {
                circle_circle_gap(*c1, *r1, *c2, *r2)
            }
            (Outline::Path(p), Outline::Circle { center, radius })
            | (Outline::Circle { center, radius }, Outline::Path(p)) => {
                let n = p.len();
                (0..n).map(|i| circle_seg_gap(*center, *radius, p[i], p[(i + 1) % n])).fold(f64::MAX, f64::min)
            }
            (Outline::Path(p), Outline::Path(q)) => path_path_gap(p, q),
        }
    }
}

fn path_path_gap(p: &[[f64; 2]], q: &[[f64; 2]]) -> f64 {
    let (n, m) = (p.len(), q.len());
    let mut best = f64::MAX;
    for i in 0..n {
        for j in 0..m {
            best = best.min(seg_seg_dist(p[i], p[(i + 1) % n], q[j], q[(j + 1) % m]));
        }
    }
    best
}
