mod common;
use cadaster_kernel::{prism, Body, FaceId, Outline};
use common::*;
use std::f64::consts::PI;

const SQ3: f64 = 1.7320508075688772;

// regular hexagon with the given distance across flats, centered at the origin
fn hexagon(across_flats: f64) -> Outline {
    let r = across_flats / SQ3;
    Outline::Path((0..6).map(|k| [r * (PI / 3.0 * k as f64).cos(), r * (PI / 3.0 * k as f64).sin()]).collect())
}

fn hex_area(af: f64) -> f64 {
    SQ3 / 2.0 * af * af
}

fn bolt() -> Body {
    let mut b = prism(&hexagon(30.0), &[], 12.5).unwrap();
    b.boss(FaceId(0), &circle(0.0, 0.0, 10.0), 60.0).unwrap();
    b
}

fn pocket_plate() -> Body {
    let mut b = prism(&rect(60.0, 40.0), &[], 10.0).unwrap();
    b.pocket(FaceId(0), &circle(20.0, 20.0, 8.0), 4.0).unwrap();
    b.pocket(FaceId(0), &square(40.0, 15.0, 10.0), 3.0).unwrap();
    b
}

fn z_range(b: &Body) -> (f64, f64) {
    b.vertices.iter().fold((f64::MAX, f64::MIN), |a, v| (a.0.min(v[2]), a.1.max(v[2])))
}

// signed mesh volume against the exact one: circles lose at most 2 pi r chord per length
fn mesh_matches(b: &Body, chord: f64, slack: f64) {
    let m = b.mesh(chord);
    assert_closed(&m);
    let (mv, v) = (mesh_volume(&m), b.volume());
    assert!((mv - v).abs() <= slack + 1e-9 * v.abs(), "mesh {} exact {} slack {}", mv, v, slack);
}

#[test]
fn bolt_volume_faces_and_mesh() {
    let b = bolt();
    b.check().unwrap();
    assert_eq!(b.faces.len(), 10);
    let exact = hex_area(30.0) * 12.5 + PI * 100.0 * 60.0;
    assert!(rel(b.volume(), exact) < 1e-12, "{} {}", b.volume(), exact);
    let area = 6.0 * (30.0 / SQ3) * 12.5 + 2.0 * hex_area(30.0) + 2.0 * PI * 10.0 * 60.0;
    assert!(rel(b.area(), area) < 1e-12);
    mesh_matches(&b, 0.05, 2.0 * PI * 10.0 * 0.05 * 60.0);
    assert_eq!(b.faces[0].inner.len(), 1);
}

#[test]
fn two_pockets_in_a_plate() {
    let b = pocket_plate();
    b.check().unwrap();
    assert_eq!(b.faces.len(), 6 + 2 + 5);
    let vol = 60.0 * 40.0 * 10.0 - PI * 64.0 * 4.0 - 100.0 * 3.0;
    assert!(rel(b.volume(), vol) < 1e-12);
    let area = 2.0 * 2400.0 + 2.0 * 100.0 * 10.0 + 2.0 * PI * 8.0 * 4.0 + 4.0 * 10.0 * 3.0;
    assert!(rel(b.area(), area) < 1e-12);
    mesh_matches(&b, 0.05, 2.0 * PI * 8.0 * 0.05 * 4.0);
}

fn shaft() -> Body {
    let mut b = prism(&circle(0.0, 0.0, 30.0), &[], 10.0).unwrap();
    let c1 = b.boss(FaceId(0), &circle(0.0, 0.0, 20.0), 15.0).unwrap();
    b.boss(c1, &circle(0.0, 0.0, 10.0), 20.0).unwrap();
    b
}

#[test]
fn stepped_shaft_of_three_steps() {
    let b = shaft();
    b.check().unwrap();
    let vol = PI * (900.0 * 10.0 + 400.0 * 15.0 + 100.0 * 20.0);
    assert!(rel(b.volume(), vol) < 1e-12);
    assert_eq!(z_range(&b), (0.0, 45.0));
    let slack = 2.0 * PI * 0.05 * (30.0 * 10.0 + 20.0 * 15.0 + 10.0 * 20.0);
    mesh_matches(&b, 0.05, slack);
}

#[test]
fn pocket_in_the_top_of_a_boss() {
    let mut b = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    let cap = b.boss(FaceId(0), &circle(30.0, 30.0, 15.0), 20.0).unwrap();
    let floor = b.pocket(cap, &circle(30.0, 30.0, 5.0), 8.0).unwrap();
    b.check().unwrap();
    let vol = 3600.0 * 10.0 + PI * 225.0 * 20.0 - PI * 25.0 * 8.0;
    assert!(rel(b.volume(), vol) < 1e-12);
    assert_eq!(b.face_at([30.0, 30.0, 22.0]), Some(floor));
    // a boss on that floor, standing in the pocket
    b.boss(floor, &square(28.0, 28.0, 4.0), 3.0).unwrap();
    b.check().unwrap();
    assert!(rel(b.volume(), vol + 16.0 * 3.0) < 1e-12);
    assert_closed(&b.mesh(0.1));
}

#[test]
fn boss_on_the_floor_of_a_pocket() {
    let mut b = prism(&rect(60.0, 40.0), &[], 10.0).unwrap();
    let floor = b.pocket(FaceId(0), &circle(30.0, 20.0, 12.0), 4.0).unwrap();
    // the boss grows higher than the plate top, still inside the pocket
    let cap = b.boss(floor, &circle(30.0, 20.0, 4.0), 6.0).unwrap();
    b.check().unwrap();
    let vol = 2400.0 * 10.0 - PI * 144.0 * 4.0 + PI * 16.0 * 6.0;
    assert!(rel(b.volume(), vol) < 1e-12);
    assert_eq!(z_range(&b), (0.0, 12.0));
    assert_eq!(b.face_at([30.0, 20.0, 12.0]), Some(cap));
    assert_closed(&b.mesh(0.05));
}

#[test]
fn boss_on_the_bottom_grows_down() {
    let mut b = prism(&rect(60.0, 40.0), &[], 10.0).unwrap();
    let cap = b.boss(FaceId(1), &circle(30.0, 20.0, 6.0), 7.0).unwrap();
    b.check().unwrap();
    assert_eq!(z_range(&b), (-7.0, 10.0));
    assert!(rel(b.volume(), 24000.0 + PI * 36.0 * 7.0) < 1e-12);
    assert_eq!(b.face_at([30.0, 20.0, -7.0]), Some(cap));
    let cap2 = b.boss(cap, &square(28.0, 18.0, 4.0), 2.0).unwrap();
    assert_eq!(z_range(&b), (-9.0, 10.0));
    assert_eq!(b.face_at([30.0, 20.0, -9.0]), Some(cap2));
    b.check().unwrap();
    assert!(rel(b.volume(), 24000.0 + PI * 36.0 * 7.0 + 32.0) < 1e-12);
    // a pocket sunk upward from the bottom
    let floor = b.pocket(FaceId(1), &circle(10.0, 10.0, 3.0), 5.0).unwrap();
    assert_eq!(b.face_at([10.0, 10.0, 5.0]), Some(floor));
    b.check().unwrap();
    assert!(rel(b.volume(), 24000.0 + PI * 36.0 * 7.0 + 32.0 - PI * 9.0 * 5.0) < 1e-12);
    assert_closed(&b.mesh(0.05));
}

fn l_path() -> Vec<[f64; 2]> {
    vec![[10.0, 10.0], [30.0, 10.0], [30.0, 20.0], [20.0, 20.0], [20.0, 30.0], [10.0, 30.0]]
}

#[test]
fn path_boss_and_path_pocket_both_windings() {
    let mut rev = l_path();
    rev.reverse();
    for (k, pts) in [l_path(), rev].into_iter().enumerate() {
        let l_area = 20.0 * 10.0 + 10.0 * 10.0;
        let mut b = prism(&rect(80.0, 60.0), &[], 10.0).unwrap();
        b.boss(FaceId(0), &Outline::Path(pts.clone()), 5.0).unwrap();
        b.boss(FaceId(0), &square(50.0, 10.0, 12.0), 8.0).unwrap();
        b.check().unwrap();
        assert!(rel(b.volume(), 48000.0 + l_area * 5.0 + 144.0 * 8.0) < 1e-12, "case {}", k);
        assert_eq!(b.faces.len(), 6 + 6 + 1 + 4 + 1);
        let moved: Vec<[f64; 2]> = pts.iter().map(|p| [p[0] + 30.0, p[1] + 20.0]).collect();
        let mut c = prism(&rect(80.0, 60.0), &[], 10.0).unwrap();
        c.pocket(FaceId(1), &Outline::Path(pts.clone()), 4.0).unwrap();
        c.pocket(FaceId(0), &Outline::Path(moved), 6.0).unwrap();
        c.check().unwrap();
        assert!(rel(c.volume(), 48000.0 - l_area * 10.0) < 1e-12, "case {}", k);
        assert_closed(&c.mesh(0.1));
        assert_closed(&b.mesh(0.1));
        assert!(c.step("x").contains("ADVANCED_FACE"));
    }
}

#[test]
fn face_at_cases() {
    let mut b = prism(&rect(100.0, 60.0), &[], 10.0).unwrap();
    b.through_hole([20.0, 30.0], 5.0).unwrap();
    let floor = b.pocket(FaceId(0), &circle(60.0, 30.0, 10.0), 4.0).unwrap();
    assert_eq!(b.face_at([50.0, 10.0, 10.0]), Some(FaceId(0)));
    assert_eq!(b.face_at([50.0, 10.0, 0.0]), Some(FaceId(1)));
    assert_eq!(b.face_at([60.0, 30.0, 6.0]), Some(floor));
    // inside the hole, inside the pocket at the old top, off the plane, outside the outline
    assert_eq!(b.face_at([20.0, 30.0, 10.0]), None);
    assert_eq!(b.face_at([20.0, 30.0, 0.0]), None);
    assert_eq!(b.face_at([60.0, 30.0, 10.0]), None);
    assert_eq!(b.face_at([50.0, 10.0, 5.0]), None);
    assert_eq!(b.face_at([150.0, 10.0, 10.0]), None);
    // a side wall
    assert_eq!(b.face_at([50.0, 0.0, 5.0]), None);
    assert_eq!(b.face_at([100.0, 30.0, 5.0]), None);
    // on a loop counts as inside the face; the rim of the pocket belongs to the top
    assert_eq!(b.face_at([70.0, 30.0, 10.0]), Some(FaceId(0)));
    assert_eq!(b.face_at([0.0, 0.0, 10.0]), Some(FaceId(0)));
    assert_eq!(b.face_at([60.0, 40.0, 6.0]), Some(floor));
    assert_eq!(b.face_at([f64::NAN, 0.0, 0.0]), None);
}

#[test]
fn through_hole_after_features() {
    let mut b = prism(&rect(100.0, 60.0), &[], 10.0).unwrap();
    b.boss(FaceId(0), &circle(30.0, 30.0, 10.0), 5.0).unwrap();
    b.pocket(FaceId(1), &square(60.0, 20.0, 10.0), 4.0).unwrap();
    let before = b.clone();
    // over the boss, in the bottom pocket, across a rim: refused, body unchanged
    for (c, r) in [([30.0, 30.0], 3.0), ([65.0, 25.0], 2.0), ([42.0, 30.0], 3.0), ([60.0, 25.0], 3.0)] {
        assert!(b.through_hole(c, r).is_err());
        assert_eq!(b, before);
    }
    b.through_hole([85.0, 30.0], 5.0).unwrap();
    b.check().unwrap();
    let vol = 60000.0 + PI * 100.0 * 5.0 - 400.0 - PI * 25.0 * 10.0;
    assert!(rel(b.volume(), vol) < 1e-12);
    assert_closed(&b.mesh(0.05));
}
