mod common;
use cadaster_kernel::{prism, Body, FaceId, Outline, Refusal};
use common::*;
use std::f64::consts::PI;

fn plate() -> Body {
    let mut b = prism(&rect(100.0, 60.0), &[], 10.0).unwrap();
    b.pocket(FaceId(0), &circle(30.0, 30.0, 8.0), 4.0).unwrap();
    b.boss(FaceId(0), &square(60.0, 10.0, 10.0), 5.0).unwrap();
    b
}

// both operations must give the same refusal and leave the body as it was
fn refused(b: &mut Body, face: FaceId, o: &Outline, len: f64, want: Refusal) {
    let before = b.clone();
    assert_eq!(b.boss(face, o, len), Err(want), "boss {:?}", o);
    assert_eq!(*b, before);
    assert_eq!(b.pocket(face, o, len), Err(want), "pocket {:?}", o);
    assert_eq!(*b, before);
}

#[test]
fn unsupported_faces() {
    let mut b = plate();
    // a side wall of the prism and the wall of the round pocket
    refused(&mut b, FaceId(2), &circle(30.0, 30.0, 2.0), 1.0, Refusal::Unsupported);
    let cyl = b.faces.iter().position(|f| matches!(f.surface, cadaster_kernel::Surface::Cylinder { .. })).unwrap();
    refused(&mut b, FaceId(cyl as u32), &circle(30.0, 30.0, 2.0), 1.0, Refusal::Unsupported);
}

#[test]
fn outline_not_inside_the_face() {
    let mut b = plate();
    let cases = [
        circle(150.0, 30.0, 3.0),
        circle(30.0, 30.0, 3.0),
        square(62.0, 12.0, 4.0),
        circle(30.0, 30.0, 20.0),
        square(-5.0, -5.0, 200.0),
        Outline::Path(vec![[200.0, 0.0], [210.0, 0.0], [205.0, 8.0]]),
    ];
    for o in &cases {
        refused(&mut b, FaceId(0), o, 1.0, Refusal::NotInsideFace);
    }
}

#[test]
fn outline_too_close_to_an_edge() {
    let mut b = plate();
    let cases = [
        circle(2.0, 30.0, 2.0),
        circle(2.0, 30.0, 3.0),
        circle(30.0, 30.0, 8.0),
        circle(45.0, 30.0, 8.0),
        circle(38.0, 30.0, 8.0),
        square(0.0, 10.0, 5.0),
        square(60.0, 20.0, 5.0),
        square(69.0, 12.0, 4.0),
        square(1e-8, 10.0, 5.0),
        Outline::Path(vec![[20.0, 24.0], [40.0, 24.0], [40.0, 36.0], [20.0, 36.0]]),
    ];
    for o in &cases {
        refused(&mut b, FaceId(0), o, 1.0, Refusal::TooCloseToEdge);
    }
    // a gap above 1e-7 is fine, exactly 1e-7 is not
    assert!(b.boss(FaceId(0), &square(1e-6, 10.0, 5.0), 1.0).is_ok());
}

#[test]
fn bad_numbers_and_outlines() {
    let mut b = plate();
    refused(&mut b, FaceId(0), &circle(80.0, 40.0, 2.0), 0.0, Refusal::NotPositive);
    refused(&mut b, FaceId(0), &circle(80.0, 40.0, 2.0), -3.0, Refusal::NotPositive);
    refused(&mut b, FaceId(0), &circle(80.0, 40.0, 0.0), 1.0, Refusal::NotPositive);
    refused(&mut b, FaceId(0), &circle(80.0, 40.0, -1.0), 1.0, Refusal::NotPositive);
    refused(&mut b, FaceId(0), &circle(80.0, 40.0, 2.0), f64::NAN, Refusal::NotFinite);
    refused(&mut b, FaceId(0), &circle(f64::INFINITY, 40.0, 2.0), 1.0, Refusal::NotFinite);
    refused(&mut b, FaceId(0), &Outline::Path(vec![[80.0, 40.0], [f64::NAN, 41.0], [85.0, 45.0]]), 1.0, Refusal::NotFinite);
    refused(&mut b, FaceId(0), &Outline::Path(vec![[80.0, 40.0], [85.0, 40.0]]), 1.0, Refusal::TooFewPoints);
    let bow = Outline::Path(vec![[80.0, 40.0], [90.0, 50.0], [90.0, 40.0], [80.0, 50.0]]);
    refused(&mut b, FaceId(0), &bow, 1.0, Refusal::SelfCrossing);
    let zero = Outline::Path(vec![[80.0, 40.0], [90.0, 40.0], [90.0, 40.0], [90.0, 50.0]]);
    refused(&mut b, FaceId(0), &zero, 1.0, Refusal::ZeroLengthSide);
}

#[test]
fn no_such_face() {
    let mut b = plate();
    refused(&mut b, FaceId(9999), &circle(80.0, 40.0, 2.0), 1.0, Refusal::NoSuchFace);
    let mut e = Body::empty();
    assert_eq!(e.boss(FaceId(0), &circle(0.0, 0.0, 1.0), 1.0), Err(Refusal::NoSuchFace));
    assert_eq!(e.pocket(FaceId(0), &circle(0.0, 0.0, 1.0), 1.0), Err(Refusal::NoSuchFace));
    assert_eq!(e, Body::empty());
}

#[test]
fn pockets_that_go_too_deep() {
    let mut b = prism(&rect(100.0, 60.0), &[], 10.0).unwrap();
    let c = circle(30.0, 30.0, 5.0);
    let before = b.clone();
    for d in [10.0, 10.00000001, 9.99999999, 12.0, 1e6] {
        assert_eq!(b.pocket(FaceId(0), &c, d), Err(Refusal::TooDeep), "depth {}", d);
        assert_eq!(b.pocket(FaceId(1), &c, d), Err(Refusal::TooDeep), "depth {}", d);
        assert_eq!(b, before);
    }
    // a pocket from below stops a pocket from above
    b.pocket(FaceId(1), &c, 6.0).unwrap();
    let before = b.clone();
    assert_eq!(b.pocket(FaceId(0), &circle(30.0, 30.0, 3.0), 4.0), Err(Refusal::TooDeep));
    assert_eq!(b.pocket(FaceId(0), &circle(30.0, 30.0, 3.0), 3.99999999), Err(Refusal::TooDeep));
    assert_eq!(b, before);
    b.pocket(FaceId(0), &circle(30.0, 30.0, 3.0), 3.0).unwrap();
    b.check().unwrap();
    assert!(rel(b.volume(), 60000.0 - PI * 25.0 * 6.0 - PI * 9.0 * 3.0) < 1e-12);
    // a pocket in a boss may not sink past what the code can prove
    let mut s = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    let cap = s.boss(FaceId(0), &circle(30.0, 30.0, 15.0), 20.0).unwrap();
    let before = s.clone();
    assert_eq!(s.pocket(cap, &circle(30.0, 30.0, 5.0), 200.0), Err(Refusal::TooDeep));
    assert_eq!(s, before);
}

// footprint of a random feature: (kind, x, y, size a, size b, bounding radius)
fn footprint(rng: &mut Rng) -> (bool, f64, f64, f64, f64, f64) {
    if rng.next() < 0.5 {
        let r = rng.range(2.0, 8.0);
        (true, 0.0, 0.0, r, r, r)
    } else {
        let (a, b) = (rng.range(4.0, 14.0), rng.range(4.0, 14.0));
        (false, 0.0, 0.0, a, b, 0.5 * (a * a + b * b).sqrt())
    }
}

#[test]
fn two_hundred_random_stacks() {
    let mut rng = Rng(0xC0FFEE_1234_5678);
    for case in 0..200 {
        let (w, h, t) = (rng.range(60.0, 160.0), rng.range(60.0, 120.0), rng.range(4.0, 15.0));
        let mut body = prism(&rect(w, h), &[], t).unwrap();
        let mut placed: Vec<(f64, f64, f64)> = Vec::new();
        let mut volume = w * h * t;
        let want = 1 + (rng.next() * 4.0) as usize;
        for _ in 0..60 {
            if placed.len() >= want {
                break;
            }
            let (round, _, _, a, b, bound) = footprint(&mut rng);
            let (cx, cy) = (rng.range(bound + 1.0, w - bound - 1.0), rng.range(bound + 1.0, h - bound - 1.0));
            if placed.iter().any(|&(x, y, r)| ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() < r + bound + 1.0) {
                continue;
            }
            placed.push((cx, cy, bound));
            let (o, area) = if round { (circle(cx, cy, a), disc(a)) } else { (square_ab(cx, cy, a, b), a * b) };
            let top = rng.next() < 0.5;
            let face = FaceId(if top { 0 } else { 1 });
            if rng.next() < 0.5 {
                let len = rng.range(1.0, 20.0);
                body.boss(face, &o, len).unwrap_or_else(|e| panic!("case {} boss {:?}", case, e));
                volume += area * len;
            } else {
                let len = rng.range(0.2 * t, 0.8 * t);
                body.pocket(face, &o, len).unwrap_or_else(|e| panic!("case {} pocket {:?}", case, e));
                volume -= area * len;
            }
        }
        body.check().unwrap_or_else(|e| panic!("case {} check {:?}", case, e));
        assert!(rel(body.volume(), volume) < 1e-12, "case {} {} {}", case, body.volume(), volume);
        assert_closed(&body.mesh(0.1));
    }
}

fn square_ab(x: f64, y: f64, a: f64, b: f64) -> Outline {
    Outline::Path(vec![[x - a / 2.0, y - b / 2.0], [x + a / 2.0, y - b / 2.0], [x + a / 2.0, y + b / 2.0], [x - a / 2.0, y + b / 2.0]])
}
