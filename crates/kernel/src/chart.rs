// flat charts of the surfaces for the general mesher: a face is cut open and laid flat,
// triangulated there, and the new points are put back on the surface.
//
// A chart gives: the parameters of a point (with the angle about an axis when the surface
// is closed round it), the flat position of parameters (lengths kept where the surface can
// be unrolled), the way back, and the shift of one turn. Planes, cylinders and cones unroll
// without stretching. One turn round the axis is the angle parameter plus 2 pi (the mesher
// moves whole loops by turns in parameters, then lays them flat). A sphere, a torus or a
// spline surface joins by adding an arm here: parameters and their point (the surface's own
// map), a flat position (it may stretch: the mesher refines by the true distance to the
// surface, not by the chart), and which parameters are periodic (a torus is closed both
// ways: the band cut of mesh_any.rs is then made in both directions); a pole of a sphere is
// a tip as for the cone.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;


#[derive(Clone, Copy, Debug)]
pub(crate) enum Chart {
    /// origin and an orthonormal pair in the plane, u x v = normal
    Plane { o: Vec3, u: Vec3, v: Vec3 },
    /// p = o + h z + r (cos t x + sin t y); flat (r t, h)
    Cylinder { o: Vec3, x: Vec3, y: Vec3, z: Vec3, r: f64 },
    /// p = apex + s (cos(a) z + sin(a) (cos t x + sin t y)); flat: the unrolled cone, polar
    /// (s, t sin(a) - phi0)
    Cone { apex: Vec3, x: Vec3, y: Vec3, z: Vec3, sin_a: f64, cos_a: f64, phi0: f64 },
}

fn unit(v: Vec3) -> Vec3 {
    let l = dot3(v, v).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

fn frame(z: Vec3) -> (Vec3, Vec3) {
    let t = if z[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let x = unit(cross3(t, z));
    (x, cross3(z, x))
}

impl Chart {
    pub fn of(s: &Surface) -> Option<Chart> {
        Some(match s {
            Surface::Plane { origin, normal } => {
                let n = unit(*normal);
                let (u, v) = frame(n);
                Chart::Plane { o: *origin, u, v }
            }
            Surface::Cylinder { origin, axis, radius } => {
                let z = unit(*axis);
                let (x, y) = frame(z);
                Chart::Cylinder { o: *origin, x, y, z, r: *radius }
            }
            Surface::Cone { origin, axis, radius, half_angle } => {
                let z = unit(*axis);
                let (x, y) = frame(z);
                let apex = crate::measure::cone_apex(*origin, z, *radius, *half_angle);
                Chart::Cone { apex, x, y, z, sin_a: half_angle.sin(), cos_a: half_angle.cos(), phi0: 0.0 }
            }
            Surface::Screw { .. } => return None,
        })
    }

    /// is the surface closed round an axis (the first parameter is an angle)
    pub fn periodic(&self) -> bool {
        !matches!(self, Chart::Plane { .. })
    }

    /// the parameters of a point: (angle or u, the other); the angle in (-pi, pi]
    pub fn param(&self, p: Vec3) -> [f64; 2] {
        match *self {
            Chart::Plane { o, u, v } => {
                let d = sub3(p, o);
                [dot3(d, u), dot3(d, v)]
            }
            Chart::Cylinder { o, x, y, z, .. } => {
                let d = sub3(p, o);
                [dot3(d, y).atan2(dot3(d, x)), dot3(d, z)]
            }
            Chart::Cone { apex, x, y, .. } => {
                let d = sub3(p, apex);
                [dot3(d, y).atan2(dot3(d, x)), dot3(d, d).sqrt()]
            }
        }
    }

    /// is this point the tip of a cone (its angle means nothing)
    pub fn at_tip(&self, prm: [f64; 2], scale: f64) -> bool {
        matches!(self, Chart::Cone { .. }) && prm[1] <= 1e-12 * scale.max(1.0)
    }

    pub fn flat(&self, prm: [f64; 2]) -> [f64; 2] {
        match *self {
            Chart::Plane { .. } => prm,
            Chart::Cylinder { r, .. } => [r * prm[0], prm[1]],
            Chart::Cone { sin_a, phi0, .. } => {
                let phi = prm[0] * sin_a - phi0;
                [prm[1] * phi.cos(), prm[1] * phi.sin()]
            }
        }
    }

    /// the point of the surface at a flat position
    pub fn point(&self, f: [f64; 2]) -> Vec3 {
        match *self {
            Chart::Plane { o, u, v } => std::array::from_fn(|i| o[i] + f[0] * u[i] + f[1] * v[i]),
            Chart::Cylinder { o, x, y, z, r } => {
                let t = f[0] / r;
                let (s, c) = t.sin_cos();
                std::array::from_fn(|i| o[i] + f[1] * z[i] + r * (c * x[i] + s * y[i]))
            }
            Chart::Cone { apex, x, y, z, sin_a, cos_a, phi0 } => {
                let s = (f[0] * f[0] + f[1] * f[1]).sqrt();
                let t = (f[1].atan2(f[0]) + phi0) / sin_a;
                let (sn, cs) = t.sin_cos();
                std::array::from_fn(|i| apex[i] + s * (cos_a * z[i] + sin_a * (cs * x[i] + sn * y[i])))
            }
        }
    }

    /// set the cone's reference angle so that angles around `mid` (an unrolled angle t)
    /// lie in the middle of the flat chart
    pub fn center_on(&mut self, mid: f64) {
        if let Chart::Cone { sin_a, phi0, .. } = self {
            *phi0 = mid * *sin_a;
        }
    }
}

impl Chart {
    /// the surface normal (the surface's own side: radial out for a cylinder, away from the
    /// axis and against it for a cone, the plane's normal)
    pub fn normal(&self, p: Vec3) -> Vec3 {
        match *self {
            Chart::Plane { u, v, .. } => cross3(u, v),
            Chart::Cylinder { o, z, .. } => {
                let d = sub3(p, o);
                let h = dot3(d, z);
                unit([d[0] - h * z[0], d[1] - h * z[1], d[2] - h * z[2]])
            }
            Chart::Cone { apex, z, sin_a, cos_a, .. } => {
                let d = sub3(p, apex);
                let h = dot3(d, z);
                let r = [d[0] - h * z[0], d[1] - h * z[1], d[2] - h * z[2]];
                let l = dot3(r, r).sqrt();
                if l == 0.0 {
                    return [-z[0], -z[1], -z[2]];
                }
                std::array::from_fn(|i| cos_a * r[i] / l - sin_a * z[i])
            }
        }
    }
}
