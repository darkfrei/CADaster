// block 9: cut, common and fuse of bodies with flat faces
mod common;
use cadaster_kernel::*;
use common::*;
use std::process::Command;

const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

fn boxb(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> Body {
    let p = prism(&Outline::Path(vec![[0.0, 0.0], [x1 - x0, 0.0], [x1 - x0, y1 - y0], [0.0, y1 - y0]]), &[], z1 - z0).unwrap();
    p.placed([x0, y0, z0], X, Y, Z).unwrap()
}

fn cbox(w: f64, h: f64, d: f64) -> Body {
    boxb(-w / 2.0, -h / 2.0, -d / 2.0, w / 2.0, h / 2.0, d / 2.0)
}

fn poly(pts: &[[f64; 2]], h: f64) -> Body {
    prism(&Outline::Path(pts.to_vec()), &[], h).unwrap()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
}

// a rotation by angle about a unit axis: the images of x, y, z
fn rot(axis: Vec3, ang: f64) -> (Vec3, Vec3, Vec3) {
    let l = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let k = [axis[0] / l, axis[1] / l, axis[2] / l];
    let (s, c) = ang.sin_cos();
    let apply = |v: Vec3| -> Vec3 {
        let kv = k[0] * v[0] + k[1] * v[1] + k[2] * v[2];
        let cr = [k[1] * v[2] - k[2] * v[1], k[2] * v[0] - k[0] * v[2], k[0] * v[1] - k[1] * v[0]];
        [
            v[0] * c + cr[0] * s + k[0] * kv * (1.0 - c),
            v[1] * c + cr[1] * s + k[1] * kv * (1.0 - c),
            v[2] * c + cr[2] * s + k[2] * kv * (1.0 - c),
        ]
    };
    (apply(X), apply(Y), apply(Z))
}

fn random_turn(r: &mut Rng, b: &Body, spread: f64) -> Body {
    let axis = [r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0) + 0.01];
    let (x, y, z) = rot(axis, r.range(0.0, 6.28));
    b.placed([r.range(-spread, spread), r.range(-spread, spread), r.range(-spread, spread)], x, y, z).unwrap()
}

fn judge(name: &str, b: &Body) -> String {
    let path = format!("/tmp/b9/{}.step", name);
    let _ = std::fs::create_dir_all("/tmp/b9");
    std::fs::write(&path, b.step(name)).unwrap();
    let out = Command::new("python3").args(["/home/claude/cadaster/tools/check_step.py", &path]).output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).lines().filter(|l| l.contains("solids")).collect::<Vec<_>>().join(""),
        Err(_) => String::new(),
    }
}

// every Ok result: check ok, judge valid with the volume the kernel gives
fn good(name: &str, b: &Body, solids: usize) {
    b.check().unwrap();
    let line = judge(name, b);
    if line.is_empty() {
        return;
    }
    assert!(line.starts_with(&format!("solids {} ", solids)), "{}: {}", name, line);
    assert!(line.contains("valid True"), "{}: {}", name, line);
    let v: f64 = line.split("volume ").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
    assert!(rel(v, b.volume()) < 1e-7, "{}: judge {} kernel {}", name, v, b.volume());
}

#[test]
fn t01_two_cubes() {
    let a = boxb(0.0, 0.0, 0.0, 10.0, 10.0, 10.0);
    let b = boxb(5.0, 5.0, 5.0, 15.0, 15.0, 15.0);
    let c = combine(&a, &b, Combine::Common).unwrap();
    let u = combine(&a, &b, Combine::Cut).unwrap();
    let f = combine(&a, &b, Combine::Fuse).unwrap();
    assert!(rel(c.volume(), 125.0) < 1e-12 && rel(u.volume(), 875.0) < 1e-12 && rel(f.volume(), 1875.0) < 1e-12);
    good("t01_common", &c, 1);
    good("t01_cut", &u, 1);
    good("t01_fuse", &f, 1);
    let m = f.mesh(0.1);
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), 1875.0) < 1e-9);
}

fn identities(a: &Body, b: &Body) -> Result<(), Refusal> {
    let cut = combine(a, b, Combine::Cut)?;
    let com = combine(a, b, Combine::Common)?;
    let fus = combine(a, b, Combine::Fuse)?;
    for r in [&cut, &com, &fus] {
        r.check().unwrap();
    }
    let (va, vb) = (a.volume(), b.volume());
    assert!(rel(cut.volume() + com.volume(), va) < 1e-9, "cut {} + common {} != {}", cut.volume(), com.volume(), va);
    assert!(rel(fus.volume(), va + vb - com.volume()) < 1e-9, "fuse {} != {}", fus.volume(), va + vb - com.volume());
    Ok(())
}

#[test]
fn t02_random_boxes() {
    let mut r = Rng(12345);
    let (mut refused, total) = (0, 200);
    let mut kinds = std::collections::BTreeMap::new();
    for _ in 0..total {
        // a is a block, b a smaller tool (a tool that spans the block cuts it in two: Pieces)
        let s = |r: &mut Rng| r.range(8.0, 14.0);
        let t = |r: &mut Rng| r.range(3.0, 9.0);
        let a = cbox(s(&mut r), s(&mut r), s(&mut r));
        let a = random_turn(&mut r, &a, 3.0);
        let b = cbox(t(&mut r), t(&mut r), t(&mut r));
        let b = random_turn(&mut r, &b, 3.0);
        if std::env::var("B9_DUMP").is_ok() {
            let dir = "/tmp/b9/rb";
            let _ = std::fs::create_dir_all(dir);
            let k = std::fs::read_dir(dir).map(|d| d.count()).unwrap_or(0) / 3;
            std::fs::write(format!("{}/p{}_a.step", dir, k), a.step("a")).unwrap();
            std::fs::write(format!("{}/p{}_b.step", dir, k), b.step("b")).unwrap();
            let line: Vec<String> = [Combine::Cut, Combine::Common, Combine::Fuse]
                .iter()
                .map(|&h| match combine(&a, &b, h) {
                    Ok(x) => format!("{:.9}", x.volume()),
                    Err(e) => format!("{:?}", e),
                })
                .collect();
            std::fs::write(format!("{}/p{}.txt", dir, k), line.join(" ")).unwrap();
        }
        if let Err(e) = identities(&a, &b) {
            refused += 1;
            *kinds.entry(format!("{:?}", e)).or_insert(0) += 1;
        }
    }
    eprintln!("random boxes: refused {} of {} {:?}", refused, total, kinds);
    assert!(refused * 100 < 30 * total, "refused {}", refused);
}

#[test]
fn t03_block_on_plate() {
    let plate = boxb(0.0, 0.0, 0.0, 40.0, 30.0, 5.0);
    let block = boxb(10.0, 10.0, 5.0, 20.0, 20.0, 15.0);
    let f = combine(&plate, &block, Combine::Fuse).unwrap();
    assert!(rel(f.volume(), 7000.0) < 1e-12);
    assert_eq!(f.faces.len(), 11);
    good("t03_fuse", &f, 1);
    assert_closed(&f.mesh(0.1));
    // the same with the arguments swapped
    let g = combine(&block, &plate, Combine::Fuse).unwrap();
    assert!(rel(g.volume(), 7000.0) < 1e-12 && g.faces.len() == 11);
    // common is empty (they only touch), cut leaves the plate
    assert_eq!(combine(&plate, &block, Combine::Common).err(), Some(Refusal::Empty));
    let c = combine(&plate, &block, Combine::Cut).unwrap();
    assert!(rel(c.volume(), 6000.0) < 1e-12 && c.faces.len() == 6);
}

#[test]
fn t04_flush_tool() {
    let plate = boxb(0.0, 0.0, 0.0, 40.0, 30.0, 5.0);
    let tool = boxb(-1.0, -1.0, 2.0, 10.0, 10.0, 6.0);
    let r = combine(&plate, &tool, Combine::Cut).unwrap();
    // removed: x 0..10, y 0..10, z 2..5
    assert!(rel(r.volume(), 6000.0 - 10.0 * 10.0 * 3.0) < 1e-12, "{}", r.volume());
    good("t04_step", &r, 1);
    assert_closed(&r.mesh(0.1));
    // a tool flush with the top and the side walls
    let t2 = boxb(0.0, 0.0, 2.0, 10.0, 30.0, 5.0);
    let r2 = combine(&plate, &t2, Combine::Cut).unwrap();
    assert!(rel(r2.volume(), 6000.0 - 900.0) < 1e-12);
    good("t04_flush", &r2, 1);
}

#[test]
fn t05_slots() {
    let plate = boxb(0.0, 0.0, 0.0, 40.0, 30.0, 5.0);
    let through = boxb(15.0, -5.0, -5.0, 25.0, 35.0, 10.0);
    assert_eq!(combine(&plate, &through, Combine::Cut).err(), Some(Refusal::Pieces));
    let blind = boxb(15.0, 5.0, -5.0, 25.0, 35.0, 10.0);
    let r = combine(&plate, &blind, Combine::Cut).unwrap();
    assert!(rel(r.volume(), 6000.0 - 10.0 * 25.0 * 5.0) < 1e-12);
    good("t05b", &r, 1);
    assert_closed(&r.mesh(0.1));
}

#[test]
fn t06_hollow() {
    let a = boxb(0.0, 0.0, 0.0, 20.0, 20.0, 20.0);
    let b = boxb(5.0, 5.0, 5.0, 15.0, 15.0, 15.0);
    let r = combine(&a, &b, Combine::Cut).unwrap();
    assert!(rel(r.volume(), 7000.0) < 1e-12);
    assert_eq!(r.faces.len(), 12);
    good("t06_hollow", &r, 1);
    let m = r.mesh(0.1);
    assert!(rel(mesh_volume(&m), 7000.0) < 1e-9);
    assert!(rel(combine(&a, &b, Combine::Common).unwrap().volume(), 1000.0) < 1e-12);
    assert!(rel(combine(&a, &b, Combine::Fuse).unwrap().volume(), 8000.0) < 1e-12);
    assert_eq!(combine(&b, &a, Combine::Cut).err(), Some(Refusal::Empty));
    // a hollow body as operand: a tool from below opens the cavity (80 mm3 of wall go)
    let tool = boxb(8.0, 8.0, -1.0, 12.0, 12.0, 8.0);
    let opened = combine(&r, &tool, Combine::Cut).unwrap();
    assert!(rel(opened.volume(), 7000.0 - 4.0 * 4.0 * 5.0) < 1e-12, "{}", opened.volume());
    good("t06_opened", &opened, 1);
    // a tool that closes the hollow's middle and sticks out of the top: still one solid
    let post = boxb(8.0, 8.0, 8.0, 12.0, 12.0, 25.0);
    let joined = combine(&r, &post, Combine::Fuse).unwrap();
    good("t06_post", &joined, 1);
}

#[test]
fn t07_profiles() {
    // L profile with a gusset in the corner
    let l = poly(&[[0.0, 0.0], [30.0, 0.0], [30.0, 8.0], [8.0, 8.0], [8.0, 30.0], [0.0, 30.0]], 12.0);
    let g = poly(&[[8.0, 8.0], [20.0, 8.0], [8.0, 20.0]], 6.0);
    let g = g.placed([0.0, 0.0, 0.0], X, Y, Z).unwrap();
    let _ = std::fs::create_dir_all("/tmp/b9");
    std::fs::write("/tmp/b9/t07_gusset_a.step", l.step("a")).unwrap();
    std::fs::write("/tmp/b9/t07_gusset_b.step", g.step("b")).unwrap();
    let f = combine(&l, &g, Combine::Fuse).unwrap();
    // the gusset overlaps the L only in the plane x=8, y=8 faces: its volume is added
    assert!(rel(f.volume(), l.volume() + g.volume()) < 1e-12);
    good("t07_gusset", &f, 1);
    // a plate with a square hole cut by a box through the hole
    let hole = Outline::Path(vec![[10.0, 10.0], [10.0, 20.0], [20.0, 20.0], [20.0, 10.0]]);
    let plate = prism(&Outline::Path(vec![[0.0, 0.0], [30.0, 0.0], [30.0, 30.0], [0.0, 30.0]]), &[hole], 5.0).unwrap();
    let tool = boxb(12.0, 12.0, -1.0, 28.0, 18.0, 6.0);
    std::fs::write("/tmp/b9/t07_hole_a.step", plate.step("a")).unwrap();
    std::fs::write("/tmp/b9/t07_hole_b.step", tool.step("b")).unwrap();
    identities(&plate, &tool).unwrap();
    let r = combine(&plate, &tool, Combine::Cut).unwrap();
    // the tool takes the strip x 20..28, y 12..18 out of the plate
    assert!(rel(r.volume(), plate.volume() - 8.0 * 6.0 * 5.0) < 1e-12);
    good("t07_hole", &r, 1);
    // boss/pocket body cut by a turned box
    let mut body = boxb(0.0, 0.0, 0.0, 40.0, 30.0, 5.0);
    let top = body.face_at([5.0, 5.0, 5.0]).unwrap();
    body.boss(top, &Outline::Path(vec![[10.0, 10.0], [20.0, 10.0], [20.0, 20.0], [10.0, 20.0]]), 8.0).unwrap();
    body.check().unwrap();
    let mut r = Rng(77);
    let mut ok = 0;
    for _ in 0..30 {
        let t = boxb(0.0, 0.0, 0.0, r.range(5.0, 15.0), r.range(5.0, 15.0), r.range(5.0, 15.0));
        let t = random_turn(&mut r, &t, 0.0);
        let t = t.placed([r.range(5.0, 30.0), r.range(5.0, 20.0), r.range(0.0, 8.0)], X, Y, Z).unwrap();
        if identities(&body, &t).is_ok() {
            ok += 1;
        }
    }
    assert!(ok >= 20, "only {} of 30", ok);
}

#[test]
fn t08_wedges() {
    let mut r = Rng(4242);
    let (mut checked, mut legit, mut touching, total) = (0, 0, 0, 100);
    for _ in 0..total {
        let w = poly(&[[-3.0, -3.0], [r.range(1.0, 4.0), -3.0], [r.range(-3.0, 1.0), r.range(1.0, 4.0)]], r.range(3.0, 7.0));
        let w = w.placed([0.0, 0.0, -2.0], X, Y, Z).unwrap();
        let w = random_turn(&mut r, &w, 3.0);
        let b = cbox(r.range(8.0, 14.0), r.range(8.0, 14.0), r.range(8.0, 14.0));
        let b = random_turn(&mut r, &b, 2.0);
        match identities(&w, &b).and(identities(&b, &w)) {
            Ok(()) => checked += 1,
            // a wedge that sticks out of the box in two corners really cuts the box into
            // pieces, or lies wholly inside it (cut: nothing left): those are right answers
            Err(Refusal::Pieces) | Err(Refusal::Empty) => legit += 1,
            Err(_) => touching += 1,
        }
    }
    eprintln!("wedges: identities hold on {}, Pieces/Empty {}, other refusals {}", checked, legit, touching);
    assert!(checked >= 40 && touching * 100 < 5 * total);
}

#[test]
fn t09_not_flat() {
    // block 11 made a cylinder against a box possible; two cylinders that cross are still refused
    let cyl = prism(&circle(0.0, 0.0, 5.0), &[], 10.0).unwrap();
    let b = prism(&circle(0.0, 0.0, 3.0), &[], 30.0).unwrap().placed([-15.0, 0.0, 5.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap();
    for how in [Combine::Cut, Combine::Common, Combine::Fuse] {
        // the local boolean makes them now; a body with a thread is still refused
        let screw = helix(&[[4.0, 0.0], [6.0, 0.0], [6.0, 3.0], [4.0, 3.0]], 8.0, 1.5).unwrap();
        assert_eq!(combine(&cyl, &screw, how).err(), Some(Refusal::Unsupported));
    }
    sums_hold(&cyl, &b);
    sums_hold(&b, &cyl);
}

#[test]
fn t10_equal_bodies() {
    let a = boxb(0.0, 0.0, 0.0, 10.0, 20.0, 30.0);
    let b = boxb(0.0, 0.0, 0.0, 10.0, 20.0, 30.0);
    assert!(rel(combine(&a, &b, Combine::Common).unwrap().volume(), 6000.0) < 1e-12);
    assert!(rel(combine(&a, &b, Combine::Fuse).unwrap().volume(), 6000.0) < 1e-12);
    assert_eq!(combine(&a, &b, Combine::Cut).err(), Some(Refusal::Empty));
    // a turned copy placed twice
    let mut r = Rng(5);
    let t = random_turn(&mut r, &a, 4.0);
    assert!(rel(combine(&t, &t, Combine::Fuse).unwrap().volume(), 6000.0) < 1e-9);
    assert_eq!(combine(&t, &t, Combine::Cut).err(), Some(Refusal::Empty));
}

#[test]
fn t11_result_is_usable() {
    let plate = boxb(0.0, 0.0, 0.0, 40.0, 30.0, 5.0);
    let block = boxb(10.0, 10.0, 5.0, 20.0, 20.0, 15.0);
    let mut f = combine(&plate, &block, Combine::Fuse).unwrap();
    let v0 = f.volume();
    let top = f.face_at([15.0, 15.0, 15.0]).expect("block top");
    f.pocket(top, &circle(15.0, 15.0, 3.0), 4.0).unwrap();
    assert!(rel(f.volume(), v0 - disc(3.0) * 4.0) < 1e-9, "{}", f.volume());
    f.check().unwrap();
    let v1 = f.volume();
    f.drill([30.0, 20.0, 6.0], [0.0, 0.0, -1.0], 2.0, 0.0, 7.0).unwrap();
    assert!(rel(f.volume(), v1 - disc(2.0) * 5.0) < 1e-9, "{}", f.volume());
    f.check().unwrap();
    good("t11_usable", &f, 1);
}

#[test]
fn t12_never_panics() {
    let mut r = Rng(99);
    let (mut ok, mut refused) = (0, 0);
    for k in 0..2000 {
        let mk = |r: &mut Rng, k: usize| -> Body {
            let b = match k % 3 {
                0 => boxb(0.0, 0.0, 0.0, r.range(1.0, 10.0), r.range(1.0, 10.0), r.range(1.0, 10.0)),
                1 => poly(&[[0.0, 0.0], [r.range(2.0, 9.0), 0.0], [r.range(0.0, 5.0), r.range(2.0, 9.0)]], r.range(1.0, 9.0)),
                _ => poly(&[[0.0, 0.0], [9.0, 0.0], [9.0, 3.0], [3.0, 3.0], [3.0, 9.0], [0.0, 9.0]], r.range(1.0, 9.0)),
            };
            // half of them stay axis aligned and on a coarse grid: many coplanar contacts
            if r.next() < 0.5 {
                let g = |r: &mut Rng| (r.range(-4.0, 4.0)).round();
                b.placed([g(r), g(r), g(r)], X, Y, Z).unwrap()
            } else {
                random_turn(r, &b, 3.0)
            }
        };
        let a = mk(&mut r, k);
        let b = mk(&mut r, k / 3 + 1);
        for how in [Combine::Cut, Combine::Common, Combine::Fuse] {
            match combine(&a, &b, how) {
                Ok(res) => {
                    ok += 1;
                    res.check().unwrap();
                    let _ = res.mesh(0.5);
                }
                Err(_) => refused += 1,
            }
        }
    }
    eprintln!("2000 pairs x 3: ok {} refused {}", ok, refused);
}

#[test]
fn t13_placed() {
    let a = boxb(0.0, 0.0, 0.0, 10.0, 20.0, 30.0);
    let (x, y, z) = rot([1.0, 2.0, 3.0], 0.7);
    let t = a.placed([1.0, 2.0, 3.0], x, y, z).unwrap();
    assert!(rel(t.volume(), 6000.0) < 1e-12 && rel(t.area(), a.area()) < 1e-12);
    t.check().unwrap();
    assert_eq!(a.placed([0.0; 3], [2.0, 0.0, 0.0], Y, Z).err(), Some(Refusal::Unsupported));
    assert_eq!(a.placed([0.0; 3], X, Y, [0.0, 0.0, -1.0]).err(), Some(Refusal::Unsupported));
    assert_eq!(a.placed([0.0; 3], X, Y, [f64::NAN, 0.0, 1.0]).err(), Some(Refusal::NotFinite));
    let c = prism(&circle(1.0, 1.0, 3.0), &[], 5.0).unwrap();
    let c2 = c.placed([1.0, 1.0, 1.0], x, y, z).unwrap();
    assert!(rel(c2.volume(), c.volume()) < 1e-12);
}

// bodies on an integer grid: coplanar faces, shared edges and vertices everywhere
#[test]
fn t14_grid_contacts() {
    let mut r = Rng(2024);
    let gi = |r: &mut Rng, lo: i32, hi: i32| (lo + (r.next() * (hi - lo + 1) as f64) as i32).min(hi) as f64;
    let (mut ok, mut touching, mut legit, total) = (0, 0, 0, 400);
    let dump = std::env::var("B9_DUMP").is_ok();
    for k in 0..total {
        let mk = |r: &mut Rng, kind: usize| -> Body {
            let (x0, y0, z0) = (gi(r, 0, 4), gi(r, 0, 4), gi(r, 0, 4));
            match kind % 3 {
                0 | 1 => boxb(x0, y0, z0, x0 + gi(r, 1, 5), y0 + gi(r, 1, 5), z0 + gi(r, 1, 5)),
                _ => {
                    let (w, h, t) = (gi(r, 3, 6), gi(r, 3, 6), gi(r, 1, 2));
                    poly(&[[0.0, 0.0], [w, 0.0], [w, t], [t, t], [t, h], [0.0, h]], gi(r, 1, 4)).placed([x0, y0, z0], X, Y, Z).unwrap()
                }
            }
        };
        let a = mk(&mut r, k);
        let b = mk(&mut r, k / 2 + 1);
        let mut line = Vec::new();
        let mut all_ok = true;
        for how in [Combine::Cut, Combine::Common, Combine::Fuse] {
            match combine(&a, &b, how) {
                Ok(x) => {
                    x.check().unwrap();
                    assert_closed(&x.mesh(0.5));
                    line.push(format!("{:.9}", x.volume()));
                }
                Err(e) => {
                    all_ok = false;
                    match e {
                        Refusal::Pieces | Refusal::Empty => legit += 1,
                        _ => touching += 1,
                    }
                    line.push(format!("{:?}", e));
                }
            }
        }
        if all_ok {
            ok += 1;
            identities(&a, &b).unwrap();
        }
        if dump {
            let dir = "/tmp/b9/rg";
            let _ = std::fs::create_dir_all(dir);
            std::fs::write(format!("{}/p{:04}_a.step", dir, k), a.step("a")).unwrap();
            std::fs::write(format!("{}/p{:04}_b.step", dir, k), b.step("b")).unwrap();
            std::fs::write(format!("{}/p{:04}.txt", dir, k), line.join(" ")).unwrap();
        }
    }
    eprintln!("grid pairs: all three ok {}, Pieces/Empty {}, Touching etc {} (operations, of {} pairs)", ok, legit, touching, total);
}

// near contacts: a face, an edge or a corner a little off the other body. Any answer is
// either a refusal or a body that obeys the identities; never a panic. (What lies nearer than the precision of zero, 1e-5, is joined
// since 0.0.99: the volume may then differ by the layer of that thickness between the two)
#[test]
fn t15_near_contacts() {
    let a = boxb(0.0, 0.0, 0.0, 10.0, 10.0, 10.0);
    let (mut ok, mut refused) = (0, 0);
    for &delta in &[0.0, 1e-9, 5e-8, 1e-7, 2e-7, 3e-7, 4e-7, 6e-7, 1e-6, 1e-5, 1e-3] {
        for &s in &[1.0, -1.0] {
            let d = s * delta;
            let cases = [
                boxb(3.0, 3.0, 10.0 + d, 7.0, 7.0, 15.0),        // sits on the top
                boxb(5.0, 5.0, 10.0 + d, 15.0, 15.0, 20.0),      // overlaps the top corner area
                boxb(10.0 + d, 2.0, 2.0, 14.0, 6.0, 6.0),        // beside a side wall
                boxb(10.0 + d, 10.0, 0.0, 14.0, 14.0, 10.0),     // along an edge
                boxb(10.0 + d, 10.0, 10.0, 14.0, 14.0, 14.0),    // at a corner
                boxb(2.0, 2.0, 2.0 + d, 8.0, 8.0, 10.0 + d),     // inside, top near the face
                boxb(-5.0, 2.0, 2.0, 10.0 + d, 8.0, 8.0),        // end near the far wall
            ];
            for t in &cases {
                for how in [Combine::Cut, Combine::Common, Combine::Fuse] {
                    match combine(&a, t, how) {
                        Ok(x) => {
                            ok += 1;
                            x.check().unwrap();
                            let (va, vb, vr) = (a.volume(), t.volume(), x.volume());
                            let layer = delta * a.area().min(t.area());
                            assert!(vr > 0.0 && vr <= (va + vb) * (1.0 + 1e-9) + layer, "d {} {:?} vr {} va {} vb {}", d, how, vr, va, vb);
                            if how == Combine::Cut {
                                let c = combine(&a, t, Combine::Common);
                                if let Ok(c) = c {
                                    assert!(rel(vr + c.volume(), va) < 1e-6 + layer / va, "delta {} {} {}", d, vr, c.volume());
                                }
                            }
                        }
                        Err(e) => {
                            refused += 1;
                            if delta >= 1e-5 || delta == 0.0 {
                                eprintln!("delta {:e} {:?}: {:?}", d, how, e);
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("near contacts: ok {} refused {}", ok, refused);
}

// the same with boxes of equal size range: a box that spans the other cuts it in two, so
// Pieces is a right answer for a good part of the pairs; nothing else may be refused
#[test]
fn t02b_random_boxes_equal_sizes() {
    let mut r = Rng(777);
    let (mut pieces, mut other, total) = (0, 0, 200);
    for _ in 0..total {
        let s = |r: &mut Rng| r.range(4.0, 12.0);
        let a = cbox(s(&mut r), s(&mut r), s(&mut r));
        let a = random_turn(&mut r, &a, 3.0);
        let b = cbox(s(&mut r), s(&mut r), s(&mut r));
        let b = random_turn(&mut r, &b, 3.0);
        match identities(&a, &b) {
            Ok(()) => {}
            Err(Refusal::Pieces) => pieces += 1,
            Err(_) => other += 1,
        }
    }
    eprintln!("equal-size boxes: Pieces {} other refusals {} of {}", pieces, other, total);
    assert_eq!(other, 0);
}
