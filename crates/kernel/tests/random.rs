mod common;
use cadaster_kernel::{prism, Outline};
use common::*;

fn plate(rng: &mut Rng) -> (f64, f64, f64, Vec<(f64, f64, f64)>) {
    let (w, h, t) = (rng.range(40.0, 200.0), rng.range(40.0, 160.0), rng.range(1.0, 20.0));
    let target = 1 + (rng.next() * 25.0) as usize;
    let mut holes: Vec<(f64, f64, f64)> = Vec::new();
    for _ in 0..target * 6 {
        if holes.len() >= target {
            break;
        }
        let r = rng.range(0.5, 8.0);
        let (x, y) = (rng.range(r + 1.0, w - r - 1.0), rng.range(r + 1.0, h - r - 1.0));
        let free = holes.iter().all(|&(a, b, s)| ((a - x).powi(2) + (b - y).powi(2)).sqrt() > r + s + 0.5);
        if free {
            holes.push((x, y, r));
        }
    }
    (w, h, t, holes)
}

#[test]
fn two_hundred_random_plates() {
    let mut rng = Rng(0x9E3779B97F4A7C15);
    for case in 0..200 {
        let (w, h, t, holes) = plate(&mut rng);
        let all: Vec<Outline> = holes.iter().map(|&(x, y, r)| circle(x, y, r)).collect();
        let direct = prism(&rect(w, h), &all, t).unwrap();
        // a random share of the holes comes from the prism call, the rest from through_hole
        let split = (rng.next() * (holes.len() + 1) as f64) as usize;
        let mut grown = prism(&rect(w, h), &all[..split], t).unwrap();
        for hl in &holes[split..] {
            grown.through_hole([hl.0, hl.1], hl.2).unwrap_or_else(|e| panic!("case {} {:?}", case, e));
        }
        grown.check().unwrap();
        direct.check().unwrap();
        let exact = (w * h - holes.iter().map(|&(_, _, r)| disc(r)).sum::<f64>()) * t;
        assert!(rel(direct.volume(), exact) < 1e-12, "case {}", case);
        assert!(rel(grown.volume(), direct.volume()) < 1e-12, "case {}", case);
        assert!(rel(grown.area(), direct.area()) < 1e-12, "case {}", case);
        assert_eq!(grown.faces.len(), direct.faces.len());
        assert_eq!(counts(&grown), counts(&direct));
    }
}

#[test]
fn random_meshes_are_closed() {
    let mut rng = Rng(12345);
    for _ in 0..20 {
        let (w, h, t, holes) = plate(&mut rng);
        let all: Vec<Outline> = holes.iter().map(|&(x, y, r)| circle(x, y, r)).collect();
        let b = prism(&rect(w, h), &all, t).unwrap();
        assert_closed(&b.mesh(0.1));
    }
}

#[test]
fn step_text_is_stable_and_numbers_have_dots() {
    let b = prism(&rect(30.0, 20.0), &[circle(15.0, 10.0, 2.5)], 7.0).unwrap();
    let s = b.step("part");
    assert!(s.starts_with("ISO-10303-21;"));
    assert!(s.contains("AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }"));
    assert_eq!(s.matches("MANIFOLD_SOLID_BREP").count(), 1);
    assert_eq!(s.matches("ADVANCED_FACE").count(), b.faces.len());
    assert!(s.contains("CARTESIAN_POINT('',(30.,0.,0.))") || s.contains("CARTESIAN_POINT('',(30.0,0.0,0.0))"));
    assert_eq!(s, b.step("part"));
}
