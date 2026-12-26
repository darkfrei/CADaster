// flat charts of the surfaces for the general mesher: a face is cut open and laid flat,
// triangulated there, and the new points are put back on the surface.
//
// A chart gives: the parameters of a point (with the angle about an axis when the surface
// is closed round it), the flat position of parameters (lengths kept where the surface can
// be unrolled), the way back, and the shift of one turn. Planes, cylinders and cones unroll
// without stretching. One turn round the axis is the angle parameter plus 2 pi (the mesher
// moves whole loops by turns in parameters, then lays them flat). Spheres and tori stretch when
// laid flat: the mesher refines by the true distance to the surface, not by the chart. Their
// charts are made by mesh_curved.rs, which picks one that needs no cut; a spline surface joins
// in the same way (parameters and their point, a flat position, distance and normal).

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;


#[derive(Clone, Copy, Debug)]
pub(crate) enum Chart {
    /// origin and an orthonormal pair in the plane, u x v = normal
    Plane { o: Vec3, u: Vec3, v: Vec3 },
    /// p = o + h z + r (cos t x + sin t y); flat (r t, k h): the straight lines of the wall
    /// are pressed together by k <= 1 (see `press`)
    Cylinder { o: Vec3, x: Vec3, y: Vec3, z: Vec3, r: f64, k: f64 },
    /// p = apex + s (cos(a) z + sin(a) (cos t x + sin t y)); flat: the unrolled cone, polar
    /// (s, t sin(a) - phi0); a face that stays off the tip: flat (rho t, k s) instead when
    /// `band` holds (rho, k)
    Cone { apex: Vec3, x: Vec3, y: Vec3, z: Vec3, sin_a: f64, cos_a: f64, phi0: f64, band: Option<(f64, f64)> },
    /// the sphere seen from its point o + r z (stereographic projection): parameters are the
    /// flat position itself, lengths true opposite to that point; angles are kept everywhere
    Sphere { o: Vec3, x: Vec3, y: Vec3, z: Vec3, r: f64 },
    /// p = o + (major + minor cos v) (cos u x + sin u y) + minor sin v z, laid flat as `flat`
    Torus { o: Vec3, x: Vec3, y: Vec3, z: Vec3, major: f64, minor: f64, flat: TorusFlat },
}

/// how (u, v) of a torus is laid flat (mesh_curved.rs chooses)
#[derive(Clone, Copy, Debug)]
pub(crate) enum TorusFlat {
    /// (a u, b v)
    Net { a: f64, b: f64 },
    /// a ring: parameter `about` (0 u, 1 v) is the angle, exp(k (the other - mid)) the radius
    Ring { about: usize, k: f64, mid: f64 },
    /// the tip at v (top) or -v in the middle: u the angle, the way to it in v the radius
    Tip { v: f64, top: bool },
}

impl TorusFlat {
    fn lay(&self, p: [f64; 2]) -> [f64; 2] {
        let (a, r) = match *self {
            TorusFlat::Net { a, b } => return [a * p[0], b * p[1]],
            TorusFlat::Ring { about, k, mid } => (p[about], (k * (p[1 - about] - mid)).exp()),
            TorusFlat::Tip { v, top } => (p[0], if top { v - p[1] } else { v + p[1] }),
        };
        [r * a.cos(), r * a.sin()]
    }
    fn back(&self, f: [f64; 2]) -> [f64; 2] {
        let (a, r) = (f[1].atan2(f[0]), f[0].hypot(f[1]));
        match *self {
            TorusFlat::Net { a, b } => [f[0] / a, f[1] / b],
            TorusFlat::Ring { about, k, mid } => {
                let s = r.ln() / k + mid;
                if about == 0 {
                    [a, s]
                } else {
                    [s, a]
                }
            }
            TorusFlat::Tip { v, top } => [a, if top { v - r } else { r - v }],
        }
    }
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
                Chart::Cylinder { o: *origin, x, y, z, r: *radius, k: 1.0 }
            }
            Surface::Cone { origin, axis, radius, half_angle } => {
                let z = unit(*axis);
                let (x, y) = frame(z);
                let apex = crate::measure::cone_apex(*origin, z, *radius, *half_angle);
                Chart::Cone { apex, x, y, z, sin_a: half_angle.sin(), cos_a: half_angle.cos(), phi0: 0.0, band: None }
            }
            // mesh_curved.rs makes their charts
            Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spline(_) | Surface::Screw { .. } => return None,
        })
    }

    /// is the surface closed round an axis (the first parameter is an angle)
    pub fn periodic(&self) -> bool {
        matches!(self, Chart::Cylinder { .. } | Chart::Cone { .. })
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
            Chart::Sphere { o, x, y, z, r } => {
                let d = sub3(p, o);
                let l = dot3(d, d).sqrt();
                let q = 2.0 * r / (l - dot3(d, z));
                // y turned over: a loop counter-clockwise seen from outside stays so
                [q * dot3(d, x), -q * dot3(d, y)]
            }
            Chart::Torus { o, x, y, z, major, .. } => {
                let d = sub3(p, o);
                let (a, b) = (dot3(d, x), dot3(d, y));
                [b.atan2(a), dot3(d, z).atan2(a.hypot(b) - major)]
            }
        }
    }

    /// is this point the tip of a cone (its angle means nothing)
    pub fn at_tip(&self, prm: [f64; 2], scale: f64) -> bool {
        matches!(self, Chart::Cone { .. }) && prm[1] <= (num!(length.smallest_size.solids_at_tip_2) * scale).max(num!(length.smallest_size.solids_at_tip))
    }

    pub fn flat(&self, prm: [f64; 2]) -> [f64; 2] {
        match *self {
            Chart::Plane { .. } | Chart::Sphere { .. } => prm,
            Chart::Torus { flat, .. } => flat.lay(prm),
            Chart::Cylinder { r, k, .. } => [r * prm[0], k * prm[1]],
            Chart::Cone { band: Some((rho, k)), .. } => [rho * prm[0], k * prm[1]],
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
            Chart::Cylinder { o, x, y, z, r, k } => {
                let t = f[0] / r;
                let (s, c) = t.sin_cos();
                std::array::from_fn(|i| o[i] + f[1] / k * z[i] + r * (c * x[i] + s * y[i]))
            }
            Chart::Cone { apex, x, y, z, sin_a, cos_a, phi0, band } => {
                let (s, t) = match band {
                    Some((rho, k)) => (f[1] / k, f[0] / rho),
                    None => ((f[0] * f[0] + f[1] * f[1]).sqrt(), (f[1].atan2(f[0]) + phi0) / sin_a),
                };
                let (sn, cs) = t.sin_cos();
                std::array::from_fn(|i| apex[i] + s * (cos_a * z[i] + sin_a * (cs * x[i] + sn * y[i])))
            }
            Chart::Sphere { o, x, y, z, r } => {
                let (a, b) = (f[0] / (2.0 * r), -f[1] / (2.0 * r));
                let s = a * a + b * b;
                std::array::from_fn(|i| o[i] + r * (2.0 * a * x[i] + 2.0 * b * y[i] + (s - 1.0) * z[i]) / (s + 1.0))
            }
            Chart::Torus { flat, .. } => self.torus_point(flat.back(f)),
        }
    }

    /// set the cone's reference angle so that angles around `mid` (an unrolled angle t)
    /// lie in the middle of the flat chart
    pub fn center_on(&mut self, mid: f64) {
        if let Chart::Cone { sin_a, phi0, .. } = self {
            *phi0 = mid * *sin_a;
        }
    }

    /// distance of a point from the surface (near it)
    pub fn gap(&self, p: Vec3) -> f64 {
        match *self {
            Chart::Plane { .. } => 0.0,
            Chart::Cylinder { o, z, r, .. } => {
                let d = sub3(p, o);
                let h = dot3(d, z);
                ((dot3(d, d) - h * h).max(0.0).sqrt() - r).abs()
            }
            Chart::Cone { apex, z, sin_a, cos_a, .. } => {
                let d = sub3(p, apex);
                let h = dot3(d, z);
                ((dot3(d, d) - h * h).max(0.0).sqrt() * cos_a - h * sin_a).abs()
            }
            Chart::Sphere { o, r, .. } => {
                let d = sub3(p, o);
                (dot3(d, d).sqrt() - r).abs()
            }
            Chart::Torus { o, z, major, minor, .. } => crate::sphere_torus::torus_level(o, z, major, minor, p).map_or(minor, |x| x.0.abs()),
        }
    }

    /// the turn about the axis between two flat positions
    pub fn turn(&self, a: [f64; 2], b: [f64; 2]) -> f64 {
        match *self {
            Chart::Plane { .. } => 0.0,
            // their normals are compared instead
            Chart::Sphere { .. } | Chart::Torus { .. } => 0.0,
            Chart::Cylinder { r, .. } => (a[0] - b[0]).abs() / r,
            Chart::Cone { band: Some((rho, _)), .. } => (a[0] - b[0]).abs() / rho,
            Chart::Cone { sin_a, .. } => {
                let l = (a[0].hypot(a[1])) * (b[0].hypot(b[1]));
                if l == 0.0 {
                    0.0
                } else {
                    (a[1].atan2(a[0]) - b[1].atan2(b[0])).abs() / sin_a
                }
            }
        }
    }

    /// Cylinders and cones are straight along one direction, so a triangle may be as long as
    /// the face that way and only its turn about the axis costs accuracy. The flat chart is
    /// pressed in that direction until the face (from `lo` to `hi` there) is about one step
    /// (the turn the chord allows) high: the triangulation then joins neighbours across the
    /// face instead of filling it with points. `tip`: the face reaches a cone's tip (that
    /// chart stays polar).
    pub fn press(&mut self, lo: f64, hi: f64, chord: f64, tip: bool) {
        let step = |r: f64| (2.0 * (2.0 * r * chord).sqrt()).min(r);
        match self {
            Chart::Cylinder { r, k, .. } if hi > lo => *k = (step(*r) / (hi - lo)).clamp(num!(param.inside.solids_press), 1.0),
            Chart::Cone { sin_a, band, .. } if hi > lo && !tip => {
                let rho = hi * *sin_a;
                *band = Some((rho, (step(rho) / (hi - lo)).clamp(num!(param.inside.solids_press), 1.0)));
            }
            _ => {}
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
            Chart::Sphere { o, .. } => unit(sub3(p, o)),
            Chart::Torus { o, z, major, minor, .. } => crate::sphere_torus::torus_level(o, z, major, minor, p).map_or(z, |x| x.1),
        }
    }
}

impl Chart {
    /// the chart of the torus (origin, unit axis, major, minor)
    pub fn torus(geo: (Vec3, Vec3, f64, f64), flat: TorusFlat) -> Chart {
        let (x, y) = frame(geo.1);
        Chart::Torus { o: geo.0, x, y, z: geo.1, major: geo.2, minor: geo.3, flat }
    }

    /// the point of a torus at (u, v)
    pub fn torus_point(&self, prm: [f64; 2]) -> Vec3 {
        let Chart::Torus { o, x, y, z, major, minor, .. } = *self else { return [f64::NAN; 3] };
        let ((su, cu), (sv, cv)) = (prm[0].sin_cos(), prm[1].sin_cos());
        let rho = major + minor * cv;
        std::array::from_fn(|i| o[i] + rho * (cu * x[i] + su * y[i]) + minor * sv * z[i])
    }

    /// is p on the axis of a torus (a tip of an apple or lemon)
    pub fn tip_near(&self, p: Vec3) -> bool {
        let Chart::Torus { o, x, y, minor, .. } = *self else { return false };
        let d = sub3(p, o);
        dot3(d, x).hypot(dot3(d, y)) <= num!(relative.result_check.solids_tip_near) * minor
    }
}

/// what `fill_flat` asks of a face laid flat; `Chart` for the plain surfaces, `mesh_spline::Net` for
/// spline surfaces
pub(crate) trait Laid {
    /// the point of the surface at a flat position
    fn point(&self, f: [f64; 2]) -> Vec3;
    /// the distance from the surface of a point that belongs to about the flat position `near`; need not
    /// be exact when it is under `limit`
    fn gap(&self, p: Vec3, near: [f64; 2], limit: f64) -> f64;
    /// the turn about the axis between two flat positions (surfaces that do not stretch)
    fn turn(&self, a: [f64; 2], b: [f64; 2]) -> f64;
    /// the normal at a flat position (surfaces that stretch); None at a tip, where there is none
    fn view(&self, f: [f64; 2]) -> Option<Vec3>;
    /// the surface's own normal (not asked when `faces_up`)
    fn normal(&self, p: Vec3) -> Vec3;
    fn is_plane(&self) -> bool;
    fn stretched(&self) -> bool;
    /// does a triangle that runs counter-clockwise in the flat face along the surface's normal
    fn faces_up(&self) -> bool;
}

impl Laid for Chart {
    fn point(&self, f: [f64; 2]) -> Vec3 {
        Chart::point(self, f)
    }
    fn gap(&self, p: Vec3, _: [f64; 2], _: f64) -> f64 {
        Chart::gap(self, p)
    }
    fn turn(&self, a: [f64; 2], b: [f64; 2]) -> f64 {
        Chart::turn(self, a, b)
    }
    fn view(&self, f: [f64; 2]) -> Option<Vec3> {
        let p = Chart::point(self, f);
        (!self.tip_near(p)).then(|| Chart::normal(self, p))
    }
    fn normal(&self, p: Vec3) -> Vec3 {
        Chart::normal(self, p)
    }
    fn is_plane(&self) -> bool {
        matches!(self, Chart::Plane { .. })
    }
    fn stretched(&self) -> bool {
        matches!(self, Chart::Torus { .. } | Chart::Sphere { .. })
    }
    fn faces_up(&self) -> bool {
        false
    }
}

/// a face laid flat that is to be filled from its outline alone, as if it were flat: `is_plane` ends the filling there
pub(crate) struct Outlined<'a>(pub &'a dyn Laid);

impl Laid for Outlined<'_> {
    fn point(&self, f: [f64; 2]) -> Vec3 {
        self.0.point(f)
    }
    fn gap(&self, p: Vec3, near: [f64; 2], limit: f64) -> f64 {
        self.0.gap(p, near, limit)
    }
    fn turn(&self, a: [f64; 2], b: [f64; 2]) -> f64 {
        self.0.turn(a, b)
    }
    fn view(&self, f: [f64; 2]) -> Option<Vec3> {
        self.0.view(f)
    }
    fn normal(&self, p: Vec3) -> Vec3 {
        self.0.normal(p)
    }
    fn is_plane(&self) -> bool {
        true
    }
    fn stretched(&self) -> bool {
        self.0.stretched()
    }
    fn faces_up(&self) -> bool {
        self.0.faces_up()
    }
}
