// whole bodies with an edge between two surfaces that no other builder makes (cone with a slanted plane,
// cones and balls with skew axes, a torus with a plane, a spline surface), rounded by the general fillet.
// The change of volume is held against numbers that know nothing of paths and splines.
// FG58_DUMP=1 writes the bodies to /tmp/fg58/*.step

use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::fillet_general::{fillet_edges_general_fit, FilletFit, GENERAL_TOLERANCE};
use crate::fillet_general_fit::{curve, sites, ALONG};
use crate::fillet_general_path::{Carrier, Pair};
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;
use crate::spline_surface::SplineSurface;
use std::f64::consts::{PI, TAU};

const Z: Vec3 = [0.0, 0.0, 1.0];

fn unit(v: Vec3) -> Vec3 {
    unit3(v).unwrap()
}

fn plane(origin: Vec3, normal: Vec3) -> Surface {
    Surface::Plane { origin, normal: unit(normal) }
}

fn cone(tip: Vec3, axis: Vec3, half_angle: f64) -> Surface {
    // widening along the axis from the tip
    Surface::Cone { origin: add3(tip, scale3(unit(axis), 10.0 / half_angle.tan())), axis: unit(axis), radius: 10.0, half_angle }
}

/// a face for the meet: surface, does its normal point out of the body
type Side = (Surface, bool);

/// the meet of two faces round the axis (o, w): a closed spline counter-clockwise about w. `reach`: a guess
/// of its distance from the axis and of its height
fn ring(a: &Side, b: &Side, o: Vec3, w: Vec3, reach: [f64; 2]) -> crate::spline::SplineCurve {
    let w = unit(w);
    let u = unit(cross3(if w[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }, w));
    let v = cross3(w, u);
    let on = [Carrier::new(&a.0, a.1).unwrap(), Carrier::new(&b.0, b.1).unwrap()];
    let pair = Pair { on, r: 10.0, convex: true };
    let at = |t: f64| -> Vec3 {
        let (s, c) = t.sin_cos();
        let e: Vec3 = std::array::from_fn(|i| c * u[i] + s * v[i]);
        let x = add3(o, add3(scale3(e, reach[0]), scale3(w, reach[1])));
        pair.meet(x, cross3(w, e), 0.0).expect("a point of the edge").0
    };
    // (a spline surface is bent smoothly only between its knots: many pieces there)
    for n in [96, 384, 1536] {
        let breaks: Vec<f64> = (0..=n).map(|k| TAU * f64::from(k) / f64::from(n)).collect();
        let c = curve(&breaks, &sites(&breaks, ALONG).into_iter().map(at).collect::<Vec<_>>(), true).unwrap();
        let off = (0..777).map(|k| c.point(TAU * f64::from(k) / 777.0)).map(|p| pair.on.iter().map(|s| s.level(p).unwrap().0.abs()).fold(0.0, f64::max)).fold(0.0, f64::max);
        if off < if n < 384 { 2e-8 } else { 2e-6 } {
            return c;
        }
        println!("{n} pieces: the edge is {off:.1e} off its faces");
    }
    panic!("no edge");
}

fn push_ring(b: &mut Body, c: crate::spline::SplineCurve) -> EdgeId {
    b.vertices.push(c.point(0.0));
    let v = VertexId(b.vertices.len() as u32 - 1);
    b.edges.push(Edge::Spline { from: v, to: v, curve: Box::new(c), range: [0.0, TAU], meet: None });
    EdgeId(b.edges.len() as u32 - 1)
}

/// the body between two faces that meet in one closed edge; `w` points out of the second one
fn lens(a: Side, b: Side, o: Vec3, w: Vec3, reach: [f64; 2]) -> Body {
    let mut out = Body::empty();
    let e = push_ring(&mut out, ring(&a, &b, o, w, reach));
    out.faces.push(Face { surface: a.0, outward: a.1, outer: vec![(e, true)], inner: vec![] });
    out.faces.push(Face { surface: b.0, outward: b.1, outer: vec![(e, false)], inner: vec![] });
    out
}

/// rounds edge `e` with two tolerances, looks at the bodies by their meshes and through a STEP file. The
/// fillet and its room
fn round(name: &str, b: &Body, e: EdgeId, r: f64) -> FilletFit {
    b.check().unwrap_or_else(|x| panic!("{name}: the body itself: {x}"));
    let mut fits = Vec::new();
    for tol in [1e-4, GENERAL_TOLERANCE] {
        let t = std::time::Instant::now();
        let (f, fit) = fillet_edges_general_fit(b, &[e], r, tol).unwrap_or_else(|x| panic!("{name} at {tol}: {x}"));
        let took = t.elapsed();
        let fit = fit[0];
        let v = f.body.volume_measured().unwrap().value;
        println!("{name} r {r} tolerance {tol:.0e}: {} pieces, error {:.1e} mm, kink {:.1e} deg, grown {:.9}, body less room {:.1e}, {took:?}", fit.pieces, fit.error, fit.kink, fit.grown, fit.volume_gap);
        assert!(fit.error <= tol);
        let m = f.body.mesh_checked(0.002).unwrap();
        let mesh: f64 = m.triangles.iter().map(|t| { let p = t.map(|i| m.points[i as usize]); dot3(p[0], cross3(p[1], p[2])) / 6.0 }).sum();
        assert!((mesh / v - 1.0).abs() < 2e-3, "{name}: mesh {mesh} {v}");
        let text = crate::write_step(std::slice::from_ref(&f.body), name, (20.0 * tol).max(2e-6));
        let back = crate::read_step(text.as_bytes()).unwrap_or_else(|x| panic!("{name}: {x:?}"));
        let again = back.solids[0].body.volume_measured().unwrap().value;
        assert!((again / v - 1.0).abs() < 1e-7, "{name}: read again {again} {v}");
        if tol == GENERAL_TOLERANCE && std::env::var_os("FG58_DUMP").is_some() {
            std::fs::create_dir_all("/tmp/fg58").unwrap();
            std::fs::write(format!("/tmp/fg58/{name}_r{r}.step"), text).unwrap();
        }
        fits.push(fit);
    }
    // the body's own change of volume: a thousand times nearer to the room with the finer tolerance or
    // at the noise of the measure
    assert!(fits[1].volume_gap.abs() < 2e-6 * fits[1].grown.abs() + 1e-7, "{name}: {fits:?}");
    fits[1]
}

/// Steiner: a convex body with all its faces moved in by r (volume v, area s, integral of the mean curvature
/// m) and blown up again by r
fn blown(v: f64, s: f64, m: f64, r: f64) -> f64 {
    v + r * s + r * r * m + 4.0 * PI * r.powi(3) / 3.0
}

/// what a ball of radius r leaves of the tip of a cone
fn tip(half: f64, r: f64) -> f64 {
    // cone up to the touch circle, less the cap of the ball over it
    let (rho, high) = (r * half.cos(), r * half.cos() * half.cos() / half.sin());
    let cap = r * (1.0 - half.sin());
    PI * rho * rho * high / 3.0 - PI * cap * cap * (3.0 * r - cap) / 3.0
}

/// one face of a convex body with one edge: a flat one (point, normal) or a cone (tip, axis into its
/// wide side, half angle)
#[derive(Clone, Copy)]
enum Part {
    Flat(Vec3, Vec3),
    Cone(Vec3, Vec3, f64),
}

impl Part {
    fn side(&self) -> Side {
        match *self {
            Part::Flat(o, n) => (plane(o, n), true),
            Part::Cone(t, z, h) => (cone(t, z, h), true),
        }
    }
    fn inwards(&self, r: f64) -> Part {
        match *self {
            Part::Flat(o, n) => Part::Flat(add3(o, scale3(unit(n), -r)), n),
            Part::Cone(t, z, h) => Part::Cone(add3(t, scale3(unit(z), r / h.sin())), z, h),
        }
    }
    /// how far along the ray (o, d) it is left
    fn hit(&self, o: Vec3, d: Vec3) -> f64 {
        match *self {
            Part::Flat(p, n) => {
                let l = dot3(sub3(p, o), n) / dot3(d, n);
                if l > 0.0 { l } else { f64::INFINITY }
            }
            Part::Cone(t, z, h) => {
                let (z, v, c2) = (unit(z), sub3(o, t), h.cos() * h.cos());
                let (dz, vz) = (dot3(d, z), dot3(v, z));
                let (a, b, c) = (dz * dz - c2 * dot3(d, d), dz * vz - c2 * dot3(d, v), vz * vz - c2 * dot3(v, v));
                // the ray starts inside (c > 0): the first place where it is on the sheet of the tip
                let q = (b * b - a * c).max(0.0).sqrt();
                [(-b - q) / a, (-b + q) / a].into_iter().filter(|l| *l > 0.0 && vz + l * dz > 0.0).fold(f64::INFINITY, f64::min)
            }
        }
    }
    fn normal(&self, p: Vec3) -> Vec3 {
        match *self {
            Part::Flat(_, n) => unit(n),
            Part::Cone(t, z, h) => {
                let v = sub3(p, t);
                let e = unit(sub3(v, scale3(unit(z), dot3(v, unit(z)))));
                sub3(scale3(e, h.cos()), scale3(unit(z), h.sin()))
            }
        }
    }
}

/// volume, area and integral of the mean curvature of the convex body between two such faces, by sums over the
/// edge alone. `o` inside the edge's ring, on neither face
fn measures(parts: [Part; 2], o: Vec3, w: Vec3) -> (f64, f64, f64) {
    let w = unit(w);
    let u = unit(cross3([0.3, 0.9, -0.2], w));
    let x = cross3(w, u);
    // the edge: in every half plane about w the place where both faces are hit at once
    let at = |t: f64| -> Vec3 {
        let e: Vec3 = std::array::from_fn(|i| t.cos() * u[i] + t.sin() * x[i]);
        let ray = |a: f64| -> Vec3 { std::array::from_fn(|i| a.cos() * e[i] + a.sin() * w[i]) };
        // straight up the second face comes first, straight down the first
        let (mut lo, mut hi) = (-PI / 2.0 + 1e-9, PI / 2.0 - 1e-9);
        for _ in 0..60 {
            let m = (lo + hi) / 2.0;
            if parts[1].hit(o, ray(m)) < parts[0].hit(o, ray(m)) { hi = m } else { lo = m }
        }
        let d = ray((lo + hi) / 2.0);
        add3(o, scale3(d, parts[0].hit(o, d).min(parts[1].hit(o, d))))
    };
    // (sums over a full turn of smooth periodic terms: they gain digits faster than any power)
    const N: usize = 1440;
    let ps: Vec<Vec3> = (0..N).map(|k| at(TAU * k as f64 / N as f64)).collect();
    let d = |k: usize| -> Vec3 {
        // the derivative by differences of the eighth order
        let p = |j: isize| ps[(k as isize + j).rem_euclid(N as isize) as usize];
        std::array::from_fn(|i| [(1, 4.0 / 5.0), (2, -1.0 / 5.0), (3, 4.0 / 105.0), (4, -1.0 / 280.0)].iter().map(|(j, c)| c * (p(*j)[i] - p(-*j)[i])).sum::<f64>())
    };
    let (mut v, mut s, mut m) = (0.0, 0.0, 0.0);
    let mut area = [0.0; 3];
    for k in 0..N {
        area = add3(area, scale3(cross3(sub3(ps[k], o), d(k)), 0.5));
        let turn = dot3(parts[0].normal(ps[k]), parts[1].normal(ps[k])).clamp(-1.0, 1.0).acos();
        m += turn * len3(d(k)) / 2.0;
    }
    for (part, sign) in [(parts[1], 1.0), (parts[0], -1.0)] {
        // counter-clockwise about w: the vector area of the second face, less that of the first
        let va = scale3(area, sign);
        match part {
            Part::Flat(p, n) => {
                s += len3(va);
                v += dot3(sub3(p, o), unit(n)) * len3(va) / 3.0;
            }
            Part::Cone(t, z, h) => {
                s += dot3(va, unit(z)).abs() / h.sin();
                v += dot3(sub3(t, o), va) / 3.0;
                // mean curvature cos h / rho / 2 over dS = rho dphi dl: cos h / 2 times the length of the
                // line from the tip to the edge
                for k in 0..N {
                    let q = sub3(ps[k], t);
                    let e = sub3(q, scale3(unit(z), dot3(q, unit(z))));
                    let dphi = dot3(cross3(e, d(k)), unit(z)).abs() / dot3(e, e);
                    m += h.cos() / 2.0 * len3(q) * dphi;
                }
            }
        }
    }
    (v, s, m)
}

/// the room at the edge of such a body: its volume less the body after a ball has been everywhere in it, less
/// what the ball leaves at the tips
fn room_of(parts: [Part; 2], o: Vec3, w: Vec3, r: f64) -> f64 {
    let whole = measures(parts, o, w).0;
    let (v, s, m) = measures(parts.map(|p| p.inwards(r)), o, w);
    let tips: f64 = parts.iter().map(|p| if let Part::Cone(_, _, h) = p { tip(*h, r) } else { 0.0 }).sum();
    whole - blown(v, s, m, r) - tips
}

#[test]
fn a_cone_cut_off_at_a_slant() {
    // tip up at z = 30, the cut z = k y below: outer edge between a cone and a plane that is not square to it
    for (k, h, r) in [(0.3, 0.5f64, 1.0), (0.8, 0.5, 2.0), (0.5, 0.9, 0.7)] {
        let parts = [Part::Flat([0.0; 3], [0.0, k, -1.0]), Part::Cone([0.0, 0.0, 30.0], [0.0, 0.0, -1.0], h)];
        let b = lens(parts[0].side(), parts[1].side(), [0.0; 3], Z, [30.0 * h.tan(), 0.0]);
        // the whole cone over an ellipse: base times height by three
        let v = b.volume_checked().unwrap();
        let o = [0.0, 0.0, 6.0];
        let (w, ..) = measures(parts, o, Z);
        let want = room_of(parts, o, Z, r);
        let fit = round(&format!("cone_slant_{k}_{h}"), &b, EdgeId(0), r);
        println!("   body {:.1e}, room of Steiner {want:.9}: off {:.1e}", v / w - 1.0, -fit.grown / want - 1.0);
        assert!((v / w - 1.0).abs() < 1e-10 && (-fit.grown / want - 1.0).abs() < 1e-9);
    }
}

#[test]
fn two_cones_with_skew_axes() {
    for (lean, shift, h1, h2, r) in [(0.0, 2.0, 0.6, 0.8, 1.0), (0.2, 1.0, 0.6, 0.9, 1.0), (0.3, 3.0, 0.5, 1.2, 2.0)] {
        let parts = [Part::Cone([0.0, 0.0, -25.0], Z, h1), Part::Cone([shift, 0.0, 15.0], [f64::sin(lean), 0.0, -f64::cos(lean)], h2)];
        let b = lens(parts[0].side(), parts[1].side(), [0.0; 3], Z, [15.0, 0.0]);
        let v = b.volume_checked().unwrap();
        let o = [0.5, 0.0, 0.0];
        let (w, ..) = measures(parts, o, Z);
        let want = room_of(parts, o, Z, r);
        let fit = round(&format!("cones_{lean}_{shift}"), &b, EdgeId(0), r);
        println!("   body {:.1e}, room of Steiner {want:.9}: off {:.1e}", v / w - 1.0, -fit.grown / want - 1.0);
        assert!((v / w - 1.0).abs() < 1e-9 && (-fit.grown / want - 1.0).abs() < 1e-9);
    }
}

#[test]
fn a_slice_off_a_ring() {
    // the piece x > c of a ring (axis z), c not less than its middle radius: convex, one flat face
    let torus = |major: f64, minor: f64| Surface::Torus { origin: [0.0; 3], axis: Z, major, minor };
    let rule = crate::spline::gauss(40);
    // sums over the angle t of the ring's section, up to the plane x = c (with t = top sin(x), as the terms
    // go there like a root)
    let sums = |big: f64, a: f64, c: f64| -> (f64, f64, f64) {
        let top = ((c - big) / a).acos();
        let (mut v, mut s, mut m) = (0.0, 0.0, 0.0);
        for part in 0..8 {
            for (x, w) in &rule {
                let y = (f64::from(part) + (x + 1.0) / 2.0) / 8.0 * PI / 2.0;
                let (t, w) = (top * y.sin(), w / 16.0 * PI / 2.0 * top * y.cos());
                let rho = big + a * t.cos();
                let half = (c / rho).min(1.0).acos();
                // slices square to z: a segment of the circle rho
                v += 2.0 * w * a * t.cos() * rho * rho * (half - half.sin() * half.cos());
                s += 2.0 * w * 2.0 * a * rho * half;
                m += 2.0 * w * 2.0 * a * rho * half * (1.0 / a + t.cos() / rho) / 2.0;
                // the edge at half: (rho cos half, rho sin half, a sin t), four times
                let (dr, dz) = (-a * t.sin(), a * t.cos());
                let dy = rho * dr / (rho * rho - c * c).sqrt();
                let turn = (-(t.cos() * half.cos())).acos();
                m += 4.0 * w * dy.hypot(dz) * turn / 2.0;
            }
        }
        // the flat face
        let mut flat = 0.0;
        for part in 0..8 {
            for (x, w) in &rule {
                let y = (f64::from(part) + (x + 1.0) / 2.0) / 8.0 * PI / 2.0;
                let (t, w) = (top * y.sin(), w / 16.0 * PI / 2.0 * top * y.cos());
                let rho = big + a * t.cos();
                flat += 4.0 * w * (rho * rho - c * c).max(0.0).sqrt() * a * t.cos();
            }
        }
        (v, s + flat, m)
    };
    let (big, a) = (30.0, 12.0);
    for (c, r) in [(34.0, 1.0), (31.0, 2.0)] {
        let edge = |c: f64| lens((plane([c, 0.0, 0.0], [-1.0, 0.0, 0.0]), true), (torus(big, a), true), [c, 0.0, 0.0], [1.0, 0.0, 0.0], [12.0, 0.0]);
        let b = edge(c);
        let v = b.volume_checked().unwrap();
        let (w, ..) = sums(big, a, c);
        let (v1, s1, m1) = sums(big, a - r, c + r);
        let want = w - blown(v1, s1, m1, r);
        let fit = round(&format!("ring_slice_{c}"), &b, EdgeId(0), r);
        println!("   body {:.1e}, room of Steiner {want:.9}: off {:.1e}", v / w - 1.0, -fit.grown / want - 1.0);
        assert!((v / w - 1.0).abs() < 1e-9 && (-fit.grown / want - 1.0).abs() < 1e-9);
    }
}

/// a wavy roof over -20 .. 20 in x and y, about 8 high
fn roof(wave: f64) -> SplineSurface {
    let n = 8;
    let points = (0..n * n).map(|k| {
        let (i, j) = ((k / n) as f64, (k % n) as f64);
        [-20.0 + 40.0 * i / 7.0, -20.0 + 40.0 * j / 7.0, 8.0 + wave * ((i * 1.1).sin() + (j * 0.9 + 0.4).cos())]
    });
    let knots: Vec<f64> = (0..=5).map(f64::from).collect();
    SplineSurface { degree: [3, 3], nv: n, points: points.collect(), weights: None, knots: [knots.clone(), knots], mults: [vec![4, 1, 1, 1, 1, 4], vec![4, 1, 1, 1, 1, 4]], closed: [false; 2] }
}

fn wavy(wave: f64) -> Surface {
    Surface::Spline(std::sync::Arc::new(roof(wave)))
}

#[test]
fn a_spline_roof_on_a_cone() {
    // outer edge: a cone from its tip below up to the wavy roof
    for r in [0.5, 1.5] {
        let b = lens((cone([0.0, 1.0, -20.0], [0.05, 0.0, 1.0], 0.4), true), (wavy(1.0), true), [0.0; 3], Z, [11.0, 8.0]);
        let fit = round("roof", &b, EdgeId(0), r);
        assert!(fit.grown < 0.0);
    }
}

/// a cylinder of radius 16 from z = -20 up to the surface `top`, on which a cone with its tip up stands
fn stand(top: Side, foot: Part, high: f64) -> (Body, EdgeId) {
    let mut b = Body::empty();
    let wall = (Surface::Cylinder { origin: [0.0; 3], axis: Z, radius: 16.0 }, true);
    b.vertices.push([16.0, 0.0, -20.0]);
    b.edges.push(Edge::Circle { center: [0.0, 0.0, -20.0], axis: Z, radius: 16.0, vertex: VertexId(0) });
    let low = EdgeId(0);
    let rim = push_ring(&mut b, ring(&wall, &top, [0.0; 3], Z, [16.0, high]));
    let foot = foot.side();
    let e = push_ring(&mut b, ring(&top, &foot, [0.0; 3], Z, [8.0, high]));
    b.faces.push(Face { surface: plane([0.0, 0.0, -20.0], [0.0, 0.0, -1.0]), outward: true, outer: vec![(low, true)], inner: vec![] });
    b.faces.push(Face { surface: wall.0, outward: true, outer: vec![(low, false)], inner: vec![vec![(rim, true)]] });
    b.faces.push(Face { surface: top.0, outward: top.1, outer: vec![(rim, false)], inner: vec![vec![(e, true)]] });
    b.faces.push(Face { surface: foot.0, outward: foot.1, outer: vec![(e, false)], inner: vec![] });
    (b, e)
}

#[test]
fn a_cone_standing_on_a_cone_and_on_a_spline() {
    let foot = Part::Cone([1.0, 0.0, 30.0], [0.1, 0.0, -1.0], 0.35);
    for r in [1.0, 3.0] {
        // a blunt cone as the ground, its tip under the other one
        let (b, e) = stand((cone([0.0, 0.0, 12.0], [0.0, 0.0, -1.0], 1.35), true), foot, 10.0);
        let fit = round("cone_on_cone", &b, e, r);
        assert!(fit.grown > 0.0);
        let (b, e) = stand((wavy(0.8), true), foot, 8.0);
        let fit = round("cone_on_spline", &b, e, r);
        assert!(fit.grown > 0.0);
        // and the outer rim of the wavy ground
        let fit = round("spline_rim", &b, EdgeId(1), r / 2.0);
        assert!(fit.grown < 0.0);
    }
}

#[test]
fn what_no_ball_fits_is_told() {
    // hollows of the wavy ground are tighter than the ball: its offset folds
    let foot = Part::Cone([1.0, 0.0, 30.0], [0.1, 0.0, -1.0], 0.35);
    let (b, e) = stand((wavy(2.5), true), foot, 8.0);
    b.check().unwrap();
    let mut told = Vec::new();
    for r in [1.0, 4.0, 6.0, 7.0, 9.0] {
        let x = fillet_edges_general_fit(&b, &[e], r, GENERAL_TOLERANCE).map(|x| x.1[0].grown);
        println!("wavy ground, r {r}: {x:?}");
        told.push(x);
    }
    assert!(told[0].is_ok() && told[4].is_err() && !told.iter().any(|x| matches!(x, Err(Refusal::FilletUnproven))));
    // the ball of the tip: a cone that is too thin for it
    let parts = [Part::Flat([0.0; 3], [0.0, 0.2, -1.0]), Part::Cone([0.0, 0.0, 10.0], [0.0, 0.0, -1.0], 0.4)];
    let b = lens(parts[0].side(), parts[1].side(), [0.0; 3], Z, [4.0, 0.0]);
    for r in [2.0, 2.9, 3.5] {
        let x = fillet_edges_general_fit(&b, &[EdgeId(0)], r, GENERAL_TOLERANCE).map(|x| x.1[0].grown);
        println!("small cone, r {r}: {x:?}");
        assert_eq!(x.is_ok(), r < 2.5);
    }
}
