// the numerical core of the general fillet against closed forms (the bodies: tests/fillet_general.rs)

use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::fillet_general_fit::{canal, curve, sites, ALONG};
use crate::fillet_general_path::{Carrier, Pair, Path};
use crate::fillet_general_room::volume;
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::spline_surface::{Patch, SplineSurface};
use std::f64::consts::{PI, TAU};

const X: Vec3 = [1.0, 0.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

fn plane(origin: Vec3, normal: Vec3) -> Surface {
    Surface::Plane { origin, normal }
}

fn wavy() -> SplineSurface {
    let (nu, nv) = (7, 5);
    let points = (0..nu * nv).map(|k| {
        let (i, j) = ((k / nv) as f64, (k % nv) as f64);
        [i * 2.0, j * 3.0 + 0.2 * i, (i * 1.3).sin() + 0.5 * (j * 1.7).cos()]
    });
    SplineSurface { degree: [3, 2], nv, points: points.collect(), weights: None, knots: [vec![0.0, 1.0, 1.5, 4.0, 5.0], vec![-1.0, 0.0, 2.0, 3.0]], mults: [vec![4, 1, 1, 1, 4], vec![3, 1, 1, 3]], closed: [false; 2] }
}

fn closed_path<'a>(a: &'a Surface, b: &'a Surface, out: [bool; 2], convex: bool, r: f64, p: Vec3, t: Vec3, long: f64) -> Path<'a> {
    let on = [Carrier::new(a, out[0]).unwrap(), Carrier::new(b, out[1]).unwrap()];
    Pair { on, r, convex }.path(p, unit3(t).unwrap(), long, true, &|_, _, _| Ok(false)).unwrap()
}

#[test]
fn the_offset_of_every_surface_has_the_right_place_and_normal() {
    let tilt = unit3([0.3, -0.5, 0.8]).unwrap();
    let o = [3.0, -2.0, 7.0];
    let list = [
        plane(o, tilt),
        Surface::Cylinder { origin: o, axis: tilt, radius: 5.0 },
        Surface::Cone { origin: o, axis: tilt, radius: 6.0, half_angle: 0.4 },
        Surface::Sphere { origin: o, axis: Z, radius: 5.0 },
        Surface::Torus { origin: o, axis: tilt, major: 9.0, minor: 4.0 },
        Surface::Spline(std::sync::Arc::new(wavy())),
    ];
    for s in &list {
        for (side, d) in [(true, 0.3), (true, -0.3), (false, 0.3), (false, -0.3), (true, -0.15)] {
            let c = Carrier::new(s, side).unwrap();
            for k in 0..60 {
                // a point of the surface with its normal, by the shape's own rule
                let start = [o[0] + 4.0 * (k as f64).sin(), o[1] + 5.0 * (1.7 * k as f64).cos(), o[2] + 3.0 * (0.6 * k as f64).sin()];
                let (q, n) = if let Surface::Spline(w) = s {
                    let p = Patch::new(w);
                    let uv = [0, 1].map(|i| p.lo[i] + (p.hi[i] - p.lo[i]) * (0.1 + 0.8 * ((k * (7 + 6 * i)) % 60) as f64 / 60.0));
                    (p.at(uv).p, p.normal(uv).map(|x| if side { x } else { -x }))
                } else {
                    let Some((l, n)) = c.level(start) else { continue };
                    (sub3(start, scale3(n, l)), n)
                };
                assert!(c.level(q).unwrap().0.abs() < 1e-12);
                let (l, m) = c.level(add3(q, scale3(n, d))).unwrap();
                assert!((l - d).abs() < 1e-11 && len3(sub3(n, m)) < 1e-9, "{s:?} {side} {d}: {l} {n:?} {m:?}");
                // the stretch of the offset, against two neighbouring normals
                let t = unit3(cross3(n, X)).unwrap();
                let near = |h: f64| { let x = add3(q, scale3(t, h)); let (l, n) = c.level(x).unwrap(); (sub3(x, scale3(n, l)), n) };
                let ((p0, n0), (p1, n1)) = (near(-1e-4), near(1e-4));
                let along = dot3(sub3(n1, n0), sub3(p1, p0)) / dot3(sub3(p1, p0), sub3(p1, p0));
                let k = c.bend(q);
                assert!(along > k[0].min(k[1]) - 1e-4 && along < k[0].max(k[1]) + 1e-4, "{s:?}: {along} not in {k:?}");
            }
        }
    }
}

#[test]
fn splines_are_interpolated_to_the_sixth_order() {
    let f = |t: f64| [3.0 * t.cos(), 3.0 * t.sin(), 0.4 * (2.0 * t).cos()];
    let mut last = 1.0;
    for n in [8, 16, 32] {
        // uneven breaks
        let b: Vec<f64> = (0..=n).map(|k| TAU * k as f64 / n as f64).map(|t| t + 0.1 * t.sin()).collect();
        let c = curve(&b, &sites(&b, ALONG).into_iter().map(f).collect::<Vec<_>>(), true).unwrap();
        let e = (0..500).map(|k| TAU * k as f64 / 499.0).map(|t| len3(sub3(c.point(t), f(t)))).fold(0.0, f64::max);
        println!("{n} pieces: {e:.2e}");
        assert!(e < last / 30.0);
        last = e;
    }
}

// the path against its closed form; the canal and the volume of the room for every one
fn judge(name: &str, p: &Path, form: &dyn Fn(Vec3) -> f64, length: f64, room: Option<f64>) {
    let l = p.length();
    let worst = (0..=400).map(|k| form(p.at(l * k as f64 / 400.0).unwrap().c)).fold(0.0, f64::max);
    let t0 = std::time::Instant::now();
    let c = canal(p, 1e-6).unwrap();
    let t1 = t0.elapsed();
    let fine = canal(p, 1e-8).unwrap();
    let (v, e) = volume(p, None).unwrap();
    println!("{name}: nodes {} off the closed form {worst:.1e}, length off {:.1e}; fit 1e-6: {} pieces, error {:.1e}, kink {:.1e} rad, {t1:?}; fit 1e-8: {} pieces {:.1e}; room {v:.9} +- {e:.0e} ({:.0e})", p.nodes.len(), l / length - 1.0, c.surface.knots[1].len() - 1, c.error, c.kink, fine.surface.knots[1].len() - 1, fine.error, room.map_or(0.0, |x| v / x - 1.0));
    assert!(worst < 1e-11 && (l / length - 1.0).abs() < 1e-6 && c.error <= 1e-6 && c.kink < 1e-4 && fine.error < 1e-8);
    if let Some(x) = room {
        assert!((v / x - 1.0).abs() < 1e-9);
    }
}

#[test]
fn circles_of_plane_cylinder_cone_and_sphere() {
    let floor = plane([0.0; 3], Z);
    // the foot of a cylinder on a plate: filled, a circle of radius 10 + 2 at the height 2
    let pin = Surface::Cylinder { origin: [0.0; 3], axis: Z, radius: 10.0 };
    let p = closed_path(&floor, &pin, [true, true], false, 2.0, [10.0, 0.0, 0.0], [0.0, -1.0, 0.0], 20.0 * PI);
    let area = 4.0 - PI;
    let arm = 10.0 + 2.0 * (5.0 / 6.0 - PI / 4.0) / (1.0 - PI / 4.0) - 0.0;
    judge("plane and cylinder", &p, &|c| (c[0].hypot(c[1]) - 12.0).abs().max((c[2] - 2.0).abs()), TAU * 12.0, Some(area * TAU * arm));
    // the rim of a pin's end: an outer edge
    let p = closed_path(&floor, &pin, [true, true], true, 2.0, [10.0, 0.0, 0.0], [0.0, 1.0, 0.0], 20.0 * PI);
    let arm = 10.0 - 2.0 * (5.0 / 6.0 - PI / 4.0) / (1.0 - PI / 4.0);
    judge("rim of a pin", &p, &|c| (c[0].hypot(c[1]) - 8.0).abs().max((c[2] + 2.0).abs()), TAU * 8.0, Some(area * TAU * arm));
    // a cone standing on the plate, its radius growing downwards: the centre at the height r
    let h: f64 = 0.4;
    let cone = Surface::Cone { origin: [0.0; 3], axis: [0.0, 0.0, -1.0], radius: 10.0, half_angle: h };
    let p = closed_path(&floor, &cone, [true, true], false, 2.0, [10.0, 0.0, 0.0], [0.0, -1.0, 0.0], 20.0 * PI);
    // (rho - 10) cos h + z sin h = r at z = r
    let rho = 10.0 + 2.0 * (1.0 - h.sin()) / h.cos();
    judge("plane and cone", &p, &|c| (c[0].hypot(c[1]) - rho).abs().max((c[2] - 2.0).abs()), TAU * rho, None);
    // a ball of radius 10 cut by the plate 6 above its centre: circle at distance 12 from the centre
    let ball = Surface::Sphere { origin: [0.0, 0.0, -6.0], axis: Z, radius: 10.0 };
    let p = closed_path(&floor, &ball, [true, true], false, 2.0, [8.0, 0.0, 0.0], [0.0, -1.0, 0.0], 16.0 * PI);
    let rho = (144.0f64 - 64.0).sqrt();
    judge("plane and sphere", &p, &|c| (c[0].hypot(c[1]) - rho).abs().max((c[2] - 2.0).abs()), TAU * rho, None);
}

#[test]
fn ellipses_of_a_slanted_plane_and_of_two_cylinders() {
    // a cylinder on a plane tilted by 30 degrees: the centre runs on the cylinder of radius 12 in the
    // plane 2 above: an ellipse
    let n = [0.0, -(0.5f64), 0.75f64.sqrt()];
    let floor = plane([0.0; 3], n);
    let pin = Surface::Cylinder { origin: [0.0; 3], axis: Z, radius: 10.0 };
    let long = |r: f64| (0..20000).map(|k| { let t = TAU * (k as f64 + 0.5) / 20000.0; (r * t.sin()).hypot(r * t.cos() * (2.0 / 3f64.sqrt())) }).sum::<f64>() * TAU / 20000.0;
    let p = closed_path(&floor, &pin, [true, true], false, 2.0, [10.0, 0.0, 0.0], [0.0, -1.0, -(1.0 / 3f64.sqrt())], long(10.0));
    judge("cylinder on a slanted plane", &p, &|c| (c[0].hypot(c[1]) - 12.0).abs().max((dot3(c, n) - 2.0).abs()), long(12.0), None);
    // two cylinders of radius 10 crossing square: the edges are two ellipses in the planes x = +-z, so are the
    // paths, with radius 12. (Followed over a quarter only: at the crossing of the two the faces touch)
    let a = Surface::Cylinder { origin: [0.0; 3], axis: Z, radius: 10.0 };
    let b = Surface::Cylinder { origin: [0.0; 3], axis: X, radius: 10.0 };
    let on = [Carrier::new(&a, true).unwrap(), Carrier::new(&b, true).unwrap()];
    let pair = Pair { on, r: 2.0, convex: false };
    let start = [10.0, 0.0, 10.0];
    let (n0, n1) = (X, Z);
    let t = scale3(cross3(n0, n1), -1.0);
    let p = pair.path(start, t, 20.0, false, &|_, c, f| Ok(if f { c.c[1] > 9.0 } else { c.c[1] < -9.0 })).unwrap();
    let worst = (0..=400).map(|k| p.at(p.length() * k as f64 / 400.0).unwrap().c).map(|c| (c[0] - c[2]).abs().max((c[0].hypot(c[1]) - 12.0).abs())).fold(0.0, f64::max);
    let c = canal(&p, 1e-6).unwrap();
    println!("two cylinders: nodes {} off the ellipse {worst:.1e}, pieces {}, error {:.1e}, kink {:.1e}", p.nodes.len(), c.surface.knots[1].len() - 1, c.error, c.kink);
    assert!(worst < 1e-11 && c.error < 1e-6);
}

#[test]
fn a_line_of_two_planes() {
    let (a, b) = (plane([0.0; 3], Z), plane([0.0; 3], X));
    let on = [Carrier::new(&a, true).unwrap(), Carrier::new(&b, true).unwrap()];
    let p = Pair { on, r: 1.5, convex: true }.path([0.0; 3], [0.0, 1.0, 0.0], 30.0, false, &|_, c, f| Ok(if f { c.c[1] > 15.0 } else { c.c[1] < -15.0 })).unwrap();
    let worst = (0..=100).map(|k| p.at(p.length() * k as f64 / 100.0).unwrap().c).map(|c| (c[0] + 1.5).abs().max((c[2] + 1.5).abs())).fold(0.0, f64::max);
    println!("two planes: nodes {} off the line {worst:.1e}", p.nodes.len());
    assert!(worst < 1e-13);
}

#[test]
fn a_ball_larger_than_the_hollow_is_told() {
    // the floor of a blind hole of radius 3
    let floor = plane([0.0; 3], Z);
    let wall = Surface::Cylinder { origin: [0.0; 3], axis: Z, radius: 3.0 };
    for (r, good) in [(2.9, true), (2.999, false), (3.5, false)] {
        let on = [Carrier::new(&floor, true).unwrap(), Carrier::new(&wall, false).unwrap()];
        let p = Pair { on, r, convex: false }.path([3.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0 * PI, true, &|_, _, _| Ok(false));
        assert_eq!(p.is_ok(), good, "{r}: {:?}", p.err());
    }
}

#[test]
fn the_room_at_a_slanted_end_against_a_closed_form() {
    // a pin cut off by the plane z = k y. The body rounded all over is the smaller body (all faces moved
    // in by r) blown up by r: volume V + r S + r^2 M + 4 pi r^3 / 3 of the smaller body (Steiner), exact
    // up to one integral along an ellipse. Less the round at the square end, whose volume is known
    let (big, high) = (10.0, 30.0);
    for (k, r) in [(0.3f64, 1.0f64), (0.577, 2.0), (0.577, 3.0), (1.0, 2.0)] {
        let (a, q) = (big - r, (1.0 + k * k).sqrt());
        let h = high - r - r * q;
        let n = 4000;
        let edge = (0..n).map(|i| TAU * (f64::from(i) + 0.5) / f64::from(n)).map(|t| (-k * t.sin() / q).acos() * a * (1.0 + (k * t.cos()).powi(2)).sqrt()).sum::<f64>() * TAU / f64::from(n);
        let (v, s, m) = (PI * a * a * h, PI * a * a * (1.0 + q) + TAU * a * h, PI * h + PI * PI / 2.0 * a + edge / 2.0);
        let all = v + r * s + r * r * m + 4.0 * PI * r.powi(3) / 3.0;
        let square = (4.0 - PI) / 4.0 * r * r * TAU * (big - r * (5.0 / 6.0 - PI / 4.0) / (1.0 - PI / 4.0));
        let want = PI * big * big * high - all - square;
        let floor = plane([0.0; 3], unit3([0.0, -k, 1.0]).unwrap());
        let pin = Surface::Cylinder { origin: [0.0; 3], axis: Z, radius: big };
        let p = closed_path(&floor, &pin, [true, true], true, r, [big, 0.0, 0.0], [0.0, 1.0, k], TAU * big * q);
        let (got, err) = volume(&p, None).unwrap();
        println!("slanted end k {k} r {r}: room {got:.9} +- {err:.0e}, closed form off {:.1e}", got / want - 1.0);
        assert!((got / want - 1.0).abs() < 1e-8);
    }
}
