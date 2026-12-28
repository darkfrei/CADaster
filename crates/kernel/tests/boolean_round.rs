// block 11, part 2: combine with cylinders and cones
mod common;
use cadaster_kernel::*;
use common::*;
use std::f64::consts::PI;
use std::process::Command;

const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

fn plate() -> Body {
    prism(&rect(60.0, 40.0), &[], 10.0).unwrap()
}

fn cyl(x: f64, y: f64, r: f64, z0: f64, h: f64) -> Body {
    prism(&circle(x, y, r), &[], h).unwrap().placed([0.0, 0.0, z0], X, Y, Z).unwrap()
}

fn judge(name: &str, b: &Body) -> String {
    // (the folder is made here: a test must not lean on what an earlier run left in the temporary folder)
    std::fs::create_dir_all("/tmp/b11").unwrap();
    let path = format!("/tmp/b11/{}.step", name);
    std::fs::write(&path, b.step(name)).unwrap();
    let out = Command::new("python3").args(["/home/claude/cadaster/tools/check_step.py", &path]).output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).lines().filter(|l| l.contains("solids")).collect::<Vec<_>>().join(""),
        Err(_) => String::new(),
    }
}

fn judge_volume(line: &str) -> Option<f64> {
    line.split("volume ").nth(1)?.split_whitespace().next()?.parse().ok()
}

// a result must be a valid solid: check, mesh, judge; its volume is `want`
fn good(name: &str, b: &Body, want: f64) {
    assert_eq!(b.check(), Ok(()), "{}", name);
    assert!(rel(b.volume(), want) < 1e-9, "{}: volume {} want {}", name, b.volume(), want);
    let m = b.mesh(0.004);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), b.volume()) < 5e-3, "{}: mesh volume {} exact {}", name, mesh_volume(&m), b.volume());
    let line = judge(name, b);
    println!("{} {}   (kernel volume {})", name, line, b.volume());
    assert!(line.starts_with("solids 1 "), "{}: {}", name, line);
    assert!(line.contains("valid True"), "{}: {}", name, line);
    let v = judge_volume(&line).unwrap();
    assert!(rel(v, b.volume()) < 1e-6, "{}: judge {} kernel {}", name, v, b.volume());
}

#[test]
fn t1_plate_and_upright_cylinder() {
    let p = plate();
    let c = cyl(30.0, 20.0, 5.0, -5.0, 30.0);
    let r = combine(&p, &c, Combine::Cut).unwrap();
    let mut h = plate();
    h.through_hole([30.0, 20.0], 5.0).unwrap();
    good("t1_through", &r, h.volume());
    assert!((r.volume() - 23214.6018).abs() < 1e-3);
}

#[test]
fn t1_more() {
    let p = plate();
    // blind from the top, 6 deep
    let c = cyl(30.0, 20.0, 5.0, 4.0, 10.0);
    good("t1_blind", &combine(&p, &c, Combine::Cut).unwrap(), 24000.0 - PI * 25.0 * 6.0);
    // a cylinder standing on the plate
    let c = cyl(30.0, 20.0, 8.0, 10.0, 20.0);
    good("t1_fuse", &combine(&p, &c, Combine::Fuse).unwrap(), 24000.0 + PI * 64.0 * 20.0);
    let c = cyl(30.0, 20.0, 8.0, -5.0, 35.0);
    good("t1_common", &combine(&p, &c, Combine::Common).unwrap(), PI * 64.0 * 10.0);
}




// a cylinder lying along x: from x = -10 to 70, axis through (y, z)
fn lying_x(y: f64, z: f64, r: f64, x0: f64, len: f64) -> Body {
    prism(&circle(0.0, 0.0, r), &[], len).unwrap().placed([x0, y, z], Y, Z, X).unwrap()
}

fn tall_plate() -> Body {
    prism(&rect(60.0, 40.0), &[], 20.0).unwrap()
}

fn cap_area(r: f64, d: f64) -> f64 {
    r * r * (d / r).acos() - d * (r * r - d * d).sqrt()
}

#[test]
fn t2_lying_cylinder() {
    let p = tall_plate();
    // a tunnel inside
    let c = lying_x(20.0, 10.0, 6.0, -10.0, 80.0);
    good("t2_tunnel", &combine(&p, &c, Combine::Cut).unwrap(), 48000.0 - PI * 36.0 * 60.0);
    // the tunnel at z = 5 breaks through the bottom
    let c = lying_x(20.0, 5.0, 6.0, -10.0, 80.0);
    let want = 48000.0 - (PI * 36.0 - cap_area(6.0, 5.0)) * 60.0;
    good("t2_tunnel_open", &combine(&p, &c, Combine::Cut).unwrap(), want);
    // half sunk into the top face: a groove
    let c = lying_x(20.0, 20.0, 6.0, -10.0, 80.0);
    good("t2_groove", &combine(&p, &c, Combine::Cut).unwrap(), 48000.0 - PI * 36.0 * 60.0 / 2.0);
    // fuse and common
    let c = lying_x(20.0, 20.0, 6.0, -10.0, 80.0);
    good("t2_groove_common", &combine(&p, &c, Combine::Common).unwrap(), PI * 36.0 * 60.0 / 2.0);
}





fn unit(v: Vec3) -> Vec3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

// a cylinder of radius r along `dir` through `o`, from s0 to s1 along the axis
fn tilted(o: Vec3, dir: Vec3, r: f64, s0: f64, s1: f64) -> Body {
    let z = unit(dir);
    let x = unit(cross(if z[0].abs() < 0.9 { X } else { Y }, z));
    let y = cross(z, x);
    let start = [o[0] + s0 * z[0], o[1] + s0 * z[1], o[2] + s0 * z[2]];
    prism(&circle(0.0, 0.0, r), &[], s1 - s0).unwrap().placed(start, x, y, z).unwrap()
}

#[test]
fn t3_tilted_cylinder_is_drill() {
    let p = plate();
    let o = [30.0, 20.0, 5.0];
    let dir = [0.3, 0.2, 1.0];
    let c = tilted(o, dir, 4.0, -30.0, 30.0);
    let r = combine(&p, &c, Combine::Cut).unwrap();
    let mut d = plate();
    d.drill(o, unit(dir), 4.0, -30.0, 30.0).unwrap();
    good("t3_tilted", &r, d.volume());
    // face counts agree with the drilled plate
    assert_eq!(r.faces.len(), d.faces.len());
}

fn lens(r: f64, d: f64) -> f64 {
    2.0 * r * r * (d / (2.0 * r)).acos() - 0.5 * d * (4.0 * r * r - d * d).sqrt()
}

#[test]
fn t4_coaxial() {
    let big = cyl(0.0, 0.0, 10.0, 0.0, 30.0);
    let small = cyl(0.0, 0.0, 6.0, -5.0, 40.0);
    // a tube
    let tube = combine(&big, &small, Combine::Cut).unwrap();
    good("t4_tube", &tube, PI * 64.0 * 30.0);
    assert_eq!(tube.faces.len(), 4);
    // a flange with a bore, at the foot of the tube
    let flange = prism(&circle(0.0, 0.0, 15.0), &[circle(0.0, 0.0, 6.0)], 5.0).unwrap();
    let flanged = combine(&tube, &flange, Combine::Fuse).unwrap();
    good("t4_flanged", &flanged, PI * 64.0 * 25.0 + PI * 189.0 * 5.0);
    // a solid flange closes the bore at the foot
    let disc = cyl(0.0, 0.0, 15.0, 0.0, 5.0);
    let closed = combine(&tube, &disc, Combine::Fuse).unwrap();
    good("t4_flanged_closed", &closed, PI * 64.0 * 25.0 + PI * 225.0 * 5.0);
    // common of two coaxial cylinders
    let c = combine(&big, &small, Combine::Common).unwrap();
    good("t4_common", &c, PI * 36.0 * 30.0);
    // the cut the other way round: the part of the small one above and below
    assert!(matches!(combine(&small, &big, Combine::Cut), Err(Refusal::Pieces)));
}

#[test]
fn t4_turning() {
    // a stepped shaft
    let shaft = revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [6.0, 20.0], [6.0, 40.0], [0.0, 40.0]]).unwrap();
    // a cone: radius 19 at z = 0, 5 at z = 40
    let k: f64 = 14.0 / 40.0;
    let cone = tapered(&circle(0.0, 0.0, 19.0), 45.0, k.atan().to_degrees()).unwrap();
    let r = combine(&shaft, &cone, Combine::Common).unwrap();
    let z6 = (19.0 - 6.0) / k; // where the cone has radius 6
    let frustum = PI * (40.0 - z6) / 3.0 * (36.0 + 30.0 + 25.0);
    good("t4_turned", &r, PI * 100.0 * 20.0 + PI * 36.0 * (z6 - 20.0) + frustum);
    // a V groove in a cylinder cut by a revolved triangle ring
    let rod = cyl(0.0, 0.0, 10.0, 0.0, 30.0);
    let ring = revolve(&[[7.0, 15.0], [12.0, 12.0], [12.0, 18.0]]).unwrap();
    let g = combine(&rod, &ring, Combine::Cut).unwrap();
    let area = 0.5 * 3.6 * 3.0;
    good("t4_vgroove", &g, PI * 100.0 * 30.0 - 2.0 * PI * 9.0 * area);
}

#[test]
fn t5_parallel_cylinders() {
    let a = cyl(20.0, 20.0, 8.0, 0.0, 10.0);
    let b = cyl(32.0, 20.0, 8.0, 0.0, 10.0);
    let l = lens(8.0, 12.0);
    good("t5_fuse", &combine(&a, &b, Combine::Fuse).unwrap(), (2.0 * PI * 64.0 - l) * 10.0);
    good("t5_common", &combine(&a, &b, Combine::Common).unwrap(), l * 10.0);
    good("t5_cut", &combine(&a, &b, Combine::Cut).unwrap(), (PI * 64.0 - l) * 10.0);
    // different heights
    let b2 = cyl(32.0, 20.0, 8.0, 4.0, 10.0);
    good("t5_cut_shifted", &combine(&a, &b2, Combine::Cut).unwrap(), PI * 64.0 * 10.0 - l * 6.0);
}

#[test]
fn t6_slot_prism() {
    let b = prism(&rect(60.0, 40.0), &[], 10.0).unwrap();
    let slot = Outline::Bent {
        start: [5.0, 14.0],
        sides: vec![
            Side::Line([30.0, 14.0]),
            Side::Arc { to: [30.0, 26.0], center: [30.0, 20.0], ccw: true },
            Side::Line([5.0, 26.0]),
            Side::Arc { to: [5.0, 14.0], center: [5.0, 20.0], ccw: true },
        ],
    };
    let tool = prism(&slot, &[], 12.0).unwrap().placed([0.0, 0.0, -1.0], X, Y, Z).unwrap();
    let r = combine(&b, &tool, Combine::Cut).unwrap();
    let area = 25.0 * 12.0 + PI * 36.0 / 2.0 + (PI * 36.0 / 2.0 - cap_area(6.0, 5.0));
    good("t6_slot", &r, 24000.0 - area * 10.0);
}

#[test]
fn t7_plate_with_holes() {
    let mut p = plate();
    p.through_hole([15.0, 20.0], 5.0).unwrap();
    let o = [45.0, 20.0, 5.0];
    let dir = unit([0.2, 0.0, 1.0]);
    p.drill(o, dir, 3.0, -20.0, 20.0).unwrap();
    let v0 = p.volume();
    // a block standing on the plate
    let block = prism(&Outline::Path(vec![[25.0, 10.0], [40.0, 10.0], [40.0, 30.0], [25.0, 30.0]]), &[], 8.0).unwrap().placed([0.0, 0.0, 10.0], X, Y, Z).unwrap();
    let f = combine(&p, &block, Combine::Fuse).unwrap();
    good("t7_fuse", &f, v0 + 15.0 * 20.0 * 8.0);
    // a block sunk into the plate, over the drilled hole's neighbour
    let deep = prism(&Outline::Path(vec![[25.0, 10.0], [40.0, 10.0], [40.0, 30.0], [25.0, 30.0]]), &[], 8.0).unwrap().placed([0.0, 0.0, 6.0], X, Y, Z).unwrap();
    let f2 = combine(&p, &deep, Combine::Fuse).unwrap();
    good("t7_fuse_sunk", &f2, v0 + 15.0 * 20.0 * 4.0);
    // a box through one of the holes cuts a slot into the plate
    let bx = prism(&Outline::Path(vec![[12.0, 18.0], [30.0, 18.0], [30.0, 22.0], [12.0, 22.0]]), &[], 20.0).unwrap().placed([0.0, 0.0, -5.0], X, Y, Z).unwrap();
    let c = combine(&p, &bx, Combine::Cut).unwrap();
    let inside = 12.0 + 2.0 * 21.0f64.sqrt() + 25.0 * 0.4f64.asin();
    good("t7_slot", &c, v0 - (72.0 - inside) * 10.0);
    // the same on the fused body
    let c2 = combine(&f, &bx, Combine::Cut).unwrap();
    assert_eq!(c2.check(), Ok(()));
    assert!(c2.volume() < f.volume());
}

// ---- random pairs

struct Rng(u64);
static LAST: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
    // on a grid of `step` or at a random place
    fn val(&mut self, lo: f64, hi: f64, grid: bool) -> f64 {
        let v = lo + (hi - lo) * self.next();
        if grid {
            (v / 2.0).round() * 2.0
        } else {
            v
        }
    }
}

// one of: box, upright cylinder, cylinder lying along x, along y
fn random_body(g: &mut Rng, grid: bool) -> Body {
    match g.pick(4) {
        0 => {
            let (x, y, z) = (g.val(0.0, 30.0, grid), g.val(0.0, 20.0, grid), g.val(0.0, 10.0, grid));
            let (w, d, h) = (g.val(6.0, 40.0, grid).max(2.0), g.val(6.0, 30.0, grid).max(2.0), g.val(4.0, 30.0, grid).max(2.0));
            prism(&Outline::Path(vec![[x, y], [x + w, y], [x + w, y + d], [x, y + d]]), &[], h).unwrap().placed([0.0, 0.0, z], X, Y, Z).unwrap()
        }
        1 => {
            let r = g.val(3.0, 12.0, grid).max(2.0);
            cyl(g.val(10.0, 50.0, grid), g.val(10.0, 30.0, grid), r, g.val(0.0, 10.0, grid), g.val(4.0, 30.0, grid).max(2.0))
        }
        2 => {
            let r = g.val(3.0, 10.0, grid).max(2.0);
            prism(&circle(0.0, 0.0, r), &[], g.val(20.0, 70.0, grid)).unwrap().placed([g.val(-10.0, 20.0, grid), g.val(8.0, 32.0, grid), g.val(4.0, 24.0, grid)], Y, Z, X).unwrap()
        }
        _ => {
            let r = g.val(3.0, 10.0, grid).max(2.0);
            prism(&circle(0.0, 0.0, r), &[], g.val(20.0, 50.0, grid)).unwrap().placed([g.val(10.0, 50.0, grid), g.val(-10.0, 10.0, grid), g.val(4.0, 24.0, grid)], Z, X, Y).unwrap()
        }
    }
}

// the axis of the first cylinder of a body: 0 none, 1 x, 2 y, 3 z
fn axis_kind(b: &Body) -> u8 {
    for f in &b.faces {
        if let Surface::Cylinder { axis, .. } = &f.surface {
            return if axis[0].abs() > 0.5 { 1 } else if axis[1].abs() > 0.5 { 2 } else { 3 };
        }
    }
    0
}

fn coaxial_body(g: &mut Rng, base: (f64, f64), grid: bool) -> Body {
    let r = g.val(3.0, 14.0, grid).max(2.0);
    cyl(base.0, base.1, r, g.val(-5.0, 15.0, grid), g.val(5.0, 35.0, grid).max(2.0))
}

#[test]
fn t8_identities_and_opencascade() {
    let mut g = Rng(0x9E3779B97F4A7C15);
    let mut refusals: std::collections::BTreeMap<String, u32> = Default::default();
    let mut splines: std::collections::HashSet<(usize, usize)> = Default::default();
    let mut ok_ops = 0;
    let mut all_ok_pairs = 0;
    let mut list = String::new();
    let mut expected: Vec<(usize, [Option<f64>; 3], [Option<Refusal>; 3])> = Vec::new();
    let mut total_ops = 0;
    let mut bad_mesh: Vec<String> = Vec::new();
    let mut by_mode: std::collections::BTreeMap<String, u32> = Default::default();
    for n in 0..300 {
        let grid = n % 2 == 0;
        let (a, b) = if n % 5 == 4 {
            let r = g.val(4.0, 12.0, grid).max(2.0);
            let c = (g.val(15.0, 45.0, grid), g.val(12.0, 28.0, grid));
            let a = cyl(c.0, c.1, r, g.val(0.0, 8.0, grid), g.val(8.0, 30.0, grid).max(2.0));
            (a, coaxial_body(&mut g, c, grid))
        } else {
            (random_body(&mut g, grid), random_body(&mut g, grid))
        };
        let (va, vb) = (a.volume(), b.volume());
        let res: Vec<Result<Body, Refusal>> = [Combine::Cut, Combine::Common, Combine::Fuse].iter().map(|&h| combine(&a, &b, h)).collect();
        let mut vols: [Option<f64>; 3] = [None; 3];
        let mut errs: [Option<Refusal>; 3] = [None, None, None];
        for (k, r) in res.iter().enumerate() {
            total_ops += 1;
            match r {
                Ok(body) => {
                    ok_ops += 1;
                    assert_eq!(body.check(), Ok(()), "pair {} op {}", n, k);
                    let m = body.mesh(0.05);
                    if std::panic::catch_unwind(|| assert_closed(&m)).is_err() {
                        std::fs::write(format!("/tmp/b11/bad_{}_{}_a.step", n, k), a.step("a")).unwrap();
                        std::fs::write(format!("/tmp/b11/bad_{}_{}_b.step", n, k), b.step("b")).unwrap();
                        bad_mesh.push(format!("pair {} op {}", n, k));
                    }
                    vols[k] = Some(body.volume());
                    if body.edges.iter().any(|e| matches!(e, Edge::Spline { .. })) {
                        splines.insert((n, k));
                    }
                }
                Err(e) => {
                    if matches!(e, Refusal::Unsupported) {
                        // only cylinders that cross are refused as unsupported
                        let (ka, kb) = (axis_kind(&a), axis_kind(&b));
                        assert!(ka != 0 && kb != 0 && ka != kb, "pair {} op {}: unsupported for kinds {} {}", n, k, ka, kb);
                    }
                    errs[k] = Some(e.clone());
                    *refusals.entry(format!("{:?}", e)).or_default() += 1;
                    *by_mode.entry(format!("{} {:?}", if grid { "grid" } else { "random" }, e)).or_default() += 1;
                }
            }
        }
        if let (Some(c), Some(m)) = (vols[0], vols[1]) {
            assert!(rel(c + m, va) < 1e-8, "pair {}: cut {} + common {} != a {}", n, c, m, va);
        }
        if let (Some(m), Some(f)) = (vols[1], vols[2]) {
            assert!(rel(f, va + vb - m) < 1e-8, "pair {}: fuse {} != {} + {} - {}", n, f, va, vb, m);
        }
        if vols.iter().all(|v| v.is_some()) {
            all_ok_pairs += 1;
        }
        if vols.iter().any(|v| v.is_some()) || errs.iter().any(|e| matches!(e, Some(Refusal::Empty) | Some(Refusal::Pieces))) {
            let (pa, pb) = (format!("/tmp/b11/r8_{}_a.step", n), format!("/tmp/b11/r8_{}_b.step", n));
            std::fs::write(&pa, a.step("a")).unwrap();
            std::fs::write(&pb, b.step("b")).unwrap();
            list.push_str(&format!("{} {}\n", pa, pb));
            expected.push((n, vols, errs));
        }
    }
    // OpenCascade's boolean as a black box
    std::fs::write("/tmp/b11/r8_list.txt", &list).unwrap();
    // (the script lies in the tree, beside this file; it once lay only in the temporary folder and was lost with it)
    let out = Command::new("python3").args([concat!(env!("CARGO_MANIFEST_DIR"), "/tests/occ_batch.py"), "/tmp/b11/r8_list.txt"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), expected.len(), "occ output: {}", String::from_utf8_lossy(&out.stderr));
    let mut compared = 0;
    let mut worst: f64 = 0.0;
    let mut mismatches = Vec::new();
    let mut refusal_checked = 0;
    for (line, (n, vols, errs)) in lines.iter().zip(expected.iter()) {
        let parts: Vec<&str> = line.split('|').collect();
        for (k, e) in errs.iter().enumerate() {
            let Some(part) = parts.get(k) else { continue };
            let w: Vec<&str> = part.split_whitespace().collect();
            if w.len() < 3 || w[1] == "failed" {
                continue;
            }
            let (solids, occ): (u32, f64) = (w[1].parse().unwrap_or(0), w[2].parse().unwrap_or(f64::NAN));
            match e {
                // an empty result: OpenCascade finds no material either
                Some(Refusal::Empty) => {
                    refusal_checked += 1;
                    assert!(solids == 0 || occ.abs() < 1e-6, "pair {} op {}: Empty but OpenCascade has {} solids volume {}", n, k, solids, occ);
                }
                // several pieces: OpenCascade has several solids
                Some(Refusal::Pieces) => {
                    refusal_checked += 1;
                    assert!(solids >= 2, "pair {} op {}: Pieces but OpenCascade has {} solids", n, k, solids);
                }
                _ => {}
            }
        }
        for (k, v) in vols.iter().enumerate() {
            let Some(v) = v else { continue };
            let Some(part) = parts.get(k) else { continue };
            let w: Vec<&str> = part.split_whitespace().collect();
            if w.len() < 3 || w[1] == "failed" {
                continue;
            }
            let (solids, occ): (u32, f64) = (w[1].parse().unwrap_or(0), w[2].parse().unwrap_or(f64::NAN));
            if solids != 1 {
                continue;
            }
            compared += 1;
            let d = rel(*v, occ);
            worst = worst.max(d);
            // (the judge's default integral over faces with spline edges is only good to 4e-4, its
            // adaptive one agrees with us to 1e-9 in the worst case, pair 151: such
            // results are held to the sums above, exact to 1e-8)
            if d > 1e-6 && !(splines.contains(&(*n, k)) && d < 1e-3) {
                mismatches.push(format!("pair {} op {}: kernel {} occ {}", n, k, v, occ));
            }
        }
    }
    println!("t8: {} pairs, {} operations, {} Ok ({} pairs with all three Ok), {} volumes compared with OpenCascade, worst relative difference {:e}", 300, total_ops, ok_ops, all_ok_pairs, compared, worst);
    let refused = total_ops - ok_ops;
    println!("t8: {} Empty/Pieces refusals confirmed by OpenCascade", refusal_checked);
    println!("t8: refused {} of {} ({:.1} percent): {:?}", refused, total_ops, 100.0 * refused as f64 / total_ops as f64, refusals);
    println!("t8: refusals by placement: {:?}", by_mode);
    assert!(bad_mesh.is_empty(), "meshes not watertight: {:?}", bad_mesh);
    assert!(mismatches.is_empty(), "{:?}", mismatches);
    assert!(compared >= 100, "only {} volumes compared", compared);
}

// ---- unsupported positions, and a crowd of random pairs

#[test]
fn t9_unsupported_positions() {
    let all = [Combine::Cut, Combine::Common, Combine::Fuse];
    // two cylinders that cross: an upright one and one lying along x
    let up = cyl(30.0, 20.0, 5.0, -5.0, 40.0);
    let lying = lying_x(20.0, 10.0, 6.0, -10.0, 80.0);
    // (made by the local boolean now, as the other pairs here: the volumes must add up)
    sums_hold(&up, &lying);
    sums_hold(&lying, &up);
    // a flat face that cuts a cone at a slant
    let cone = tapered(&circle(0.0, 0.0, 12.0), 30.0, 10.0).unwrap().placed([30.0, 20.0, 0.0], X, Y, Z).unwrap();
    let c = 0.5f64.sqrt();
    let slab = prism(&rect(80.0, 60.0), &[], 10.0).unwrap().placed([30.0 - 40.0 * c, 10.0, 15.0 + 40.0 * c], [c, 0.0, -c], Y, [c, 0.0, c]).unwrap();
    sums_hold(&cone, &slab);
    // a body with a helix
    let screw = helix(&[[10.0, 0.0], [14.0, 0.0], [14.0, 3.0], [10.0, 3.0]], 8.0, 2.0).unwrap();
    let blk = prism(&rect(30.0, 30.0), &[], 10.0).unwrap().placed([-15.0, -15.0, 2.0], X, Y, Z).unwrap();
    for h in all {
        match combine(&screw, &blk, h) {
            Err(Refusal::Unsupported) => {}
            other => panic!("helix body: {:?}", other.map(|b| b.volume())),
        }
    }
    // a cylinder against a cone that is not on its axis
    let cone2 = tapered(&circle(0.0, 0.0, 12.0), 30.0, 10.0).unwrap().placed([33.0, 20.0, 0.0], X, Y, Z).unwrap();
    let c1 = cyl(30.0, 20.0, 5.0, 5.0, 40.0);
    sums_hold(&cone2, &c1);
}

fn zoo(g: &mut Rng) -> Body {
    let (x, y, z) = (g.val(0.0, 50.0, false), g.val(0.0, 30.0, false), g.val(-5.0, 15.0, false));
    let which = g.pick(14);
    LAST.store(which, std::sync::atomic::Ordering::Relaxed);
    match which {
        0 => prism(&rect(g.val(10.0, 40.0, false), g.val(10.0, 30.0, false)), &[], g.val(5.0, 25.0, false)).unwrap().placed([x, y, z], X, Y, Z).unwrap(),
        1 => cyl(x, y, g.val(3.0, 12.0, false), z, g.val(5.0, 30.0, false)),
        2 => lying_x(y, z + 10.0, g.val(3.0, 9.0, false), x - 20.0, g.val(30.0, 70.0, false)),
        3 => tilted([x, y, z + 10.0], [g.val(-1.0, 1.0, false), g.val(-1.0, 1.0, false), 1.0], g.val(3.0, 8.0, false), -20.0, 20.0),
        4 => tapered(&circle(0.0, 0.0, g.val(6.0, 14.0, false)), g.val(10.0, 30.0, false), g.val(-8.0, 12.0, false)).unwrap().placed([x, y, z], X, Y, Z).unwrap(),
        5 => tapered(&rect(g.val(10.0, 30.0, false), g.val(10.0, 30.0, false)), g.val(10.0, 25.0, false), g.val(-5.0, 10.0, false)).unwrap().placed([x, y, z], X, Y, Z).unwrap(),
        6 => revolve(&[[0.0, 0.0], [g.val(6.0, 12.0, false), 0.0], [g.val(6.0, 12.0, false), g.val(8.0, 15.0, false)], [g.val(3.0, 6.0, false), 20.0], [0.0, g.val(22.0, 35.0, false)]]).map(|b| b.placed([x, y, z], X, Y, Z).unwrap()).unwrap_or_else(|_| cyl(x, y, 5.0, z, 10.0)),
        7 => helix(&[[10.0, 0.0], [14.0, 0.0], [14.0, 3.0], [10.0, 3.0]], 8.0, 2.0).unwrap().placed([0.0, 0.0, z], X, Y, Z).unwrap(),
        8 => twisted(&square(0.0, 0.0, g.val(8.0, 20.0, false)), &[], g.val(10.0, 30.0, false), g.val(20.0, 90.0, false)).unwrap().placed([0.0, 0.0, z], X, Y, Z).unwrap(),
        9 => {
            let mut p = prism(&rect(60.0, 40.0), &[], 10.0).unwrap();
            let _ = p.through_hole([g.val(10.0, 50.0, false), g.val(10.0, 30.0, false)], g.val(2.0, 8.0, false));
            p.placed([x - 20.0, y - 10.0, z], X, Y, Z).unwrap()
        }
        10 => {
            let c = unit([g.val(-1.0, 1.0, false), g.val(-1.0, 1.0, false), 1.0]);
            let c2 = unit(cross(c, X));
            let c3 = cross(c, c2);
            prism(&rect(g.val(10.0, 30.0, false), g.val(10.0, 30.0, false)), &[], g.val(5.0, 15.0, false)).unwrap().placed([x, y, z], c2, c3, c).unwrap()
        }
        11 => {
            let r = g.val(8.0, 16.0, false);
            prism(&circle(0.0, 0.0, r), &[circle(0.0, 0.0, r * 0.5)], g.val(5.0, 20.0, false)).unwrap().placed([x, y, z], X, Y, Z).unwrap()
        }
        12 => prism(&circle(0.0, 0.0, g.val(4.0, 10.0, false)), &[], g.val(20.0, 50.0, false)).unwrap().placed([x, y - 10.0, z + 8.0], Z, X, Y).unwrap(),
        _ => revolve(&[[0.0, 0.0], [g.val(8.0, 14.0, false), 0.0], [g.val(8.0, 14.0, false), 6.0], [0.0, 6.0]]).unwrap().placed([x, y, z], X, Y, Z).unwrap(),
    }
}

#[test]
fn t9_random_pairs_never_panic() {
    let mut g = Rng(0xD1B54A32D192ED03);
    let (mut ok, mut refused) = (0, std::collections::BTreeMap::<String, u32>::new());
    let mut bad: Vec<String> = Vec::new();
    for n in 0..2000 {
        let a = zoo(&mut g);
        let ka = LAST.load(std::sync::atomic::Ordering::Relaxed);
        let b = zoo(&mut g);
        let kb = LAST.load(std::sync::atomic::Ordering::Relaxed);
        let how = [Combine::Cut, Combine::Common, Combine::Fuse][g.pick(3)];
        match combine(&a, &b, how) {
            Ok(r) => {
                ok += 1;
                assert_eq!(r.check(), Ok(()), "pair {}", n);
                let (va, vb, vr) = (a.volume(), b.volume(), r.volume());
                assert!(vr > 0.0 && vr.is_finite(), "pair {}: volume {}", n, vr);
                match how {
                    Combine::Cut => assert!(vr <= va * (1.0 + 1e-9), "pair {}", n),
                    Combine::Common => assert!(vr <= va.min(vb) * (1.0 + 1e-9), "pair {}", n),
                    Combine::Fuse => assert!(vr >= va.max(vb) * (1.0 - 1e-9) && vr <= (va + vb) * (1.0 + 1e-9), "pair {}", n),
                }
                // the mesh of a result must be a closed surface, its volume the exact one
                let m = r.mesh(0.05);
                if std::panic::catch_unwind(|| assert_closed(&m)).is_err() {
                    std::fs::write(format!("/tmp/b11/t9_{}_a.step", n), a.step("a")).unwrap();
                    std::fs::write(format!("/tmp/b11/t9_{}_b.step", n), b.step("b")).unwrap();
                    bad.push(format!("pair {} kinds {} {} op {:?}", n, ka, kb, how as u8));
                }
            }
            Err(e) => *refused.entry(format!("{:?}", e)).or_default() += 1,
        }
    }
    println!("t9: 2000 random pairs: {} Ok, refused {:?}", ok, refused);
    assert!(bad.is_empty(), "meshes not closed: {:?}", bad);
}


#[test]
fn t10_cavity_and_judge_samples() {
    // a cylinder wholly inside the block: a closed cavity (a second shell)
    let p = tall_plate();
    let c = cyl(30.0, 20.0, 5.0, 5.0, 10.0);
    let r = combine(&p, &c, Combine::Cut).unwrap();
    good("t10_cavity", &r, 48000.0 - PI * 25.0 * 10.0);
    // a lying cylinder wholly inside
    let c = lying_x(20.0, 10.0, 4.0, 10.0, 30.0);
    let r = combine(&p, &c, Combine::Cut).unwrap();
    good("t10_cavity_lying", &r, 48000.0 - PI * 16.0 * 30.0);
    // face_at on the round results: the top face of a plate with a round pocket
    let plate10 = plate();
    let bore = cyl(30.0, 20.0, 5.0, 4.0, 10.0);
    let r = combine(&plate10, &bore, Combine::Cut).unwrap();
    assert!(r.face_at([5.0, 5.0, 10.0]).is_some());
    assert!(r.face_at([30.0, 20.0, 10.0]).is_none());
    assert!(r.face_at([30.0, 20.0, 4.0]).is_some());
    assert!(r.face_at([30.0, 24.9, 4.0]).is_some());
    assert!(r.face_at([30.0, 25.1, 4.0]).is_none());
}
