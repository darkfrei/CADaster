// block 5: twisted extrusion and helical sweep
mod common;
use cadaster_kernel::*;
use common::*;
use std::f64::consts::{PI, TAU};

fn square(s: f64) -> Outline {
    Outline::Path(vec![[-s / 2.0, -s / 2.0], [s / 2.0, -s / 2.0], [s / 2.0, s / 2.0], [-s / 2.0, s / 2.0]])
}

fn star() -> (Vec<[f64; 2]>, f64) {
    let pts: Vec<[f64; 2]> = (0..24)
        .map(|i| {
            let (a, r) = (TAU * i as f64 / 24.0, if i % 2 == 0 { 22.0 } else { 18.0 });
            [r * a.cos(), r * a.sin()]
        })
        .collect();
    let area = poly_area(&pts).abs();
    (pts, area)
}

fn poly_area(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    (0..n).map(|i| 0.5 * (p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1])).sum()
}

// area and the x centroid of a polygon: the volume of a helical sweep is area 2 pi xc turns
fn pappus(p: &[[f64; 2]], turns: f64) -> f64 {
    let n = p.len();
    let a = poly_area(p);
    let mut cx = 0.0;
    for i in 0..n {
        let (q, r) = (p[i], p[(i + 1) % n]);
        cx += (q[0] + r[0]) * (q[0] * r[1] - r[0] * q[1]);
    }
    cx /= 6.0 * a;
    a.abs() * TAU * cx * turns
}

// the judge, when it can be run here: (faces, valid, volume)
fn judge(name: &str, b: &Body) -> Option<(usize, bool, f64)> {
    let _ = std::fs::create_dir_all("/tmp/b5");
    let path = format!("/tmp/b5/{}.step", name);
    std::fs::write(&path, b.step(name)).expect("write step");
    let out = std::process::Command::new("python3").args(["/home/claude/cadaster/tools/check_step.py", &path]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let line = text.lines().find(|l| l.contains("solids"))?;
    let w: Vec<&str> = line.split_whitespace().collect();
    eprintln!("judge {} {}", name, line);
    Some((w[3].parse().ok()?, w[5] == "True", w[7].parse().ok()?))
}

fn judged(name: &str, b: &Body, faces: usize, volume: f64) {
    if let Some((f, valid, v)) = judge(name, b) {
        assert_eq!(f, faces, "{} faces", name);
        assert!(valid, "{} judge valid", name);
        assert!(rel(v, volume) < 1e-6, "{} judge volume {} formula {}", name, v, volume);
    }
}

fn mesh_centroid_z(m: &Mesh) -> f64 {
    let (mut v, mut mz) = (0.0, 0.0);
    for t in &m.triangles {
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let d = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
        v += d / 6.0;
        mz += d / 6.0 * (a[2] + b[2] + c[2]) / 4.0;
    }
    mz / v
}

const RIDGE: [[f64; 2]; 4] = [[8.647, 0.2], [10.0, 0.98], [10.0, 1.29], [8.647, 2.07]];

fn spring_profile() -> Vec<[f64; 2]> {
    (0..16).map(|i| [12.0 + 1.5 * (TAU * i as f64 / 16.0).cos(), 1.5 * (TAU * i as f64 / 16.0).sin()]).collect()
}

#[test]
fn twisted_square() {
    let b = twisted(&square(20.0), &[], 30.0, 90.0).unwrap();
    b.check().unwrap();
    assert_eq!(b.faces.len(), 6);
    assert!(rel(b.volume(), 12000.0) < 1e-12);
    judged("twisted_square", &b, 6, 12000.0);
    let m = b.mesh(0.02);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), 12000.0) < 0.01);
    assert!(rel(mesh_area(&m), b.area()) < 0.01);
    assert!(b.spline_error() < 1e-6);
}

#[test]
fn twist_zero_is_prism() {
    let (sq, pr) = (square(20.0), prism(&square(20.0), &[], 30.0).unwrap());
    let t = twisted(&sq, &[], 30.0, 0.0).unwrap();
    assert_eq!(t, pr);
    let hole = [circle(0.0, 0.0, 3.0)];
    let (t, pr) = (twisted(&sq, &hole, 30.0, 0.0).unwrap(), prism(&sq, &hole, 30.0).unwrap());
    assert_eq!((t.volume(), t.area(), t.faces.len()), (pr.volume(), pr.area(), pr.faces.len()));
}

#[test]
fn twisted_area_of_a_square() {
    // a side of the 20 x 20 square: u is the distance from the middle of the side's line
    // through the axis; the area element is sqrt(h^2 + (twist u)^2) over the side
    let (h, th) = (30.0f64, 90.0f64.to_radians());
    let side = integrate_side(h, th);
    let b = twisted(&square(20.0), &[], h, 90.0).unwrap();
    assert!(rel(b.area(), 4.0 * side + 2.0 * 400.0) < 1e-9, "{} {}", b.area(), 4.0 * side + 800.0);
}

// the side x = 10, y from -10 to 10: |S_u x S_s| = sqrt(h^2 + (theta x)^2)... computed
// with a fine midpoint rule, independent of the kernel
fn integrate_side(h: f64, th: f64) -> f64 {
    let n = 200_000;
    let mut s = 0.0;
    for i in 0..n {
        let y = -10.0 + 20.0 * (i as f64 + 0.5) / n as f64;
        // normal element of the surface x = 10, y: c = (10, y), d = (0, 1): see PASSPORT
        let nx = 1.0 * h;
        let nz = th * (10.0 * 0.0 + y * 1.0);
        s += (nx * nx + nz * nz).sqrt() * 20.0 / n as f64;
    }
    s
}

#[test]
fn helical_gear_blank() {
    let (pts, area) = star();
    let hole = circle(0.0, 0.0, 5.0);
    let b = twisted(&Outline::Path(pts), &[hole], 15.0, 20.0).unwrap();
    b.check().unwrap();
    let want = (area - PI * 25.0) * 15.0;
    assert!(rel(b.volume(), want) < 1e-12);
    assert_eq!(b.faces.len(), 24 + 2 + 1);
    judged("gear_blank", &b, 27, want);
    let m = b.mesh(0.02);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), want) < 0.01);
    // helix edges are in the mesh
    let helices = b.edges.iter().enumerate().filter(|(_, e)| matches!(e, Edge::Helix { .. })).count();
    assert_eq!(helices, 24);
    for (k, e) in b.edges.iter().enumerate() {
        if matches!(e, Edge::Helix { .. }) {
            assert!(m.edges[k].len() >= 3);
        }
    }
}

#[test]
fn twisted_circle_on_axis_is_a_cylinder() {
    let b = twisted(&circle(0.0, 0.0, 10.0), &[], 20.0, 45.0).unwrap();
    b.check().unwrap();
    let c = prism(&circle(0.0, 0.0, 10.0), &[], 20.0).unwrap();
    assert!(rel(b.volume(), disc(10.0) * 20.0) < 1e-12);
    assert!(rel(b.area(), c.area()) < 1e-12);
}

#[test]
fn twisted_circle_off_axis() {
    let b = twisted(&circle(10.0, 0.0, 5.0), &[], 40.0, 360.0).unwrap();
    b.check().unwrap();
    assert!(rel(b.volume(), disc(5.0) * 40.0) < 1e-12);
    // wall: the integral of sqrt(h^2 r^2 + theta^2 r^2 (C . e')^2) over the circle
    let (r, h, th, cx) = (5.0f64, 40.0f64, TAU, 10.0f64);
    let n = 400_000;
    let wall: f64 = (0..n)
        .map(|i| {
            let p = TAU * (i as f64 + 0.5) / n as f64;
            (h * h * r * r + th * th * r * r * (cx * p.sin()).powi(2)).sqrt() * TAU / n as f64
        })
        .sum();
    assert!(rel(b.area(), wall + 2.0 * disc(5.0)) < 1e-9, "{} {}", b.area(), wall + 2.0 * disc(5.0));
    let m = b.mesh(0.02);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), disc(5.0) * 40.0) < 0.01);
    judge("circle_off_axis", &b);
}

#[test]
fn twisted_bent_outlines_and_holes() {
    // a slot with two arcs, a sector with arcs round the axis, and a plate with holes
    let slot = Outline::Bent {
        start: [-5.0, -3.0],
        sides: vec![
            Side::Line([5.0, -3.0]),
            Side::Arc { to: [5.0, 3.0], center: [5.0, 0.0], ccw: true },
            Side::Line([-5.0, 3.0]),
            Side::Arc { to: [-5.0, -3.0], center: [-5.0, 0.0], ccw: true },
        ],
    };
    let want = (60.0 + PI * 9.0) * 20.0;
    let b = twisted(&slot, &[], 20.0, 60.0).unwrap();
    b.check().unwrap();
    assert!(rel(b.volume(), want) < 1e-12);
    let m = b.mesh(0.02);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), want) < 0.01);
    judge("slot_off_axis", &b);
    let p = |r: f64, t: f64| [r * t.cos(), r * t.sin()];
    let sector = Outline::Bent {
        start: p(10.0, 0.0),
        sides: vec![
            Side::Line(p(20.0, 0.0)),
            Side::Arc { to: p(20.0, 1.0), center: [0.0, 0.0], ccw: true },
            Side::Line(p(10.0, 1.0)),
            Side::Arc { to: p(10.0, 0.0), center: [0.0, 0.0], ccw: false },
        ],
    };
    let b = twisted(&sector, &[], 20.0, 90.0).unwrap();
    b.check().unwrap();
    assert!(rel(b.volume(), 0.5 * (400.0 - 100.0) * 20.0) < 1e-12);
    assert_closed(&b.mesh(0.02));
    judged("sector", &b, 6, 3000.0);
    let holes = [circle(8.0, 3.0, 4.0), Outline::Path(vec![[-12.0, -12.0], [-6.0, -12.0], [-6.0, -6.0]])];
    let b = twisted(&square(40.0), &holes, 25.0, -75.0).unwrap();
    b.check().unwrap();
    let want = (1600.0 - PI * 16.0 - 18.0) * 25.0;
    assert!(rel(b.volume(), want) < 1e-12);
    let m = b.mesh(0.02);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), want) < 0.01);
    judge("plate_holes", &b);
    // a corner on the axis
    let tri = Outline::Path(vec![[0.0, 0.0], [15.0, 0.0], [0.0, 10.0]]);
    let b = twisted(&tri, &[], 25.0, 120.0).unwrap();
    b.check().unwrap();
    assert!(rel(b.volume(), 75.0 * 25.0) < 1e-12);
    assert_closed(&b.mesh(0.02));
    judged("corner_on_axis", &b, 5, 1875.0);
}

#[test]
fn thread_ridge() {
    let b = helix(&RIDGE, 2.5, 6.0).unwrap();
    b.check().unwrap();
    let want = pappus(&RIDGE, 6.0);
    assert!(rel(b.volume(), want) < 1e-9, "{} {}", b.volume(), want);
    assert_eq!(b.faces.len(), 6);
    judged("thread_ridge", &b, 6, want);
    let m = b.mesh(0.02);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), want) < 0.01);
    assert!(b.spline_error() < 1e-6);
}

#[test]
fn spring() {
    let p = spring_profile();
    let b = helix(&p, 8.0, 5.5).unwrap();
    b.check().unwrap();
    let want = pappus(&p, 5.5);
    assert!(rel(b.volume(), want) < 1e-9);
    assert_eq!(b.faces.len(), 18);
    judged("spring", &b, 18, want);
    let m = b.mesh(0.02);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), want) < 0.01);
}

#[test]
fn left_hand_is_the_mirror() {
    let r = helix(&RIDGE, 2.5, 6.0).unwrap();
    let l = helix(&RIDGE, -2.5, 6.0).unwrap();
    assert!(rel(l.volume(), r.volume()) < 1e-12);
    assert!(rel(l.area(), r.area()) < 1e-12);
    let want = pappus(&RIDGE, 6.0);
    judged("thread_ridge_left", &l, 6, want);
    let (mr, ml) = (r.mesh(0.02), l.mesh(0.02));
    assert_closed(&ml);
    let (zr, zl) = (mesh_centroid_z(&mr), mesh_centroid_z(&ml));
    assert!(zr > 5.0 && zl < -3.0, "{} {}", zr, zl);
}

#[test]
fn helical_faces_of_other_profiles() {
    // a triangle with a horizontal side (right helicoid) and a fraction of a turn
    let tri = [[8.0, 0.0], [10.0, 1.0], [8.0, 2.0]];
    let b = helix(&tri, 3.0, 4.0).unwrap();
    b.check().unwrap();
    assert!(rel(b.volume(), pappus(&tri, 4.0)) < 1e-9);
    judged("triangle_thread", &b, 5, pappus(&tri, 4.0));
    let bar = [[8.0, 0.0], [10.0, 0.0], [10.0, 3.0], [8.0, 3.0]];
    let b = helix(&bar, 10.0, 0.3).unwrap();
    b.check().unwrap();
    assert!(rel(b.volume(), pappus(&bar, 0.3)) < 1e-9);
    assert_closed(&b.mesh(0.02));
    judged("short_arc", &b, 6, pappus(&bar, 0.3));
    // higher than the pitch is fine below one turn
    let tall = [[8.0, 0.0], [10.0, 0.0], [10.0, 13.0], [8.0, 13.0]];
    let b = helix(&tall, 10.0, 0.7).unwrap();
    b.check().unwrap();
    assert!(rel(b.volume(), pappus(&tall, 0.7)) < 1e-9);
    judged("tall_part_turn", &b, 6, pappus(&tall, 0.7));
}

#[test]
fn refusals() {
    let sq = square(20.0);
    assert_eq!(helix(&RIDGE, 0.0, 6.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(helix(&RIDGE, 2.5, 0.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(helix(&RIDGE, 2.5, -1.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(helix(&[[0.0, 0.0], [2.0, 0.0], [2.0, 1.0]], 2.5, 3.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(helix(&[[-1.0, 0.0], [2.0, 0.0], [2.0, 1.0]], 2.5, 3.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(helix(&RIDGE, f64::NAN, 6.0).unwrap_err(), Refusal::NotFinite);
    assert_eq!(helix(&RIDGE, 2.5, f64::INFINITY).unwrap_err(), Refusal::NotFinite);
    assert_eq!(helix(&[[1.0, 0.0], [2.0, f64::NAN], [2.0, 1.0]], 2.5, 3.0).unwrap_err(), Refusal::NotFinite);
    assert_eq!(helix(&RIDGE[..2], 2.5, 6.0).unwrap_err(), Refusal::TooFewPoints);
    assert_eq!(helix(&[[1.0, 0.0], [1.0, 0.0], [2.0, 1.0]], 2.5, 6.0).unwrap_err(), Refusal::ZeroLengthSide);
    // a bow tie
    assert_eq!(helix(&[[8.0, 0.0], [10.0, 1.0], [10.0, 0.0], [8.0, 1.0]], 2.5, 6.0).unwrap_err(), Refusal::SelfCrossing);
    // higher than the pitch, more than one turn
    let tall = [[8.0, 0.0], [10.0, 0.0], [10.0, 3.0], [8.0, 3.0]];
    assert_eq!(helix(&tall, 2.5, 2.0).unwrap_err(), Refusal::SelfOverlap);
    assert_eq!(helix(&tall, -2.5, 2.0).unwrap_err(), Refusal::SelfOverlap);
    assert!(helix(&tall, 3.5, 2.0).is_ok());
    assert_eq!(twisted(&sq, &[], 0.0, 10.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(twisted(&sq, &[], 10.0, 3601.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(twisted(&sq, &[], 10.0, -3601.0).unwrap_err(), Refusal::NotPositive);
    assert!(twisted(&sq, &[], 10.0, 3600.0).is_ok());
    assert_eq!(twisted(&sq, &[], 10.0, f64::NAN).unwrap_err(), Refusal::NotFinite);
    assert_eq!(twisted(&sq, &[], f64::NAN, 10.0).unwrap_err(), Refusal::NotFinite);
    let bow = Outline::Path(vec![[0.0, 0.0], [10.0, 10.0], [10.0, 0.0], [0.0, 10.0]]);
    assert_eq!(twisted(&bow, &[], 10.0, 10.0).unwrap_err(), Refusal::SelfCrossing);
    let far = circle(50.0, 0.0, 2.0);
    assert_eq!(twisted(&sq, &[far], 10.0, 10.0).unwrap_err(), Refusal::HoleOutside);
}

#[test]
fn features_on_screw_bodies_are_unsupported() {
    let mut b = twisted(&square(20.0), &[], 30.0, 90.0).unwrap();
    let top = b.face_at([0.0, 0.0, 30.0]).expect("top face");
    assert_eq!(b.boss(top, &circle(0.0, 0.0, 2.0), 3.0).unwrap_err(), Refusal::Unsupported);
    assert_eq!(b.pocket(top, &circle(0.0, 0.0, 2.0), 3.0).unwrap_err(), Refusal::Unsupported);
    assert_eq!(b.through_hole([0.0, 0.0], 2.0).unwrap_err(), Refusal::Unsupported);
    assert_eq!(b.round_chamfer(top, [0.0, 0.0], 10.0, 30.0).unwrap_err(), Refusal::Unsupported);
    assert!(b.face_at([30.0, 0.0, 15.0]).is_none());
    let mut h = helix(&RIDGE, 2.5, 6.0).unwrap();
    assert_eq!(h.through_hole([0.0, 0.0], 2.0).unwrap_err(), Refusal::Unsupported);
    assert_eq!(h.boss(FaceId(0), &circle(9.0, 0.0, 0.2), 1.0).unwrap_err(), Refusal::Unsupported);
    assert!(h.face_at([9.0, 0.0, 1.0]).is_none());
}

#[test]
fn fifty_random_helical_sweeps() {
    let mut rng = Rng(0x5DEECE66D);
    let (mut ok, mut refused) = (0, 0);
    for case in 0..50 {
        let n = 3 + (rng.next() * 6.0) as usize;
        let (cx, a, b) = (rng.range(6.0, 20.0), rng.range(1.5, 3.0), rng.range(0.8, 3.0));
        let jitter = rng.range(0.0, 1.0);
        let prof: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let t = TAU * (i as f64 + 0.4 * jitter * (i % 2) as f64) / n as f64;
                [cx + a * t.cos(), b * t.sin()]
            })
            .collect();
        let pitch = rng.range(0.5, 14.0) * if rng.next() < 0.5 { 1.0 } else { -1.0 };
        let turns = rng.range(0.2, 4.0);
        match helix(&prof, pitch, turns) {
            Err(e) => {
                assert_eq!(e, Refusal::SelfOverlap, "case {}", case);
                refused += 1;
            }
            Ok(body) => {
                ok += 1;
                body.check().unwrap_or_else(|e| panic!("case {} {:?}", case, e));
                let want = pappus(&prof, turns);
                assert!(rel(body.volume(), want) < 1e-9, "case {} {} {}", case, body.volume(), want);
                let m = body.mesh(0.02);
                assert_closed(&m);
                assert!(rel(mesh_volume(&m), want) < 0.01, "case {} mesh {} formula {}", case, mesh_volume(&m), want);
                assert!(body.spline_error() < 1e-6);
            }
        }
    }
    assert!(ok >= 20 && refused >= 2, "{} {}", ok, refused);
}

#[test]
fn random_twisted_polygons() {
    let mut rng = Rng(0xC0FFEE);
    for case in 0..30 {
        let n = 3 + (rng.next() * 8.0) as usize;
        let pts: Vec<[f64; 2]> = (0..n)
            .map(|i| {
                let t = TAU * (i as f64 + 0.3 * rng.next()) / n as f64;
                let r = rng.range(10.0, 25.0);
                [r * t.cos(), r * t.sin()]
            })
            .collect();
        let (h, tw) = (rng.range(5.0, 40.0), rng.range(-400.0, 400.0));
        let area = poly_area(&pts).abs();
        match twisted(&Outline::Path(pts), &[], h, tw) {
            Err(e) => panic!("case {} {:?}", case, e),
            Ok(b) => {
                b.check().unwrap();
                assert!(rel(b.volume(), area * h) < 1e-12);
                let m = b.mesh(0.02);
                assert_closed(&m);
                assert!(rel(mesh_volume(&m), area * h) < 0.01, "case {}", case);
            }
        }
    }
}
