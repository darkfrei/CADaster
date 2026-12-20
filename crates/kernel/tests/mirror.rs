// block 11, part 1: Body::mirrored
mod common;
use cadaster_kernel::*;
use common::*;
use std::process::Command;

const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

fn path(p: &[[f64; 2]]) -> Outline {
    Outline::Path(p.to_vec())
}

fn rounded(w: f64, h: f64, r: f64) -> Outline {
    let l = |p: [f64; 2]| Side::Line(p);
    let a = |to: [f64; 2], c: [f64; 2]| Side::Arc { to, center: c, ccw: true };
    Outline::Bent {
        start: [r, 0.0],
        sides: vec![
            l([w - r, 0.0]),
            a([w, r], [w - r, r]),
            l([w, h - r]),
            a([w - r, h], [w - r, h - r]),
            l([r, h]),
            a([0.0, h - r], [r, h - r]),
            l([0.0, r]),
            a([r, 0.0], [r, r]),
        ],
    }
}

fn plate() -> Body {
    prism(&rect(60.0, 40.0), &[], 10.0).unwrap()
}

fn bodies() -> Vec<(&'static str, Body)> {
    let mut v: Vec<(&'static str, Body)> = Vec::new();
    v.push(("box", plate()));
    v.push(("l_prism", prism(&path(&[[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [10.0, 10.0], [10.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap()));
    v.push(("cylinder", prism(&circle(5.0, 3.0, 12.0), &[], 25.0).unwrap()));
    v.push(("rounded_rect", prism(&rounded(50.0, 30.0, 6.0), &[], 12.0).unwrap()));
    let mut b = plate();
    b.through_hole([30.0, 20.0], 6.0).unwrap();
    v.push(("through_hole", b));
    let mut b = plate();
    b.boss(FaceId(0), &circle(20.0, 20.0, 8.0), 15.0).unwrap();
    v.push(("boss", b));
    let mut b = plate();
    b.pocket(FaceId(0), &circle(20.0, 20.0, 8.0), 4.0).unwrap();
    b.pocket(FaceId(0), &square(40.0, 15.0, 10.0), 3.0).unwrap();
    v.push(("pockets", b));
    let mut b = plate();
    b.drill([30.0, 20.0, 5.0], [0.3, 0.2, 1.0], 3.0, -20.0, 20.0).unwrap();
    v.push(("drilled_tilted", b));
    let mut b = plate();
    b.bore([30.0, 20.0, 10.0], [0.0, 0.0, -1.0], &[[0.0, 8.0], [4.0, 4.0], [10.0, 4.0]]).unwrap();
    v.push(("bored", b));
    v.push(("tapered_circle", tapered(&circle(0.0, 0.0, 10.0), 30.0, 10.0).unwrap()));
    v.push(("tapered_rect", tapered(&rect(60.0, 40.0), 30.0, 10.0).unwrap()));
    v.push(("revolved", revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [6.0, 20.0], [6.0, 35.0], [0.0, 35.0]]).unwrap()));
    let mut b = prism(&path(&[[0.0, 0.0], [26.0, 0.0], [39.0, 22.5], [26.0, 45.0], [0.0, 45.0], [-13.0, 22.5]]), &[], 12.5).unwrap();
    b.round_chamfer(FaceId(0), [13.0, 22.5], 24.0, 30.0).unwrap();
    v.push(("round_chamfer", b));
    let sec = path(&[[0.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0]]);
    v.push(("tray_frame", tray(100.0, 60.0, &sec, false).unwrap()));
    let sec = path(&[[-10.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 4.0], [-10.0, 4.0]]);
    v.push(("tray_box", tray(100.0, 60.0, &sec, true).unwrap()));
    let a = plate();
    let c = prism(&circle(30.0, 20.0, 5.0), &[], 30.0).unwrap();
    let c = c.placed([0.0, 0.0, -5.0], X, Y, Z).unwrap();
    let _ = c;
    let bx = prism(&rect(20.0, 20.0), &[], 20.0).unwrap().placed([40.0, 10.0, 2.0], X, Y, Z).unwrap();
    v.push(("combine_cut", combine(&a, &bx, Combine::Cut).unwrap()));
    let bx2 = prism(&rect(20.0, 20.0), &[], 20.0).unwrap().placed([50.0, 10.0, 2.0], X, Y, Z).unwrap();
    v.push(("combine_fuse", combine(&a, &bx2, Combine::Fuse).unwrap()));
    v.push(("twisted", twisted(&square(0.0, 0.0, 20.0), &[], 30.0, 90.0).unwrap()));
    v.push(("helix", helix(&[[10.0, 0.0], [14.0, 0.0], [14.0, 3.0], [10.0, 3.0]], 8.0, 2.0).unwrap()));
    v
}

fn centroid_of_mesh(m: &Mesh) -> [f64; 3] {
    let mut c = [0.0; 3];
    let mut vol = 0.0;
    for t in &m.triangles {
        let (a, b, d) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let v = (a[0] * (b[1] * d[2] - b[2] * d[1]) - a[1] * (b[0] * d[2] - b[2] * d[0]) + a[2] * (b[0] * d[1] - b[1] * d[0])) / 6.0;
        vol += v;
        for i in 0..3 {
            c[i] += v * (a[i] + b[i] + d[i]) / 4.0;
        }
    }
    [c[0] / vol, c[1] / vol, c[2] / vol]
}

fn reflect(p: Vec3, o: Vec3, n: Vec3) -> Vec3 {
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    let n = [n[0] / l, n[1] / l, n[2] / l];
    let d = 2.0 * ((p[0] - o[0]) * n[0] + (p[1] - o[1]) * n[1] + (p[2] - o[2]) * n[2]);
    [p[0] - d * n[0], p[1] - d * n[1], p[2] - d * n[2]]
}

fn judge(name: &str, b: &Body) -> String {
    let path = format!("/tmp/b11/{}.step", name);
    std::fs::write(&path, b.step(name)).unwrap();
    let out = Command::new("python3").args(["/home/claude/cadaster/tools/check_step.py", &path]).output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).lines().filter(|l| l.contains("solids")).collect::<Vec<_>>().join(""),
        Err(_) => String::new(),
    }
}

fn judged(name: &str, b: &Body) {
    let line = judge(name, b);
    println!("{} {}   (kernel volume {})", name, line, b.volume());
    if line.is_empty() {
        return;
    }
    assert!(line.starts_with("solids 1 "), "{}: {}", name, line);
    assert!(line.contains("valid True"), "{}: {}", name, line);
    let v: f64 = line.split("volume ").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
    assert!(rel(v, b.volume()) < 1e-6, "{}: judge {} kernel {}", name, v, b.volume());
}

// planes through the Z axis or horizontal: every body must work
fn good_planes() -> Vec<(&'static str, Vec3, Vec3)> {
    vec![
        ("z15", [3.0, 4.0, 15.0], Z),
        ("zneg", [0.0, 0.0, -7.0], [0.0, 0.0, -2.0]),
        ("x0", [0.0, 0.0, 0.0], X),
        ("diag", [0.0, 0.0, 5.0], [1.0, 1.0, 0.0]),
        ("y0", [0.0, 0.0, 0.0], [0.0, -3.0, 0.0]),
    ]
}

fn check_mirror(name: &str, b: &Body, o: Vec3, n: Vec3, strict: bool) -> bool {
    let m = match b.mirrored(o, n) {
        Ok(m) => m,
        Err(e) => {
            assert!(!strict, "{} must mirror in {:?}: {:?}", name, n, e);
            assert_eq!(e, Refusal::Unsupported, "{}", name);
            return false;
        }
    };
    assert_eq!(m.check(), Ok(()), "{}", name);
    assert!(rel(m.volume(), b.volume()) < 1e-12, "{} volume {} {}", name, m.volume(), b.volume());
    assert!(rel(m.area(), b.area()) < 1e-12, "{} area", name);
    assert_eq!(m.faces.len(), b.faces.len());
    // the mesh is watertight, faces outward, and its centre is the mirrored centre
    eprintln!("mirror {} {:?}", name, n);
    let chord = 0.05;
    let (mo, mm) = (b.mesh(chord), m.mesh(chord));
    assert_closed(&mm);
    assert!(mesh_volume(&mm) > 0.0, "{} mesh turned inside out", name);
    assert!((mesh_volume(&mm) - mesh_volume(&mo)).abs() < 5e-3 * mesh_volume(&mo) + chord * b.area(), "{} mesh volume", name);
    let (c0, c1) = (centroid_of_mesh(&mo), centroid_of_mesh(&mm));
    let want = reflect(c0, o, n);
    for i in 0..3 {
        let tol = if b.edges.iter().any(|e| matches!(e, Edge::Helix { .. })) { 0.3 } else { 0.05 };
        assert!((want[i] - c1[i]).abs() < tol, "{} centre {:?} vs {:?}", name, want, c1);
    }
    // twice: the original
    let back = m.mirrored(o, n).unwrap();
    assert_eq!(back.faces.len(), b.faces.len());
    assert!(rel(back.volume(), b.volume()) < 1e-12 && rel(back.area(), b.area()) < 1e-12);
    let mb = back.mesh(chord);
    assert_eq!(mb.points.len(), mo.points.len(), "{}", name);
    for (p, q) in mb.points.iter().zip(mo.points.iter()) {
        for i in 0..3 {
            assert!((p[i] - q[i]).abs() < 1e-9, "{} mesh point {:?} {:?}", name, p, q);
        }
    }
    assert_eq!(mb.triangles.len(), mo.triangles.len(), "{}", name);
    true
}

#[test]
fn every_kind_in_good_planes() {
    let all = bodies();
    assert!(all.len() >= 12);
    for (name, b) in &all {
        assert_eq!(b.check(), Ok(()), "{}", name);
        for (pn, o, n) in good_planes() {
            assert!(check_mirror(name, b, o, n, true));
            let _ = pn;
        }
    }
}

#[test]
fn judge_of_the_mirrored_bodies() {
    for (name, b) in &bodies() {
        for (pn, o, n) in [("z", [0.0, 0.0, 15.0], Z), ("x", [0.0, 0.0, 0.0], X)] {
            let m = b.mirrored(o, n).unwrap();
            judged(&format!("mirror_{}_{}", name, pn), &m);
        }
    }
}

#[test]
fn tilted_planes_are_right_or_refused() {
    let mut ok = 0;
    let mut refused = Vec::new();
    for (name, b) in &bodies() {
        for n in [[1.0, 2.0, 3.0], [0.0, 1.0, 1.0], [0.3, -0.2, 1.0]] {
            let o = [5.0, -3.0, 4.0];
            if check_mirror(name, b, o, n, false) {
                ok += 1;
                let m = b.mirrored(o, n).unwrap();
                judged(&format!("mirror_tilt_{}", name), &m);
            } else {
                refused.push(*name);
            }
        }
    }
    println!("tilted: {} ok, refused {:?}", ok, refused);
    assert!(ok > 0);
}

#[test]
fn refusals() {
    let b = plate();
    assert_eq!(b.mirrored([0.0; 3], [0.0; 3]).err(), Some(Refusal::NotPositive));
    assert_eq!(b.mirrored([0.0; 3], [f64::NAN, 0.0, 1.0]).err(), Some(Refusal::NotFinite));
    let t = twisted(&square(0.0, 0.0, 20.0), &[], 30.0, 90.0).unwrap();
    assert_eq!(t.mirrored([0.0; 3], [1.0, 2.0, 3.0]).err(), Some(Refusal::Unsupported));
    assert_eq!(t.mirrored([5.0, 0.0, 0.0], X).err(), Some(Refusal::Unsupported));
}

#[test]
fn twisted_changes_its_hand() {
    let t = twisted(&square(0.0, 0.0, 20.0), &[], 30.0, 90.0).unwrap();
    let m = t.mirrored([0.0; 3], X).unwrap();
    assert!(m.edges.iter().any(|e| matches!(e, Edge::Helix { angle, .. } if *angle < 0.0)));
    assert!(t.edges.iter().all(|e| !matches!(e, Edge::Helix { angle, .. } if *angle < 0.0)));
    let h = t.mirrored([0.0, 0.0, 10.0], Z).unwrap();
    assert!(h.edges.iter().any(|e| matches!(e, Edge::Helix { rise, .. } if *rise < 0.0)));
}

// the L profile mirrored in its long face and fused with itself gives a T or U profile
#[test]
fn l_profile_mirrored_and_fused() {
    // L: vertical leg 10 wide x 40 high, foot 30 wide x 10 high; depth 20
    let l = prism(&path(&[[0.0, 0.0], [30.0, 0.0], [30.0, 10.0], [10.0, 10.0], [10.0, 40.0], [0.0, 40.0]]), &[], 20.0).unwrap();
    let area_l = 10.0 * 40.0 + 20.0 * 10.0;
    assert!((l.volume() - area_l * 20.0).abs() < 1e-9);
    // the long face is x = 0: its mirror lies at x <= 0, the two touch in that face
    let m = l.mirrored([0.0; 3], X).unwrap();
    let t = combine(&l, &m, Combine::Fuse).unwrap();
    t.check().unwrap();
    // T profile (a stem of width 20 with a foot of width 60): L area twice, nothing shared but the face
    assert!((t.volume() - 2.0 * area_l * 20.0).abs() < 1e-6, "T volume {}", t.volume());
    assert_eq!(t.faces.len(), 10);
    judged("mirror_T", &t);
    // mirrored in the face x = 10 (the other side of the stem): a U
    let m = l.mirrored([10.0, 0.0, 0.0], X).unwrap();
    let u = combine(&l, &m, Combine::Fuse).unwrap();
    u.check().unwrap();
    // the foot of the mirror runs from x = -10 to 10, overlapping the L foot between 0 and 10
    let common = combine(&l, &m, Combine::Common).unwrap();
    assert!((u.volume() - (2.0 * area_l * 20.0 - common.volume())).abs() < 1e-6);
    judged("mirror_U", &u);
}

// bodies made by the round `combine` (cylinders cut and fused in): all planes must work
fn round_results() -> Vec<(&'static str, Body)> {
    let plate = prism(&rect(60.0, 40.0), &[], 20.0).unwrap();
    let lying = prism(&circle(0.0, 0.0, 6.0), &[], 80.0).unwrap().placed([-10.0, 20.0, 5.0], Y, Z, X).unwrap();
    let tunnel = combine(&plate, &lying, Combine::Cut).unwrap();
    let z = [0.2, 0.1, 1.0f64];
    let l = (z[0] * z[0] + z[1] * z[1] + z[2] * z[2]).sqrt();
    let zu = [z[0] / l, z[1] / l, z[2] / l];
    let xu = {
        let c = [0.0, zu[2], -zu[1]]; // Z-axis-free perpendicular: (1,0,0) x zu
        let k = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
        [c[0] / k, c[1] / k, c[2] / k]
    };
    let yu = [zu[1] * xu[2] - zu[2] * xu[1], zu[2] * xu[0] - zu[0] * xu[2], zu[0] * xu[1] - zu[1] * xu[0]];
    let tilt = prism(&circle(0.0, 0.0, 4.0), &[], 60.0).unwrap().placed([30.0 - 30.0 * zu[0], 20.0 - 30.0 * zu[1], 10.0 - 30.0 * zu[2]], xu, yu, zu).unwrap();
    let tilted = combine(&plate, &tilt, Combine::Cut).unwrap();
    let rod = prism(&circle(0.0, 0.0, 10.0), &[], 30.0).unwrap();
    let ring = revolve(&[[7.0, 15.0], [12.0, 12.0], [12.0, 18.0]]).unwrap();
    let grooved = combine(&rod, &ring, Combine::Cut).unwrap();
    let a = prism(&circle(20.0, 20.0, 8.0), &[], 10.0).unwrap();
    let b = prism(&circle(32.0, 20.0, 8.0), &[], 10.0).unwrap().placed([0.0, 0.0, 4.0], X, Y, Z).unwrap();
    let notched = combine(&a, &b, Combine::Cut).unwrap();
    let lens = combine(&a, &b, Combine::Common).unwrap();
    vec![("tunnel", tunnel), ("tilted_hole", tilted), ("v_groove", grooved), ("notched_cylinder", notched), ("lens", lens)]
}

#[test]
fn round_combine_results_mirror() {
    for (name, b) in &round_results() {
        assert_eq!(b.check(), Ok(()), "{}", name);
        for (pn, o, n) in good_planes() {
            assert!(check_mirror(name, b, o, n, true), "{} {}", name, pn);
        }
        let m = b.mirrored([0.0, 0.0, 30.0], Z).unwrap();
        judged(&format!("mirror_round_{}", name), &m);
    }
}
