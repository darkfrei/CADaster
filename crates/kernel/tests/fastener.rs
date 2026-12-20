use cadaster_kernel::{nut_mesh, screw_mesh, Head, Mesh, NutSpec, Refusal, ScrewSpec, ThreadForm};
use std::collections::HashMap;
use std::f64::consts::PI;

// ------------------------------------------------------------------ helpers

fn metric(major: f64, pitch: f64) -> ThreadForm {
    ThreadForm { major, pitch, angle_deg: 60.0, crest_flat: pitch / 8.0, root_flat: pitch / 4.0, left_hand: false }
}

fn rod(t: ThreadForm, len: f64, clearance: f64) -> ScrewSpec {
    ScrewSpec { thread: t, length: len, threaded: len, tip_chamfer: 0.0, head: Head::None, clearance }
}

fn depth(t: &ThreadForm) -> f64 {
    (t.pitch - t.crest_flat - t.root_flat) / (2.0 * (t.angle_deg.to_radians() / 2.0).tan())
}

fn volume(m: &Mesh) -> f64 {
    m.triangles
        .iter()
        .map(|t| {
            let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
            let n = [(b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]), (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]), (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])];
            (a[0] * n[0] + a[1] * n[1] + a[2] * n[2]) / 6.0
        })
        .sum()
}

// every edge of every triangle shared by exactly two triangles in opposite directions, no
// empty triangle, no point twice (1e-9), no unused point, face_of one number per triangle
fn assert_watertight(m: &Mesh) {
    assert_eq!(m.face_of.len(), m.triangles.len());
    let mut dir: HashMap<(u32, u32), u32> = HashMap::new();
    for t in &m.triangles {
        for k in 0..3 {
            assert!((t[k] as usize) < m.points.len());
            *dir.entry((t[k], t[(k + 1) % 3])).or_insert(0) += 1;
        }
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let n = [(b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]), (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]), (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])];
        assert!(n[0] * n[0] + n[1] * n[1] + n[2] * n[2] > 0.0, "empty triangle");
    }
    for (&(a, b), &c) in &dir {
        assert_eq!(c, 1, "edge {}-{} used {} times in one direction", a, b, c);
        assert_eq!(dir.get(&(b, a)), Some(&1), "edge {}-{} has no partner", a, b);
    }
    let mut used = vec![false; m.points.len()];
    for t in &m.triangles {
        for &i in t {
            used[i as usize] = true;
        }
    }
    assert!(used.iter().all(|&u| u), "unused point");
    // duplicate points: hash on a grid of 1e-6 and compare the neighbours
    let mut grid: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
    for (i, p) in m.points.iter().enumerate() {
        let key = (p[0] / 1e-6).floor() as i64;
        let (ky, kz) = ((p[1] / 1e-6).floor() as i64, (p[2] / 1e-6).floor() as i64);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(v) = grid.get(&(key + dx, ky + dy, kz + dz)) {
                        for &j in v {
                            let q = m.points[j];
                            let far = (p[0] - q[0]).abs() > 1e-9 || (p[1] - q[1]).abs() > 1e-9 || (p[2] - q[2]).abs() > 1e-9;
                            assert!(far, "points {} and {} are one place", i, j);
                        }
                    }
                }
            }
        }
        grid.entry((key, ky, kz)).or_default().push(i);
    }
    assert!(volume(m) > 0.0);
}

fn radii(m: &Mesh) -> (f64, f64) {
    let mut lo = f64::MAX;
    let mut hi: f64 = 0.0;
    for p in &m.points {
        let r = p[0].hypot(p[1]);
        if r > 1e-6 {
            lo = lo.min(r);
            hi = hi.max(r);
        }
    }
    (lo, hi)
}

fn zrange(m: &Mesh) -> (f64, f64) {
    let lo = m.points.iter().map(|p| p[2]).fold(f64::MAX, f64::min);
    let hi = m.points.iter().map(|p| p[2]).fold(f64::MIN, f64::max);
    (lo, hi)
}

// mean over one pitch of the squared radius of the tooth profile (crest radius rc, depth h)
fn mean_r2(t: &ThreadForm, rc: f64) -> f64 {
    let h = depth(t);
    let w = (t.pitch - t.crest_flat - t.root_flat) / 2.0;
    let rr = rc - h;
    let flank = w * (rc * rc + rc * rr + rr * rr) / 3.0;
    (t.crest_flat * rc * rc + t.root_flat * rr * rr + 2.0 * flank) / t.pitch
}

// radius of the tooth profile at phase u in [0, pitch) counted from the start of the crest flat
fn tooth_r(t: &ThreadForm, rc: f64, u: f64) -> f64 {
    let h = depth(t);
    let w = (t.pitch - t.crest_flat - t.root_flat) / 2.0;
    let rr = rc - h;
    if u < t.crest_flat {
        rc
    } else if u < t.crest_flat + w {
        rc - (u - t.crest_flat) / w * h
    } else if u < t.crest_flat + w + t.root_flat {
        rr
    } else {
        rr + (u - t.crest_flat - w - t.root_flat) / w * h
    }
}

// expected volume of a rod of this length that is "threaded = length": the run-out (root rises
// linearly over one pitch) takes the first pitch of the thread, which starts one pitch above z = 0
fn rod_volume(t: &ThreadForm, rc: f64, len: f64) -> f64 {
    let (p, h) = (t.pitch, depth(t));
    let (ns, nz) = (4000, 400);
    let mut ramp_part = 0.0;
    for k in 0..nz {
        let u = rc - h * (1.0 - (k as f64 + 0.5) / nz as f64);
        let mut g = 0.0;
        for i in 0..ns {
            let r = tooth_r(t, rc, p * (i as f64 + 0.5) / ns as f64).max(u);
            g += r * r;
        }
        ramp_part += g / ns as f64 * p / nz as f64;
    }
    PI * (p * rc * rc + ramp_part + (len - 2.0 * p) * mean_r2(t, rc))
}

// ray parity: is the point inside the closed mesh
fn inside(m: &Mesh, p: [f64; 3]) -> bool {
    let d = [0.3719_f64, 0.5613, 0.7389];
    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let d = [d[0] / l, d[1] / l, d[2] / l];
    let mut hits = 0;
    for t in &m.triangles {
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let sub = |u: [f64; 3], v: [f64; 3]| [u[0] - v[0], u[1] - v[1], u[2] - v[2]];
        let cross = |u: [f64; 3], v: [f64; 3]| [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let dot = |u: [f64; 3], v: [f64; 3]| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
        let (e1, e2) = (sub(b, a), sub(c, a));
        let pv = cross(d, e2);
        let det = dot(e1, pv);
        if det.abs() < 1e-14 {
            continue;
        }
        let tv = sub(p, a);
        let u = dot(tv, pv) / det;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let q = cross(tv, e1);
        let v = dot(d, q) / det;
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        if dot(e2, q) / det > 0.0 {
            hits += 1;
        }
    }
    hits % 2 == 1
}

fn write_stl(path: &str, m: &Mesh) {
    let mut out: Vec<u8> = vec![0; 80];
    out.extend((m.triangles.len() as u32).to_le_bytes());
    for t in &m.triangles {
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let n = [(b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]), (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]), (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        for v in [n[0] / l, n[1] / l, n[2] / l] {
            out.extend((v as f32).to_le_bytes());
        }
        for p in [a, b, c] {
            for v in p {
                out.extend((v as f32).to_le_bytes());
            }
        }
        out.extend([0u8, 0]);
    }
    std::fs::create_dir_all("/tmp/b8").unwrap();
    std::fs::write(path, out).unwrap();
}

fn hex_screw(clearance: f64) -> ScrewSpec {
    ScrewSpec { thread: metric(8.0, 1.25), length: 30.0, threaded: 22.0, tip_chamfer: 1.0, head: Head::Hex { across: 13.0, height: 5.3, chamfer_deg: 30.0 }, clearance }
}

fn nut8(clearance: f64) -> NutSpec {
    NutSpec { thread: metric(8.0, 1.25), across: 13.0, height: 6.8, chamfer_deg: 30.0, clearance }
}

fn hex_area(across: f64) -> f64 {
    3.0_f64.sqrt() / 2.0 * across * across
}

// ------------------------------------------------------------------ tests

#[test]
fn threaded_rod_volume() {
    for angle in [60.0, 90.0] {
        let mut t = metric(10.0, 1.5);
        t.angle_deg = angle;
        let m = screw_mesh(&rod(t, 20.0, 0.0), 0.01).unwrap();
        assert_watertight(&m);
        let want = rod_volume(&t, 5.0, 20.0);
        let got = volume(&m);
        assert!((got - want).abs() / want < 0.005, "angle {} volume {} want {}", angle, got, want);
        assert!(got < want, "an inscribed mesh is smaller");
        assert!((zrange(&m).0).abs() < 1e-12 && (zrange(&m).1 - 20.0).abs() < 1e-12);
    }
}

#[test]
fn radius_bounds() {
    for angle in [60.0, 90.0] {
        let mut t = metric(10.0, 1.5);
        t.angle_deg = angle;
        let root = 5.0 - depth(&t);
        let m = screw_mesh(&rod(t, 20.0, 0.0), 0.01).unwrap();
        let (lo, hi) = radii(&m);
        assert!(hi <= 5.0 + 1e-9, "{}", hi);
        assert!(lo >= root - 1e-9, "{} {}", lo, root);
        assert!(hi > 5.0 - 1e-9 && lo < root + 1e-9, "the extremes are reached");
    }
}

#[test]
fn clearance_makes_the_thread_thinner() {
    let a = screw_mesh(&rod(metric(10.0, 1.5), 20.0, 0.2), 0.01).unwrap();
    let b = screw_mesh(&rod(metric(9.6, 1.5), 20.0, 0.0), 0.01).unwrap();
    assert_watertight(&a);
    let (la, ha) = radii(&a);
    let (lb, hb) = radii(&b);
    assert!((ha - 4.8).abs() < 1e-9 && (hb - 4.8).abs() < 1e-9);
    assert!((la - lb).abs() < 1e-9, "{} {}", la, lb);
    let (va, vb) = (volume(&a), volume(&b));
    // the thread depth is the same, so the two surfaces are the same
    assert!((va - vb).abs() / vb < 1e-3, "{} {}", va, vb);
    let c = screw_mesh(&rod(metric(10.0, 1.5), 20.0, 0.0), 0.01).unwrap();
    assert!(volume(&c) > va);
    assert!((radii(&c).1 - radii(&a).1 - 0.2).abs() < 1e-9);
}

#[test]
fn hex_screw_m8() {
    let spec = hex_screw(0.0);
    let m = screw_mesh(&spec, 0.01).unwrap();
    assert_watertight(&m);
    let (zl, zh) = zrange(&m);
    assert!((zl + 5.3).abs() < 1e-9 && (zh - 30.0).abs() < 1e-9, "{} {}", zl, zh);
    let t = spec.thread;
    let root = 4.0 - depth(&t);
    let r0 = 0.98 * 6.5;
    // the chamfer cuts at most the part of the hexagon outside the chamfer circle
    let hc = (13.0 / 3.0_f64.sqrt() - r0) * 30.0_f64.to_radians().tan();
    let cut = (hex_area(13.0) - PI * r0 * r0) * hc;
    let head = hex_area(13.0) * 5.3;
    let lower = PI * root * root * 30.0 + head - cut - 1.0;
    let upper = PI * 16.0 * 30.0 + head;
    let v = volume(&m);
    assert!(v > lower && v < upper, "{} not in {}..{}", v, lower, upper);
    // the bounding box
    let xs = m.points.iter().map(|p| p[0].abs()).fold(0.0, f64::max);
    assert!((xs - 13.0 / 3.0_f64.sqrt() * 1.0).abs() < 1e-6, "{}", xs);
    // size
    println!("hex screw M8x30: {} triangles, volume {}", m.triangles.len(), v);
    assert!(m.triangles.len() < 400_000);
    // halving the chord changes the volume by less than 0.2 %
    let m2 = screw_mesh(&spec, 0.005).unwrap();
    assert_watertight(&m2);
    assert!((volume(&m2) - v).abs() / v < 0.002, "{} {}", volume(&m2), v);
    write_stl("/tmp/b8/hex_screw_m8x30.stl", &m);
}

#[test]
fn countersunk_and_cylinder_heads_with_sockets() {
    let csk = ScrewSpec { thread: metric(6.0, 1.0), length: 20.0, threaded: 16.0, tip_chamfer: 1.0, head: Head::Countersunk { diameter: 12.0, angle_deg: 90.0, socket: Some([4.0, 3.0]) }, clearance: 0.0 };
    let m = screw_mesh(&csk, 0.01).unwrap();
    assert_watertight(&m);
    let (zl, zh) = zrange(&m);
    assert!(zl.abs() < 1e-12 && (zh - 20.0).abs() < 1e-12, "{} {}", zl, zh);
    assert!(!inside(&m, [0.0, 0.0, 0.5]), "the socket is empty");
    assert!(!inside(&m, [0.0, 0.0, 2.9]));
    assert!(inside(&m, [0.0, 0.0, 3.2]), "under the socket there is material");
    assert!(inside(&m, [4.0, 0.0, 1.0]) && !inside(&m, [7.0, 0.0, 1.0]));
    println!("countersunk M6x20: {} triangles, volume {}", m.triangles.len(), volume(&m));
    write_stl("/tmp/b8/countersunk_m6x20.stl", &m);
    // a socket of the same size removes its volume: hexagon 4 across flats, depth 3
    let plain = screw_mesh(&ScrewSpec { head: Head::Countersunk { diameter: 12.0, angle_deg: 90.0, socket: None }, ..csk }, 0.01).unwrap();
    assert_watertight(&plain);
    let dv = volume(&plain) - volume(&m);
    let want = hex_area(4.0) * 3.0;
    assert!((dv - want).abs() / want < 0.01, "{} {}", dv, want);

    let cyl = ScrewSpec { thread: metric(6.0, 1.0), length: 16.0, threaded: 12.0, tip_chamfer: 1.0, head: Head::Cylinder { diameter: 10.0, height: 6.0, socket: Some([5.0, 3.0]) }, clearance: 0.0 };
    let m = screw_mesh(&cyl, 0.01).unwrap();
    assert_watertight(&m);
    let (zl, zh) = zrange(&m);
    assert!((zl + 6.0).abs() < 1e-12 && (zh - 16.0).abs() < 1e-12);
    assert!(!inside(&m, [0.0, 0.0, -5.5]));
    assert!(!inside(&m, [0.0, 0.0, -3.2]));
    assert!(inside(&m, [0.0, 0.0, -2.0]));
    assert!(inside(&m, [4.5, 0.0, -2.0]) && !inside(&m, [5.5, 0.0, -2.0]));
    println!("cylinder head M6x16: {} triangles, volume {}", m.triangles.len(), volume(&m));
    write_stl("/tmp/b8/cylinder_head_m6x16.stl", &m);
}

#[test]
fn nut_m8() {
    let spec = nut8(0.0);
    let m = nut_mesh(&spec, 0.01).unwrap();
    assert_watertight(&m);
    let (zl, zh) = zrange(&m);
    assert!(zl.abs() < 1e-12 && (zh - 6.8).abs() < 1e-12);
    assert!(!inside(&m, [0.0, 0.0, 3.4]), "the hole is open");
    assert!(inside(&m, [5.5, 0.0, 3.4]) && inside(&m, [7.2, 0.0, 3.4]) && !inside(&m, [8.0, 0.0, 3.4]));
    let pitch_d = 8.0 - 0.6495 * 1.25;
    let want = hex_area(13.0) * 6.8 - PI * pitch_d * pitch_d / 4.0 * 6.8;
    let v = volume(&m);
    assert!((v - want).abs() / want < 0.02, "{} {}", v, want);
    println!("nut M8: {} triangles, volume {}", m.triangles.len(), v);
    write_stl("/tmp/b8/nut_m8.stl", &m);
    let (lo0, _) = radii(&m);
    let m2 = nut_mesh(&nut8(0.2), 0.01).unwrap();
    assert_watertight(&m2);
    let (lo2, _) = radii(&m2);
    assert!((lo2 - lo0 - 0.2).abs() < 1e-9, "{} {}", lo0, lo2);
    // without a chamfer
    let m3 = nut_mesh(&NutSpec { chamfer_deg: 0.0, ..spec }, 0.02).unwrap();
    assert_watertight(&m3);
}

fn rotate_move(p: [f64; 3], phi: f64, dz: f64) -> [f64; 3] {
    let (s, c) = phi.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2] + dz]
}

// number of points of the nut's thread surface that lie inside the screw
fn collisions(screw: &Mesh, nut: &Mesh, phi: f64, dz: f64) -> usize {
    let mut n = 0;
    for (i, p) in nut.points.iter().enumerate() {
        let _ = i;
        if p[0].hypot(p[1]) > 5.0 {
            continue;
        }
        if inside(screw, rotate_move(*p, phi, dz)) {
            n += 1;
        }
    }
    n
}

#[test]
fn nut_screws_onto_the_screw() {
    let screw = screw_mesh(&hex_screw(0.1), 0.02).unwrap();
    let nut = nut_mesh(&nut8(0.1), 0.02).unwrap();
    let tight_screw = screw_mesh(&hex_screw(-0.2), 0.02).unwrap();
    let tight_nut = nut_mesh(&nut8(-0.2), 0.02).unwrap();
    let p = 1.25;
    for k in 0..16 {
        let phi = 2.0 * PI * k as f64 / 16.0;
        // the same thread: turning by phi moves the nut by p phi / 2 pi
        let dz = 12.5 + (k % 4) as f64 * p + p * phi / (2.0 * PI);
        assert_eq!(collisions(&screw, &nut, phi, dz), 0, "k {}", k);
        assert!(collisions(&tight_screw, &tight_nut, phi, dz) > 0, "k {}", k);
    }
    // the wrong phase (half a pitch off) must run into the screw
    assert!(collisions(&screw, &nut, 0.0, 12.5 + p / 2.0) > 0);
    // the wrong hand must run into the screw
    let mut lt = nut8(0.1);
    lt.thread.left_hand = true;
    let lnut = nut_mesh(&lt, 0.02).unwrap();
    assert!(collisions(&screw, &lnut, 0.0, 12.5) > 0 || collisions(&screw, &lnut, 1.0, 12.8) > 0);
}

#[test]
fn left_hand_mirrors() {
    let r = rod(metric(10.0, 1.5), 20.0, 0.0);
    let mut l = r;
    l.thread.left_hand = true;
    let (a, b) = (screw_mesh(&r, 0.01).unwrap(), screw_mesh(&l, 0.01).unwrap());
    assert_watertight(&b);
    assert!((volume(&a) - volume(&b)).abs() / volume(&a) < 1e-4);
    // a point on a crest of the right-hand thread: the left-hand one does not have it there
    let mut differ = 0;
    for k in 0..40 {
        let ang = 0.37 * k as f64;
        let p = [4.95 * ang.cos(), 4.95 * ang.sin(), 3.0 + 0.4 * k as f64 * 0.31];
        if inside(&a, p) != inside(&b, p) {
            differ += 1;
        }
        // the mirror image (y -> -y) of the right-hand screw is the left-hand screw
        let q = [p[0], -p[1], p[2]];
        if inside(&a, p) != inside(&b, q) {
            differ += 1000;
        }
    }
    assert!(differ > 0 && differ < 1000, "{}", differ);
}

#[test]
fn refusals() {
    let ok = rod(metric(10.0, 1.5), 20.0, 0.0);
    assert!(screw_mesh(&ok, 0.05).is_ok());
    let mut s = ok;
    s.thread.pitch = 0.0;
    assert_eq!(screw_mesh(&s, 0.05).unwrap_err(), Refusal::NotPositive);
    let mut s = ok;
    s.thread.crest_flat = 1.0;
    s.thread.root_flat = 0.6;
    assert_eq!(screw_mesh(&s, 0.05).unwrap_err(), Refusal::NotPositive);
    let mut s = ok;
    s.threaded = 21.0;
    assert_eq!(screw_mesh(&s, 0.05).unwrap_err(), Refusal::NotPositive);
    assert_eq!(screw_mesh(&ok, 0.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(screw_mesh(&ok, -1.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(screw_mesh(&ok, f64::NAN).unwrap_err(), Refusal::NotFinite);
    let mut s = ok;
    s.thread.major = f64::NAN;
    assert_eq!(screw_mesh(&s, 0.05).unwrap_err(), Refusal::NotFinite);
    let mut s = ok;
    s.length = f64::INFINITY;
    assert!(screw_mesh(&s, 0.05).is_err());
    let mut s = ok;
    s.thread.angle_deg = 180.0;
    assert!(screw_mesh(&s, 0.05).is_err());
    // root diameter <= 0
    let mut s = ok;
    s.thread.major = 1.0;
    s.thread.pitch = 3.0;
    assert!(screw_mesh(&s, 0.05).is_err());
    // head smaller than the shank
    let mut s = ok;
    s.head = Head::Cylinder { diameter: 8.0, height: 4.0, socket: None };
    assert!(screw_mesh(&s, 0.05).is_err());
    // a socket that does not fit
    s.head = Head::Cylinder { diameter: 14.0, height: 4.0, socket: Some([14.0, 2.0]) };
    assert!(screw_mesh(&s, 0.05).is_err());
    // a chord so small that the mesh would be absurd
    assert_eq!(screw_mesh(&ok, 1e-12).unwrap_err(), Refusal::Unsupported);
    // nut
    let n = nut8(0.0);
    assert!(nut_mesh(&n, 0.05).is_ok());
    assert!(nut_mesh(&n, 0.0).is_err());
    assert!(nut_mesh(&n, f64::NAN).is_err());
    assert!(nut_mesh(&NutSpec { height: 0.0, ..n }, 0.05).is_err());
    assert!(nut_mesh(&NutSpec { across: 8.0, ..n }, 0.05).is_err());
    let mut bad = n;
    bad.thread.pitch = -1.0;
    assert!(nut_mesh(&bad, 0.05).is_err());
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

#[test]
fn random_specs_never_panic_and_are_watertight() {
    let mut g = Lcg(12345);
    let (mut ok_s, mut ok_n) = (0, 0);
    for _ in 0..200 {
        let major = g.range(3.0, 24.0);
        let pitch = g.range(0.4, 3.0);
        let t = ThreadForm {
            major,
            pitch,
            angle_deg: g.range(40.0, 100.0),
            crest_flat: pitch * g.range(0.06, 0.3),
            root_flat: pitch * g.range(0.06, 0.4),
            left_hand: g.next() < 0.5,
        };
        let len = g.range(4.0, 30.0);
        let head = match (g.next() * 4.0) as u32 {
            0 => Head::None,
            1 => Head::Hex { across: major * g.range(1.4, 1.9), height: g.range(2.0, 8.0), chamfer_deg: if g.next() < 0.3 { 0.0 } else { g.range(15.0, 45.0) } },
            2 => {
                let d = major * g.range(1.5, 2.2);
                Head::Countersunk { diameter: d, angle_deg: g.range(60.0, 120.0), socket: if g.next() < 0.5 { None } else { Some([major * g.range(0.3, 0.6), g.range(1.0, 3.0)]) } }
            }
            _ => {
                let d = major * g.range(1.5, 2.0);
                Head::Cylinder { diameter: d, height: g.range(3.0, 8.0), socket: if g.next() < 0.5 { None } else { Some([major * g.range(0.3, 0.6), g.range(1.0, 2.5)]) } }
            }
        };
        let spec = ScrewSpec { thread: t, length: len, threaded: if g.next() < 0.3 { len } else { g.range(0.0, len) }, tip_chamfer: if g.next() < 0.5 { 0.0 } else { g.range(0.3, 1.5) }, head, clearance: g.range(-0.1, 0.3) };
        let chord = g.range(0.05, 0.2);
        match screw_mesh(&spec, chord) {
            Ok(m) => {
                assert_watertight(&m);
                ok_s += 1;
            }
            Err(e) => assert!(e != Refusal::BrokenModel && e != Refusal::Unsupported, "{:?} for {:?}", e, spec),
        }
        let nut = NutSpec { thread: t, across: major * g.range(1.4, 1.9), height: g.range(2.0, 12.0), chamfer_deg: if g.next() < 0.3 { 0.0 } else { g.range(15.0, 45.0) }, clearance: g.range(-0.1, 0.3) };
        match nut_mesh(&nut, chord) {
            Ok(m) => {
                assert_watertight(&m);
                ok_n += 1;
            }
            Err(e) => assert!(e != Refusal::BrokenModel && e != Refusal::Unsupported, "{:?} for {:?}", e, nut),
        }
    }
    println!("random: {} screws and {} nuts built of 200 each", ok_s, ok_n);
    assert!(ok_s > 100 && ok_n > 100);
}

// shortest altitude of all triangles, and the smallest (altitude / longest side) of the thread
// triangles (face 0) that lie completely between z = zlo and z = zhi
fn quality(m: &Mesh, zlo: f64, zhi: f64) -> (f64, f64, f64) {
    let (mut alt, mut ratio, mut ratio_all) = (f64::MAX, f64::MAX, f64::MAX);
    for (k, t) in m.triangles.iter().enumerate() {
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        let d = |p: [f64; 3], q: [f64; 3]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
        let (x, y, z) = (d(a, b), d(b, c), d(c, a));
        let sp = (x + y + z) / 2.0;
        let area = (sp * (sp - x) * (sp - y) * (sp - z)).max(0.0).sqrt();
        let longest = x.max(y).max(z);
        let h = 2.0 * area / longest;
        alt = alt.min(h);
        if m.face_of[k] == 0 {
            ratio_all = ratio_all.min(h / longest);
            if [a, b, c].iter().all(|p| p[2] > zlo && p[2] < zhi) {
                ratio = ratio.min(h / longest);
            }
        }
    }
    (alt, ratio, ratio_all)
}

fn cap_screw() -> ScrewSpec {
    ScrewSpec { thread: metric(6.0, 1.0), length: 16.0, threaded: 12.0, tip_chamfer: 1.0, head: Head::Cylinder { diameter: 10.0, height: 6.0, socket: Some([5.0, 3.0]) }, clearance: 0.0 }
}

fn csk_screw() -> ScrewSpec {
    ScrewSpec { thread: metric(6.0, 1.0), length: 20.0, threaded: 16.0, tip_chamfer: 1.0, head: Head::Countersunk { diameter: 12.0, angle_deg: 90.0, socket: Some([4.0, 3.0]) }, clearance: 0.0 }
}

#[test]
fn no_slivers_and_square_cells() {
    for chord in [0.01, 0.03] {
        let cases: Vec<(&str, Mesh, f64, f64)> = vec![
            ("hex M8x30", screw_mesh(&hex_screw(0.0), chord).unwrap(), 9.5, 28.5),
            ("countersunk M6x20", screw_mesh(&csk_screw(), chord).unwrap(), 5.5, 18.5),
            ("cap M6x16", screw_mesh(&cap_screw(), chord).unwrap(), 5.5, 14.5),
            ("nut M8", nut_mesh(&nut8(0.0), chord).unwrap(), 0.8, 6.0),
        ];
        for (name, m, lo, hi) in cases {
            assert_watertight(&m);
            let (alt, ratio, ratio_all) = quality(&m, lo, hi);
            println!("chord {} {}: {} triangles, min altitude {:.4}, thread altitude/longest: interior {:.3}, all {:.3}", chord, name, m.triangles.len(), alt, ratio, ratio_all);
            assert!(alt >= chord / 2.0, "{} chord {}: altitude {}", name, chord, alt);
            assert!(ratio >= 1.0 / 3.0, "{} chord {}: thread ratio {}", name, chord, ratio);
        }
    }
}

// the flank angle measured in the plane y = 0 is exactly angle_deg, and the thread never
// reaches the underside of the head
#[test]
fn flank_angle_and_run_out() {
    for angle in [60.0, 90.0] {
        let mut t = metric(12.0, 1.75);
        t.angle_deg = angle;
        let spec = ScrewSpec { thread: t, length: 40.0, threaded: 40.0, tip_chamfer: 1.0, head: Head::Hex { across: 19.0, height: 7.5, chamfer_deg: 30.0 }, clearance: 0.0 };
        let m = screw_mesh(&spec, 0.01).unwrap();
        assert_watertight(&m);
        let mut col: Vec<[f64; 3]> = m.points.iter().copied().filter(|p| p[1] == 0.0 && p[0] > 0.0 && p[2] > 0.0).collect();
        col.sort_by(|a, b| a[2].total_cmp(&b[2]));
        let (mut seen, mut worst): (usize, f64) = (0, 0.0);
        for w in col.windows(2) {
            let (dz, dr) = (w[1][2] - w[0][2], w[1][0] - w[0][0]);
            // thread zone of the full thread: after the run-out (z > 2 pitch), before the tip chamfer
            if w[0][2] > 2.0 * 1.75 && w[1][2] < 38.9 && dr.abs() > 1e-6 && dz > 1e-6 {
                // only flank rows get here (a flat row has dr = 0); the flank leans by half the
                // angle from the radius
                let got = 2.0 * (dz / dr.abs()).atan().to_degrees();
                worst = worst.max((got - angle).abs());
                seen += 1;
            }
        }
        assert!(seen > 100 && worst < 1e-9, "angle {}: {} segments, worst {}", angle, seen, worst);
        // the smooth shank under the head: radius is the major radius, up to z = pitch
        assert!(m.points.iter().filter(|p| p[2] > 0.0 && p[2] < 1.75 - 1e-9 && p[0].hypot(p[1]) > 1e-6).all(|p| (p[0].hypot(p[1]) - 6.0).abs() < 1e-9));
        // the root rises through the run-out: the smallest radius below z = 1.75 + 0.5 pitch is bigger than the root
        let root = 6.0 - depth(&t);
        let lo = m.points.iter().filter(|p| p[2] > 1.75 && p[2] < 1.75 * 1.5 && p[0].hypot(p[1]) > 1e-6).map(|p| p[0].hypot(p[1])).fold(f64::MAX, f64::min);
        assert!(lo > root + 0.2 * depth(&t), "{} {}", lo, root);
    }
}

#[test]
fn v2_files() {
    std::fs::create_dir_all("/tmp/b8/v2").unwrap();
    let mut t90 = metric(12.0, 1.75);
    t90.angle_deg = 90.0;
    let m12 = |t: ThreadForm| ScrewSpec { thread: t, length: 40.0, threaded: 40.0, tip_chamfer: 1.0, head: Head::Hex { across: 19.0, height: 7.5, chamfer_deg: 30.0 }, clearance: 0.0 };
    let screws: Vec<(&str, ScrewSpec, f64, f64)> = vec![
        ("hex_m8x30_thr22", hex_screw(0.0), 9.5, 28.5),
        ("hex_m12x40_60deg", m12(metric(12.0, 1.75)), 4.0, 38.0),
        ("hex_m12x40_90deg", m12(t90), 4.0, 38.0),
        ("countersunk_m6x20", csk_screw(), 5.5, 18.5),
        ("cap_m6x16", cap_screw(), 5.5, 14.5),
    ];
    for (name, spec, lo, hi) in screws {
        let m = screw_mesh(&spec, 0.01).unwrap();
        assert_watertight(&m);
        let (alt, ratio, ratio_all) = quality(&m, lo, hi);
        println!("{}: {} triangles, volume {:.3}, min altitude {:.4}, thread altitude/longest interior {:.3} all {:.3}", name, m.triangles.len(), volume(&m), alt, ratio, ratio_all);
        write_stl(&format!("/tmp/b8/v2/{}.stl", name), &m);
    }
    let mut n12 = metric(12.0, 1.75);
    n12.angle_deg = 90.0;
    for (name, spec) in [("nut_m8", nut8(0.0)), ("nut_m12_90deg", NutSpec { thread: n12, across: 19.0, height: 10.0, chamfer_deg: 30.0, clearance: 0.0 })] {
        let m = nut_mesh(&spec, 0.01).unwrap();
        assert_watertight(&m);
        let (alt, ratio, ratio_all) = quality(&m, 1.0, spec.height - 1.0);
        println!("{}: {} triangles, volume {:.3}, min altitude {:.4}, thread altitude/longest interior {:.3} all {:.3}", name, m.triangles.len(), volume(&m), alt, ratio, ratio_all);
        write_stl(&format!("/tmp/b8/v2/{}.stl", name), &m);
    }
}
