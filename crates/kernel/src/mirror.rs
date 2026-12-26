// block 11, part 1: the mirror image of a body

use crate::geom::{dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn neg(a: Vec3) -> Vec3 {
    [-a[0], -a[1], -a[2]]
}

/// the reflection `p -> p - 2 ((p - o) . n) n`
struct Mirror {
    o: Vec3,
    n: Vec3,
}

impl Mirror {
    fn point(&self, p: Vec3) -> Vec3 {
        let d = 2.0 * dot3(sub3(p, self.o), self.n);
        [p[0] - d * self.n[0], p[1] - d * self.n[1], p[2] - d * self.n[2]]
    }
    fn dir(&self, v: Vec3) -> Vec3 {
        let d = 2.0 * dot3(v, self.n);
        [v[0] - d * self.n[0], v[1] - d * self.n[1], v[2] - d * self.n[2]]
    }
}

impl Body {
    /// the mirror image of the body in the plane through `origin` with the normal `normal`
    /// (any length). Face normals keep pointing out of the body, loops are walked the other
    /// way round, the axis of every circle and arc is turned (a mirror image of a counter-
    /// clockwise path is clockwise about the mirrored axis), helices and screw surfaces change
    /// their hand. Refused (`Unsupported`): a helix or screw body mirrored in a plane that is
    /// neither horizontal nor a vertical plane through the Z axis; arcs of an outline whose
    /// mirrored axis is not +-z. Last guard: `check`, volume and area of the result must
    /// equal those of the original, else `Unsupported`.
    pub fn mirrored(&self, origin: Vec3, normal: Vec3) -> Result<Body, Refusal> {
        if !(origin.iter().chain(normal.iter()).all(|v| v.is_finite())) {
            return Err(Refusal::NotFinite);
        }
        let len = dot3(normal, normal).sqrt();
        if !(len > num!(length.zero_edge.solids_way)) || !len.is_finite() {
            return Err(Refusal::NotPositive);
        }
        let n = [normal[0] / len, normal[1] / len, normal[2] / len];
        let m = Mirror { o: origin, n };
        let horizontal = n[0].abs() < num!(angle.parallel.solids) && n[1].abs() < num!(angle.parallel.solids);
        let vertical = n[2].abs() < num!(angle.parallel.solids) && dot3(origin, n).abs() < num!(length.lies_on.sheet_app);
        if self.has_screw() && !(horizontal || vertical) {
            return Err(Refusal::Unsupported);
        }
        // direction of the mirror line in the xy plane (vertical case)
        let theta = n[0].atan2(-n[1]);
        let mut b = Body { vertices: self.vertices.iter().map(|&p| m.point(p)).collect(), ..Body::default() };
        for e in &self.edges {
            b.edges.push(match e {
                Edge::Line { from, to } => Edge::Line { from: *from, to: *to },
                Edge::Circle { center, axis, radius, vertex } => {
                    Edge::Circle { center: m.point(*center), axis: neg(m.dir(*axis)), radius: *radius, vertex: *vertex }
                }
                Edge::Arc { from, to, center, axis, radius } => {
                    // an arc of any axis (the round combine makes them about x or y or slanted):
                    // the volume and area guards at the end catch a body the measure cannot read
                    let a = neg(m.dir(*axis));
                    Edge::Arc { from: *from, to: *to, center: m.point(*center), axis: a, radius: *radius }
                }
                Edge::Hyperbola { from, to, center, axis, refdir, a, b: bb } => Edge::Hyperbola {
                    from: *from,
                    to: *to,
                    center: m.point(*center),
                    axis: neg(m.dir(*axis)),
                    refdir: m.dir(*refdir),
                    a: *a,
                    b: *bb,
                },
                Edge::Spline { from, to, curve, range, meet } => {
                    let turned = |s: &Surface| {
                        let mut s = s.clone();
                        match &mut s {
                            Surface::Plane { origin, normal: d } | Surface::Cylinder { origin, axis: d, .. } | Surface::Cone { origin, axis: d, .. } | Surface::Sphere { origin, axis: d, .. } | Surface::Torus { origin, axis: d, .. } => {
                                *origin = m.point(*origin);
                                *d = m.dir(*d);
                            }
                            Surface::Spline(s) => *s = std::sync::Arc::new(s.mapped(&|p| m.point(p))),
                            Surface::Screw { .. } => {}
                        }
                        s
                    };
                    Edge::Spline {
                        from: *from,
                        to: *to,
                        curve: Box::new(curve.mapped(&|p| m.point(p))),
                        range: *range,
                        meet: meet.as_ref().map(|x| Box::new(crate::spline::Meet { a: turned(&x.a), b: turned(&x.b) })),
                    }
                }
                Edge::Parabola { from, to, apex, axis, refdir, focal } => Edge::Parabola {
                    from: *from,
                    to: *to,
                    apex: m.point(*apex),
                    axis: neg(m.dir(*axis)),
                    refdir: m.dir(*refdir),
                    focal: *focal,
                },
                Edge::Ellipse { center, major, minor, vertex } => {
                    Edge::Ellipse { center: m.point(*center), major: m.dir(*major), minor: m.dir(*minor), vertex: *vertex }
                }
                Edge::EllipseArc { from, to, center, major, minor } => {
                    Edge::EllipseArc { from: *from, to: *to, center: m.point(*center), major: m.dir(*major), minor: m.dir(*minor) }
                }
                // vertical plane: the turn changes sign; horizontal plane: the rise does
                Edge::Helix { from, to, angle, rise } => {
                    if vertical {
                        Edge::Helix { from: *from, to: *to, angle: -angle, rise: *rise }
                    } else {
                        Edge::Helix { from: *from, to: *to, angle: *angle, rise: -rise }
                    }
                }
            });
        }
        for f in &self.faces {
            let surface = match &f.surface {
                Surface::Plane { origin, normal } => Surface::Plane { origin: m.point(*origin), normal: m.dir(*normal) },
                Surface::Cylinder { origin, axis, radius } => {
                    {
                    let a = m.dir(*axis);
                    // the axis of a cylinder has no sense: keep it near the old one
                    Surface::Cylinder { origin: m.point(*origin), axis: if dot3(a, *axis) < 0.0 { neg(a) } else { a }, radius: *radius }
                }
                }
                Surface::Cone { origin, axis, radius, half_angle } => {
                    Surface::Cone { origin: m.point(*origin), axis: m.dir(*axis), radius: *radius, half_angle: *half_angle }
                }
                Surface::Spline(s) => Surface::Spline(std::sync::Arc::new(s.mapped(&|p| m.point(p)))),
                Surface::Sphere { origin, axis, radius } => Surface::Sphere { origin: m.point(*origin), axis: m.dir(*axis), radius: *radius },
                Surface::Torus { origin, axis, major, minor } => {
                    Surface::Torus { origin: m.point(*origin), axis: m.dir(*axis), major: *major, minor: *minor }
                }
                Surface::Screw { gen, angle, rise } => {
                    // reflect, then run the generator backwards so that S_u x S_s is again
                    // the outward normal
                    let (gen2, angle2, rise2) = match gen {
                        Generator::Line { from, to } => {
                            let g = Generator::Line { from: m.point(*to), to: m.point(*from) };
                            (g, if vertical { -angle } else { *angle }, if vertical { *rise } else { -rise })
                        }
                        Generator::Arc { center, z, radius, start, sweep } => {
                            if vertical {
                                let c = m.point([center[0], center[1], *z]);
                                let g = Generator::Arc {
                                    center: [c[0], c[1]],
                                    z: *z,
                                    radius: *radius,
                                    start: 2.0 * theta - start - sweep,
                                    sweep: *sweep,
                                };
                                (g, -angle, *rise)
                            } else {
                                let c = m.point([center[0], center[1], *z]);
                                let g = Generator::Arc {
                                    center: [c[0], c[1]],
                                    z: c[2],
                                    radius: *radius,
                                    start: start + sweep,
                                    sweep: -sweep,
                                };
                                (g, *angle, -rise)
                            }
                        }
                    };
                    Surface::Screw { gen: gen2, angle: angle2, rise: rise2 }
                }
            };
            let flip = |l: &Loop| -> Loop { l.iter().rev().map(|&(e, r)| (e, !r)).collect() };
            // dS/du x dS/dv of a mirrored spline surface points the other way
            let outward = f.outward != matches!(surface, Surface::Spline(_));
            b.faces.push(Face { surface, outward, outer: flip(&f.outer), inner: f.inner.iter().map(flip).collect() });
        }
        // a cylinder wall between two closed rims keeps its upper rim (larger axis coordinate)
        // as `outer`; a mirror in a plane across the axis turns the order over
        for k in 0..b.faces.len() {
            let Surface::Cylinder { axis, .. } = b.faces[k].surface else { continue };
            let f = &b.faces[k];
            let (Some(&(ea, _)), [l]) = (f.outer.first(), f.inner.as_slice()) else { continue };
            let Some(&(eb, _)) = l.first() else { continue };
            if f.outer.len() != 1 || l.len() != 1 {
                continue;
            }
            if let (Some((_, ca)), Some((_, cb))) = (b.rim_plane(ea), b.rim_plane(eb)) {
                if dot3(ca, axis) < dot3(cb, axis) {
                    let f = &mut b.faces[k];
                    std::mem::swap(&mut f.outer, &mut f.inner[0]);
                }
            }
        }
        // top and bottom of the through-hole pairs: a horizontal mirror turns them over
        b.caps = if horizontal {
            self.caps.iter().map(|&(t, bo)| (bo, t)).collect()
        } else if n[2].abs() < num!(angle.parallel.solids) {
            self.caps.clone()
        } else {
            Vec::new()
        };
        let _ = add;
        b.check().map_err(|_| Refusal::Unsupported)?;
        let (v0, v1, a0, a1) = (self.volume(), b.volume(), self.area(), b.area());
        let close = |x: f64, y: f64| (x - y).abs() <= num!(relative.result_check.solids_bore_direct) * x.abs().max(y.abs()).max(num!(guard.division.mesh));
        if !(v1 > 0.0) || !close(v0, v1) || !close(a0, a1) {
            return Err(Refusal::Unsupported);
        }
        Ok(b)
    }
}
