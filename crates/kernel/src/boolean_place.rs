// block 9: Body::placed, the same body at another place

use crate::geom::{cross3, dot3};
use crate::model::*;
use crate::refusal::Refusal;

fn ok_frame(x: Vec3, y: Vec3, z: Vec3) -> Result<(), Refusal> {
    let all = [x, y, z];
    if !all.iter().all(|v| v.iter().all(|c| c.is_finite())) {
        return Err(Refusal::NotFinite);
    }
    let near = |a: f64, b: f64| (a - b).abs() <= num!(length.same_point.model);
    let unit = all.iter().all(|v| near(dot3(*v, *v), 1.0));
    let square = near(dot3(x, y), 0.0) && near(dot3(y, z), 0.0) && near(dot3(x, z), 0.0);
    if !unit || !square || dot3(cross3(x, y), z) < 0.0 {
        return Err(Refusal::Unsupported);
    }
    Ok(())
}

impl Body {
    /// the same body at another place: a point p goes to origin + p.x * x + p.y * y + p.z * z;
    /// x, y, z must be unit, square to each other and right-handed (else NotFinite /
    /// Unsupported). Bodies with helices or screw faces (they are tied to the Z axis through
    /// the origin) can only be turned about Z and lifted along Z: else Unsupported.
    pub fn placed(&self, origin: Vec3, x: Vec3, y: Vec3, z: Vec3) -> Result<Body, Refusal> {
        if !origin.iter().all(|c| c.is_finite()) {
            return Err(Refusal::NotFinite);
        }
        ok_frame(x, y, z)?;
        let pt = |p: Vec3| -> Vec3 { std::array::from_fn(|i| origin[i] + p[0] * x[i] + p[1] * y[i] + p[2] * z[i]) };
        let dr = |p: Vec3| -> Vec3 { std::array::from_fn(|i| p[0] * x[i] + p[1] * y[i] + p[2] * z[i]) };
        let mut out = self.clone();
        out.vertices = self.vertices.iter().map(|&p| pt(p)).collect();
        // a helix or screw face only survives a turn about Z and a lift along Z
        let about_z = origin[0] == 0.0
            && origin[1] == 0.0
            && z == [0.0, 0.0, 1.0]
            && x[2] == 0.0
            && y[2] == 0.0;
        if self.has_screw() && !about_z {
            return Err(Refusal::Unsupported);
        }
        let phi = x[1].atan2(x[0]);
        for e in out.edges.iter_mut() {
            match e {
                Edge::Line { .. } | Edge::Helix { .. } => {}
                Edge::Circle { center, axis, .. } => {
                    *center = pt(*center);
                    *axis = dr(*axis);
                }
                Edge::Hyperbola { center, axis, refdir, .. } => {
                    *center = pt(*center);
                    *axis = dr(*axis);
                    *refdir = dr(*refdir);
                }
                Edge::Spline { curve, meet, .. } => {
                    **curve = curve.mapped(&pt);
                    if let Some(m) = meet {
                        for s in [&mut m.a, &mut m.b] {
                            match s {
                                Surface::Plane { origin, normal: d } | Surface::Cylinder { origin, axis: d, .. } | Surface::Cone { origin, axis: d, .. } | Surface::Sphere { origin, axis: d, .. } | Surface::Torus { origin, axis: d, .. } => {
                                    *origin = pt(*origin);
                                    *d = dr(*d);
                                }
                                Surface::Spline(s) => *s = std::sync::Arc::new(s.mapped(&pt)),
                                Surface::Screw { .. } => {}
                            }
                        }
                    }
                }
                Edge::Parabola { apex, axis, refdir, .. } => {
                    *apex = pt(*apex);
                    *axis = dr(*axis);
                    *refdir = dr(*refdir);
                }
                Edge::Arc { center, axis, .. } => {
                    *center = pt(*center);
                    *axis = dr(*axis);
                }
                Edge::EllipseArc { center, major, minor, .. } => {
                    *center = pt(*center);
                    *major = dr(*major);
                    *minor = dr(*minor);
                }
                Edge::Ellipse { center, major, minor, .. } => {
                    *center = pt(*center);
                    *major = dr(*major);
                    *minor = dr(*minor);
                }
            }
        }
        for f in out.faces.iter_mut() {
            match &mut f.surface {
                Surface::Plane { origin: o, normal } => {
                    *o = pt(*o);
                    *normal = dr(*normal);
                }
                Surface::Cylinder { origin: o, axis, .. } | Surface::Cone { origin: o, axis, .. } | Surface::Sphere { origin: o, axis, .. } | Surface::Torus { origin: o, axis, .. } => {
                    *o = pt(*o);
                    *axis = dr(*axis);
                }
                Surface::Spline(s) => *s = std::sync::Arc::new(s.mapped(&pt)),
                Surface::Screw { gen, .. } => match gen {
                    Generator::Line { from, to } => {
                        *from = pt(*from);
                        *to = pt(*to);
                    }
                    Generator::Arc { center, z: gz, start, .. } => {
                        let c = pt([center[0], center[1], *gz]);
                        *center = [c[0], c[1]];
                        *gz = c[2];
                        *start += phi;
                    }
                },
            }
        }
        Ok(out)
    }
}
