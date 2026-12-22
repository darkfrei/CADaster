mod common;
use cadaster_kernel::{combine, prism, Combine, Body, Edge, Outline, Refusal, Surface, Vec3};
use common::*;
use std::f64::consts::PI;

fn bx() -> Body {
    prism(&rect(60.0, 40.0), &[], 10.0).unwrap()
}

fn u_profile() -> Body {
    let o = Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [37.0, 30.0], [37.0, 3.0], [3.0, 3.0], [3.0, 30.0], [0.0, 30.0]]);
    prism(&o, &[], 50.0).unwrap()
}

fn write(b: &Body, name: &str) {
    let _ = std::fs::create_dir_all("/tmp/b7");
    std::fs::write(format!("/tmp/b7/{}.step", name), b.step(name)).unwrap();
}

fn verify(b: &Body, volume: f64) {
    b.check().expect("closed");
    assert!(rel(b.volume(), volume) < 1e-12, "volume {} expected {}", b.volume(), volume);
    let m = b.mesh(0.02);
    assert_closed(&m);
    let (mv, v) = (mesh_volume(&m), b.volume());
    assert!((mv - v).abs() < 0.01 * v.abs() + 1.0, "mesh {} exact {}", mv, v);
    assert!(mesh_area(&m) > 0.0);
}

fn frustum(h: f64, r0: f64, r1: f64) -> f64 {
    PI * h * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0
}

const Z: Vec3 = [0.0, 0.0, 1.0];
const ZD: Vec3 = [0.0, 0.0, -1.0];
const X: Vec3 = [1.0, 0.0, 0.0];

#[test]
fn t1_drill_is_bore_with_two_points() {
    let cases: [(Vec3, Vec3, f64, f64, f64); 4] = [
        ([30.0, 20.0, 0.0], Z, 5.0, -1.0, 11.0),
        ([-5.0, 20.0, 5.0], X, 3.0, 0.0, 70.0),
        ([30.0, 20.0, 5.0], [1.0, 0.0, 2.0], 3.0, -20.0, 20.0),
        ([30.0, 20.0, 10.0], ZD, 5.0, -1.0, 6.0),
    ];
    let expect = [23214.6018366, 22303.5399671, 23683.88334, 23528.7611];
    for (k, &(o, d, r, from, to)) in cases.iter().enumerate() {
        let mut a = bx();
        let mut b = bx();
        assert_eq!(a.drill(o, d, r, from, to), Ok(1));
        assert_eq!(b.bore(o, d, &[[from, r], [to, r]]), Ok(1));
        assert!(rel(a.volume(), b.volume()) < 1e-15);
        assert!(rel(a.area(), b.area()) < 1e-15);
        assert_eq!(a.faces.len(), b.faces.len());
        assert_eq!(a, b);
        assert!(rel(b.volume(), expect[k]) < 1e-8, "{} {}", b.volume(), expect[k]);
        verify(&b, a.volume());
    }
}

#[test]
fn t2_countersink() {
    let mut b = bx();
    assert_eq!(b.bore([30.0, 20.0, 10.0], ZD, &[[0.0, 8.0], [4.0, 4.0], [10.0, 4.0]]), Ok(1));
    let removed = frustum(4.0, 8.0, 4.0) + PI * 16.0 * 6.0;
    assert!(rel(removed, 770.7374) < 1e-6);
    verify(&b, 24000.0 - removed);
    assert!(rel(b.volume(), 23229.2626) < 1e-8);
    assert_eq!(b.faces.len(), 8);
    assert_eq!(b.faces.iter().filter(|f| matches!(f.surface, Surface::Cone { .. })).count(), 1);
    // the area: top and bottom lose a disc, the cone and the cylinder are added
    let a0 = 2.0 * (60.0 * 40.0 + 60.0 * 10.0 + 40.0 * 10.0);
    let cone = PI * (8.0 + 4.0) * (32.0f64).sqrt();
    let expect = a0 - PI * 64.0 - PI * 16.0 + cone + 2.0 * PI * 4.0 * 6.0;
    assert!(rel(b.area(), expect) < 1e-12, "{} {}", b.area(), expect);
    assert_eq!(b.face_at([30.0, 20.0, 10.0]), None);
    assert!(b.face_at([30.0 + 8.1, 20.0, 10.0]).is_some());
    assert!(b.face_at([30.0 + 7.9, 20.0, 10.0]).is_none());
    write(&b, "t2_countersink");
}

#[test]
fn t2b_crossing_within_the_tolerance_of_a_profile_point_snaps() {
    for dz in [5e-8, -5e-8, 0.0] {
        let mut b = bx();
        assert_eq!(b.bore([30.0, 20.0, 10.0 + dz], ZD, &[[0.0, 8.0], [4.0, 4.0], [10.0, 4.0]]), Ok(1), "dz {}", dz);
        b.check().unwrap();
        assert_eq!(b.faces.len(), 8, "no face of zero height");
        assert!((b.volume() - 23229.2626).abs() < 1e-3);
        assert_closed(&b.mesh(0.02));
    }
}

#[test]
fn t3_profile_starts_above_the_face() {
    let mut b = bx();
    assert_eq!(b.bore([30.0, 20.0, 10.0], ZD, &[[-2.0, 8.0], [0.0, 8.0], [4.0, 4.0], [12.0, 4.0]]), Ok(1));
    let mut c = bx();
    c.bore([30.0, 20.0, 10.0], ZD, &[[0.0, 8.0], [4.0, 4.0], [10.0, 4.0]]).unwrap();
    verify(&b, c.volume());
    assert_eq!(b.faces.len(), c.faces.len());
    assert!(rel(b.area(), c.area()) < 1e-12);
    assert!(rel(b.volume(), 23229.2626) < 1e-8);
    write(&b, "t3_above_face");
}

#[test]
fn t4_counterbore() {
    let mut b = bx();
    assert_eq!(b.bore([30.0, 20.0, 10.0], ZD, &[[0.0, 7.0], [5.0, 7.0], [5.0, 4.0], [10.0, 4.0]]), Ok(1));
    let removed = PI * 49.0 * 5.0 + PI * 16.0 * 5.0;
    verify(&b, 24000.0 - removed);
    assert!(rel(b.volume(), 22978.9824) < 1e-8);
    // top, bottom, 4 sides, wall r7, ring, wall r4
    assert_eq!(b.faces.len(), 9);
    // the ring is a flat face seen from above
    assert!(b.face_at([30.0 + 5.5, 20.0, 5.0]).is_some());
    assert!(b.face_at([30.0 + 3.5, 20.0, 5.0]).is_none());
    let a0 = 2.0 * (60.0 * 40.0 + 60.0 * 10.0 + 40.0 * 10.0);
    let expect = a0 - PI * 49.0 - PI * 16.0 + 2.0 * PI * 7.0 * 5.0 + PI * (49.0 - 16.0) + 2.0 * PI * 4.0 * 5.0;
    assert!(rel(b.area(), expect) < 1e-12, "{} {}", b.area(), expect);
    write(&b, "t4_counterbore");
}

#[test]
fn t5_chamfers_on_both_faces() {
    let mut b = bx();
    assert_eq!(b.bore([30.0, 20.0, 10.0], ZD, &[[0.0, 5.0], [1.0, 4.0], [9.0, 4.0], [10.0, 5.0]]), Ok(1));
    let removed = 2.0 * frustum(1.0, 5.0, 4.0) + PI * 16.0 * 8.0;
    verify(&b, 24000.0 - removed);
    assert!(rel(b.volume(), 23470.1180) < 1e-8);
    assert_eq!(b.faces.iter().filter(|f| matches!(f.surface, Surface::Cone { .. })).count(), 2);
    write(&b, "t5_chamfers");
}

#[test]
fn t6_blind_countersunk() {
    let mut b = bx();
    assert_eq!(b.bore([30.0, 20.0, 10.0], ZD, &[[0.0, 6.0], [3.0, 3.0], [7.0, 3.0]]), Ok(1));
    let removed = frustum(3.0, 6.0, 3.0) + PI * 9.0 * 4.0;
    verify(&b, 24000.0 - removed);
    assert!(rel(b.volume(), 23688.9823) < 1e-8);
    // the floor is a flat disc of radius 3 at z = 3
    assert_eq!(b.faces.len(), 9);
    assert!(b.face_at([30.0 + 2.9, 20.0, 3.0]).is_some());
    assert!(b.face_at([30.0 + 3.1, 20.0, 3.0]).is_none());
    write(&b, "t6_blind_countersunk");
}

#[test]
fn t7_sideways_through_the_u_with_a_counterbore() {
    let mut b = u_profile();
    // x from -5: the first arm is t 5 .. 8, the second t 42 .. 45; counterbore r 6 two deep
    let profile = [[0.0, 6.0], [7.0, 6.0], [7.0, 3.0], [50.0, 3.0]];
    assert_eq!(b.bore([-5.0, 20.0, 25.0], X, &profile), Ok(2));
    let removed = PI * 36.0 * 2.0 + PI * 9.0 * 1.0 + PI * 9.0 * 3.0;
    verify(&b, 14100.0 - removed);
    write(&b, "t7_u_counterbore");
    // a countersink on the outside of the second arm, going back along -x: the second arm is
    // t 5 .. 8, the first one t 45 .. 48
    let mut c = u_profile();
    assert_eq!(c.bore([45.0, 20.0, 25.0], [-1.0, 0.0, 0.0], &[[5.0, 6.0], [8.0, 3.0], [50.0, 3.0]]), Ok(2));
    verify(&c, 14100.0 - frustum(3.0, 6.0, 3.0) - PI * 9.0 * 3.0);
    write(&c, "t7_u_countersink_back");
}

#[test]
fn t8_tilted() {
    // a cone across a tilted face: refused, body unchanged
    let mut b = bx();
    let c = b.clone();
    let tilt = [1.0, 0.0, 2.0];
    // (refused by the direct code; the local boolean may make it: refused or right)
    bore_or_refuse(&mut b, &[([0.0; 3], [60.0, 40.0, 10.0])], [30.0, 20.0, 5.0], tilt, &[[-20.0, 3.0], [5.0, 3.0], [8.0, 6.0]]);
    assert_eq!(b, c);
    // a step across it too
    bore_or_refuse(&mut b, &[([0.0; 3], [60.0, 40.0, 10.0])], [30.0, 20.0, 5.0], tilt, &[[-20.0, 3.0], [5.5, 3.0], [5.5, 4.0], [20.0, 4.0]]);
    assert_eq!(b, c);
    // a plain cylinder given as bore: equal to drill
    let mut d = bx();
    let mut e = bx();
    assert_eq!(d.drill([30.0, 20.0, 5.0], tilt, 3.0, -20.0, 20.0), Ok(1));
    assert_eq!(e.bore([30.0, 20.0, 5.0], tilt, &[[-20.0, 3.0], [20.0, 3.0]]), Ok(1));
    assert_eq!(d, e);
    // a cone inside the material between two tilted cuts: fine
    let mut f = bx();
    let prof = [[-8.0, 3.0], [-2.0, 3.0], [2.0, 5.0], [12.0, 5.0]];
    assert_eq!(f.bore([30.0, 20.0, 5.0], tilt, &prof), Ok(1));
    let s5 = 5.0f64.sqrt();
    let (t_lo, t_hi) = (-5.0 * s5 / 2.0, 5.0 * s5 / 2.0);
    let removed = PI * 9.0 * (-2.0 - t_lo) + frustum(4.0, 3.0, 5.0) + PI * 25.0 * (t_hi - 2.0);
    verify(&f, 24000.0 - removed);
    assert_eq!(f.edges.iter().filter(|e| matches!(e, Edge::Ellipse { .. })).count(), 2);
    write(&f, "t8_tilted_with_cone");
}

#[test]
fn t9_walls() {
    let b = bx();
    assert_eq!(b.walls([30.0, 20.0, -5.0], Z, 4.0, 0.0, 30.0), Ok(vec![[5.0, 15.0]]));
    // blind: the end of the stretch is the end of the profile
    let w = b.walls([30.0, 20.0, 10.0], ZD, 5.0, -1.0, 6.0).unwrap();
    assert_eq!(w.len(), 1);
    assert!((w[0][0] - 0.0).abs() < 1e-12 && (w[0][1] - 6.0).abs() < 1e-12, "{:?}", w);
    let u = u_profile();
    let w = u.walls([-5.0, 20.0, 25.0], X, 4.0, 0.0, 50.0).unwrap();
    assert_eq!(w.len(), 2);
    assert!((w[0][0] - 5.0).abs() < 1e-12 && (w[0][1] - 8.0).abs() < 1e-12);
    assert!((w[1][0] - 42.0).abs() < 1e-12 && (w[1][1] - 45.0).abs() < 1e-12);
    // a miss
    assert_eq!(b.walls([100.0, 100.0, -5.0], Z, 2.0, 0.0, 20.0), Ok(vec![]));
    // the same refusals as drill, the body untouched
    let c = b.clone();
    let mut d = b.clone();
    for (o, dir, r, from, to) in [
        ([0.0, 20.0, 0.0], Z, 5.0, -1.0, 11.0),
        ([-5.0, 20.0, 9.0], X, 3.0, 0.0, 70.0),
        ([30.0, 20.0, 5.0], X, 3.0, 10.0, 20.0),
        ([30.0, 20.0, 5.0], [1.0, 0.0, 2.0], 3.0, -20.0, 5.0),
        ([30.0, 20.0, 0.0], Z, 0.0, -1.0, 11.0),
        ([30.0, 20.0, 0.0], Z, 2.0, 5.0, 5.0),
        ([30.0, 20.0, 0.0], [0.0; 3], 2.0, 0.0, 5.0),
        ([f64::NAN, 20.0, 0.0], Z, 2.0, 0.0, 5.0),
    ] {
        let w = b.walls(o, dir, r, from, to);
        assert!(w.is_err(), "{:?}", w);
        // (what the direct code does not support the local boolean may make)
        match d.drill(o, dir, r, from, to) {
            Err(e) => assert_eq!(w, Err(e)),
            Ok(_) => {
                assert_eq!(w, Err(Refusal::Unsupported));
                d = b.clone();
            }
        }
    }
    assert_eq!(b, c);
    assert_eq!(d, c);
}

#[test]
fn t10_refusals() {
    let mut b = bx();
    let c = b.clone();
    let o = [30.0, 20.0, 10.0];
    let ok = [[0.0, 3.0], [5.0, 3.0]];
    assert_eq!(b.bore(o, ZD, &[[0.0, 3.0], [5.0, 3.0], [4.0, 3.0]]), Err(Refusal::BadProfile));
    assert_eq!(b.bore(o, ZD, &[[1.0, 3.0], [0.0, 3.0]]), Err(Refusal::BadProfile));
    assert_eq!(b.bore(o, ZD, &[[0.0, 3.0], [2.0, 3.0], [2.0, 4.0], [2.0, 5.0], [8.0, 5.0]]), Err(Refusal::BadProfile));
    assert_eq!(b.bore(o, ZD, &[[0.0, 0.0], [5.0, 3.0]]), Err(Refusal::NotPositive));
    assert_eq!(b.bore(o, ZD, &[[0.0, 3.0], [5.0, -1.0]]), Err(Refusal::NotPositive));
    assert_eq!(b.bore(o, ZD, &[[0.0, 3.0]]), Err(Refusal::NotPositive));
    assert_eq!(b.bore(o, ZD, &[]), Err(Refusal::NotPositive));
    assert_eq!(b.bore(o, ZD, &[[1.0, 3.0], [1.0, 4.0]]), Err(Refusal::NotPositive));
    assert_eq!(b.bore(o, [0.0; 3], &ok), Err(Refusal::NotPositive));
    assert_eq!(b.bore(o, ZD, &[[0.0, f64::NAN], [5.0, 3.0]]), Err(Refusal::NotFinite));
    assert_eq!(b.bore(o, ZD, &[[f64::INFINITY, 3.0], [5.0, 3.0]]), Err(Refusal::NotFinite));
    assert_eq!(b.bore([f64::NAN, 0.0, 0.0], ZD, &ok), Err(Refusal::NotFinite));
    assert_eq!(b.bore(o, [0.0, f64::NAN, 1.0], &ok), Err(Refusal::NotFinite));
    assert_eq!(b.bore([1e12, 0.0, 0.0], ZD, &ok), Err(Refusal::Unsupported));
    // a step exactly on a face crossed square: not supported
    bore_or_refuse(&mut b, &[([0.0; 3], [60.0, 40.0, 10.0])], o, ZD, &[[-1.0, 6.0], [0.0, 6.0], [0.0, 3.0], [11.0, 3.0]]);
    assert_eq!(b, c);
    let mut e = bx();
    assert_eq!(e.bore(o, ZD, &[[-1.0, 3.0], [5.0, 3.0], [5.0, 4.0], [11.0, 4.0]]), Ok(1));
    let mut f = bx();
    bore_or_refuse(&mut f, &[([0.0; 3], [60.0, 40.0, 10.0])], o, ZD, &[[-1.0, 3.0], [0.0, 3.0], [0.0, 4.0], [11.0, 4.0]]);
    assert_eq!(f, c);
    // half over an edge, grazing
    let mut g = bx();
    let k = g.clone();
    assert!(matches!(g.bore([0.0, 20.0, 10.0], ZD, &[[-1.0, 5.0], [11.0, 5.0]]), Err(Refusal::TooCloseToEdge | Refusal::NotInsideFace)));
    assert!(g.bore([-5.0, 20.0, 9.0], X, &[[0.0, 3.0], [70.0, 3.0]]).is_err());
    assert_eq!(g, k);
    // a countersink that reaches the edge of the face
    assert!(g.bore([5.0, 20.0, 10.0], ZD, &[[0.0, 8.0], [4.0, 4.0], [10.0, 4.0]]).is_err());
    assert_eq!(g, k);
    // a closed cavity
    assert_eq!(g.bore([30.0, 20.0, 5.0], X, &[[10.0, 3.0], [20.0, 3.0]]), Err(Refusal::Unsupported));
    assert_eq!(g, k);
    // a hole through an earlier hole's wall
    g.bore([30.0, 20.0, 10.0], ZD, &[[0.0, 8.0], [4.0, 4.0], [10.0, 4.0]]).unwrap();
    let k2 = g.clone();
    if g.bore([-5.0, 20.0, 5.0], X, &[[0.0, 1.0], [70.0, 1.0]]).is_ok() {
        crosses_well(&g, &k2);
        g = k2.clone();
    }
    assert_eq!(g, k2);
    // a profile whose pieces all stay out of the material: Ok(0)
    assert_eq!(g.bore([100.0, 100.0, 5.0], ZD, &[[0.0, 3.0], [4.0, 5.0]]), Ok(0));
    assert_eq!(g, k2);
}

fn interval(o: Vec3, d: Vec3, lo: Vec3, hi: Vec3) -> Option<(f64, f64)> {
    let (mut a, mut b) = (f64::MIN, f64::MAX);
    for i in 0..3 {
        if d[i] == 0.0 {
            if o[i] <= lo[i] || o[i] >= hi[i] {
                return None;
            }
        } else {
            let (t0, t1) = ((lo[i] - o[i]) / d[i], (hi[i] - o[i]) / d[i]);
            a = a.max(t0.min(t1));
            b = b.min(t0.max(t1));
        }
    }
    (b > a).then_some((a, b))
}

// the volume of the negative body of a profile over the interval [m0, m1] of the axis
fn profile_volume(p: &[[f64; 2]], m0: f64, m1: f64) -> f64 {
    let mut v = 0.0;
    for w in p.windows(2) {
        let (t0, t1) = (w[0][0], w[1][0]);
        if t1 <= t0 {
            continue;
        }
        let (a, b) = (t0.max(m0), t1.min(m1));
        if b <= a {
            continue;
        }
        let r = |t: f64| w[0][1] + (w[1][1] - w[0][1]) * (t - t0) / (t1 - t0);
        v += frustum(b - a, r(a), r(b));
    }
    v
}

#[test]
fn t11_random_profiles() {
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let u_boxes = [([0.0, 0.0, 0.0], [40.0, 3.0, 50.0]), ([0.0, 3.0, 0.0], [3.0, 30.0, 50.0]), ([37.0, 3.0, 0.0], [40.0, 30.0, 50.0])];
    let b_boxes = [([0.0, 0.0, 0.0], [60.0, 40.0, 10.0])];
    let (mut ok, mut walls_total, mut refused, mut zero) = (0, 0, 0, 0);
    for k in 0..300 {
        let on_u = k % 2 == 1;
        let along_x = (k / 2) % 2 == 1;
        let (base, boxes): (Body, &[(Vec3, Vec3)]) = if on_u { (u_profile(), &u_boxes) } else { (bx(), &b_boxes) };
        let (d, o): (Vec3, Vec3) = match (on_u, along_x) {
            (false, false) => (Z, [rng.range(-3.0, 63.0), rng.range(-3.0, 43.0), -6.0]),
            (false, true) => (X, [-6.0, rng.range(-3.0, 43.0), rng.range(-1.0, 11.0)]),
            (true, false) => (Z, [rng.range(-3.0, 43.0), rng.range(-3.0, 33.0), -6.0]),
            (true, true) => (X, [-6.0, rng.range(-3.0, 33.0), rng.range(-2.0, 52.0)]),
        };
        let top = match (on_u, along_x) {
            (false, false) => 20.0,
            (false, true) => 70.0,
            (true, false) => 62.0,
            (true, true) => 50.0,
        };
        // 2 to 5 points; t sorted; sometimes a step; radii 0.5 .. 6
        let n = 2 + (rng.next() * 4.0) as usize % 4;
        let mut ts: Vec<f64> = (0..n).map(|_| rng.range(-3.0, top)).collect();
        ts.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if k % 7 == 0 && n >= 3 {
            ts[1] = ts[2 - 1];
            ts[2] = ts[1];
            if n > 3 {
                ts[2] = ts[3];
            }
            // no three equal
            if n > 3 && ts[1] == ts[2] && ts[2] == ts[3] {
                ts[3] += 1.0;
            }
        }
        if k % 5 == 0 {
            // start on a face: the profile begins exactly at the entry plane
            ts[0] = 6.0;
        }
        let profile: Vec<[f64; 2]> = ts.iter().map(|&t| [t, rng.range(0.5, if on_u { 4.0 } else { 6.0 })]).collect();
        let mut b = base.clone();
        let res = b.bore(o, d, &profile);
        match res {
            Ok(0) => {
                zero += 1;
                assert_eq!(b, base);
            }
            Ok(w) => {
                ok += 1;
                walls_total += w;
                b.check().unwrap_or_else(|e| panic!("case {} check {:?} {:?}", k, e, profile));
                let mut lost = 0.0;
                let mut cnt = 0;
                for (lo, hi) in boxes {
                    if let Some((m0, m1)) = interval(o, d, *lo, *hi) {
                        let v = profile_volume(&profile, m0, m1);
                        if v > 0.0 {
                            cnt += 1;
                        }
                        lost += v;
                    }
                }
                let expect = base.volume() - lost;
                let sums = || hole_fits(base.volume() - b.volume(), boxes, o, d, &profile);
                assert!((b.volume() - expect).abs() < 1e-9 * base.volume() || sums(), "case {}: {} expected {} profile {:?} o {:?}", k, b.volume(), expect, profile, o);
                assert!(w >= 1 && w <= cnt.max(1) + 1, "case {} walls {} cnt {}", k, w, cnt);
                let m = b.mesh(0.05);
                assert_closed(&m);
                let (mv, v) = (mesh_volume(&m), b.volume());
                assert!((mv - v).abs() < 0.02 * v.abs() + 1.0, "case {} mesh {} exact {}", k, mv, v);
            }
            Err(_) => {
                refused += 1;
                assert_eq!(b, base);
            }
        }
    }
    println!("random bores: {} ok ({} walls), {} misses, {} refused", ok, walls_total, zero, refused);
    assert!(ok >= 30, "only {} accepted", ok);
    assert!(refused >= 10);
}

#[test]
fn t12_after_a_bore() {
    let mut b = bx();
    assert_eq!(b.bore([30.0, 20.0, 10.0], ZD, &[[0.0, 8.0], [4.0, 4.0], [10.0, 4.0]]), Ok(1));
    let v1 = b.volume();
    // a second one, clear of the first
    assert_eq!(b.bore([10.0, 10.0, 10.0], ZD, &[[0.0, 7.0], [5.0, 7.0], [5.0, 4.0], [10.0, 4.0]]), Ok(1));
    let v2 = b.volume();
    assert!(rel(v1 - v2, PI * 49.0 * 5.0 + PI * 16.0 * 5.0) < 1e-10);
    // and a plain drill sideways, clear of both (y 35, z 5)
    assert_eq!(b.drill([-5.0, 35.0, 5.0], X, 2.0, 0.0, 70.0), Ok(1));
    b.check().unwrap();
    assert!(rel(b.volume(), v2 - PI * 4.0 * 60.0) < 1e-10);
    // through the first one: refused
    let c = b.clone();
    if b.bore([-5.0, 20.0, 5.0], X, &[[0.0, 1.0], [70.0, 1.0]]).is_ok() {
        crosses_well(&b, &c);
        b = c.clone();
    }
    assert_eq!(b, c);
    // boss and pocket on the top face, far from the holes
    let top = b.face_at([55.0, 5.0, 10.0]).expect("top face");
    let vb = b.volume();
    b.boss(top, &square(52.0, 3.0, 4.0), 2.0).unwrap();
    assert!(rel(b.volume(), vb + 16.0 * 2.0) < 1e-10);
    b.pocket(top, &square(46.0, 3.0, 4.0), 3.0).unwrap();
    assert!(rel(b.volume(), vb + 32.0 - 48.0) < 1e-10);
    b.check().unwrap();
    assert_closed(&b.mesh(0.05));
    // a pocket over the countersink hole: refused
    assert!(b.pocket(top, &circle(30.0, 20.0, 1.0), 2.0).is_err());
    // a pocket with its column over the cone of the countersink but outside its circle: refused
    let mut e = bx();
    e.bore([30.0, 20.0, 10.0], ZD, &[[0.0, 3.0], [3.0, 3.0], [3.0, 8.0], [7.0, 8.0], [7.0, 3.0], [10.0, 3.0]]).unwrap();
    e.check().unwrap();
    let removed = PI * 9.0 * 3.0 + PI * 64.0 * 4.0 + PI * 9.0 * 3.0;
    verify(&e, 24000.0 - removed);
    write(&e, "t12_cavity");
    let ce = e.clone();
    // a vertical hole through the room inside: refused
    assert!(e.through_hole([36.0, 20.0], 1.5).is_err());
    assert_eq!(e, ce);
    // a pocket that stays above the room: fine, a deeper one: refused
    let top = e.face_at([5.0, 5.0, 10.0]).unwrap();
    // (the local boolean may open the room: 3 mm of roof go, the rest of the column is air)
    if e.pocket(top, &square(34.0, 18.0, 4.0), 5.0).is_ok() {
        verify(&e, ce.volume() - 48.0);
        e = ce.clone();
    }
    assert_eq!(e, ce);
    e.pocket(top, &square(34.0, 18.0, 4.0), 2.0).unwrap();
    assert!(rel(e.volume(), ce.volume() - 32.0) < 1e-10);
    // a sideways bore through the room: refused, a clear one after: fine
    let mut f = ce.clone();
    if f.bore([-5.0, 20.0, 5.0], X, &[[0.0, 1.0], [70.0, 1.0]]).is_ok() {
        crosses_well(&f, &ce);
        f = ce.clone();
    }
    assert_eq!(f, ce);
    assert_eq!(f.bore([-5.0, 36.0, 5.0], X, &[[0.0, 1.0], [70.0, 1.0]]), Ok(1));
}

// a thin hole of radius 1 along x at y = 20, z = 5 right through a drilled plate: it takes less
// than in the solid plate, and with OpenCascade's rule of sums (cut + common = whole)
fn crosses_well(now: &Body, was: &Body) {
    now.check().unwrap();
    assert_closed(&now.mesh(0.05));
    let lost = was.volume() - now.volume();
    let tool = prism(&circle(0.0, 0.0, 1.0), &[], 70.0).unwrap().placed([-5.0, 20.0, 5.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], X).unwrap();
    let common = combine(was, &tool, Combine::Common);
    assert!(lost > 0.0 && lost < 60.0 * PI);
    assert!(matches!(common, Err(Refusal::Pieces)) || rel(common.unwrap().volume(), lost) < 1e-7);
}
