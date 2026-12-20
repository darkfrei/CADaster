// block 3: revolve, tapered, round chamfer
mod common;
use cadaster_kernel::{prism, revolve, tapered, Body, FaceId, Outline, Refusal};
use common::*;
use std::f64::consts::PI;

const SQ3: f64 = 1.7320508075688772;

fn hexagon(across_flats: f64) -> Outline {
    let r = across_flats / SQ3;
    Outline::Path((0..6).map(|k| [r * (PI / 3.0 * k as f64).cos(), r * (PI / 3.0 * k as f64).sin()]).collect())
}

fn path_area(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[i][1] * p[(i + 1) % n][0]).sum::<f64>().abs() / 2.0
}

// volume of the part of a polygon prism that a round chamfer removes: the integral over the
// polygon outside the circle of (rho - r0) tan(angle). The polygon is seen from the circle
// center as a fan of triangles; the integral over a triangle is done in polar coordinates
// with Simpson's rule (the integrand is smooth, 4000 intervals per side).
fn removed(poly: &[[f64; 2]], c: [f64; 2], r0: f64, angle_deg: f64) -> f64 {
    let t = angle_deg.to_radians().tan();
    let n = poly.len();
    let mut total = 0.0;
    for i in 0..n {
        let (a, b) = ([poly[i][0] - c[0], poly[i][1] - c[1]], [poly[(i + 1) % n][0] - c[0], poly[(i + 1) % n][1] - c[1]]);
        let (ta, mut tb) = (a[1].atan2(a[0]), b[1].atan2(b[0]));
        let mut ta = ta;
        let cross = a[0] * b[1] - a[1] * b[0];
        if cross < 0.0 {
            std::mem::swap(&mut ta, &mut tb);
        }
        while tb < ta {
            tb += 2.0 * PI;
        }
        // distance from the center to the line of the side and the direction of its foot
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt();
        let d = cross.abs() / l;
        let foot = (-(a[0] * dx + a[1] * dy) / (l * l), 0.0).0;
        let fp = [a[0] + foot * dx, a[1] + foot * dy];
        let tf = fp[1].atan2(fp[0]);
        let f = |th: f64| {
            let r = d / (th - tf).cos();
            (r.powi(3) / 3.0 - r0 * r * r / 2.0) - (r0.powi(3) / 3.0 - r0.powi(3) / 2.0)
        };
        let m = 4000;
        let h = (tb - ta) / m as f64;
        let mut s = f(ta) + f(tb);
        for k in 1..m {
            s += f(ta + h * k as f64) * if k % 2 == 1 { 4.0 } else { 2.0 };
        }
        total += s * h / 3.0;
    }
    total * t
}

fn hex_pts(af: f64) -> Vec<[f64; 2]> {
    match hexagon(af) {
        Outline::Path(p) => p,
        _ => unreachable!(),
    }
}

fn head() -> (Body, FaceId) {
    let mut b = prism(&hexagon(30.0), &[], 12.5).unwrap();
    let cone = b.round_chamfer(FaceId(0), [0.0, 0.0], 28.0, 30.0).unwrap();
    (b, cone)
}

fn head_volume() -> f64 {
    path_area(&hex_pts(30.0)) * 12.5 - removed(&hex_pts(30.0), [0.0, 0.0], 14.0, 30.0)
}

#[test]
fn revolve_cylinder_cone_and_washer() {
    let c = revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [0.0, 20.0]]).unwrap();
    c.check().unwrap();
    assert_eq!(c.faces.len(), 3);
    assert!(rel(c.volume(), PI * 100.0 * 20.0) < 1e-12);
    assert!(rel(c.area(), 2.0 * PI * 10.0 * 20.0 + 2.0 * PI * 100.0) < 1e-12);

    let k = revolve(&[[0.0, 0.0], [10.0, 0.0], [0.0, 15.0]]).unwrap();
    k.check().unwrap();
    assert_eq!(k.faces.len(), 2);
    assert!(rel(k.volume(), PI * 100.0 * 15.0 / 3.0) < 1e-12);
    let slant = (100.0f64 + 225.0).sqrt();
    assert!(rel(k.area(), PI * 100.0 + PI * 10.0 * slant) < 1e-12);

    // either winding gives the same body
    let k2 = revolve(&[[0.0, 15.0], [10.0, 0.0], [0.0, 0.0]]).unwrap();
    assert!(rel(k2.volume(), k.volume()) < 1e-12);
    assert!(rel(k2.area(), k.area()) < 1e-12);
}

fn washer() -> Body {
    revolve(&[[10.5, 0.0], [17.5, 0.0], [18.5, 1.0], [18.5, 3.0], [10.5, 3.0]]).unwrap()
}

#[test]
fn revolve_washer_by_pappus() {
    let w = washer();
    w.check().unwrap();
    assert_eq!(w.faces.len(), 5);
    // Pappus: area of the profile times 2 pi times the radius of its centroid
    let prof = [[10.5, 0.0], [17.5, 0.0], [18.5, 1.0], [18.5, 3.0], [10.5, 3.0]];
    let n = prof.len();
    let (mut a, mut cx) = (0.0, 0.0);
    for i in 0..n {
        let (p, q) = (prof[i], prof[(i + 1) % n]);
        let cr = p[0] * q[1] - q[0] * p[1];
        a += cr;
        cx += (p[0] + q[0]) * cr;
    }
    a /= 2.0;
    cx /= 6.0 * a;
    assert!(rel(w.volume(), 2.0 * PI * cx * a) < 1e-12, "{} {}", w.volume(), 2.0 * PI * cx * a);
    // lateral areas by hand: bottom ring, chamfer cone, outer cylinder, top ring, bore
    let cone = PI * (17.5 + 18.5) * 2.0f64.sqrt();
    let area = PI * (17.5f64.powi(2) - 10.5f64.powi(2)) + cone + 2.0 * PI * 18.5 * 2.0 + PI * (18.5f64.powi(2) - 10.5f64.powi(2)) + 2.0 * PI * 10.5 * 3.0;
    assert!(rel(w.area(), area) < 1e-12);
    // a pocket in the top ring: works, stays closed, loses the right volume
    let mut w = w;
    let top = w.face_at([14.0, 0.0, 3.0]).expect("top ring");
    w.pocket(top, &circle(14.0, 0.0, 2.0), 1.5).unwrap();
    w.check().unwrap();
    assert!(rel(w.volume(), 2.0 * PI * cx * a - PI * 4.0 * 1.5) < 1e-12);
    // too deep for the ring below: refused cleanly
    let mut w2 = washer();
    let top = w2.face_at([14.0, 0.0, 3.0]).unwrap();
    assert_eq!(w2.pocket(top, &circle(14.0, 0.0, 2.0), 3.0), Err(Refusal::TooDeep));
}

#[test]
fn revolve_refusals() {
    assert_eq!(revolve(&[[0.0, 0.0], [f64::NAN, 1.0], [1.0, 1.0]]).unwrap_err(), Refusal::NotFinite);
    assert_eq!(revolve(&[[0.0, 0.0], [1.0, 0.0]]).unwrap_err(), Refusal::TooFewPoints);
    assert_eq!(revolve(&[[0.0, 0.0], [-1.0, 0.0], [1.0, 1.0]]).unwrap_err(), Refusal::NotPositive);
    assert_eq!(revolve(&[[1.0, 0.0], [1.0, 0.0], [2.0, 1.0]]).unwrap_err(), Refusal::ZeroLengthSide);
    // a bow tie crosses itself
    assert_eq!(revolve(&[[1.0, 0.0], [3.0, 2.0], [3.0, 0.0], [1.0, 2.0]]).unwrap_err(), Refusal::SelfCrossing);
    // a point on the axis between two sides that both leave it
    assert_eq!(revolve(&[[2.0, 0.0], [0.0, 1.0], [2.0, 2.0], [3.0, 1.0]]).unwrap_err(), Refusal::SelfCrossing);
    // neighbouring sides on one line
    assert_eq!(revolve(&[[0.0, 0.0], [5.0, 0.0], [10.0, 0.0], [10.0, 5.0], [0.0, 5.0]]).unwrap_err(), Refusal::Unsupported);
}

#[test]
fn tapered_circle_and_draft_zero() {
    let b = tapered(&circle(0.0, 0.0, 10.0), 20.0, 10.0).unwrap();
    b.check().unwrap();
    assert_eq!(b.faces.len(), 3);
    let r2 = 10.0 - 20.0 * 10f64.to_radians().tan();
    assert!(rel(b.volume(), PI * 20.0 / 3.0 * (100.0 + 10.0 * r2 + r2 * r2)) < 1e-12);
    let slant = (20.0f64.powi(2) + (10.0 - r2).powi(2)).sqrt();
    assert!(rel(b.area(), PI * 100.0 + PI * r2 * r2 + PI * (10.0 + r2) * slant) < 1e-12);
    // negative draft: the top is larger
    let n = tapered(&circle(0.0, 0.0, 10.0), 5.0, -20.0).unwrap();
    n.check().unwrap();
    let r3 = 10.0 + 5.0 * 20f64.to_radians().tan();
    assert!(rel(n.volume(), PI * 5.0 / 3.0 * (100.0 + 10.0 * r3 + r3 * r3)) < 1e-12);
    // draft 0 is the prism
    assert_eq!(tapered(&circle(0.0, 0.0, 10.0), 20.0, 0.0).unwrap(), prism(&circle(0.0, 0.0, 10.0), &[], 20.0).unwrap());
    assert_eq!(tapered(&rect(5.0, 7.0), 3.0, 0.0).unwrap(), prism(&rect(5.0, 7.0), &[], 3.0).unwrap());
}

#[test]
fn tapered_square_and_hexagon() {
    let b = tapered(&square(0.0, 0.0, 40.0), 10.0, 15.0).unwrap();
    b.check().unwrap();
    assert_eq!(b.faces.len(), 6);
    let s2 = 40.0 - 2.0 * 10.0 * 15f64.to_radians().tan();
    let (a1, a2) = (1600.0, s2 * s2);
    assert!(rel(b.volume(), 10.0 / 3.0 * (a1 + a2 + (a1 * a2).sqrt())) < 1e-12);
    // lateral faces: four trapezoids
    let slant = (100.0f64 + (10.0f64 * 15f64.to_radians().tan()).powi(2)).sqrt();
    assert!(rel(b.area(), a1 + a2 + 4.0 * 0.5 * (40.0 + s2) * slant) < 1e-12);
    // negative draft on a clockwise square works as well
    let cw = Outline::Path(vec![[0.0, 0.0], [0.0, 40.0], [40.0, 40.0], [40.0, 0.0]]);
    let n = tapered(&cw, 10.0, 15.0).unwrap();
    assert!(rel(n.volume(), b.volume()) < 1e-12);
    // regular hexagon: side moved by h tan(draft), area scales with the inradius
    let h = tapered(&hexagon(30.0), 8.0, 5.0).unwrap();
    h.check().unwrap();
    let af2 = 30.0 - 2.0 * 8.0 * 5f64.to_radians().tan();
    let (b1, b2) = (SQ3 / 2.0 * 900.0, SQ3 / 2.0 * af2 * af2);
    assert!(rel(h.volume(), 8.0 / 3.0 * (b1 + b2 + (b1 * b2).sqrt())) < 1e-12);
}

#[test]
fn tapered_refusals() {
    assert_eq!(tapered(&circle(0.0, 0.0, 10.0), 100.0, 10.0).unwrap_err(), Refusal::TooSteep);
    assert_eq!(tapered(&rect(10.0, 100.0), 20.0, 30.0).unwrap_err(), Refusal::TooSteep);
    assert_eq!(tapered(&rect(10.0, 100.0), 20.0, 89.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(tapered(&rect(10.0, 100.0), 20.0, f64::NAN).unwrap_err(), Refusal::NotFinite);
    // an L shape: the inner corner is fine, a thin arm folds
    let l = Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 4.0], [4.0, 4.0], [4.0, 40.0], [0.0, 40.0]]);
    assert_eq!(tapered(&l, 10.0, 20.0).unwrap_err(), Refusal::TooSteep);
    assert!(tapered(&l, 10.0, 5.0).is_ok());
}

fn plate() -> Body {
    prism(&rect(100.0, 100.0), &[], 10.0).unwrap()
}

#[test]
fn boss_tapered_volumes() {
    let mut b = plate();
    let cap = b.boss_tapered(FaceId(0), &circle(50.0, 50.0, 10.0), 20.0, 10.0).unwrap();
    b.check().unwrap();
    let r2 = 10.0 - 20.0 * 10f64.to_radians().tan();
    assert!(rel(b.volume(), 100000.0 + PI * 20.0 / 3.0 * (100.0 + 10.0 * r2 + r2 * r2)) < 1e-12);
    assert_eq!(b.faces[cap.0 as usize].outer.len(), 1);
    // a hexagon on top of the plate, a wide boss under it
    let mut h = plate();
    let hexo = Outline::Path(hex_pts(30.0).iter().map(|p| [p[0] + 50.0, p[1] + 50.0]).collect());
    h.boss_tapered(FaceId(0), &hexo, 8.0, 5.0).unwrap();
    h.check().unwrap();
    let af2 = 30.0 - 2.0 * 8.0 * 5f64.to_radians().tan();
    let (b1, b2) = (SQ3 / 2.0 * 900.0, SQ3 / 2.0 * af2 * af2);
    assert!(rel(h.volume(), 100000.0 + 8.0 / 3.0 * (b1 + b2 + (b1 * b2).sqrt())) < 1e-12);
    // negative draft on the extreme face (the bottom) hangs over nothing
    let mut g = plate();
    g.boss_tapered(FaceId(1), &circle(50.0, 50.0, 10.0), 6.0, -10.0).unwrap();
    g.check().unwrap();
    // but not on a face with body beyond it
    let mut g2 = plate();
    g2.boss(FaceId(0), &circle(20.0, 20.0, 5.0), 5.0).unwrap();
    assert_eq!(g2.boss_tapered(FaceId(0), &circle(70.0, 70.0, 5.0), 3.0, -10.0), Err(Refusal::Unsupported));
    // draft 0 equals boss
    let (mut x, mut y) = (plate(), plate());
    x.boss(FaceId(0), &circle(50.0, 50.0, 10.0), 20.0).unwrap();
    y.boss_tapered(FaceId(0), &circle(50.0, 50.0, 10.0), 20.0, 0.0).unwrap();
    assert_eq!(x, y);
}

#[test]
fn pocket_tapered_volumes() {
    // a countersink shape: the pocket narrows towards the floor
    let mut b = plate();
    b.pocket_tapered(FaceId(0), &circle(50.0, 50.0, 10.0), 5.0, 45.0).unwrap();
    b.check().unwrap();
    let r2 = 5.0;
    assert!(rel(b.volume(), 100000.0 - PI * 5.0 / 3.0 * (100.0 + 10.0 * r2 + r2 * r2)) < 1e-12);
    // a square pocket
    let mut s = plate();
    s.pocket_tapered(FaceId(0), &square(40.0, 40.0, 20.0), 6.0, 10.0).unwrap();
    s.check().unwrap();
    let s2 = 20.0 - 2.0 * 6.0 * 10f64.to_radians().tan();
    let (a1, a2) = (400.0, s2 * s2);
    assert!(rel(s.volume(), 100000.0 - 6.0 / 3.0 * (a1 + a2 + (a1 * a2).sqrt())) < 1e-12);
    // the pocket may have a boss cap tapered too and the mesh is closed
    assert_closed(&s.mesh(0.05));
    assert_closed(&b.mesh(0.05));
    // a pocket that widens downward inside a straight plate
    let mut w = plate();
    w.pocket_tapered(FaceId(0), &circle(50.0, 50.0, 10.0), 5.0, -20.0).unwrap();
    w.check().unwrap();
    let r3 = 10.0 + 5.0 * 20f64.to_radians().tan();
    assert!(rel(w.volume(), 100000.0 - PI * 5.0 / 3.0 * (100.0 + 10.0 * r3 + r3 * r3)) < 1e-12);
    // not if the wide end leaves the face, or a wall leans somewhere else
    let mut e = plate();
    assert_eq!(e.pocket_tapered(FaceId(0), &circle(12.0, 50.0, 10.0), 5.0, -30.0), Err(Refusal::Unsupported));
    assert_eq!(e.pocket_tapered(FaceId(0), &circle(50.0, 50.0, 10.0), 10.0, 20.0), Err(Refusal::TooDeep));
    assert_eq!(e.pocket_tapered(FaceId(0), &circle(50.0, 50.0, 10.0), 5.0, 89.5), Err(Refusal::NotPositive));
    // draft 0 equals pocket
    let (mut x, mut y) = (plate(), plate());
    x.pocket(FaceId(0), &circle(50.0, 50.0, 10.0), 4.0).unwrap();
    y.pocket_tapered(FaceId(0), &circle(50.0, 50.0, 10.0), 4.0, 0.0).unwrap();
    assert_eq!(x, y);
}

#[test]
fn bolt_head_volume_and_faces() {
    let (b, cone) = head();
    b.check().unwrap();
    assert_eq!(b.faces.len(), 9);
    assert_eq!(cone, FaceId(8));
    let v = head_volume();
    assert!(rel(b.volume(), v) < 1e-9, "{:.12} {:.12}", b.volume(), v);
    println!("bolt head volume {:.12}", b.volume());
    // area: the exact cone area is the vector area over sin(half angle); here via the mesh
    let m = b.mesh(0.01);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), b.volume()) < 1e-3);
    assert!(rel(mesh_area(&m), b.area()) < 2e-3);
    // the top face is a disc of the chamfer diameter, a point below it the cone starts
    assert_eq!(b.face_at([5.0, 5.0, 12.5]), Some(FaceId(0)));
    assert_eq!(b.face_at([16.0, 0.0, 12.5]), None);
}

#[test]
fn nut_chamfered_on_both_sides() {
    let mut n = prism(&hexagon(30.0), &[circle(0.0, 0.0, 10.0)], 18.0).unwrap();
    n.round_chamfer(FaceId(0), [0.0, 0.0], 28.0, 30.0).unwrap();
    n.round_chamfer(FaceId(1), [0.0, 0.0], 28.0, 30.0).unwrap();
    n.check().unwrap();
    assert_eq!(n.faces.len(), 11);
    let hp = hex_pts(30.0);
    let v = path_area(&hp) * 18.0 - PI * 100.0 * 18.0 - 2.0 * removed(&hp, [0.0, 0.0], 14.0, 30.0);
    assert!(rel(n.volume(), v) < 1e-9, "{} {}", n.volume(), v);
    let m = n.mesh(0.05);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), n.volume()) < 0.01);
}

fn bolt() -> Body {
    let (mut b, _) = head();
    // the shank hangs down from the bottom face of the head
    let cap = b.boss(FaceId(1), &circle(0.0, 0.0, 10.0), 60.0).unwrap();
    b.round_chamfer(cap, [0.0, 0.0], 17.0, 45.0).unwrap();
    b
}

#[test]
fn whole_bolt() {
    let b = bolt();
    b.check().unwrap();
    // head + shank minus the chamfer ring of the shank end (a triangle turned around the axis)
    let ring = PI * (10.0f64.powi(2) - 8.5f64.powi(2)) * 1.5 / 3.0 * 1.0;
    let _ = ring;
    // chamfer volume: frustum of height 1.5 from r 8.5 to 10 against the cylinder
    let frustum = PI * 1.5 / 3.0 * (8.5 * 8.5 + 8.5 * 10.0 + 100.0);
    let v = head_volume() + PI * 100.0 * 60.0 - (PI * 100.0 * 1.5 - frustum);
    assert!(rel(b.volume(), v) < 1e-9, "{} {}", b.volume(), v);
    assert_closed(&b.mesh(0.05));
    // the other order: shank first, then the head chamfer
    let mut c = prism(&hexagon(30.0), &[], 12.5).unwrap();
    let cap = c.boss(FaceId(1), &circle(0.0, 0.0, 10.0), 60.0).unwrap();
    c.round_chamfer(FaceId(0), [0.0, 0.0], 28.0, 30.0).unwrap();
    c.round_chamfer(cap, [0.0, 0.0], 17.0, 45.0).unwrap();
    c.check().unwrap();
    assert!(rel(c.volume(), v) < 1e-9);
}

#[test]
fn chamfer_refusals() {
    let mut b = prism(&hexagon(30.0), &[], 12.5).unwrap();
    // wider than the across-flats
    let e = b.round_chamfer(FaceId(0), [0.0, 0.0], 31.0, 30.0).unwrap_err();
    assert!(e == Refusal::TooCloseToEdge || e == Refusal::NotInsideFace);
    // a circle around the whole polygon
    assert_eq!(b.round_chamfer(FaceId(0), [0.0, 0.0], 40.0, 30.0), Err(Refusal::NotInsideFace));
    assert_eq!(b.round_chamfer(FaceId(0), [40.0, 0.0], 5.0, 30.0), Err(Refusal::NotInsideFace));
    assert_eq!(b.round_chamfer(FaceId(0), [0.0, 0.0], 30.0, 30.0), Err(Refusal::TooCloseToEdge));
    // a side wall is not flat Z
    assert_eq!(b.round_chamfer(FaceId(2), [0.0, 0.0], 10.0, 30.0), Err(Refusal::Unsupported));
    assert_eq!(b.round_chamfer(FaceId(99), [0.0, 0.0], 10.0, 30.0), Err(Refusal::NoSuchFace));
    assert_eq!(b.round_chamfer(FaceId(0), [0.0, 0.0], 10.0, 0.0), Err(Refusal::NotPositive));
    assert_eq!(b.round_chamfer(FaceId(0), [0.0, 0.0], 10.0, 90.0), Err(Refusal::NotPositive));
    assert_eq!(b.round_chamfer(FaceId(0), [0.0, 0.0], -1.0, 30.0), Err(Refusal::NotPositive));
    assert_eq!(b.round_chamfer(FaceId(0), [f64::NAN, 0.0], 10.0, 30.0), Err(Refusal::NotFinite));
    // the refused body is untouched
    assert_eq!(b, prism(&hexagon(30.0), &[], 12.5).unwrap());
    // a low head: the cone passes the wall
    let mut low = prism(&hexagon(30.0), &[], 1.9).unwrap();
    assert_eq!(low.round_chamfer(FaceId(0), [0.0, 0.0], 28.0, 30.0), Err(Refusal::TooDeep));
    // a short shaft
    let mut s = prism(&circle(0.0, 0.0, 10.0), &[], 1.0).unwrap();
    assert_eq!(s.round_chamfer(FaceId(0), [0.0, 0.0], 4.0, 45.0), Err(Refusal::TooDeep));
    // a hole that is not inside the circle
    let mut h = prism(&hexagon(30.0), &[circle(10.0, 0.0, 2.0)], 12.5).unwrap();
    assert_eq!(h.round_chamfer(FaceId(0), [0.0, 0.0], 14.0, 30.0), Err(Refusal::NotInsideFace));
    // a chamfered face cannot be chamfered again
    let (mut c, _) = head();
    assert_eq!(c.round_chamfer(FaceId(0), [0.0, 0.0], 10.0, 30.0), Err(Refusal::Unsupported));
    // a body with a different shape under the circle: the cone would reach the pocket wall
    let mut q = prism(&rect(100.0, 100.0), &[], 20.0).unwrap();
    q.pocket(FaceId(1), &circle(50.0, 50.0, 40.0), 18.0).unwrap();
    assert!(q.round_chamfer(FaceId(0), [50.0, 50.0], 20.0, 30.0).is_err());
}

#[test]
fn chamfer_on_a_boss_and_a_concave_prism() {
    // the hexagon is a boss on a plate; the wall ends where the plate begins
    let mut b = prism(&rect(100.0, 100.0), &[], 10.0).unwrap();
    let hexo = Outline::Path(hex_pts(30.0).iter().map(|p| [p[0] + 50.0, p[1] + 50.0]).collect());
    let cap = b.boss(FaceId(0), &hexo, 12.5).unwrap();
    b.round_chamfer(cap, [50.0, 50.0], 28.0, 30.0).unwrap();
    b.check().unwrap();
    let hp = hex_pts(30.0);
    assert!(rel(b.volume(), 100000.0 + head_volume()) < 1e-9);
    let _ = hp;
    // a boss that is too low for the cone
    let mut c = prism(&rect(100.0, 100.0), &[], 10.0).unwrap();
    let cap = c.boss(FaceId(0), &hexo, 1.5).unwrap();
    assert_eq!(c.round_chamfer(cap, [50.0, 50.0], 28.0, 30.0), Err(Refusal::TooDeep));
    // a chamfer on the bottom side of a plate with a bolt hole in the center
    let mut d = prism(&hexagon(30.0), &[circle(0.0, 0.0, 5.0)], 10.0).unwrap();
    d.round_chamfer(FaceId(1), [0.0, 0.0], 20.0, 30.0).unwrap();
    d.check().unwrap();
    let v = path_area(&hex_pts(30.0)) * 10.0 - PI * 25.0 * 10.0 - removed(&hex_pts(30.0), [0.0, 0.0], 10.0, 30.0);
    assert!(rel(d.volume(), v) < 1e-9);
    // a concave (star shaped) prism
    let star: Vec<[f64; 2]> = (0..10)
        .map(|k| {
            let a = PI / 5.0 * k as f64;
            let r = if k % 2 == 0 { 30.0 } else { 15.0 };
            [r * a.cos(), r * a.sin()]
        })
        .collect();
    let mut s = prism(&Outline::Path(star.clone()), &[], 40.0).unwrap();
    s.round_chamfer(FaceId(0), [0.0, 0.0], 20.0, 45.0).unwrap();
    s.check().unwrap();
    let v = path_area(&star) * 40.0 - removed(&star, [0.0, 0.0], 10.0, 45.0);
    assert!(rel(s.volume(), v) < 1e-9, "{} {}", s.volume(), v);
    let m = s.mesh(0.05);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), s.volume()) < 0.01);
    // further features on a chamfered face: a boss inside its round outer loop
    let (mut h, _) = head();
    h.boss(FaceId(0), &circle(0.0, 0.0, 5.0), 3.0).unwrap();
    h.check().unwrap();
    assert!(rel(h.volume(), head_volume() + PI * 25.0 * 3.0) < 1e-9);
    h.pocket(FaceId(0), &circle(8.0, 0.0, 2.0), 3.0).unwrap();
}

#[test]
fn random_chamfers_agree_with_the_integral() {
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let (mut done, mut refused) = (0, 0);
    for _ in 0..200 {
        // a convex polygon: points on a circle with random angles
        let n = 5 + (rng.next() * 5.0) as usize;
        let rr = rng.range(15.0, 40.0);
        let mut ang: Vec<f64> = (0..n).map(|_| rng.range(0.0, 2.0 * PI)).collect();
        ang.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let pts: Vec<[f64; 2]> = ang.iter().map(|a| [rr * a.cos(), rr * a.sin()]).collect();
        let c = [rng.range(-3.0, 3.0), rng.range(-3.0, 3.0)];
        let r0 = rng.range(0.5, 14.0);
        let angle = rng.range(5.0, 80.0);
        let h = rng.range(5.0, 60.0);
        let Ok(mut b) = prism(&Outline::Path(pts.clone()), &[], h) else { continue };
        match b.round_chamfer(FaceId(0), c, 2.0 * r0, angle) {
            Err(_) => refused += 1,
            Ok(_) => {
                done += 1;
                b.check().unwrap();
                let v = path_area(&pts) * h - removed(&pts, c, r0, angle);
                assert!(rel(b.volume(), v) < 1e-6, "{} {}", b.volume(), v);
            }
        }
    }
    assert!(done > 20, "only {} chamfers worked ({} refused)", done, refused);
}

#[test]
fn meshes_are_watertight() {
    let (b, _) = head();
    let m = b.mesh(0.05);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), b.volume()) < 0.01);
    // hyperbola edges appear in the mesh edges, shared by the wall and the cone
    let hyp = b.edges.iter().position(|e| matches!(e, cadaster_kernel::Edge::Hyperbola { .. })).unwrap();
    assert!(m.edges[hyp].len() > 3);
    let w = washer();
    let m = w.mesh(0.05);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), w.volume()) < 0.01);
    let k = revolve(&[[0.0, 0.0], [10.0, 0.0], [0.0, 15.0]]).unwrap();
    let m = k.mesh(0.05);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), k.volume()) < 0.01);
    for (o, d) in [(circle(0.0, 0.0, 10.0), 10.0), (square(0.0, 0.0, 40.0), -12.0)] {
        let t = tapered(&o, 10.0, d).unwrap();
        let m = t.mesh(0.05);
        assert_closed(&m);
        assert!(rel(mesh_volume(&m), t.volume()) < 0.01);
    }
}
