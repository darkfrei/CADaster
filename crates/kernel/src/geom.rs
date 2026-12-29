// the helpers of the kernel live in the shared library now (plane.rs, space.rs); the old names stay

#[allow(dead_code)] pub const TOL: f64 = crate::numbers::DEFAULT.length.same_point.geom_tol;

pub use crate::plane::{circle_circle_gap, circle_seg_gap, crosses_ray, dist, point_in_poly, seg_point_dist, seg_seg_dist, signed_area};
pub use crate::space::{cross as cross3, dot as dot3, sub as sub3};
