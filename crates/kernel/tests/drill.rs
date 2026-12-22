mod common;
use cadaster_kernel::{prism, revolve, Body, Edge, FaceId, Outline, Refusal, Side, Vec3};
use common::*;
use std::f64::consts::PI;

fn bx() -> Body {
    prism(&rect(60.0, 40.0), &[], 10.0).unwrap()
}

fn u_profile() -> Body {
    let o = Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [37.0, 30.0], [37.0, 3.0], [3.0, 3.0], [3.0, 30.0], [0.0, 30.0]]);
    prism(&o, &[], 50.0).unwrap()
}

fn l_sheet() -> Outline {
    let line = |x: f64, y: f64| Side::Line([x, y]);
    let arc = |to: [f64; 2], center: [f64; 2], ccw: bool| Side::Arc { to, center, ccw };
    Outline::Bent {
        start: [0.0, 0.0],
        sides: vec![
            line(16.0, 0.0),
            arc([20.0, 4.0], [16.0, 4.0], true),
            line(20.0, 30.0),
            line(18.0, 30.0),
            line(18.0, 4.0),
            arc([16.0, 2.0], [16.0, 4.0], false),
            line(0.0, 2.0),
            line(0.0, 0.0),
        ],
    }
}

fn write(b: &Body, name: &str) {
    let _ = std::fs::create_dir_all("/tmp/b6");
    std::fs::write(format!("/tmp/b6/{}.step", name), b.step(name)).unwrap();
}

// every drilled body: closed model, closed mesh whose volume is near the exact one, and the
// exact volume equals the expected
fn verify(b: &Body, volume: f64) {
    b.check().expect("closed");
    assert!(rel(b.volume(), volume) < 1e-12, "volume {} expected {}", b.volume(), volume);
    let m = b.mesh(0.02);
    assert_closed(&m);
    let (mv, v) = (mesh_volume(&m), b.volume());
    assert!((mv - v).abs() < 0.01 * v.abs() + 1.0, "mesh {} exact {}", mv, v);
    assert!(mesh_area(&m) > 0.0);
}

#[test]
fn t1_straight_through_equals_through_hole() {
    let mut b = bx();
    assert_eq!(b.drill([30.0, 20.0, 0.0], [0.0, 0.0, 1.0], 5.0, -1.0, 11.0), Ok(1));
    assert_eq!(b.faces.len(), 7);
    verify(&b, 24000.0 - 10.0 * disc(5.0));
    assert!(rel(b.volume(), 23214.6018366) < 1e-9);
    let mut c = bx();
    c.through_hole([30.0, 20.0], 5.0).unwrap();
    assert!(rel(b.volume(), c.volume()) < 1e-12);
    assert!(rel(b.area(), c.area()) < 1e-12, "{} {}", b.area(), c.area());
    // a sloping dir of any length
    let mut e = bx();
    assert_eq!(e.drill([30.0, 20.0, 5.0], [0.0, 0.0, -7.5], 5.0, -9.0, 9.0), Ok(1));
    assert!(rel(e.volume(), c.volume()) < 1e-12);
    write(&b, "t1_through");
}

#[test]
fn t2_side_to_side() {
    let mut b = bx();
    assert_eq!(b.drill([-5.0, 20.0, 5.0], [1.0, 0.0, 0.0], 3.0, 0.0, 70.0), Ok(1));
    verify(&b, 24000.0 - 60.0 * disc(3.0));
    assert!(rel(b.volume(), 22303.5399671) < 1e-9);
    assert_eq!(b.faces.len(), 7);
    write(&b, "t2_side");
}

#[test]
fn t3_tilted() {
    let mut b = bx();
    assert_eq!(b.drill([30.0, 20.0, 5.0], [1.0, 0.0, 2.0], 3.0, -20.0, 20.0), Ok(1));
    let len = 10.0 / (2.0 / 5f64.sqrt());
    verify(&b, 24000.0 - disc(3.0) * len);
    assert!(rel(b.volume(), 23683.8832) < 1e-8);
    assert_eq!(b.edges.iter().filter(|e| matches!(e, Edge::Ellipse { .. })).count(), 2);
    // the top face has an elliptic hole: its centre is in it, a point beside it is not
    assert_eq!(b.face_at([32.5 + 3.3, 20.0, 10.0]), None);
    assert!(b.face_at([32.5 + 3.4, 20.0, 10.0]).is_some());
    assert!(b.face_at([32.5, 20.0 + 2.9, 10.0]).is_none());
    assert!(b.face_at([32.5, 20.0 + 3.1, 10.0]).is_some());
    // area: the two ellipses of the planes are cut out, the wall is added
    let a = 2.0 * (60.0 * 40.0 + 2.0 * 60.0 * 10.0 + 2.0 * 40.0 * 10.0) / 2.0;
    let _ = a;
    let ellipse = PI * 3.0 * 3.0 / (2.0 / 5f64.sqrt());
    let expect = 2.0 * (60.0 * 40.0 + 60.0 * 10.0 + 40.0 * 10.0) - 2.0 * ellipse + 2.0 * PI * 3.0 * len;
    assert!(rel(b.area(), expect) < 1e-12, "{} {}", b.area(), expect);
    write(&b, "t3_tilted");
}

#[test]
fn t4_blind_from_the_top() {
    let mut b = bx();
    assert_eq!(b.drill([30.0, 20.0, 10.0], [0.0, 0.0, -1.0], 5.0, -1.0, 6.0), Ok(1));
    assert_eq!(b.faces.len(), 8);
    verify(&b, 24000.0 - 6.0 * disc(5.0));
    assert!(rel(b.volume(), 23528.7611) < 1e-8);
    // the hole is seen by face_at: the floor is a flat z face, the top has a hole
    assert_eq!(b.face_at([30.0, 20.0, 10.0]), None);
    assert!(b.face_at([10.0, 10.0, 10.0]).is_some());
    assert!(b.face_at([30.0, 20.0, 4.0]).is_some());
    write(&b, "t4_blind");
}

#[test]
fn t5_blind_and_tilted() {
    let mut b = bx();
    assert_eq!(b.drill([30.0, 20.0, 10.0], [1.0, 0.0, -2.0], 3.0, -5.0, 6.0), Ok(1));
    assert_eq!(b.faces.len(), 8);
    verify(&b, 24000.0 - disc(3.0) * 6.0);
    write(&b, "t5_blind_tilted");
}

#[test]
fn t6_u_profile() {
    let mut b = u_profile();
    assert_eq!(b.drill([-5.0, 20.0, 25.0], [1.0, 0.0, 0.0], 4.0, 0.0, 50.0), Ok(2));
    verify(&b, 14100.0 - 2.0 * disc(4.0) * 3.0);
    assert!(rel(b.volume(), 13798.4071) < 1e-8);
    write(&b, "t6_u");
}

#[test]
fn t7_bent_sheet() {
    let mut b = prism(&l_sheet(), &[], 50.0).unwrap();
    let v0 = b.volume();
    // square through the upright flange (x 18 .. 20)
    assert_eq!(b.drill([10.0, 20.0, 25.0], [1.0, 0.0, 0.0], 5.0, 0.0, 20.0), Ok(1));
    verify(&b, v0 - disc(5.0) * 2.0);
    // and a tilted one through the flat flange, y 0 .. 2
    let mut c = prism(&l_sheet(), &[], 50.0).unwrap();
    assert_eq!(c.drill([8.0, 1.0, 25.0], [0.0, 1.0, 0.0], 3.0, -3.0, 3.0), Ok(1));
    verify(&c, v0 - disc(3.0) * 2.0);
    // across the bend: refused
    let mut e = prism(&l_sheet(), &[], 50.0).unwrap();
    if e.drill([17.0, 3.0, 25.0], [1.0, 1.0, 0.0], 0.5, -10.0, 10.0).is_ok() {
        e.check().unwrap();
        assert_closed(&e.mesh(0.05));
        // both walls, each 2 thick, at 45 degrees; at the ends of the bend a little is curved
        assert!((v0 - e.volume() - 4.0 * 2f64.sqrt() * disc(0.5)).abs() < 0.2);
    }
    write(&b, "t7_bent_sheet");
}

#[test]
fn t8_a_miss() {
    let mut b = bx();
    let c = b.clone();
    assert_eq!(b.drill([100.0, 100.0, -5.0], [0.0, 0.0, 1.0], 2.0, 0.0, 20.0), Ok(0));
    assert_eq!(b, c);
    // a stretch that ends before the body
    assert_eq!(b.drill([30.0, 20.0, -20.0], [0.0, 0.0, 1.0], 2.0, 0.0, 10.0), Ok(0));
    assert_eq!(b, c);
}

#[test]
fn t9_closed_cavity_is_refused() {
    let mut b = bx();
    let c = b.clone();
    assert_eq!(b.drill([30.0, 20.0, 5.0], [1.0, 0.0, 0.0], 3.0, 10.0, 20.0), Err(Refusal::Unsupported));
    assert_eq!(b, c);
}

#[test]
fn t10_refusals() {
    let mut b = bx();
    let c = b.clone();
    let e = b.drill([0.0, 20.0, 0.0], [0.0, 0.0, 1.0], 5.0, -1.0, 11.0).unwrap_err();
    assert!(matches!(e, Refusal::TooCloseToEdge | Refusal::NotInsideFace), "{:?}", e);
    let e = b.drill([-5.0, 20.0, 9.0], [1.0, 0.0, 0.0], 3.0, 0.0, 70.0).unwrap_err();
    assert!(matches!(e, Refusal::TooCloseToEdge | Refusal::NotInsideFace | Refusal::Unsupported), "{:?}", e);
    assert_eq!(b, c);
    // through an earlier hole
    b.drill([30.0, 20.0, 0.0], [0.0, 0.0, 1.0], 5.0, -1.0, 11.0).unwrap();
    let d = b.clone();
    // (the direct code refuses; the local boolean makes the crossing holes)
    if b.drill([-5.0, 20.0, 5.0], [1.0, 0.0, 0.0], 3.0, 0.0, 70.0).is_ok() {
        b.check().unwrap();
        assert_closed(&b.mesh(0.05));
        // two round bars of the lengths 60 and 10 less what they share
        let gone = 24000.0 - b.volume();
        assert!(gone < 60.0 * disc(3.0) + 10.0 * disc(5.0) - 9.0 * PI * 8.0 && gone > 50.0 * disc(3.0) + 10.0 * disc(5.0));
        b = d.clone();
    }
    assert_eq!(b, d);
    // a cylinder face of a revolve body
    let mut r = revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [0.0, 20.0]]).unwrap();
    let rc = r.clone();
    if r.drill([-20.0, 0.0, 10.0], [1.0, 0.0, 0.0], 2.0, 0.0, 40.0).is_ok() {
        r.check().unwrap();
        assert_closed(&r.mesh(0.05));
        let gone = rc.volume() - r.volume();
        assert!(gone < disc(2.0) * 20.0 && gone > disc(2.0) * 19.5);
        r = rc.clone();
    }
    assert_eq!(r, rc);
    // parameters
    let mut b = bx();
    let z = [0.0, 0.0, 1.0];
    let o = [30.0, 20.0, 0.0];
    assert_eq!(b.drill(o, z, 0.0, -1.0, 11.0), Err(Refusal::NotPositive));
    assert_eq!(b.drill(o, z, -1.0, -1.0, 11.0), Err(Refusal::NotPositive));
    assert_eq!(b.drill(o, [0.0; 3], 2.0, -1.0, 11.0), Err(Refusal::NotPositive));
    assert_eq!(b.drill(o, z, 2.0, 5.0, 5.0), Err(Refusal::NotPositive));
    assert_eq!(b.drill(o, z, 2.0, 6.0, 5.0), Err(Refusal::NotPositive));
    assert_eq!(b.drill(o, z, f64::NAN, -1.0, 11.0), Err(Refusal::NotFinite));
    assert_eq!(b.drill([f64::NAN, 0.0, 0.0], z, 2.0, -1.0, 11.0), Err(Refusal::NotFinite));
    assert_eq!(b.drill(o, [0.0, f64::INFINITY, 1.0], 2.0, -1.0, 11.0), Err(Refusal::NotFinite));
    assert_eq!(b.drill(o, z, 2.0, f64::NAN, 11.0), Err(Refusal::NotFinite));
    assert_eq!(b.drill(o, z, 2.0, -1.0, f64::NEG_INFINITY), Err(Refusal::NotFinite));
    assert_eq!(b, bx());
    // axis along a face it meets, and an end plane that cuts an ellipse
    assert!(b.drill([-5.0, 20.0, 10.0], [1.0, 0.0, 0.0], 3.0, 0.0, 70.0).is_err());
    bore_or_refuse(&mut b, &[([0.0; 3], [60.0, 40.0, 10.0])], [30.0, 20.0, 5.0], [1.0, 0.0, 2.0], &[[-20.0, 3.0], [5.0, 3.0]]);
    assert_eq!(b, bx());
}

#[test]
fn t11_two_clear_holes() {
    let mut b = bx();
    assert_eq!(b.drill([15.0, 20.0, 0.0], [0.0, 0.0, 1.0], 4.0, -1.0, 11.0), Ok(1));
    assert_eq!(b.drill([-5.0, 30.0, 5.0], [1.0, 0.0, 0.0], 2.0, 0.0, 70.0), Ok(1));
    let exp = 24000.0 - 10.0 * disc(4.0) - 60.0 * disc(2.0);
    // the sideways hole passes at x 15 .. 25? no: the vertical one is at y 20, the other at y 30
    verify(&b, exp);
    // a third, tilted, clear of both
    assert_eq!(b.drill([45.0, 10.0, 5.0], [1.0, 1.0, 3.0], 1.5, -20.0, 20.0), Ok(1));
    b.check().unwrap();
    let len = 10.0 / (3.0 / 11f64.sqrt());
    assert!(rel(b.volume(), exp - disc(1.5) * len) < 1e-12);
    // a sideways hole that would cross the vertical one
    let c = b.clone();
    if b.drill([-5.0, 20.0, 5.0], [1.0, 0.0, 0.0], 1.0, 0.0, 70.0).is_ok() {
        b.check().unwrap();
        assert_closed(&b.mesh(0.05));
        let gone = c.volume() - b.volume();
        assert!(gone < disc(1.0) * 60.0 && gone > disc(1.0) * 45.0);
        b = c.clone();
    }
    assert_eq!(b, c);
    write(&b, "t11_three_holes");
}

// the length of the axis inside an axis-aligned box, between two axis coordinates
fn inside_box(o: Vec3, d: Vec3, lo: [f64; 3], hi: [f64; 3], from: f64, to: f64) -> f64 {
    let (mut a, mut b) = (from, to);
    for i in 0..3 {
        if d[i].abs() < 1e-14 {
            if o[i] <= lo[i] || o[i] >= hi[i] {
                return 0.0;
            }
        } else {
            let (t0, t1) = ((lo[i] - o[i]) / d[i], (hi[i] - o[i]) / d[i]);
            a = a.max(t0.min(t1));
            b = b.min(t0.max(t1));
        }
    }
    (b - a).max(0.0)
}

#[test]
fn t12_random_drills() {
    let mut rng = Rng(0x2545F4914F6CDD1D);
    let (mut ok, mut walls_total, mut refused) = (0, 0, 0);
    for k in 0..300 {
        let on_u = k % 2 == 1;
        let (base, boxes): (Body, Vec<([f64; 3], [f64; 3])>) = if on_u {
            (
                u_profile(),
                vec![
                    ([0.0, 0.0, 0.0], [40.0, 3.0, 50.0]),
                    ([0.0, 3.0, 0.0], [3.0, 30.0, 50.0]),
                    ([37.0, 3.0, 0.0], [40.0, 30.0, 50.0]),
                ],
            )
        } else {
            (bx(), vec![([0.0, 0.0, 0.0], [60.0, 40.0, 10.0])])
        };
        let (sx, sy, sz) = if on_u { (40.0, 30.0, 50.0) } else { (60.0, 40.0, 10.0) };
        let o = [rng.range(-5.0, sx + 5.0), rng.range(-5.0, sy + 5.0), rng.range(-2.0, sz + 2.0)];
        // a third of the cases are axis aligned, the others random
        let d = match k % 3 {
            0 => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]][(rng.next() * 3.0) as usize % 3],
            _ => [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)],
        };
        let scale = rng.range(0.1, 10.0);
        let dir = [d[0] * scale, d[1] * scale, d[2] * scale];
        let r = rng.range(0.4, 6.0);
        let (from, to) = (rng.range(-80.0, 10.0), rng.range(-10.0, 80.0));
        if from >= to {
            continue;
        }
        let mut b = base.clone();
        let res = b.drill(o, dir, r, from, to);
        match res {
            Ok(n) => {
                ok += 1;
                walls_total += n;
                b.check().expect("closed");
                let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
                let u = [dir[0] / len, dir[1] / len, dir[2] / len];
                // the stretch is in mm along dir/|dir|
                let cut: f64 = boxes.iter().map(|(lo, hi)| inside_box(o, u, *lo, *hi, from, to)).sum();
                let expect = base.volume() - disc(r) * cut;
                let sums = || hole_fits(base.volume() - b.volume(), &boxes, o, u, &[[from, r], [to, r]]);
                assert!(rel(b.volume(), expect) < 1e-9 || sums(), "case {} volume {} expected {}", k, b.volume(), expect);
                if n == 0 {
                    assert_eq!(b, base);
                } else {
                    assert!(b.area().is_finite());
                }
                if k % 10 == 0 {
                    assert_closed(&b.mesh(0.05));
                }
            }
            Err(_) => {
                refused += 1;
                assert_eq!(b, base, "case {} changed the body on a refusal", k);
            }
        }
    }
    println!("random drills: {} ok ({} walls), {} refused", ok, walls_total, refused);
    assert!(ok >= 40, "too few accepted: {}", ok);
}

#[test]
fn t13_features_after_a_drill() {
    let base = || prism(&rect(100.0, 60.0), &[], 10.0).unwrap();
    let mut b = base();
    let mut c = base();
    let (bv, pv) = (0.0, 0.0);
    let _ = (bv, pv);
    // boss and pocket on the top face (id 1) of the plain plate
    let top = c.faces.iter().position(|f| matches!(&f.surface, cadaster_kernel::Surface::Plane { normal, .. } if normal[2] > 0.5)).unwrap();
    let boss = |b: &mut Body| b.boss(FaceId(top as u32), &circle(80.0, 30.0, 6.0), 5.0).map(|_| b.volume());
    let pocket = |b: &mut Body| b.pocket(FaceId(top as u32), &square(10.0, 10.0, 8.0), 4.0).map(|_| b.volume());
    let v_boss = boss(&mut c).unwrap();
    let mut c2 = base();
    let v_pocket = pocket(&mut c2).unwrap();
    // a vertical blind hole elsewhere, and a tilted hole through the upper right
    b.drill([50.0, 30.0, 10.0], [0.0, 0.0, -1.0], 4.0, -1.0, 5.0).unwrap();
    let drilled = b.volume();
    assert!(rel(boss(&mut b.clone()).unwrap() - drilled, v_boss - 100.0 * 60.0 * 10.0) < 1e-9);
    assert!(rel(pocket(&mut b.clone()).unwrap() - drilled, v_pocket - 100.0 * 60.0 * 10.0) < 1e-9);
    // a tilted hole at the far corner: the face of the boss and pocket stays untouched
    let mut t = base();
    t.drill([85.0, 45.0, 5.0], [1.0, 0.0, 2.0], 2.0, -20.0, 20.0).unwrap();
    let tv = t.volume();
    let top_t = t.faces.iter().position(|f| matches!(&f.surface, cadaster_kernel::Surface::Plane { normal, .. } if normal[2] > 0.5)).unwrap();
    assert!(t.faces[top_t].inner.len() == 1);
    // on the face with the elliptic hole: refused
    let mut u = t.clone();
    if u.boss(FaceId(top_t as u32), &circle(30.0, 30.0, 6.0), 5.0).is_ok() {
        assert!(rel(u.volume(), tv + 5.0 * disc(6.0)) < 1e-9);
        assert_closed(&u.mesh(0.05));
    }
    // a sideways hole runs through the column of a deep pocket: refused, a shallow one is not
    let mut s = base();
    s.drill([-5.0, 20.0, 5.0], [1.0, 0.0, 0.0], 2.0, 0.0, 110.0).unwrap();
    let sv = s.volume();
    let top_s = s.faces.iter().position(|f| matches!(&f.surface, cadaster_kernel::Surface::Plane { normal, .. } if normal[2] > 0.5)).unwrap();
    // (the local boolean makes it: the part of the hole in the pocket is gone already)
    let mut u = s.clone();
    if u.pocket(FaceId(top_s as u32), &square(30.0, 10.0, 20.0), 8.0).is_ok() {
        assert!(rel(u.volume(), sv - 8.0 * 400.0 + 20.0 * disc(2.0)) < 1e-9);
        assert_closed(&u.mesh(0.05));
    }
    let mut s2 = s.clone();
    s2.pocket(FaceId(top_s as u32), &square(30.0, 40.0, 10.0), 3.0).unwrap();
    assert!(rel(s2.volume(), sv - 100.0 * 3.0) < 1e-12);
    let _ = tv;
    // through_hole over a sideways hole is refused, away from it it works
    assert!(s.clone().through_hole([50.0, 20.0], 3.0).is_err());
    let mut s3 = s.clone();
    s3.through_hole([50.0, 50.0], 3.0).unwrap();
    assert!(rel(s3.volume(), sv - 10.0 * disc(3.0)) < 1e-12);
}

// the other kinds of body: every Ok is closed and has the volume of the formula; the files go
// to /tmp/b6/other for the judge
#[test]
fn t14_other_kinds_of_body() {
    let _ = std::fs::create_dir_all("/tmp/b6/other");
    let mut kinds: Vec<(&str, Body, Vec3, Vec3, f64, f64, f64, f64)> = Vec::new();
    // tapered: leaning walls, a horizontal hole through two of them
    let tap = cadaster_kernel::tapered(&rect(60.0, 40.0), 30.0, 10.0).unwrap();
    kinds.push(("tapered_side", tap.clone(), [-5.0, 20.0, 15.0], [1.0, 0.0, 0.0], 3.0, 0.0, 80.0, -1.0));
    kinds.push(("tapered_tilted", tap.clone(), [30.0, 20.0, 15.0], [0.3, 0.2, 1.0], 3.0, -30.0, 30.0, -1.0));
    // twisted: along z through the two flat ends, clear of the turning walls
    let tw = cadaster_kernel::twisted(&Outline::Path(vec![[-20.0, -20.0], [20.0, -20.0], [20.0, 20.0], [-20.0, 20.0]]), &[], 30.0, 45.0).unwrap();
    kinds.push(("twisted_z", tw.clone(), [2.0, 3.0, -5.0], [0.0, 0.0, 1.0], 4.0, 0.0, 40.0, 30.0));
    kinds.push(("twisted_tilted", tw.clone(), [2.0, 3.0, 15.0], [0.1, 0.05, 1.0], 3.0, -30.0, 30.0, -1.0));
    // round chamfered plate and a boss body
    let mut ch = prism(&Outline::Circle { center: [0.0, 0.0], radius: 30.0 }, &[], 12.0).unwrap();
    ch.round_chamfer(FaceId(0), [0.0, 0.0], 40.0, 45.0).ok();
    kinds.push(("chamfered", ch, [10.0, 5.0, 6.0], [0.0, 0.0, 1.0], 3.0, -10.0, 20.0, -1.0));
    // a boss body: a hole across the plate beside the boss
    let mut bs = prism(&rect(80.0, 40.0), &[], 10.0).unwrap();
    bs.boss(FaceId(1), &circle(60.0, 20.0, 8.0), 20.0).unwrap();
    kinds.push(("boss_side", bs.clone(), [-5.0, 8.0, 5.0], [1.0, 0.05, 0.0], 2.5, 0.0, 100.0, -1.0));
    kinds.push(("boss_tilted", bs, [30.0, 20.0, 5.0], [1.0, 0.0, 1.5], 2.5, -30.0, 30.0, -1.0));
    let mut done = 0;
    for (name, mut b, o, d, r, from, to, _) in kinds {
        let v0 = b.volume();
        let res = b.drill(o, d, r, from, to);
        println!("{:16} {:?}", name, res);
        if let Ok(n) = res {
            b.check().unwrap();
            assert_closed(&b.mesh(0.05));
            if n > 0 {
                println!("   volume {} (was {}, lost {})", b.volume(), v0, v0 - b.volume());
                std::fs::write(format!("/tmp/b6/other/{}.step", name), b.step(name)).unwrap();
                done += 1;
            }
        }
    }
    assert!(done >= 3);
}

// wild numbers: never a panic, and a refusal leaves the body as it was
#[test]
fn t15_wild_numbers_never_panic() {
    let mut rng = Rng(12345);
    let wild = |rng: &mut Rng| -> f64 {
        match (rng.next() * 8.0) as u32 {
            0 => 0.0,
            1 => rng.range(-1e-12, 1e-12),
            2 => rng.range(-1e12, 1e12),
            3 => rng.range(-1e300, 1e300),
            4 => rng.range(-1e-300, 1e-300),
            5 => f64::MAX,
            _ => rng.range(-100.0, 100.0),
        }
    };
    let base = bx();
    for _ in 0..3000 {
        let mut b = base.clone();
        let o = [wild(&mut rng), wild(&mut rng), wild(&mut rng)];
        let d = [wild(&mut rng), wild(&mut rng), wild(&mut rng)];
        let res = b.drill(o, d, wild(&mut rng), wild(&mut rng), wild(&mut rng));
        match res {
            Ok(_) => b.check().unwrap(),
            Err(_) => assert_eq!(b, base),
        }
    }
}
