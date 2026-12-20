// screw shapes: an outline pulled along Z while it turns (twisted), and a small profile
// carried round the Z axis while it climbs (helix)

use crate::arcs::ang;
use crate::bent::{self, Seg};
use crate::geom::*;
use crate::model::*;
use crate::outline::Outline;
use crate::prism::prism;
use crate::refusal::Refusal;
use crate::screw::helix_at;
use crate::validate::{check_path, validate};
use std::f64::consts::TAU;

// loops a wall contributes to the top and bottom plane
struct Rim {
    top: Loop,
    bottom: Loop,
}

/// the outline in z = 0 pulled to z = `height` while it turns evenly by `twist_deg` around
/// the Z axis (positive: counter-clockwise seen from +Z). Bottom and top are flat; the walls
/// are screw surfaces, the vertical edges of the prism become helices. A twist of 0 is
/// `prism`. Refused: as `prism`, a twist above 3600 degrees (NotPositive).
pub fn twisted(outer: &Outline, holes: &[Outline], height: f64, twist_deg: f64) -> Result<Body, Refusal> {
    if !twist_deg.is_finite() {
        return Err(Refusal::NotFinite);
    }
    validate(outer, holes, height)?;
    if twist_deg.abs() > 3600.0 {
        return Err(Refusal::NotPositive);
    }
    if twist_deg.abs() < 1e-9 {
        return prism(outer, holes, height);
    }
    let theta = twist_deg.to_radians();
    let mut b = Body::empty();
    let top = b.push_face(plane_face([0.0, 0.0, height], [0.0, 0.0, 1.0]));
    let bot = b.push_face(plane_face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]));
    let rim = add_wall(&mut b, outer, height, theta, false);
    b.faces[top.0 as usize].outer = rim.top;
    b.faces[bot.0 as usize].outer = rim.bottom;
    for h in holes {
        let rim = add_wall(&mut b, h, height, theta, true);
        b.faces[top.0 as usize].inner.push(rim.top);
        b.faces[bot.0 as usize].inner.push(rim.bottom);
    }
    Ok(b)
}

fn plane_face(origin: Vec3, normal: Vec3) -> Face {
    Face { surface: Surface::Plane { origin, normal }, outward: true, outer: Vec::new(), inner: Vec::new() }
}

// outer outlines run counter-clockwise, holes clockwise, seen from above
fn add_wall(b: &mut Body, o: &Outline, h: f64, theta: f64, hole: bool) -> Rim {
    match o {
        Outline::Circle { center, radius } => {
            if center[0].hypot(center[1]) <= 1e-12 {
                // a circle round the axis turns into itself: a plain cylinder
                let (et, eb, _) = b.add_circle_wall(*center, *radius, 0.0, h, hole);
                Rim { top: vec![(et, hole)], bottom: vec![(eb, !hole)] }
            } else {
                add_circle(b, *center, *radius, h, theta, hole)
            }
        }
        Outline::Path(p) => {
            let mut pts = p.to_vec();
            if (signed_area(&pts) > 0.0) == hole {
                pts.reverse();
            }
            let n = pts.len();
            let g: Vec<Seg> = (0..n).map(|i| Seg { from: pts[i], to: pts[(i + 1) % n], arc: None }).collect();
            add_ring(b, &g, h, theta)
        }
        Outline::Bent { start, sides } => {
            let mut g = bent::segs(*start, sides);
            if (bent::area(&g) > 0.0) == hole {
                g = bent::reverse(&g);
            }
            add_ring(b, &g, h, theta)
        }
    }
}

// a closed ring of lines and arcs (outer counter-clockwise, holes clockwise): the bottom and
// top rims, one helix per corner, one screw face per side
fn add_ring(b: &mut Body, g: &[Seg], h: f64, theta: f64) -> Rim {
    let n = g.len();
    let vb: Vec<VertexId> = g.iter().map(|s| b.push_vertex([s.from[0], s.from[1], 0.0])).collect();
    let vt: Vec<VertexId> = vb.iter().map(|&v| {
        let p = helix_at(b.pos(v), theta, h, 1.0);
        b.push_vertex(p)
    }).collect();
    let rim = |b: &mut Body, v: &[VertexId], top: bool| -> Vec<EdgeId> {
        (0..n)
            .map(|i| {
                let e = match g[i].arc {
                    None => Edge::Line { from: v[i], to: v[(i + 1) % n] },
                    Some((c, ccw)) => {
                        // the top rim is the bottom rim turned
                        let center = if top { helix_at([c[0], c[1], 0.0], theta, h, 1.0) } else { [c[0], c[1], 0.0] };
                        Edge::Arc {
                            from: v[i],
                            to: v[(i + 1) % n],
                            center,
                            axis: [0.0, 0.0, if ccw { 1.0 } else { -1.0 }],
                            radius: g[i].radius(),
                        }
                    }
                };
                b.push_edge(e)
            })
            .collect()
    };
    let eb = rim(b, &vb, false);
    let et = rim(b, &vt, true);
    let eh: Vec<EdgeId> = (0..n).map(|i| b.push_edge(Edge::Helix { from: vb[i], to: vt[i], angle: theta, rise: h })).collect();
    for i in 0..n {
        let j = (i + 1) % n;
        let s = &g[i];
        let gen = match s.arc {
            None => Generator::Line { from: [s.from[0], s.from[1], 0.0], to: [s.to[0], s.to[1], 0.0] },
            Some((c, _)) => Generator::Arc { center: c, z: 0.0, radius: s.radius(), start: ang(c, s.from), sweep: s.sweep() },
        };
        let outer = vec![(eb[i], false), (eh[j], false), (et[i], true), (eh[i], true)];
        b.push_face(Face { surface: Surface::Screw { gen, angle: theta, rise: h }, outward: true, outer, inner: Vec::new() });
    }
    Rim { top: et.iter().map(|&e| (e, false)).collect(), bottom: eb.iter().rev().map(|&e| (e, true)).collect() }
}

// a full circle off the axis: one screw face with a seam (the helix of the circle's start)
fn add_circle(b: &mut Body, c: [f64; 2], r: f64, h: f64, theta: f64, hole: bool) -> Rim {
    let vb = b.push_vertex([c[0] + r, c[1], 0.0]);
    let pt = helix_at(b.pos(vb), theta, h, 1.0);
    let vt = b.push_vertex(pt);
    let ct = helix_at([c[0], c[1], 0.0], theta, h, 1.0);
    let axis = [0.0, 0.0, 1.0];
    let eb = b.push_edge(Edge::Circle { center: [c[0], c[1], 0.0], axis, radius: r, vertex: vb });
    let et = b.push_edge(Edge::Circle { center: ct, axis, radius: r, vertex: vt });
    let eh = b.push_edge(Edge::Helix { from: vb, to: vt, angle: theta, rise: h });
    let sweep = if hole { -TAU } else { TAU };
    let gen = Generator::Arc { center: c, z: 0.0, radius: r, start: 0.0, sweep };
    let outer = if hole {
        vec![(eb, true), (eh, false), (et, false), (eh, true)]
    } else {
        vec![(eb, false), (eh, false), (et, true), (eh, true)]
    };
    b.push_face(Face { surface: Surface::Screw { gen, angle: theta, rise: h }, outward: true, outer, inner: Vec::new() });
    Rim { top: vec![(et, hole)], bottom: vec![(eb, !hole)] }
}

/// The closed outline `profile`, points [r, z] with r > 0, lying in the half plane through
/// the Z axis at angle 0, carried round the axis for `turns` turns (a fraction is allowed)
/// while it climbs `pitch` per turn (a negative pitch goes down). The two ends are flat: the
/// profile at the start and at the end. Refused: NotFinite; NotPositive (turns, pitch = 0, a
/// radius <= 0); TooFewPoints, ZeroLengthSide, SelfCrossing of the profile; SelfOverlap when
/// the profile is as high as the pitch and the sweep has a full turn or more; Unsupported
/// above 10000 turns.
pub fn helix(profile: &[[f64; 2]], pitch: f64, turns: f64) -> Result<Body, Refusal> {
    if !(pitch.is_finite() && turns.is_finite() && profile.iter().all(|p| p[0].is_finite() && p[1].is_finite())) {
        return Err(Refusal::NotFinite);
    }
    if turns <= 0.0 || pitch == 0.0 || profile.iter().any(|p| p[0] <= TOL) {
        return Err(Refusal::NotPositive);
    }
    check_path(&Outline::Path(profile.to_vec()))?;
    let zs = profile.iter().map(|p| p[1]);
    let height = zs.clone().fold(f64::MIN, f64::max) - zs.fold(f64::MAX, f64::min);
    if turns >= 1.0 && height >= pitch.abs() - 1e-12 {
        return Err(Refusal::SelfOverlap);
    }
    if turns > 10_000.0 {
        return Err(Refusal::Unsupported);
    }
    // clockwise in the (r, z) plane: then the normal S_u x S_s of every side points out
    let mut pts = profile.to_vec();
    if signed_area(&pts) > 0.0 {
        pts.reverse();
    }
    let n = pts.len();
    let (angle, rise) = (TAU * turns, pitch * turns);
    let mut b = Body::empty();
    let vs: Vec<VertexId> = pts.iter().map(|p| b.push_vertex([p[0], 0.0, p[1]])).collect();
    let ve: Vec<VertexId> = vs.iter().map(|&v| {
        let p = helix_at(b.pos(v), angle, rise, 1.0);
        b.push_vertex(p)
    }).collect();
    let es: Vec<EdgeId> = (0..n).map(|i| b.push_edge(Edge::Line { from: vs[i], to: vs[(i + 1) % n] })).collect();
    let ee: Vec<EdgeId> = (0..n).map(|i| b.push_edge(Edge::Line { from: ve[i], to: ve[(i + 1) % n] })).collect();
    let eh: Vec<EdgeId> = (0..n).map(|i| b.push_edge(Edge::Helix { from: vs[i], to: ve[i], angle, rise })).collect();
    let (sn, cs) = angle.sin_cos();
    let start = b.push_face(plane_face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]));
    let end = b.push_face(plane_face([0.0, 0.0, 0.0], [-sn, cs, 0.0]));
    b.faces[start.0 as usize].outer = es.iter().rev().map(|&e| (e, true)).collect();
    b.faces[end.0 as usize].outer = ee.iter().map(|&e| (e, false)).collect();
    for i in 0..n {
        let j = (i + 1) % n;
        let (p, q) = (pts[i], pts[j]);
        let gen = Generator::Line { from: [p[0], 0.0, p[1]], to: [q[0], 0.0, q[1]] };
        let outer = vec![(es[i], false), (eh[j], false), (ee[i], true), (eh[i], true)];
        b.push_face(Face { surface: Surface::Screw { gen, angle, rise }, outward: true, outer, inner: Vec::new() });
    }
    Ok(b)
}
