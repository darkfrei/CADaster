// a plane through a paraboloid or an ellipsoid of revolution (a turned conic, held as a rational spline surface): the section is a conic
// again, given by formula. It is the edge that a cut leaves in the face.

use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::spline_surface::SplineSurface;
use crate::step_conic::Conic;

/// a surface of revolution of a conic about its own axis
pub(crate) enum Quadric {
    /// all points with r^2 = 4 focal h, h above `apex` along the unit `z`
    Paraboloid { apex: Vec3, z: Vec3, focal: f64 },
    /// all points with r^2 / a^2 + h^2 / b^2 = 1, h from `center` along the unit `z`
    Ellipsoid { center: Vec3, z: Vec3, a: f64, b: f64 },
}

pub(crate) fn quadric(s: &SplineSurface) -> Option<Quadric> {
    let (k, o, z) = crate::step_swept::turned_conic(s)?;
    let size = s.points.iter().map(|p| len3(sub3(*p, s.points[0]))).fold(0.0, f64::max);
    let on_axis = |p: Vec3| len3(cross3(sub3(p, o), z)) <= num!(length.lies_on.boolean) * size;
    let along = |v: Vec3| len3(cross3(v, z)) <= num!(angle.parallel.solids_tooth_walls) * len3(v).max(num!(guard.division.mesh));
    match k {
        Conic::Parabola { apex, refdir, focal, .. } if on_axis(apex) && along(refdir) => Some(Quadric::Paraboloid { apex, z: refdir, focal }),
        Conic::Ellipse { center, major, minor } if on_axis(center) => match (along(major), along(minor)) {
            (true, false) => Some(Quadric::Ellipsoid { center, z, a: len3(minor), b: len3(major) }),
            (false, true) => Some(Quadric::Ellipsoid { center, z, a: len3(major), b: len3(minor) }),
            _ => None,
        },
        _ => None,
    }
}

/// the conic in which the plane through `origin` with this unit normal cuts the surface, as a whole curve that runs along `t` at its point
/// `p`; None: no such surface, or nothing that is held as a curve
pub(crate) fn plane_cut(origin: Vec3, normal: Vec3, s: &SplineSurface, p: Vec3, t: Vec3) -> Option<Edge> {
    let q = quadric(s)?;
    let v = VertexId(0);
    let (o, z) = match &q {
        Quadric::Paraboloid { apex, z, .. } => (*apex, *z),
        Quadric::Ellipsoid { center, z, .. } => (*center, *z),
    };
    let (c, d) = (dot3(normal, z), dot3(sub3(origin, o), normal));
    let flat = sub3(normal, scale3(z, c));
    // a closed conic from its centre and two half axes, the way that t goes
    let round = |center: Vec3, x: Vec3, y: Vec3| -> Option<Edge> {
        let (a, b) = (len3(x), len3(y));
        if !(a > num!(length.smallest_size.solids) && b > num!(length.smallest_size.solids)) {
            return None;
        }
        let turn = dot3(cross3(cross3(x, y), sub3(p, center)), t);
        let y = if turn < 0.0 { scale3(y, -1.0) } else { y };
        if (a - b).abs() <= num!(length.same_geometry.solids_screw_mesh) * a {
            let n = unit3(cross3(x, y))?;
            return Some(Edge::Circle { center, axis: n, radius: a, vertex: v });
        }
        // (the longer half axis first, the same way round)
        let (major, minor) = if a > b { (x, y) } else { (y, scale3(x, -1.0)) };
        Some(Edge::Ellipse { center, major, minor, vertex: v })
    };
    if c.abs() < num!(angle.parallel.solids) {
        // the plane stands along the axis, at the distance d from it
        let m = unit3(flat)?;
        let foot = add3(o, scale3(m, d));
        let side = cross3(m, z);
        return match q {
            Quadric::Paraboloid { focal, .. } => {
                let apex = add3(foot, scale3(z, d * d / (4.0 * focal)));
                // the point runs along axis x refdir at the apex
                let axis = if dot3(t, cross3(m, z)) > 0.0 { m } else { scale3(m, -1.0) };
                Some(Edge::Parabola { from: v, to: v, apex, axis, refdir: z, focal })
            }
            Quadric::Ellipsoid { a, b, .. } => {
                let k = (1.0 - d * d / (a * a)).max(0.0).sqrt();
                round(foot, scale3(side, a * k), scale3(z, b * k))
            }
        };
    }
    // the height of the plane over the place x beside the axis: h = k - g along u
    let (k, g) = (d / c, len3(flat) / c.abs());
    let u = if g > num!(angle.parallel.step) { scale3(unit3(flat)?, c.signum()) } else { crate::sphere_torus::frame(z).0 };
    let w = cross3(z, u);
    match q {
        Quadric::Paraboloid { focal: f, .. } => {
            let r2 = 4.0 * f * k + 4.0 * f * f * g * g;
            if r2 <= 0.0 {
                return None;
            }
            let (y0, r) = (-2.0 * f * g, r2.sqrt());
            let center = add3(o, add3(scale3(u, y0), scale3(z, k - g * y0)));
            round(center, scale3(sub3(u, scale3(z, g)), r), scale3(w, r))
        }
        Quadric::Ellipsoid { a, b, .. } => {
            let m = 1.0 / (a * a) + g * g / (b * b);
            let y0 = k * g / (b * b * m);
            let s = 1.0 - k * k / (b * b) + m * y0 * y0;
            if s <= 0.0 {
                return None;
            }
            let center = add3(o, add3(scale3(u, y0), scale3(z, k - g * y0)));
            round(center, scale3(sub3(u, scale3(z, g)), (s / m).sqrt()), scale3(w, a * s.sqrt()))
        }
    }
}
