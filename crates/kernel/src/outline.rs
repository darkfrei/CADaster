// 2d outlines on the plane z = 0

use crate::arcs::*;
use crate::bent;
use crate::geom::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Outline {
    Path(Vec<[f64; 2]>),
    Circle { center: [f64; 2], radius: f64 },
    /// a closed outline of lines and arcs: it starts in `start`, every side goes on from the
    /// end of the one before, the last side must end in `start`
    Bent { start: [f64; 2], sides: Vec<Side> },
}

/// one side of a `Bent` outline
#[derive(Clone, Debug, PartialEq)]
pub enum Side {
    /// a straight side to this point
    Line([f64; 2]),
    /// an arc of a circle to this point around `center`; `ccw`: it runs counterclockwise
    /// seen from +Z. The arc is shorter than a full turn.
    Arc { to: [f64; 2], center: [f64; 2], ccw: bool },
    /// a span of a spline, an ellipse, a parabola or a hyperbola: it starts where the side before it ends
    /// (curved.rs; `prism` and `revolve_outline` take it, everything else refuses it as `Unsupported`)
    Curve(crate::span::Span),
}

impl Outline {
    /// [min x, min y, max x, max y]
    pub(crate) fn bbox(&self) -> [f64; 4] {
        match self {
            Outline::Circle { center, radius } => {
                [center[0] - radius, center[1] - radius, center[0] + radius, center[1] + radius]
            }
            Outline::Bent { start, sides } => bent::bbox(&bent::segs(*start, sides)),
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
            Outline::Bent { start, .. } => *start,
        }
    }

    pub(crate) fn contains(&self, q: [f64; 2]) -> bool {
        match self {
            Outline::Circle { center, radius } => dist(*center, q) < *radius,
            Outline::Path(p) => point_in_poly(p, q),
            Outline::Bent { start, sides } => bent::contains(*start, sides, q),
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
            _ => {
                let (a, b) = (self.prims(), other.prims());
                let mut best = f64::MAX;
                for x in &a {
                    for y in &b {
                        best = best.min(prim_gap(x, y));
                    }
                }
                best
            }
        }
    }

    /// the boundary as lines and arcs
    pub(crate) fn prims(&self) -> Vec<Prim> {
        match self {
            Outline::Circle { center, radius } => vec![Prim::Arc(Arc2::full(*center, *radius))],
            Outline::Path(p) => {
                let n = p.len();
                (0..n).map(|i| Prim::Seg(p[i], p[(i + 1) % n])).collect()
            }
            Outline::Bent { start, sides } => bent::segs(*start, sides).iter().map(|s| s.prim()).collect(),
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
