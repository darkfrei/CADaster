// revolve_outline: outlines of lines and arcs turned about the axis. Volumes and areas by
// closed formulas: V = pi * closed integral of r^2 dz along the profile (Pappus), and for an
// arc r = R + a cos t, z = h + a sin t the integrals have a primitive.
use cadaster_kernel::{read_step, revolve, revolve_outline, Body, Outline, Refusal, Side, Surface};
use std::f64::consts::{PI, SQRT_2, TAU};

fn line(x: f64, z: f64) -> Side {
    Side::Line([x, z])
}
fn arc(x: f64, z: f64, c: [f64; 2], ccw: bool) -> Side {
    Side::Arc { to: [x, z], center: c, ccw }
}
fn bent(start: [f64; 2], sides: &[Side]) -> Outline {
    Outline::Bent { start, sides: sides.to_vec() }
}

/// volume and area of the turned body, from the profile alone
fn formula(start: [f64; 2], sides: &[Side]) -> (f64, f64) {
    let (mut v, mut a, mut p) = (0.0, 0.0, start);
    for s in sides {
        match *s {
            Side::Line(q) => {
                v += (q[1] - p[1]) * (p[0] * p[0] + p[0] * q[0] + q[0] * q[0]) / 3.0;
                a += PI * (p[0] + q[0]) * (q[0] - p[0]).hypot(q[1] - p[1]);
                p = q;
            }
            Side::Curve(_) => unreachable!("no curves here"),
            Side::Arc { to, center: c, ccw } => {
                let r = (p[0] - c[0]).hypot(p[1] - c[1]);
                let t0 = (p[1] - c[1]).atan2(p[0] - c[0]);
                let t1 = (to[1] - c[1]).atan2(to[0] - c[0]);
                let t1 = if ccw { t0 + (t1 - t0).rem_euclid(TAU) } else { t0 - (t0 - t1).rem_euclid(TAU) };
                let f = |t: f64| r * (c[0] * c[0] * t.sin() + 2.0 * c[0] * r * (t / 2.0 + (2.0 * t).sin() / 4.0) + r * r * (t.sin() - t.sin().powi(3) / 3.0));
                v += f(t1) - f(t0);
                a += TAU * r * (c[0] * (t1 - t0) + r * (t1.sin() - t0.sin())).abs();
                p = to;
            }
        }
    }
    (PI * v.abs(), a)
}

fn near(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs(), "{a} is not {b}: {:.2e} relative", (a - b).abs() / b.abs());
}

/// everything a good body must do: closed, measured, meshed, written and read again
fn whole(b: &Body, v: f64, a: f64) {
    b.check().unwrap();
    near(b.volume_checked().unwrap(), v, 1e-12);
    near(b.area_checked().unwrap(), a, 1e-12);
    let size = v.cbrt();
    let (rough, fine) = (b.mesh_checked(size * 0.01).unwrap(), b.mesh_checked(size * 0.001).unwrap());
    for m in [&rough, &fine] {
        assert!(m.is_closed());
    }
    let vol = |m: &cadaster_kernel::Mesh| {
        m.triangles.iter().map(|t| {
            let [p, q, r] = t.map(|i| m.points[i as usize]);
            (p[0] * (q[1] * r[2] - q[2] * r[1]) - p[1] * (q[0] * r[2] - q[2] * r[0]) + p[2] * (q[0] * r[1] - q[1] * r[0])) / 6.0
        }).sum::<f64>()
    };
    near(vol(&fine), v, 0.02);
    let text = b.step("part");
    assert!(!text.contains("B_SPLINE"));
    let again = read_step(text.as_bytes()).unwrap().solids;
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].body.faces.len(), b.faces.len());
    near(again[0].body.volume_checked().unwrap(), v, 1e-11);
}

fn good(start: [f64; 2], sides: &[Side]) -> Body {
    let (v, a) = formula(start, sides);
    let b = revolve_outline(&bent(start, sides)).unwrap();
    whole(&b, v, a);
    // the same outline walked the other way gives the same body
    let mut pts = vec![start];
    pts.extend(sides.iter().map(|s| match s { Side::Line(t) | Side::Arc { to: t, .. } => *t, Side::Curve(c) => c.end() }));
    let back: Vec<Side> = (0..sides.len()).rev().map(|i| match sides[i] {
        Side::Line(_) => Side::Line(pts[i]),
        Side::Curve(_) => unreachable!("no curves here"),
        Side::Arc { center, ccw, .. } => Side::Arc { to: pts[i], center, ccw: !ccw },
    }).collect();
    near(revolve_outline(&bent(start, &back)).unwrap().volume(), v, 1e-12);
    b
}

fn kinds(b: &Body) -> String {
    let mut k: Vec<char> = b.faces.iter().map(|f| match &f.surface {
        Surface::Plane { .. } => 'p',
        Surface::Cylinder { .. } => 'y',
        Surface::Cone { .. } => 'c',
        Surface::Sphere { .. } => 's',
        Surface::Torus { .. } => 't',
        _ => '?',
    }).collect();
    k.sort();
    k.into_iter().collect()
}

#[test]
fn a_button_with_a_rounded_edge() {
    // cone -> arc tangent, arc -> flat top tangent
    let (c, d) = ([5.0 - 2.0 * SQRT_2, 8.0], 2.0);
    let q = [c[0] + d / SQRT_2, c[1] + d / SQRT_2];
    let sides = [line(5.0, 4.8), line(4.0, 5.8), line(4.0, q[1] + q[0] - 4.0), line(q[0], q[1]), arc(c[0], 10.0, c, true), line(0.0, 10.0), line(0.0, 4.8)];
    let b = good([0.0, 4.8], &sides);
    assert_eq!(kinds(&b), "ccppty");
    assert!(b.step("b").contains("TOROIDAL_SURFACE"));
}

#[test]
fn a_spherical_cap_and_a_bowl() {
    // a cap of height h cut from a ball of radius r: V = pi h^2 (3 r - h) / 3, A = 2 pi r h
    let (r, h) = (10.0f64, 4.0);
    let a = (r * r - (r - h) * (r - h)).sqrt();
    let c = [0.0, h - r];
    let sides = [line(a, 0.0), arc(0.0, h, c, true), line(0.0, 0.0)];
    let b = good([0.0, 0.0], &sides);
    assert_eq!(kinds(&b), "ps");
    near(b.volume(), PI * h * h * (3.0 * r - h) / 3.0, 1e-13);
    near(b.area(), TAU * r * h + PI * a * a, 1e-13);
    assert!(b.step("cap").contains("SPHERICAL_SURFACE"));
    // the same cap taken out of the top of a cylinder: the sphere faces inward
    let (r0, z) = (8.0f64, 7.0);
    let edge = (100.0 - r0 * r0).sqrt();
    let c = [0.0, z + edge];
    let b = good([0.0, -10.0], &[line(r0, -10.0), line(r0, z), arc(0.0, c[1] - 10.0, c, false), line(0.0, -10.0)]);
    assert_eq!(kinds(&b), "psy");
    let depth = 10.0 - edge;
    near(b.volume(), PI * r0 * r0 * (z + 10.0) - PI * depth * depth * (30.0 - depth) / 3.0, 1e-13);
    // a zone of a ball between two planes, and a bite of a ball out of a ring
    let e = 75.0f64.sqrt();
    let b = good([0.0, -5.0], &[line(e, -5.0), arc(e, 5.0, [0.0, 0.0], true), line(0.0, 5.0), line(0.0, -5.0)]);
    assert_eq!(kinds(&b), "pps");
    let b = good([12.0, -5.0], &[line(12.0, 5.0), line(e, 5.0), arc(e, -5.0, [0.0, 0.0], false), line(12.0, -5.0)]);
    assert_eq!(kinds(&b), "ppsy");
}

#[test]
fn whole_surfaces_ball_ring_lemon() {
    let b = good([0.0, -3.0], &[arc(0.0, 3.0, [0.0, 0.0], true), line(0.0, -3.0)]);
    assert_eq!(kinds(&b), "s");
    near(b.volume(), 4.0 / 3.0 * PI * 27.0, 1e-13);
    // a ring from a circle, and the same circle given as two half arcs
    let circle = Outline::Circle { center: [5.0, 1.0], radius: 2.0 };
    let b = revolve_outline(&circle).unwrap();
    whole(&b, 2.0 * PI * PI * 5.0 * 4.0, 4.0 * PI * PI * 5.0 * 2.0);
    assert_eq!(b, revolve_outline(&bent([7.0, 1.0], &[arc(3.0, 1.0, [5.0, 1.0], true), arc(7.0, 1.0, [5.0, 1.0], true)])).unwrap());
    // a lemon: the centre lies beyond the axis, tips on it
    let b = good([0.0, -4.0], &[arc(0.0, 4.0, [-3.0, 0.0], true), line(0.0, -4.0)]);
    assert_eq!(kinds(&b), "t");
    // an apple: the outer part of a tube wider than its ring, tips on the axis
    let b = good([0.0, -4.0], &[arc(0.0, 4.0, [3.0, 0.0], true), line(0.0, -4.0)]);
    assert_eq!(kinds(&b), "t");
}

#[test]
fn tori_of_every_sort() {
    // a barrel (centre beyond the axis) and a waist (centre outside, concave)
    let b = good([0.0, -4.0], &[line(6.0, -4.0), arc(6.0, 4.0, [-20.0, 0.0], true), line(0.0, 4.0), line(0.0, -4.0)]);
    assert_eq!(kinds(&b), "ppt");
    // its band is written with a seam: two rims and an arc between them, in one loop (other
    // programs take the rest of the torus for it otherwise)
    let text = b.step("barrel");
    assert_eq!((text.matches("CIRCLE(").count(), text.matches("FACE_BOUND(").count()), (3, 0));
    good([0.0, -4.0], &[line(6.0, -4.0), arc(6.0, 4.0, [30.0, 0.0], false), line(0.0, 4.0), line(0.0, -4.0)]);
    // a tube wider than its ring where the arc stays outside
    good([0.0, 0.0], &[line(6.0, 0.0), arc(1.0, 5.0, [1.0, 0.0], true), line(0.0, 5.0), line(0.0, 0.0)]);
    // one tip of an apple and of a lemon on the axis
    good([0.0, 0.0], &[line(8.0, 0.0), arc(0.0, 4.0, [3.0, 0.0], true), line(0.0, 0.0)]);
    good([0.0, 0.0], &[line(2.0, 0.0), arc(0.0, 4.0, [-3.0, 0.0], true), line(0.0, 0.0)]);
    // the inside half of a ring, a slot across the axis direction, an O-ring groove
    good([5.0, -2.0], &[line(9.0, -2.0), line(9.0, 2.0), line(5.0, 2.0), arc(5.0, -2.0, [5.0, 0.0], true)]);
    good([5.0, -2.0], &[line(9.0, -2.0), arc(9.0, 2.0, [9.0, 0.0], true), line(5.0, 2.0), arc(5.0, -2.0, [5.0, 0.0], true)]);
    good([5.0, -4.0], &[line(9.0, -4.0), line(9.0, -1.0), arc(9.0, 1.0, [9.0, 0.0], false), line(9.0, 4.0), line(5.0, 4.0), line(5.0, -4.0)]);
    // more than half a turn of the tube, on a neck
    let s = 0.5f64.sqrt() * 2.0;
    let b = good([0.0, 0.0], &[line(6.0 - s, 0.0), line(6.0 - s, 5.0 - s), arc(6.0 - s, 5.0 + s, [6.0, 5.0], true), line(0.0, 5.0 + s), line(0.0, 0.0)]);
    assert_eq!(kinds(&b), "ppty");
    // two arcs of different circles that run into each other (an S)
    good([0.0, 0.0], &[line(10.0, 0.0), line(10.0, 1.0), line(8.0, 1.0), arc(6.0, 3.0, [8.0, 3.0], false), arc(4.0, 5.0, [4.0, 3.0], true), line(0.0, 5.0), line(0.0, 0.0)]);
}

#[test]
fn many_rounded_washers() {
    // every size, all four edges rounded: 4 tori, 2 flats, 2 cylinders
    let mut x = 7u64;
    let mut rnd = || {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 33) as f64 / (1u64 << 31) as f64
    };
    for _ in 0..60 {
        let k = 10f64.powf(rnd() * 4.0 - 1.0);
        let r0 = k * (0.05 + rnd());
        let (w, h, z) = (k * (0.2 + rnd()), k * (0.2 + rnd()), k * (rnd() - 0.5) * 20.0);
        let q = |t: f64| w.min(h) * (0.02 + 0.45 * t);
        let r: [f64; 4] = [q(rnd()), q(rnd()), q(rnd()), q(rnd())];
        let (x0, x1, y0, y1) = (r0, r0 + w, z, z + h);
        let b = good([x0 + r[0], y0], &[
            line(x1 - r[1], y0), arc(x1, y0 + r[1], [x1 - r[1], y0 + r[1]], true),
            line(x1, y1 - r[2]), arc(x1 - r[2], y1, [x1 - r[2], y1 - r[2]], true),
            line(x0 + r[3], y1), arc(x0, y1 - r[3], [x0 + r[3], y1 - r[3]], true),
            line(x0, y0 + r[0]), arc(x0 + r[0], y0, [x0 + r[0], y0 + r[0]], true),
        ]);
        assert_eq!(kinds(&b), "ppttttyy");
    }
}

#[test]
fn lines_alone_are_the_old_revolve() {
    let p = [[0.0, 0.0], [10.0, 0.0], [10.0, 3.0], [0.0, 7.0]];
    let old = revolve(&p).unwrap();
    assert_eq!(revolve_outline(&Outline::Path(p.to_vec())).unwrap(), old);
    assert_eq!(revolve_outline(&bent(p[0], &[line(10.0, 0.0), line(10.0, 3.0), line(0.0, 7.0), line(0.0, 0.0)])).unwrap(), old);
}

#[test]
fn what_is_refused() {
    let no = |start: [f64; 2], sides: &[Side], why: Refusal| assert_eq!(revolve_outline(&bent(start, sides)).unwrap_err(), why);
    // an arc that crosses the axis, though both its ends lie beside it: a tube wider than its
    // ring that reaches the inside
    no([2.0, -4.0], &[line(9.0, 0.0), line(2.0, 4.0), arc(2.0, -4.0, [2.0, 0.0], true)], Refusal::NotPositive);
    // ... and one that only touches the axis (a horn torus)
    no([4.0, -4.0], &[line(9.0, 0.0), line(4.0, 4.0), arc(4.0, -4.0, [4.0, 0.0], true)], Refusal::SelfCrossing);
    // a point beyond the axis
    no([-1.0, 0.0], &[line(5.0, 0.0), arc(-1.0, 6.0, [2.0, 3.0], true), line(-1.0, 0.0)], Refusal::NotPositive);
    // an arc that runs out along the axis
    no([0.0, 0.0], &[line(4.0, 0.0), line(4.0, 4.0), arc(0.0, 0.0, [4.0, 0.0], true)], Refusal::Unsupported);
    // one point on the axis; two that no straight side joins
    no([0.0, 0.0], &[line(5.0, -5.0), arc(5.0, 5.0, [5.0, 0.0], true), line(0.0, 0.0)], Refusal::SelfCrossing);
    no([0.0, -5.0], &[arc(0.0, 5.0, [0.0, 0.0], true), line(1.0, 0.0), line(0.0, -5.0)], Refusal::SelfCrossing);
    // an outline that crosses or touches itself
    no([1.0, 0.0], &[line(9.0, 0.0), line(9.0, 5.0), arc(1.0, 5.0, [5.0, 5.0], false), arc(1.0, 0.0, [1.0, 2.5], true)], Refusal::SelfCrossing);
    no([1.0, 0.0], &[line(9.0, 0.0), line(9.0, 4.0), arc(1.0, 4.0, [5.0, 4.0], false), line(1.0, 0.0)], Refusal::SelfCrossing);
    // an end off the circle, an open outline, numbers that are none
    no([1.0, 0.0], &[line(5.0, 0.0), arc(1.0, 4.5, [1.0, 0.0], true), line(1.0, 0.0)], Refusal::BadArc);
    no([1.0, 0.0], &[line(5.0, 0.0), arc(1.0, 4.0, [1.0, 0.0], true), line(1.0, 0.5)], Refusal::NotClosed);
    no([1.0, 0.0], &[line(5.0, 0.0), arc(1.0, f64::NAN, [1.0, 0.0], true), line(1.0, 0.0)], Refusal::NotFinite);
    // neighbouring sides on one circle
    let c = [5.0, 0.0];
    let m = 3.0 / SQRT_2;
    no([5.0, 0.0], &[line(8.0, 0.0), arc(5.0 + m, m, c, true), arc(5.0, 3.0, c, true), line(5.0, 0.0)], Refusal::Unsupported);
    // circles
    let ring = |x: f64, r: f64| revolve_outline(&Outline::Circle { center: [x, 0.0], radius: r }).map(|_| ()).unwrap_err();
    assert_eq!(ring(2.0, 3.0), Refusal::NotPositive);
    assert_eq!(ring(3.0, 3.0), Refusal::SelfCrossing);
    assert_eq!(ring(3.0, 0.0), Refusal::NotPositive);
}

/// writes the bodies for a judge: CADASTER_DUMP=<folder> cargo test ... -- --ignored dump
#[test]
#[ignore]
fn dump_for_a_judge() {
    let Ok(dir) = std::env::var("CADASTER_DUMP") else { return };
    let e = 75.0f64.sqrt();
    let list = [
        ("cap", bent([0.0, 0.0], &[line(8.0, 0.0), arc(0.0, 4.0, [0.0, -6.0], true), line(0.0, 0.0)])),
        ("bite", bent([12.0, -5.0], &[line(12.0, 5.0), line(e, 5.0), arc(e, -5.0, [0.0, 0.0], false), line(12.0, -5.0)])),
        ("ball", bent([0.0, -3.0], &[arc(0.0, 3.0, [0.0, 0.0], true), line(0.0, -3.0)])),
        ("ring", Outline::Circle { center: [5.0, 1.0], radius: 2.0 }),
        ("lemon", bent([0.0, -4.0], &[arc(0.0, 4.0, [-3.0, 0.0], true), line(0.0, -4.0)])),
        ("apple", bent([0.0, -4.0], &[arc(0.0, 4.0, [3.0, 0.0], true), line(0.0, -4.0)])),
        ("barrel", bent([0.0, -4.0], &[line(6.0, -4.0), arc(6.0, 4.0, [-20.0, 0.0], true), line(0.0, 4.0), line(0.0, -4.0)])),
        ("appleband", bent([0.0, 0.0], &[line(6.0, 0.0), arc(1.0, 5.0, [1.0, 0.0], true), line(0.0, 5.0), line(0.0, 0.0)])),
        ("applering", bent([3.0, -3.0], &[line(7.0, -3.0), arc(7.0, 3.0, [3.0, 0.0], true), line(3.0, 3.0), line(3.0, -3.0)])),
        ("lemonring", bent([5.0, -4.0], &[line(6.0, -4.0), arc(6.0, 3.0, [-20.0, -0.5], true), line(5.0, 3.0), line(5.0, -4.0)])),
        ("lemondent", bent([6.0, -4.0], &[line(9.0, -4.0), line(9.0, 4.0), line(6.0, 4.0), arc(6.0, -4.0, [-20.0, 0.0], false)])),
        ("appletip", bent([0.0, 0.0], &[line(8.0, 0.0), arc(0.0, 4.0, [3.0, 0.0], true), line(0.0, 0.0)])),
        ("lemontip", bent([0.0, 0.0], &[line(2.0, 0.0), arc(0.0, 4.0, [-3.0, 0.0], true), line(0.0, 0.0)])),
        ("groove", bent([5.0, -4.0], &[line(9.0, -4.0), line(9.0, -1.0), arc(9.0, 1.0, [9.0, 0.0], false), line(9.0, 4.0), line(5.0, 4.0), line(5.0, -4.0)])),
    ];
    for (n, o) in list {
        let b = revolve_outline(&o).unwrap();
        std::fs::write(format!("{dir}/{n}.step"), b.step(n)).unwrap();
        println!("{n} {:.9} {:.9}", b.volume(), b.area());
    }
}
