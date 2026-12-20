mod common;
use cadaster_kernel::{prism, Body, Outline, Refusal};
use common::*;

fn err(o: &Outline, holes: &[Outline], h: f64) -> Refusal {
    prism(o, holes, h).unwrap_err()
}

#[test]
fn not_finite() {
    let nan = Outline::Path(vec![[0.0, 0.0], [f64::NAN, 0.0], [1.0, 1.0]]);
    assert_eq!(err(&nan, &[], 1.0), Refusal::NotFinite);
    assert_eq!(err(&rect(5.0, 5.0), &[], f64::INFINITY), Refusal::NotFinite);
    assert_eq!(err(&rect(5.0, 5.0), &[circle(f64::NAN, 1.0, 1.0)], 1.0), Refusal::NotFinite);
    let mut b = prism(&rect(10.0, 10.0), &[], 1.0).unwrap();
    assert_eq!(b.through_hole([f64::NAN, 5.0], 1.0), Err(Refusal::NotFinite));
}

#[test]
fn not_positive() {
    assert_eq!(err(&rect(5.0, 5.0), &[], 0.0), Refusal::NotPositive);
    assert_eq!(err(&rect(5.0, 5.0), &[], -1.0), Refusal::NotPositive);
    assert_eq!(err(&circle(0.0, 0.0, -2.0), &[], 1.0), Refusal::NotPositive);
    assert_eq!(err(&rect(9.0, 9.0), &[circle(4.0, 4.0, 0.0)], 1.0), Refusal::NotPositive);
    let mut b = prism(&rect(10.0, 10.0), &[], 1.0).unwrap();
    assert_eq!(b.through_hole([5.0, 5.0], 0.0), Err(Refusal::NotPositive));
}

#[test]
fn too_few_points() {
    assert_eq!(err(&Outline::Path(vec![[0.0, 0.0], [1.0, 0.0]]), &[], 1.0), Refusal::TooFewPoints);
    assert_eq!(err(&Outline::Path(vec![]), &[], 1.0), Refusal::TooFewPoints);
    let two = Outline::Path(vec![[1.0, 1.0], [2.0, 2.0]]);
    assert_eq!(err(&rect(9.0, 9.0), &[two], 1.0), Refusal::TooFewPoints);
}

#[test]
fn zero_length_side() {
    let p = Outline::Path(vec![[0.0, 0.0], [5.0, 0.0], [5.0, 0.0], [5.0, 5.0]]);
    assert_eq!(err(&p, &[], 1.0), Refusal::ZeroLengthSide);
    let q = Outline::Path(vec![[0.0, 0.0], [5.0, 0.0], [5.0, 5.0], [0.0, 5.0], [0.0, 5.00000001]]);
    assert_eq!(err(&q, &[], 1.0), Refusal::ZeroLengthSide);
}

#[test]
fn self_crossing() {
    let bow = Outline::Path(vec![[0.0, 0.0], [5.0, 5.0], [5.0, 0.0], [0.0, 5.0]]);
    assert_eq!(err(&bow, &[], 1.0), Refusal::SelfCrossing);
    // a corner touching a side
    let touch = Outline::Path(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [5.0, 0.0], [0.0, 10.0]]);
    assert_eq!(err(&touch, &[], 1.0), Refusal::SelfCrossing);
    // a path folding back on itself, and a flat one
    let fold = Outline::Path(vec![[0.0, 0.0], [10.0, 0.0], [5.0, 0.0]]);
    assert_eq!(err(&fold, &[], 1.0), Refusal::SelfCrossing);
    let flat = Outline::Path(vec![[0.0, 0.0], [5.0, 0.0], [10.0, 0.0]]);
    assert_eq!(err(&flat, &[], 1.0), Refusal::SelfCrossing);
    assert_eq!(err(&rect(20.0, 20.0), &[bow], 1.0), Refusal::SelfCrossing);
}

#[test]
fn hole_outside() {
    let r = rect(20.0, 20.0);
    assert_eq!(err(&r, &[circle(40.0, 10.0, 2.0)], 1.0), Refusal::HoleOutside);
    assert_eq!(err(&r, &[circle(1.0, 10.0, 2.0)], 1.0), Refusal::HoleOutside);
    assert_eq!(err(&r, &[circle(2.0, 10.0, 2.0)], 1.0), Refusal::HoleOutside);
    assert_eq!(err(&r, &[square(15.0, 5.0, 6.0)], 1.0), Refusal::HoleOutside);
    assert_eq!(err(&circle(0.0, 0.0, 10.0), &[circle(8.0, 0.0, 3.0)], 1.0), Refusal::HoleOutside);
    assert_eq!(err(&circle(0.0, 0.0, 10.0), &[square(7.0, 7.0, 2.0)], 1.0), Refusal::HoleOutside);
    // a hole around the whole outline
    assert_eq!(err(&r, &[circle(10.0, 10.0, 50.0)], 1.0), Refusal::HoleOutside);
}

#[test]
fn holes_touch() {
    let r = rect(60.0, 60.0);
    assert_eq!(err(&r, &[circle(20.0, 30.0, 5.0), circle(28.0, 30.0, 5.0)], 1.0), Refusal::HolesTouch);
    assert_eq!(err(&r, &[circle(20.0, 30.0, 5.0), circle(30.0, 30.0, 5.0)], 1.0), Refusal::HolesTouch);
    assert_eq!(err(&r, &[circle(30.0, 30.0, 10.0), circle(30.0, 30.0, 3.0)], 1.0), Refusal::HolesTouch);
    assert_eq!(err(&r, &[square(10.0, 10.0, 10.0), square(15.0, 15.0, 10.0)], 1.0), Refusal::HolesTouch);
    assert_eq!(err(&r, &[square(10.0, 10.0, 10.0), circle(20.0, 15.0, 3.0)], 1.0), Refusal::HolesTouch);
    assert_eq!(err(&r, &[square(10.0, 10.0, 30.0), square(15.0, 15.0, 5.0)], 1.0), Refusal::HolesTouch);
}

#[test]
fn no_such_face() {
    let mut b = Body::empty();
    assert_eq!(b.through_hole([0.0, 0.0], 1.0), Err(Refusal::NoSuchFace));
    assert_eq!(b, Body::empty());
}

#[test]
fn through_hole_refusals_leave_the_body_alone() {
    let holes = [circle(30.0, 30.0, 8.0), square(60.0, 20.0, 10.0)];
    let mut b = prism(&rect(100.0, 60.0), &holes, 5.0).unwrap();
    let before = b.clone();
    let cases: [([f64; 2], f64, Refusal); 8] = [
        ([200.0, 30.0], 3.0, Refusal::NotInsideFace),
        ([30.0, 30.0], 3.0, Refusal::NotInsideFace),
        ([65.0, 25.0], 2.0, Refusal::NotInsideFace),
        ([50.0, 30.0], 500.0, Refusal::NotInsideFace),
        ([2.0, 30.0], 3.0, Refusal::TooCloseToEdge),
        ([30.0, 30.0], 8.0, Refusal::TooCloseToEdge),
        ([42.0, 30.0], 4.0, Refusal::TooCloseToEdge),
        ([50.0, 30.0], 10.0, Refusal::TooCloseToEdge),
    ];
    for (c, r, want) in cases {
        assert_eq!(b.through_hole(c, r), Err(want), "case {:?} {}", c, r);
        assert_eq!(b, before);
    }
    // exactly touching a hole is too close, a gap above 1e-7 is fine
    assert_eq!(b.through_hole([46.0, 30.0], 8.0), Err(Refusal::TooCloseToEdge));
    assert!(b.through_hole([45.9, 30.0], 7.0).is_ok());
}
