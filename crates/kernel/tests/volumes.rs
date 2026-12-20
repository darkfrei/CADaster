mod common;
use cadaster_kernel::{prism, Outline};
use common::*;

const EPS: f64 = 1e-12;

#[test]
fn box_volume_area_counts() {
    let b = prism(&rect(30.0, 20.0), &[], 7.0).unwrap();
    assert!(rel(b.volume(), 30.0 * 20.0 * 7.0) < EPS);
    assert!(rel(b.area(), 2.0 * (600.0 + 30.0 * 7.0 + 20.0 * 7.0)) < EPS);
    assert_eq!(counts(&b), (8, 12, 6));
    b.check().unwrap();
}

#[test]
fn clockwise_path_gives_the_same_body() {
    let cw = Outline::Path(vec![[0.0, 0.0], [0.0, 20.0], [30.0, 20.0], [30.0, 0.0]]);
    let b = prism(&cw, &[], 7.0).unwrap();
    assert!(rel(b.volume(), 4200.0) < EPS);
    b.check().unwrap();
}

#[test]
fn cylinder_volume_area_counts() {
    let b = prism(&circle(5.0, -3.0, 12.5), &[], 9.0).unwrap();
    assert!(rel(b.volume(), disc(12.5) * 9.0) < EPS);
    assert!(rel(b.area(), 2.0 * disc(12.5) + 2.0 * std::f64::consts::PI * 12.5 * 9.0) < EPS);
    assert_eq!(b.faces.len(), 3);
    assert_eq!(b.edges.len(), 2);
    assert_eq!(b.vertices.len(), 2);
    b.check().unwrap();
}

#[test]
fn plate_with_holes() {
    let holes = vec![circle(20.0, 20.0, 5.0), circle(60.0, 40.0, 7.5), square(80.0, 10.0, 6.0)];
    let b = prism(&rect(100.0, 60.0), &holes, 4.0).unwrap();
    let area = 6000.0 - disc(5.0) - disc(7.5) - 36.0;
    assert!(rel(b.volume(), area * 4.0) < EPS);
    let wall = 2.0 * std::f64::consts::PI * (5.0 + 7.5) * 4.0 + 24.0 * 4.0 + 320.0 * 4.0;
    assert!(rel(b.area(), 2.0 * area + wall) < EPS);
    // 4 + 2 faces, 2 circle walls, 4 square walls
    assert_eq!(b.faces.len(), 4 + 2 + 2 + 4);
    b.check().unwrap();
}

#[test]
fn l_shape_with_holes() {
    let path = vec![[0.0, 0.0], [60.0, 0.0], [60.0, 20.0], [40.0, 20.0], [40.0, 40.0], [0.0, 40.0]];
    let holes = [circle(20.0, 30.0, 4.0), square(44.0, 6.0, 6.0)];
    let b = prism(&Outline::Path(path), &holes, 10.0).unwrap();
    assert!(rel(b.volume(), (2000.0 - disc(4.0) - 36.0) * 10.0) < EPS);
    assert_eq!(b.faces.len(), 6 + 2 + 1 + 4);
    b.check().unwrap();
}

#[test]
fn euler_check_counts() {
    let holes: Vec<Outline> = (0..5).map(|i| circle(10.0 + 10.0 * i as f64, 10.0, 3.0)).collect();
    let b = prism(&rect(80.0, 20.0), &holes, 3.0).unwrap();
    assert_eq!(counts(&b), (8 + 10, 12 + 10, 6 + 5));
    b.check().unwrap();
}

#[test]
fn hole_after_hole_after_hole_keeps_ids() {
    let mut b = prism(&rect(100.0, 50.0), &[], 5.0).unwrap();
    let before = b.clone();
    let f1 = b.through_hole([20.0, 25.0], 5.0).unwrap();
    let after1 = b.clone();
    let f2 = b.through_hole([50.0, 25.0], 6.0).unwrap();
    let after2 = b.clone();
    let f3 = b.through_hole([80.0, 25.0], 7.0).unwrap();
    assert_eq!((f1.0, f2.0, f3.0), (6, 7, 8));
    // side faces and all earlier hole faces are identical, ids of old things never move
    for (old, new) in [(&before, &after1), (&after1, &after2), (&after2, &b)] {
        assert_eq!(old.vertices[..], new.vertices[..old.vertices.len()]);
        assert_eq!(old.edges[..], new.edges[..old.edges.len()]);
        for k in 2..old.faces.len() {
            assert_eq!(old.faces[k], new.faces[k]);
        }
    }
    let area = 5000.0 - disc(5.0) - disc(6.0) - disc(7.0);
    assert!(rel(b.volume(), area * 5.0) < EPS);
    b.check().unwrap();
}
