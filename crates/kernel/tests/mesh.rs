mod common;
use cadaster_kernel::{prism, Outline};
use common::*;

fn check_mesh(o: &Outline, holes: &[Outline], height: f64, chord: f64) {
    let b = prism(o, holes, height).unwrap();
    let m = b.mesh(chord);
    assert_closed(&m);
    // circles are inscribed: each loses less than 2 pi r chord of area
    let mut slack = 0.0;
    for c in std::iter::once(o).chain(holes.iter()) {
        if let Outline::Circle { radius, .. } = c {
            slack += 2.0 * std::f64::consts::PI * radius * chord * height;
        }
    }
    let (mv, v) = (mesh_volume(&m), b.volume());
    assert!((mv - v).abs() <= slack + 1e-9 * v, "volume {} vs {} slack {}", mv, v, slack);
    assert!(mesh_area(&m) > 0.0);
    assert_eq!(m.edges.len(), b.edges.len());
    assert!(m.triangles.iter().all(|t| t.iter().all(|&i| (i as usize) < m.points.len())));
}

#[test]
fn plate_with_circle_hole() {
    check_mesh(&rect(50.0, 30.0), &[circle(25.0, 15.0, 8.0)], 4.0, 0.05);
}

#[test]
fn plate_with_path_hole() {
    let tri = Outline::Path(vec![[10.0, 10.0], [20.0, 12.0], [14.0, 22.0]]);
    check_mesh(&rect(50.0, 30.0), &[tri], 4.0, 0.05);
}

#[test]
fn l_shape_with_both_kinds_of_holes() {
    let path = vec![[0.0, 0.0], [60.0, 0.0], [60.0, 20.0], [40.0, 20.0], [40.0, 40.0], [0.0, 40.0]];
    check_mesh(&Outline::Path(path), &[circle(20.0, 30.0, 4.0), square(44.0, 6.0, 6.0)], 10.0, 0.05);
}

#[test]
fn round_plate_and_round_holes() {
    check_mesh(&circle(0.0, 0.0, 40.0), &[circle(10.0, 0.0, 5.0), circle(-15.0, 10.0, 7.0)], 6.0, 0.02);
}

#[test]
fn concave_outline_with_a_spiky_hole() {
    let star: Vec<[f64; 2]> = (0..12)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / 12.0;
            let r = if i % 2 == 0 { 40.0 } else { 18.0 };
            [r * a.cos(), r * a.sin()]
        })
        .collect();
    let notch = Outline::Path(vec![[-5.0, -3.0], [6.0, -2.0], [1.0, 2.0], [7.0, 6.0], [-4.0, 5.0]]);
    check_mesh(&Outline::Path(star), &[notch, circle(20.0, 0.0, 3.0)], 2.0, 0.05);
}

#[test]
fn big_grid_of_holes_is_closed() {
    let mut holes = Vec::new();
    for j in 0..20 {
        for i in 0..20 {
            holes.push(circle(10.0 + 10.0 * i as f64, 5.0 + 10.0 * j as f64, 3.0));
        }
    }
    check_mesh(&rect(240.0, 200.0), &holes, 10.0, 0.05);
}

#[test]
fn mesh_edges_follow_the_edges() {
    let b = prism(&rect(10.0, 10.0), &[circle(5.0, 5.0, 2.0)], 1.0).unwrap();
    let m = b.mesh(0.05);
    assert_eq!(m.edges.len(), b.edges.len());
    for poly in &m.edges {
        assert!(poly.len() >= 2);
    }
    // circle edges are closed polylines
    let last = m.edges.last().unwrap();
    assert_eq!(last.first(), last.last());
    assert!(last.len() > 8);
}

#[test]
fn random_star_plates_with_polygon_holes() {
    let mut rng = Rng(777);
    for _ in 0..60 {
        let n = 5 + (rng.next() * 30.0) as usize;
        let star: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / n as f64;
                let r = rng.range(30.0, 60.0);
                [r * a.cos(), r * a.sin()]
            })
            .collect();
        // small squares on a ring of radius 15 stay inside every star
        let holes: Vec<Outline> = (0..5)
            .map(|k| {
                let a = std::f64::consts::TAU * k as f64 / 5.0 + rng.range(0.0, 0.3);
                square(15.0 * a.cos(), 15.0 * a.sin(), rng.range(1.0, 5.0))
            })
            .collect();
        let b = prism(&Outline::Path(star), &holes, 3.0).unwrap();
        let m = b.mesh(0.05);
        assert_closed(&m);
        assert!(rel(mesh_area(&m), b.area()) < 1e-9);
        assert!(rel(mesh_volume(&m), b.volume()) < 1e-9);
    }
}
