// block 12: a sheet with flanges bent on chosen sides (`folded`, `develop`)
mod common;
use cadaster_kernel::{develop, folded, Body, Flange, Refusal};
use common::*;
use std::f64::consts::PI;

fn judge(b: &Body, name: &str) -> String {
    let path = format!("/tmp/b12/{}.step", name);
    std::fs::write(&path, b.step(name)).unwrap();
    let out = std::process::Command::new("python3")
        .args(["/home/claude/cadaster/tools/check_step.py", &path])
        .output()
        .expect("python3");
    String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.contains("solids")).collect::<Vec<_>>().join("")
}

fn rect_pts(w: f64, h: f64) -> Vec<[f64; 2]> {
    vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]]
}

fn flange(side: usize, from: f64, to: f64, angle: f64, radius: f64, outline: Vec<[f64; 2]>, flanges: Vec<Flange>) -> Flange {
    Flange { side, from, to, angle, radius, outline, flanges }
}

// a wall: the rectangle from..to wide and h high
fn wall(side: usize, from: f64, to: f64, angle: f64, radius: f64, h: f64) -> Flange {
    flange(side, from, to, angle, radius, vec![[from, 0.0], [to, 0.0], [to, h], [from, h]], vec![])
}

fn area_of(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1]).sum::<f64>().abs() / 2.0
}

// the volume of the specification
fn formula(base: &[[f64; 2]], t: f64, fl: &[Flange]) -> f64 {
    fn walk(fl: &[Flange], t: f64, area: &mut f64, bends: &mut f64) {
        for f in fl {
            *area += area_of(&f.outline);
            *bends += f.angle.abs().to_radians() * (f.radius + t / 2.0) * t * (f.to - f.from);
            walk(&f.flanges, t, area, bends);
        }
    }
    let (mut a, mut b) = (area_of(base), 0.0);
    walk(fl, t, &mut a, &mut b);
    t * a + b
}

fn judged(b: &Body, name: &str, volume: f64) {
    b.check().unwrap();
    let line = judge(b, name);
    println!("JUDGE {} {} expected {:.9} kernel {:.9} kernel area {:.9}", name, line, volume, b.volume(), b.area());
    assert!(line.contains("solids 1 "), "{}: {}", name, line);
    assert!(line.contains("valid True"), "{}: {}", name, line);
    let v: f64 = line.split("volume ").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
    assert!((v - volume).abs() <= 1e-6 * volume, "{}: judge volume {} vs {}", name, v, volume);
    assert!(rel(b.volume(), volume) <= 1e-9, "{}: kernel volume {} vs {}", name, b.volume(), volume);
    let ja: f64 = line.split("area ").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
    assert!((ja - b.area()).abs() <= 5e-8 * ja, "{}: judge area {} vs kernel {}", name, ja, b.area());
}


fn plate() -> Vec<[f64; 2]> {
    rect_pts(100.0, 60.0)
}

// 1. one flange on a side of a plate
#[test]
fn one_flange() {
    let base = plate();
    let mut cases: Vec<(String, Flange)> = Vec::new();
    for a in [90.0, 60.0, 120.0, -90.0, 30.0, -45.0, 150.0] {
        cases.push((format!("one_{}", a), wall(0, 0.0, 100.0, a, 2.0, 30.0)));
    }
    cases.push(("one_part".into(), wall(0, 20.0, 80.0, 90.0, 2.0, 30.0)));
    cases.push(("one_trapezoid".into(), flange(0, 20.0, 80.0, 90.0, 2.0, vec![[20.0, 0.0], [80.0, 0.0], [95.0, 30.0], [5.0, 30.0]], vec![])));
    // the other sides, and a side that is not the first
    cases.push(("one_side1".into(), wall(1, 0.0, 60.0, 90.0, 2.0, 30.0)));
    cases.push(("one_side2".into(), wall(2, 10.0, 90.0, -70.0, 3.0, 20.0)));
    for (name, f) in cases {
        let fl = vec![f];
        let b = folded(&base, 2.0, &fl).unwrap_or_else(|e| panic!("{}: {:?}", name, e));
        judged(&b, &name, formula(&base, 2.0, &fl));
    }
}

// the flat plate of the first case has the faces we expect: merged end faces
#[test]
fn faces_are_merged() {
    let base = plate();
    let fl = vec![wall(0, 0.0, 100.0, 90.0, 2.0, 30.0)];
    let b = folded(&base, 2.0, &fl).unwrap();
    // plate: upper, lower, two ends (merged with the end of the bend and of the wall), side y = 60;
    // wall: upper, lower, top end; bend: two cylinders
    assert_eq!(b.faces.len(), 10);
    let mut seen = std::collections::HashSet::new();
    for f in &b.faces {
        if let cadaster_kernel::Surface::Plane { origin, normal } = &f.surface {
            let d = origin[0] * normal[0] + origin[1] * normal[1] + origin[2] * normal[2];
            let key = (
                (normal[0] * 1e6).round() as i64,
                (normal[1] * 1e6).round() as i64,
                (normal[2] * 1e6).round() as i64,
                (d * 1e6).round() as i64,
            );
            assert!(seen.insert(key), "two faces in one plane");
        }
    }
}

// 2. a Z flange: the rim is parallel to the plate at the height computed by hand
#[test]
fn z_flange() {
    let base = plate();
    let (t, r, a) = (2.0, 2.0, 60f64.to_radians());
    let rim = flange(2, 0.0, 100.0, -60.0, 2.0, vec![[0.0, 0.0], [100.0, 0.0], [100.0, 15.0], [0.0, 15.0]], vec![]);
    let fl = vec![flange(0, 0.0, 100.0, 60.0, 2.0, vec![[0.0, 0.0], [100.0, 0.0], [100.0, 30.0], [0.0, 30.0]], vec![rim])];
    let b = folded(&base, t, &fl).unwrap();
    judged(&b, "z_flange", formula(&base, t, &fl));
    // the lower face of the rim: wall start + wall + the second bend
    let z_low = (t + r) - (t + r) * a.cos() + 30.0 * a.sin() + r * (1.0 - a.cos());
    let z_up = z_low + t;
    let mut found_up = 0;
    let mut found_low = 0;
    for f in &b.faces {
        if let cadaster_kernel::Surface::Plane { origin, normal } = &f.surface {
            if normal[0].abs() < 1e-12 && normal[1].abs() < 1e-12 {
                if (normal[2] - 1.0).abs() < 1e-12 && (origin[2] - z_up).abs() < 1e-9 {
                    found_up += 1;
                }
                if (normal[2] + 1.0).abs() < 1e-12 && (origin[2] - z_low).abs() < 1e-9 {
                    found_low += 1;
                }
            }
        }
    }
    assert_eq!((found_up, found_low), (1, 1), "rim faces at {} and {}", z_up, z_low);
    // face_at finds the upper face of the rim (y from the start of the rim, 7.5 into it) and the top of the plate
    let y_start = -((t + r) * a.sin() + 30.0 * a.cos() + r * a.sin());
    let rim_up = b.face_at([50.0, y_start - 7.5, z_up]).expect("the upper face of the rim");
    let rim_low = b.face_at([50.0, y_start - 7.5, z_low]).expect("the lower face of the rim");
    assert_ne!(rim_up, rim_low);
    assert!(b.face_at([50.0, y_start - 7.5, z_up + 0.5]).is_none());
    assert!(b.face_at([50.0, 30.0, 2.0]).is_some());
}

// 3. flanges on all four sides: an open box with relief at the corners
#[test]
fn open_box() {
    let base = plate();
    let lens = [100.0, 60.0, 100.0, 60.0];
    let fl: Vec<Flange> = (0..4).map(|i| wall(i, 6.0, lens[i] - 6.0, 90.0, 2.0, 25.0)).collect();
    let b = folded(&base, 2.0, &fl).unwrap();
    judged(&b, "open_box", formula(&base, 2.0, &fl));
}

// the plate and flanges of the owner
fn owner() -> (Vec<[f64; 2]>, Vec<Flange>) {
    let base = rect_pts(2000.0, 400.0);
    // the side at x = 0 is side 3, from (0, 400) to (0, 0): s runs down, 20..380
    let rim = |len: f64, ang: f64| flange(2, 0.0, len, ang, 10.0, vec![[0.0, 0.0], [len, 0.0], [len, 50.0], [0.0, 50.0]], vec![]);
    let left = flange(3, 20.0, 380.0, 60.0, 10.0, vec![[20.0, 0.0], [380.0, 0.0], [380.0, 250.0], [20.0, 250.0]], vec![rim(360.0, -60.0)]);
    let front = flange(0, 30.0, 1980.0, 70.0, 10.0, vec![[30.0, 0.0], [1980.0, 0.0], [1980.0, 240.0], [30.0, 240.0]], vec![rim(1950.0, -70.0)]);
    // the side at y = 400 is side 2, from (2000, 400) to (0, 400): x from 30 to 1980 is s from 20 to 1970
    let back = wall(2, 20.0, 1970.0, 90.0, 10.0, 240.0);
    (base, vec![left, front, back])
}

// 4. the owner's shape with square ends
#[test]
fn owners_shape() {
    let (base, fl) = owner();
    let b = folded(&base, 4.0, &fl).unwrap();
    judged(&b, "owner", formula(&base, 4.0, &fl));
}

// 5. neighbouring walls that run into each other
fn corner_walls(from0: f64, to0: f64, from1: f64, to1: f64, out0: Vec<[f64; 2]>, out1: Vec<[f64; 2]>) -> Vec<Flange> {
    vec![
        flange(0, from0, to0, 90.0, 2.0, out0, vec![]),
        flange(1, from1, to1, 90.0, 2.0, out1, vec![]),
    ]
}

fn rect_out(from: f64, to: f64, h: f64) -> Vec<[f64; 2]> {
    vec![[from, 0.0], [to, 0.0], [to, h], [from, h]]
}

#[test]
fn walls_run_into_each_other() {
    let base = rect_pts(100.0, 100.0);
    // full length: the bends collide at the corner
    let fl = corner_walls(0.0, 100.0, 0.0, 100.0, rect_out(0.0, 100.0, 30.0), rect_out(0.0, 100.0, 30.0));
    assert_eq!(folded(&base, 2.0, &fl).unwrap_err(), Refusal::SelfOverlap);
    // with relief
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, rect_out(6.0, 94.0, 30.0), rect_out(6.0, 94.0, 30.0));
    let b = folded(&base, 2.0, &fl).unwrap();
    judged(&b, "corner_relief", formula(&base, 2.0, &fl));
    // widened until the walls collide above the bends: wall 0 towards x = 100, wall 1 towards y = 0
    let out0 = |d: f64| vec![[6.0, 0.0], [94.0, 0.0], [94.0 + d, 60.0], [6.0, 60.0]];
    let out1 = |d: f64| vec![[6.0, 0.0], [94.0, 0.0], [94.0, 60.0], [6.0 - d, 60.0]];
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, out0(20.0), out1(20.0));
    assert_eq!(folded(&base, 2.0, &fl).unwrap_err(), Refusal::SelfOverlap);
    // 0.2 mm short of each other: wall 0 reaches x = 101.8, wall 1 starts at x = 102
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, out0(7.8), out1(7.8));
    let b = folded(&base, 2.0, &fl).unwrap();
    judged(&b, "corner_short", formula(&base, 2.0, &fl));
    // and 0.2 mm into each other
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, out0(8.2), out1(8.2));
    assert_eq!(folded(&base, 2.0, &fl).unwrap_err(), Refusal::SelfOverlap);
}

// a wall that bends back over the plate: far enough away it is fine (the inside of the bend
// keeps the sheet 2 (radius + thickness) above the plate), a hem that reaches the plate is not
#[test]
fn wall_touches_plate() {
    let base = plate();
    let fl = vec![wall(0, 0.0, 100.0, 179.9, 2.0, 30.0)];
    let b = folded(&base, 2.0, &fl).unwrap();
    judged(&b, "flat_over", formula(&base, 2.0, &fl));
    let hem = |angle: f64, h: f64| {
        let mut f = wall(0, 0.0, 100.0, 90.0, 2.0, 30.0);
        f.flanges.push(flange(2, 0.0, 100.0, angle, 2.0, rect_out(0.0, 100.0, h), vec![]));
        vec![f]
    };
    // 90 degrees: the rim lies over the plate, in the air
    assert!(folded(&base, 2.0, &hem(90.0, 40.0)).is_ok());
    // 170 degrees: a hem that goes down the inside of the wall; long enough it pierces the plate
    assert!(folded(&base, 2.0, &hem(170.0, 20.0)).is_ok());
    assert_eq!(folded(&base, 2.0, &hem(170.0, 40.0)).unwrap_err(), Refusal::SelfOverlap);
    assert_eq!(folded(&base, 2.0, &hem(160.0, 40.0)).unwrap_err(), Refusal::SelfOverlap);
}

// 6. refusals
#[test]
fn refusals() {
    let base = plate();
    let ok = || wall(0, 0.0, 100.0, 90.0, 2.0, 30.0);
    assert!(folded(&base, 2.0, &[ok()]).is_ok());
    let r = |b: &[[f64; 2]], t: f64, f: Vec<Flange>| folded(b, t, &f).unwrap_err();
    // NotFinite
    assert_eq!(r(&base, f64::NAN, vec![ok()]), Refusal::NotFinite);
    assert_eq!(r(&base, f64::INFINITY, vec![ok()]), Refusal::NotFinite);
    let mut f = ok();
    f.radius = f64::NAN;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::NotFinite);
    let mut f = ok();
    f.from = f64::NAN;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::NotFinite);
    let mut f = ok();
    f.to = f64::INFINITY;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::NotFinite);
    let mut f = ok();
    f.angle = f64::NAN;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::NotFinite);
    let mut f = ok();
    f.outline[2][1] = f64::INFINITY;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::NotFinite);
    let mut b2 = base.clone();
    b2[1][0] = f64::NAN;
    assert_eq!(r(&b2, 2.0, vec![ok()]), Refusal::NotFinite);
    // a nested flange with a bad number
    let mut f = ok();
    f.flanges.push(flange(2, 0.0, 100.0, 90.0, f64::NAN, rect_out(0.0, 100.0, 10.0), vec![]));
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::NotFinite);
    // NotPositive
    assert_eq!(r(&base, 0.0, vec![ok()]), Refusal::NotPositive);
    assert_eq!(r(&base, -1.0, vec![ok()]), Refusal::NotPositive);
    let mut f = ok();
    f.radius = 0.0;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::NotPositive);
    let mut f = ok();
    f.radius = -3.0;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::NotPositive);
    let mut f = ok();
    f.to = f.from;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::NotPositive);
    let mut f = ok();
    f.from = 50.0;
    f.to = 40.0;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::NotPositive);
    // the outline refusals of prism: base and outlines
    assert_eq!(r(&base[..2], 2.0, vec![]), Refusal::TooFewPoints);
    let bow = [[0.0, 0.0], [100.0, 60.0], [100.0, 0.0], [0.0, 60.0]];
    assert_eq!(r(&bow, 2.0, vec![]), Refusal::SelfCrossing);
    let dup = [[0.0, 0.0], [0.0, 0.0], [100.0, 0.0], [100.0, 60.0]];
    assert_eq!(r(&dup, 2.0, vec![]), Refusal::ZeroLengthSide);
    let flat = [[0.0, 0.0], [50.0, 0.0], [100.0, 0.0]];
    assert_eq!(r(&flat, 2.0, vec![]), Refusal::SelfCrossing);
    let mut f = ok();
    f.outline = vec![[0.0, 0.0], [100.0, 0.0]];
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::TooFewPoints);
    let mut f = ok();
    f.outline = vec![[0.0, 0.0], [100.0, 0.0], [0.0, 30.0], [100.0, 30.0]];
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::SelfCrossing);
    let mut f = ok();
    f.outline = vec![[0.0, 0.0], [100.0, 0.0], [100.0, 0.0], [0.0, 30.0]];
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::ZeroLengthSide);
    let mut f = ok();
    f.flanges.push(flange(2, 0.0, 100.0, 90.0, 2.0, vec![[0.0, 0.0], [100.0, 0.0], [100.0, 0.0]], vec![]));
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::ZeroLengthSide);
    // Unsupported
    let mut f = ok();
    f.side = 4;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    let mut f = ok();
    f.from = -1.0;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    let mut f = ok();
    f.to = 100.5;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    for a in [0.0, 180.0, -180.0, 181.0, 270.0, 360.0] {
        let mut f = ok();
        f.angle = a;
        assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported, "angle {}", a);
    }
    // an outline without the side (from, 0)-(to, 0)
    let mut f = ok();
    f.outline = rect_out(0.0, 90.0, 30.0);
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    let mut f = ok();
    f.outline = vec![[0.0, 5.0], [100.0, 5.0], [100.0, 30.0], [0.0, 30.0]];
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    // another point at w <= 0
    let mut f = ok();
    f.outline = vec![[0.0, 0.0], [100.0, 0.0], [120.0, -10.0], [120.0, 30.0], [0.0, 30.0]];
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    let mut f = ok();
    f.outline = vec![[0.0, 0.0], [100.0, 0.0], [120.0, 0.0], [120.0, 30.0], [0.0, 30.0]];
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    // a point in the middle of the joint side: the side is not exactly the bend
    let mut f = ok();
    f.outline = vec![[0.0, 0.0], [50.0, 0.0], [100.0, 0.0], [100.0, 30.0], [0.0, 30.0]];
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    // two flanges whose bends share more than a point
    assert_eq!(r(&base, 2.0, vec![wall(0, 0.0, 60.0, 90.0, 2.0, 20.0), wall(0, 50.0, 100.0, 90.0, 2.0, 20.0)]), Refusal::Unsupported);
    assert_eq!(r(&base, 2.0, vec![wall(0, 0.0, 100.0, 90.0, 2.0, 20.0), wall(0, 10.0, 20.0, 45.0, 2.0, 20.0)]), Refusal::Unsupported);
    // nested: a side out of range
    let mut f = ok();
    f.flanges.push(flange(9, 0.0, 100.0, 90.0, 2.0, rect_out(0.0, 100.0, 10.0), vec![]));
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    // nothing grows from the joint side of a piece (side 0 of the outline of ok())
    let mut f = ok();
    f.flanges.push(flange(0, 10.0, 90.0, 90.0, 2.0, rect_out(10.0, 90.0, 10.0), vec![]));
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    // a flange on a side that does not carry the whole polygon on one side: the notch of an L
    let l_plate = [[0.0, 0.0], [100.0, 0.0], [100.0, 50.0], [50.0, 50.0], [50.0, 100.0], [0.0, 100.0]];
    assert!(folded(&l_plate, 2.0, &[wall(0, 0.0, 100.0, 90.0, 2.0, 20.0)]).is_ok());
    assert_eq!(r(&l_plate, 2.0, vec![wall(2, 0.0, 50.0, 90.0, 2.0, 20.0)]), Refusal::Unsupported);
    // too many pieces, numbers too big for the arithmetic, a bend that is a hair of an angle
    let mut chain = wall(0, 0.0, 10.0, 10.0, 2.0, 20.0);
    for _ in 0..200 {
        let mut up = wall(0, 0.0, 10.0, 10.0, 2.0, 20.0);
        up.outline = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [0.0, 20.0]];
        let mut inner = chain;
        inner.side = 2;
        up.flanges.push(inner);
        chain = up;
    }
    assert_eq!(r(&base, 2.0, vec![chain]), Refusal::Unsupported);
    let huge = [[0.0, 0.0], [1e12, 0.0], [1e12, 1e12], [0.0, 1e12]];
    assert_eq!(r(&huge, 2.0, vec![]), Refusal::Unsupported);
    let mut f = ok();
    f.angle = 1e-6;
    assert_eq!(r(&base, 2.0, vec![f]), Refusal::Unsupported);
    // two bends that touch in one point of a side are accepted by the checks of the input but
    // their flat ends touch: SelfOverlap
    let touching = vec![wall(0, 0.0, 50.0, 90.0, 2.0, 20.0), wall(0, 50.0, 100.0, 90.0, 2.0, 20.0)];
    assert_eq!(r(&base, 2.0, touching), Refusal::SelfOverlap);
    // never changes the input: the same call twice gives the same body
    let fl = vec![ok()];
    assert_eq!(folded(&base, 2.0, &fl).unwrap(), folded(&base, 2.0, &fl).unwrap());
}

#[test]
fn refusals_of_develop() {
    let base = plate();
    let ok = || wall(0, 0.0, 100.0, 90.0, 2.0, 30.0);
    assert!(develop(&base, 2.0, &[ok()], 0.5).is_ok());
    assert!(develop(&base, 2.0, &[ok()], 1.0).is_ok());
    assert_eq!(develop(&base, 2.0, &[ok()], f64::NAN).unwrap_err(), Refusal::NotFinite);
    assert_eq!(develop(&base, 2.0, &[ok()], 0.0).unwrap_err(), Refusal::NotPositive);
    assert_eq!(develop(&base, 2.0, &[ok()], -0.1).unwrap_err(), Refusal::NotPositive);
    assert_eq!(develop(&base, 2.0, &[ok()], 1.01).unwrap_err(), Refusal::NotPositive);
    assert_eq!(develop(&base, 0.0, &[ok()], 0.5).unwrap_err(), Refusal::NotPositive);
    assert_eq!(develop(&base, f64::NAN, &[ok()], 0.5).unwrap_err(), Refusal::NotFinite);
    let mut f = ok();
    f.angle = 180.0;
    assert_eq!(develop(&base, 2.0, &[f], 0.5).unwrap_err(), Refusal::Unsupported);
    let mut f = ok();
    f.side = 7;
    assert_eq!(develop(&base, 2.0, &[f], 0.5).unwrap_err(), Refusal::Unsupported);
    assert_eq!(develop(&base[..2], 2.0, &[], 0.5).unwrap_err(), Refusal::TooFewPoints);
    // the strips of two neighbouring full flanges touch in the corner of the blank
    let b100 = rect_pts(100.0, 100.0);
    let fl = corner_walls(0.0, 100.0, 0.0, 100.0, rect_out(0.0, 100.0, 30.0), rect_out(0.0, 100.0, 30.0));
    assert_eq!(develop(&b100, 2.0, &fl, 0.5).unwrap_err(), Refusal::SelfOverlap);
}

// ---------------------------------------------------------------------------------------
// random inputs

fn side_len(p: &[[f64; 2]], i: usize) -> f64 {
    let (a, b) = (p[i], p[(i + 1) % p.len()]);
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn random_flange(rng: &mut Rng, p: &[[f64; 2]], depth: usize) -> Flange {
    let n = p.len();
    let mut side = (rng.next() * n as f64) as usize % n;
    if rng.next() < 0.03 {
        side = n + 2;
    }
    let l = if side < n { side_len(p, side) } else { 50.0 };
    let from = l * rng.range(0.0, 0.8);
    let mut to = from + l * rng.range(0.05, 0.7);
    if rng.next() < 0.85 {
        to = to.min(l);
    }
    if to <= from {
        to = from + 1.0;
    }
    let angle = if rng.next() < 0.5 { rng.range(-170.0, 170.0) } else { [30.0, 45.0, 60.0, 90.0, -90.0, 120.0, -60.0][(rng.next() * 7.0) as usize % 7] };
    let radius = rng.range(0.5, 12.0);
    let h = rng.range(5.0, 80.0);
    let grow = if rng.next() < 0.3 { rng.range(-0.4, 0.8) * (to - from) } else { 0.0 };
    let mut outline = vec![[from, 0.0], [to, 0.0], [to + grow, h], [from - grow, h]];
    if rng.next() < 0.3 {
        outline.reverse();
    }
    let mut flanges = Vec::new();
    if depth == 0 && rng.next() < 0.35 {
        // the far side of the outline: find its index (the side between the two points at w = h)
        let m = outline.len();
        let far = (0..m).find(|&i| outline[i][1] == h && outline[(i + 1) % m][1] == h).unwrap_or(0);
        flanges.push(random_flange(rng, &outline, depth + 1));
        flanges[0].side = far;
        let fl = side_len(&outline, far);
        flanges[0].from = fl * rng.range(0.0, 0.3);
        flanges[0].to = fl * rng.range(0.5, 1.0);
        let (f, t2) = (flanges[0].from, flanges[0].to);
        let h2 = rng.range(5.0, 40.0);
        flanges[0].outline = vec![[f, 0.0], [t2, 0.0], [t2, h2], [f, h2]];
        flanges[0].flanges.clear();
    }
    Flange { side, from, to, angle, radius, outline, flanges }
}

fn random_plate(rng: &mut Rng) -> Vec<[f64; 2]> {
    let mut p = if rng.next() < 0.6 {
        let (w, h) = (rng.range(30.0, 300.0), rng.range(30.0, 300.0));
        rect_pts(w, h)
    } else {
        let n = 3 + (rng.next() * 4.0) as usize;
        let mut angs: Vec<f64> = (0..n).map(|k| (k as f64 + rng.range(0.0, 0.8)) * 2.0 * PI / n as f64).collect();
        angs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        angs.iter().map(|a| {
            let r = rng.range(40.0, 150.0);
            [r * a.cos(), r * a.sin()]
        }).collect()
    };
    if rng.next() < 0.5 {
        p.reverse();
    }
    p
}

// a flange on any side of `outline`, any number of levels
fn random_nested(rng: &mut Rng, outline: &[[f64; 2]], depth: usize) -> Vec<Flange> {
    let mut out = Vec::new();
    let n = outline.len();
    let count = if depth >= 2 { 0 } else { (rng.next() * 2.5) as usize };
    for _ in 0..count {
        let side = (rng.next() * n as f64) as usize % n;
        let l = side_len(outline, side);
        let from = l * rng.range(0.0, 0.6);
        let to = from + (l - from) * rng.range(0.2, 1.0);
        let angle = if rng.next() < 0.5 { rng.range(-170.0, 170.0) } else { [45.0, 90.0, -90.0, 60.0, -60.0, 135.0][(rng.next() * 6.0) as usize % 6] };
        let h = rng.range(3.0, 40.0);
        let o = vec![[from, 0.0], [to, 0.0], [to, h], [from, h]];
        let sub = random_nested(rng, &o, depth + 1);
        out.push(Flange { side, from, to, angle, radius: rng.range(0.5, 8.0), outline: o, flanges: sub });
    }
    out
}

fn random_input(rng: &mut Rng) -> (Vec<[f64; 2]>, f64, Vec<Flange>) {
    let base = random_plate(rng);
    let t = rng.range(0.5, 6.0);
    let nf = (rng.next() * 5.0) as usize;
    let fl: Vec<Flange> = (0..nf).map(|_| random_flange(rng, &base, 0)).collect();
    (base, t, fl)
}

// flanges on any side of a flange, three levels deep: whatever is accepted is a valid closed
// body with the formula volume, whose mesh does not meet itself
#[test]
fn random_nested_inputs() {
    let mut rng = Rng(0x5eed_0000_aaaa_0007);
    let (mut ok, mut over, mut deep) = (0, 0, 0);
    for _ in 0..3000 {
        let (w, h) = (rng.range(40.0, 200.0), rng.range(40.0, 200.0));
        let base = rect_pts(w, h);
        let t = rng.range(1.0, 5.0);
        let mut fl = Vec::new();
        for i in 0..4 {
            if rng.next() < 0.6 {
                let l = if i % 2 == 0 { w } else { h };
                let (from, to) = (l * rng.range(0.0, 0.3), l * rng.range(0.6, 1.0));
                let hh = rng.range(10.0, 60.0);
                let o = rect_out(from, to, hh);
                let sub = random_nested(&mut rng, &o, 0);
                fl.push(Flange { side: i, from, to, angle: [90.0, 60.0, -90.0, 45.0, 120.0][(rng.next() * 5.0) as usize % 5], radius: rng.range(1.0, 6.0), outline: o, flanges: sub });
            }
        }
        match folded(&base, t, &fl) {
            Ok(b) => {
                ok += 1;
                if fl.iter().any(|f| f.flanges.iter().any(|g| !g.flanges.is_empty())) {
                    deep += 1;
                }
                b.check().unwrap();
                assert!(rel(b.volume(), formula(&base, t, &fl)) <= 1e-9);
                let m = b.mesh(0.2);
                assert_closed(&m);
                if ok % 4 == 0 {
                    assert!(!mesh_self_meets(&b), "the mesh meets itself: base {:?} t {} flanges {:?}", base, t, fl);
                }
                if ok % 150 == 1 {
                    judged(&b, &format!("nested_{}", ok), formula(&base, t, &fl));
                }
            }
            Err(Refusal::SelfOverlap) => over += 1,
            Err(_) => {}
        }
    }
    println!("NESTED ok {} (three levels {}) overlap {}", ok, deep, over);
    assert!(ok > 100 && deep > 10);
}

#[test]
fn random_inputs() {
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let (mut ok, mut over, mut uns, mut other, mut judged_n) = (0, 0, 0, 0, 0);
    let mut with_nested = 0;
    for _ in 0..2000 {
        let (base, t, fl) = random_input(&mut rng);
        match folded(&base, t, &fl) {
            Ok(b) => {
                ok += 1;
                if fl.iter().any(|f| !f.flanges.is_empty()) {
                    with_nested += 1;
                }
                b.check().unwrap();
                let v = formula(&base, t, &fl);
                assert!(rel(b.volume(), v) <= 1e-9, "volume {} vs {}", b.volume(), v);
                assert!(b.area() > 0.0);
                let m = b.mesh(0.2);
                if std::panic::catch_unwind(|| assert_closed(&m)).is_err() {
                    panic!("mesh not closed for base {:?} t {} flanges {:?}", base, t, fl);
                }
                assert!(rel(mesh_volume(&m), v) < 0.05, "mesh volume {} vs {}", mesh_volume(&m), v);
                if judged_n < 20 && !fl.is_empty() {
                    judged(&b, &format!("random_{}", judged_n), v);
                    judged_n += 1;
                }
            }
            Err(Refusal::SelfOverlap) => over += 1,
            Err(Refusal::Unsupported) => uns += 1,
            Err(_) => other += 1,
        }
        // develop never panics, and its area is the formula
        let k = rng.range(0.1, 1.0);
        if let Ok(bl) = develop(&base, t, &fl, k) {
            fn strips(fl: &[Flange], t: f64, k: f64) -> f64 {
                fl.iter().map(|f| area_of(&f.outline) + f.angle.abs().to_radians() * (f.radius + k * t) * (f.to - f.from) + strips(&f.flanges, t, k)).sum()
            }
            let a = area_of(&base) + strips(&fl, t, k);
            assert!(rel(area_of(&bl.outline), a) <= 1e-9, "blank {} vs {}", area_of(&bl.outline), a);
            fn count(fl: &[Flange]) -> usize {
                fl.iter().map(|f| 1 + count(&f.flanges)).sum()
            }
            assert_eq!(bl.bends.len(), count(&fl));
        }
    }
    println!("RANDOM ok {} (nested {}) overlap {} unsupported {} other {} judged {}", ok, with_nested, over, uns, other, judged_n);
    assert!(ok >= 100 && judged_n == 20, "too few valid inputs: {}", ok);
}

// junk: numbers of every kind, never a panic
#[test]
fn junk_never_panics() {
    let mut rng = Rng(77);
    let vals = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, 1e-300, -1e-300, 1e300, -1e300, 1e-9, 1e-12, 1e12, 179.999999, 180.0, 1e-7, 1.0, 100.0];
    let pick = |rng: &mut Rng| -> f64 {
        if rng.next() < 0.5 {
            vals[(rng.next() * vals.len() as f64) as usize % vals.len()]
        } else {
            rng.range(-200.0, 200.0)
        }
    };
    let mut results = std::collections::HashMap::new();
    for _ in 0..3000 {
        let np = 2 + (rng.next() * 5.0) as usize;
        let base: Vec<[f64; 2]> = (0..np).map(|_| [pick(&mut rng), pick(&mut rng)]).collect();
        let t = pick(&mut rng);
        let mut fl = Vec::new();
        for _ in 0..(rng.next() * 3.0) as usize {
            let no = 2 + (rng.next() * 5.0) as usize;
            let outline: Vec<[f64; 2]> = (0..no).map(|_| [pick(&mut rng), pick(&mut rng)]).collect();
            let inner = Flange { side: (rng.next() * 6.0) as usize, from: pick(&mut rng), to: pick(&mut rng), angle: pick(&mut rng), radius: pick(&mut rng), outline: outline.clone(), flanges: vec![] };
            fl.push(Flange { side: (rng.next() * 6.0) as usize, from: pick(&mut rng), to: pick(&mut rng), angle: pick(&mut rng), radius: pick(&mut rng), outline, flanges: vec![inner] });
        }
        let r = folded(&base, t, &fl).map(|_| ());
        *results.entry(format!("{:?}", r)).or_insert(0) += 1;
        let _ = develop(&base, t, &fl, pick(&mut rng));
    }
    println!("JUNK {:?}", results);
    // and the same on structured junk: a good plate, junk flanges
    let base = plate();
    for _ in 0..2000 {
        let mut f = wall(0, 0.0, 100.0, 90.0, 2.0, 30.0);
        f.side = (rng.next() * 6.0) as usize;
        f.from = pick(&mut rng);
        f.to = pick(&mut rng);
        f.angle = pick(&mut rng);
        f.radius = pick(&mut rng);
        let _ = folded(&base, pick(&mut rng), &[f.clone()]);
        let _ = develop(&base, 2.0, &[f], pick(&mut rng));
    }
}

// ---------------------------------------------------------------------------------------
// an independent look at the answer "no self contact": in the mesh of every accepted body, two
// triangles that share no point must not meet at all

type Tri = [[f64; 3]; 3];

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// does the segment p-q meet the triangle (closed)
fn seg_hits_tri(p: [f64; 3], q: [f64; 3], t: &Tri) -> bool {
    let (e1, e2) = (sub3(t[1], t[0]), sub3(t[2], t[0]));
    let d = sub3(q, p);
    let h = cross3(d, e2);
    let a = dot3(e1, h);
    let scale = dot3(d, d).sqrt() * dot3(e1, e1).sqrt() * dot3(e2, e2).sqrt();
    if a.abs() <= 1e-9 * scale {
        return false;
    }
    let f = 1.0 / a;
    let s = sub3(p, t[0]);
    let u = f * dot3(s, h);
    if !(-1e-9..=1.0 + 1e-9).contains(&u) {
        return false;
    }
    let qv = cross3(s, e1);
    let v = f * dot3(d, qv);
    if v < -1e-9 || u + v > 1.0 + 1e-9 {
        return false;
    }
    let w = f * dot3(e2, qv);
    (-1e-9..=1.0 + 1e-9).contains(&w)
}

fn tris_meet(a: &Tri, b: &Tri) -> bool {
    (0..3).any(|k| seg_hits_tri(a[k], a[(k + 1) % 3], b)) || (0..3).any(|k| seg_hits_tri(b[k], b[(k + 1) % 3], a))
}

fn mesh_self_meets(b: &Body) -> bool {
    let m = b.mesh(0.03);
    let tris: Vec<([u32; 3], Tri, [f64; 6])> = m
        .triangles
        .iter()
        .map(|t| {
            let p = [m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]];
            let mut bb = [f64::MAX, f64::MAX, f64::MAX, f64::MIN, f64::MIN, f64::MIN];
            for q in &p {
                for k in 0..3 {
                    bb[k] = bb[k].min(q[k]);
                    bb[k + 3] = bb[k + 3].max(q[k]);
                }
            }
            (*t, p, bb)
        })
        .collect();
    for i in 0..tris.len() {
        for j in i + 1..tris.len() {
            let (a, c) = (&tris[i], &tris[j]);
            if (0..3).any(|k| a.2[k] > c.2[k + 3] + 1e-9 || c.2[k] > a.2[k + 3] + 1e-9) {
                continue;
            }
            if a.0.iter().any(|v| c.0.contains(v)) {
                continue;
            }
            if tris_meet(&a.1, &c.1) {
                return true;
            }
        }
    }
    false
}

#[test]
fn accepted_bodies_do_not_meet_themselves() {
    let mut rng = Rng(0xfeed_beef_1234_0042);
    let mut checked = 0;
    for _ in 0..1200 {
        let (base, t, fl) = random_input(&mut rng);
        if let Ok(b) = folded(&base, t, &fl) {
            if fl.len() >= 2 && checked < 150 {
                checked += 1;
                assert!(!mesh_self_meets(&b), "the mesh meets itself: base {:?} t {} flanges {:?}", base, t, fl);
            }
        }
    }
    assert!(checked >= 100);
    // the cases we know to be refused: build the body the refused input would give by dropping
    // one flange, and check that the checker does see a body that meets itself when two
    // walls of the corner test are made by hand (a sanity check of the checker itself)
    let base = rect_pts(100.0, 100.0);
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, rect_out(6.0, 94.0, 30.0), rect_out(6.0, 94.0, 30.0));
    let b = folded(&base, 2.0, &fl).unwrap();
    assert!(!mesh_self_meets(&b));
    let out0 = vec![[6.0, 0.0], [94.0, 0.0], [114.0, 60.0], [6.0, 60.0]];
    let out1 = vec![[6.0, 0.0], [94.0, 0.0], [94.0, 60.0], [-14.0, 60.0]];
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, out0, out1);
    assert_eq!(folded(&base, 2.0, &fl).unwrap_err(), Refusal::SelfOverlap);
    // two bodies, each with one wall, put together in one list of triangles: the triangles of
    // the first wall and the second wall run into each other
    let b0 = folded(&base, 2.0, &fl[..1]).unwrap();
    let b1 = folded(&base, 2.0, &fl[1..]).unwrap();
    let (m0, m1) = (b0.mesh(0.03), b1.mesh(0.03));
    let wall0: Vec<Tri> = m0.triangles.iter().map(|t| [m0.points[t[0] as usize], m0.points[t[1] as usize], m0.points[t[2] as usize]]).collect();
    let wall1: Vec<Tri> = m1.triangles.iter().map(|t| [m1.points[t[0] as usize], m1.points[t[1] as usize], m1.points[t[2] as usize]]).collect();
    let mut found = false;
    for a in &wall0 {
        for c in &wall1 {
            if a[0][2] > 3.0 && c[0][2] > 3.0 && tris_meet(a, c) {
                found = true;
            }
        }
    }
    assert!(found, "the checker should see the two full walls meet");
}

// 7. develop
fn poly_area_signed(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1]).sum::<f64>() / 2.0
}

fn strip_len(deg: f64, r: f64, k: f64, t: f64) -> f64 {
    deg.abs().to_radians() * (r + k * t)
}

fn bbox2(p: &[[f64; 2]]) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for q in p {
        b = [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])];
    }
    b
}

// the area of the blank by hand: plate + outlines + strips
fn blank_area(base: &[[f64; 2]], fl: &[Flange], k: f64, t: f64) -> f64 {
    fn walk(fl: &[Flange], k: f64, t: f64) -> f64 {
        fl.iter().map(|f| area_of(&f.outline) + strip_len(f.angle, f.radius, k, t) * (f.to - f.from) + walk(&f.flanges, k, t)).sum()
    }
    area_of(base) + walk(fl, k, t)
}

fn count_bends(fl: &[Flange]) -> usize {
    fl.iter().map(|f| 1 + count_bends(&f.flanges)).sum()
}

fn check_blank(base: &[[f64; 2]], fl: &[Flange], t: f64, k: f64) -> cadaster_kernel::Blank {
    let bl = develop(base, t, fl, k).unwrap();
    assert!(poly_area_signed(&bl.outline) > 0.0, "the outline runs counter-clockwise");
    assert!(rel(poly_area_signed(&bl.outline), blank_area(base, fl, k, t)) <= 1e-12, "area {} vs {}", poly_area_signed(&bl.outline), blank_area(base, fl, k, t));
    assert_eq!(bl.bends.len(), count_bends(fl));
    bl
}

#[test]
fn develop_one_flange() {
    for k in [0.33, 0.5, 1.0] {
        for rev in [false, true] {
            let mut base = plate();
            if rev {
                base.reverse();
            }
            // reversed, the side at y = 0 is side 2 and starts at x = 100
            let fl = vec![wall(if rev { 2 } else { 0 }, 0.0, 100.0, 90.0, 2.0, 30.0)];
            let bl = check_blank(&base, &fl, 2.0, k);
            let l = strip_len(90.0, 2.0, k, 2.0);
            // a rectangle: the points on the joints are dropped
            assert_eq!(bl.outline.len(), 4, "{:?}", bl.outline);
            let b = bbox2(&bl.outline);
            assert!((b[0] - 0.0).abs() < 1e-9 && (b[2] - 100.0).abs() < 1e-9);
            assert!((b[1] + l + 30.0).abs() < 1e-9 && (b[3] - 60.0).abs() < 1e-9);
            // the bend line: in the middle of the strip, from x = 0 to 100, angle 90
            let (p, q, a) = bl.bends[0];
            assert!((p[1] + l / 2.0).abs() < 1e-9 && (q[1] + l / 2.0).abs() < 1e-9);
            assert!((p[0].min(q[0]) - 0.0).abs() < 1e-9 && (p[0].max(q[0]) - 100.0).abs() < 1e-9);
            assert!((a - 90.0).abs() < 1e-12);
        }
    }
    // a bend that is shorter than its side and a trapezoid outline
    let base = plate();
    let fl = vec![flange(0, 20.0, 80.0, -60.0, 3.0, vec![[20.0, 0.0], [80.0, 0.0], [95.0, 30.0], [5.0, 30.0]], vec![])];
    let bl = check_blank(&base, &fl, 2.0, 0.4);
    let (p, q, a) = bl.bends[0];
    let l = strip_len(60.0, 3.0, 0.4, 2.0);
    assert!((p[0] - 20.0).abs() < 1e-9 && (q[0] - 80.0).abs() < 1e-9 && (p[1] + l / 2.0).abs() < 1e-9);
    assert!((a + 60.0).abs() < 1e-12, "the angle keeps its sign");
    assert_eq!(bl.outline.len(), 10);
}

#[test]
fn develop_z_flange() {
    let base = plate();
    for k in [0.33, 0.5] {
        let rim = flange(2, 0.0, 100.0, -60.0, 2.0, rect_out(0.0, 100.0, 15.0), vec![]);
        let fl = vec![flange(0, 0.0, 100.0, 60.0, 2.0, rect_out(0.0, 100.0, 30.0), vec![rim])];
        let bl = check_blank(&base, &fl, 2.0, k);
        let across = 60.0 + strip_len(60.0, 2.0, k, 2.0) + 30.0 + strip_len(60.0, 2.0, k, 2.0) + 15.0;
        let b = bbox2(&bl.outline);
        assert!((b[3] - b[1] - across).abs() < 1e-9, "across {} vs {}", b[3] - b[1], across);
        assert_eq!(bl.outline.len(), 4);
        // the two bend lines, one behind the other
        let (l1, l2) = (strip_len(60.0, 2.0, k, 2.0), strip_len(60.0, 2.0, k, 2.0));
        assert!((bl.bends[0].0[1] + l1 / 2.0).abs() < 1e-9);
        assert!((bl.bends[1].0[1] + l1 + 30.0 + l2 / 2.0).abs() < 1e-9);
        assert!((bl.bends[1].2 + 60.0).abs() < 1e-12);
    }
}

#[test]
fn develop_box_and_owner() {
    let base = plate();
    let lens = [100.0, 60.0, 100.0, 60.0];
    let fl: Vec<Flange> = (0..4).map(|i| wall(i, 6.0, lens[i] - 6.0, 90.0, 2.0, 25.0)).collect();
    for k in [0.33, 0.5] {
        let bl = check_blank(&base, &fl, 2.0, k);
        assert_eq!(bl.bends.len(), 4);
        for (p, q, _) in &bl.bends {
            let len = ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
            assert!((len - 88.0).abs() < 1e-9 || (len - 48.0).abs() < 1e-9, "bend length {}", len);
        }
        // the blank is a cross: 12 corners
        assert_eq!(bl.outline.len(), 20);
    }
    let (base, fl) = owner();
    for k in [0.33, 0.5] {
        let bl = check_blank(&base, &fl, 4.0, k);
        assert_eq!(bl.bends.len(), 5);
        let lens: Vec<f64> = bl.bends.iter().map(|(p, q, _)| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt()).collect();
        let mut want = vec![360.0, 360.0, 1950.0, 1950.0, 1950.0];
        want.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut got = lens.clone();
        got.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for (g, w) in got.iter().zip(&want) {
            assert!((g - w).abs() < 1e-9, "bend lengths {:?}", lens);
        }
        let angles: Vec<f64> = bl.bends.iter().map(|b| b.2).collect();
        assert!(angles.contains(&60.0) && angles.contains(&-60.0) && angles.contains(&70.0) && angles.contains(&-70.0) && angles.contains(&90.0), "{:?}", angles);
    }
}

// a case that folds but overlaps flat: both walls are widened towards the common corner, one
// high up and one low down, so that in the blank they cover each other but standing they clear
#[test]
fn folds_but_has_no_blank() {
    let base = rect_pts(100.0, 100.0);
    let out0 = vec![[6.0, 0.0], [94.0, 0.0], [94.0, 40.0], [120.0, 40.0], [120.0, 50.0], [94.0, 50.0], [94.0, 60.0], [6.0, 60.0]];
    let out1 = vec![[6.0, 0.0], [94.0, 0.0], [94.0, 60.0], [6.0, 60.0], [6.0, 15.0], [-60.0, 15.0], [-60.0, 5.0], [6.0, 5.0]];
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, out0, out1);
    let b = folded(&base, 2.0, &fl).unwrap();
    judged(&b, "folds_no_blank", formula(&base, 2.0, &fl));
    for k in [0.33, 0.5] {
        assert_eq!(develop(&base, 2.0, &fl, k).unwrap_err(), Refusal::SelfOverlap);
    }
    // the reverse: flat clear, standing not clear: the same walls with the lobes at the same height
    let out0 = vec![[6.0, 0.0], [94.0, 0.0], [94.0, 40.0], [120.0, 40.0], [120.0, 50.0], [94.0, 50.0], [94.0, 60.0], [6.0, 60.0]];
    let out1 = vec![[6.0, 0.0], [94.0, 0.0], [94.0, 60.0], [6.0, 60.0], [6.0, 50.0], [-60.0, 50.0], [-60.0, 40.0], [6.0, 40.0]];
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, out0, out1);
    assert_eq!(folded(&base, 2.0, &fl).unwrap_err(), Refusal::SelfOverlap);
    // flat: wall 0 lobe at x 94..120, y -(L + 40..50); wall 1 lobe at y -60..6 and x 100 + L + (40..50): the lobes do not cover each other
    // (x 94..120 versus x >= 144), so the blank exists
    assert!(develop(&base, 2.0, &fl, 0.5).is_ok());
}

fn extent(b: &Body, axis: usize) -> (f64, f64) {
    let lo = b.vertices.iter().map(|v| v[axis]).fold(f64::MAX, f64::min);
    let hi = b.vertices.iter().map(|v| v[axis]).fold(f64::MIN, f64::max);
    (lo, hi)
}

// the shape by hand: where the far end of the wall stands
#[test]
fn geometry_by_hand() {
    let base = plate();
    let (t, r) = (2.0, 2.0);
    // 90 degrees up: axis at z = t + r = 4, wall from z = 4 to 34 at y from -(r + t) to -r
    let b = folded(&base, t, &[wall(0, 0.0, 100.0, 90.0, r, 30.0)]).unwrap();
    let (zlo, zhi) = extent(&b, 2);
    let (ylo, yhi) = extent(&b, 1);
    assert!((zlo - 0.0).abs() < 1e-9 && (zhi - 34.0).abs() < 1e-9, "{} {}", zlo, zhi);
    assert!((ylo + 4.0).abs() < 1e-9 && (yhi - 60.0).abs() < 1e-9, "{} {}", ylo, yhi);
    // 90 degrees down: the axis is r below the lower face
    let b = folded(&base, t, &[wall(0, 0.0, 100.0, -90.0, r, 30.0)]).unwrap();
    let (zlo, zhi) = extent(&b, 2);
    let (ylo, _) = extent(&b, 1);
    assert!((zlo + 32.0).abs() < 1e-9 && (zhi - 2.0).abs() < 1e-9, "{} {}", zlo, zhi);
    assert!((ylo + 4.0).abs() < 1e-9, "{}", ylo);
    // 120 degrees: the wall leans back over the plate; its outer face starts at z = 4 + 4 cos 60
    let b = folded(&base, t, &[wall(0, 0.0, 100.0, 120.0, r, 30.0)]).unwrap();
    let a = 120f64.to_radians();
    let (zlo, zhi) = extent(&b, 2);
    assert!((zhi - (4.0 - 4.0 * a.cos() + 30.0 * a.sin())).abs() < 1e-9, "{}", zhi);
    assert!(zlo.abs() < 1e-9);
    let (ylo, _) = extent(&b, 1);
    // the vertices of the bend end at 120 degrees: y = -(r + t) sin 120
    assert!((ylo + 4.0 * a.sin()).abs() < 1e-9, "{}", ylo);
    // 30 degrees: low wall; far end of the outer face at y = -(4 sin 30 + 30 cos 30)
    let b = folded(&base, t, &[wall(0, 0.0, 100.0, 30.0, r, 30.0)]).unwrap();
    let a = 30f64.to_radians();
    let (ylo, _) = extent(&b, 1);
    assert!((ylo + (4.0 * a.sin() + 30.0 * a.cos())).abs() < 1e-9, "{}", ylo);
    // the volume does not depend on the side or the direction of the plate
    let mut rev = base.clone();
    rev.reverse();
    let b1 = folded(&base, t, &[wall(0, 0.0, 100.0, 60.0, r, 30.0)]).unwrap();
    let b2 = folded(&rev, t, &[wall(2, 0.0, 100.0, 60.0, r, 30.0)]).unwrap();
    assert!(rel(b1.volume(), b2.volume()) < 1e-12);
    assert!(rel(b1.area(), b2.area()) < 1e-12);
    // an outline given clockwise gives the same body
    let mut f = wall(0, 0.0, 100.0, 60.0, r, 30.0);
    f.outline.reverse();
    let b3 = folded(&base, t, &[f]).unwrap();
    assert!(rel(b1.volume(), b3.volume()) < 1e-12 && rel(b1.area(), b3.area()) < 1e-12);
}

// 8. drill and bore through the flat pieces
#[test]
fn drill_and_bore() {
    let base = plate();
    let fl = vec![wall(0, 0.0, 100.0, 90.0, 2.0, 30.0)];
    let b = folded(&base, 2.0, &fl).unwrap();
    let v0 = formula(&base, 2.0, &fl);
    let hole = PI * 25.0 * 2.0;
    // through the middle of the wall (square to the wall) and through the plate
    let mut w = b.clone();
    assert_eq!(w.drill([50.0, -10.0, 19.0], [0.0, 1.0, 0.0], 5.0, 0.0, 20.0), Ok(1));
    judged(&w, "drill_wall", v0 - hole);
    let mut p = b.clone();
    assert_eq!(p.drill([50.0, 30.0, -5.0], [0.0, 0.0, 1.0], 5.0, 0.0, 20.0), Ok(1));
    judged(&p, "drill_plate", v0 - hole);
    assert_eq!(p.drill([50.0, -10.0, 19.0], [0.0, 1.0, 0.0], 5.0, 0.0, 20.0), Ok(1));
    judged(&p, "drill_both", v0 - 2.0 * hole);
    // a stepped bore through the plate
    let mut c = b.clone();
    assert_eq!(c.bore([50.0, 30.0, -5.0], [0.0, 0.0, 1.0], &[[0.0, 4.0], [20.0, 4.0]]), Ok(1));
    judged(&c, "bore_plate", v0 - PI * 16.0 * 2.0);
    // a tilted hole through the leaning wall of 60 degrees
    let fl60 = vec![wall(0, 0.0, 100.0, 60.0, 2.0, 30.0)];
    let b60 = folded(&base, 2.0, &fl60).unwrap();
    let a = 60f64.to_radians();
    // the middle of the wall, along its normal (square to the wall): the normal of the upper face
    let n_up = [0.0, a.sin(), a.cos()];
    // the point 15 along the wall from its start (upper face), start of the wall in space
    let start_up = [50.0, -(2.0 * a.sin()), 4.0 - 2.0 * a.cos()];
    let mid = [start_up[0], start_up[1] - 15.0 * a.cos(), start_up[2] + 15.0 * a.sin()];
    let o = [mid[0] - 8.0 * n_up[0], mid[1] - 8.0 * n_up[1], mid[2] - 8.0 * n_up[2]];
    let mut c = b60.clone();
    assert_eq!(c.drill(o, n_up, 4.0, 0.0, 16.0), Ok(1));
    judged(&c, "drill_leaning_wall", formula(&base, 2.0, &fl60) - PI * 16.0 * 2.0);
    // too close to the edge of the wall, or into the bend: refused, the body stays as it was
    let mut d = b.clone();
    assert!(d.drill([3.0, -10.0, 19.0], [0.0, 1.0, 0.0], 5.0, 0.0, 20.0).is_err());
    assert!(d.drill([50.0, -10.0, 5.0], [0.0, 1.0, 0.0], 3.0, 0.0, 20.0).is_err());
    assert_eq!(d, b);
}

// check, mesh, step, face_at, placed, combine on the folded body
#[test]
fn other_operations() {
    let base = plate();
    let fl = vec![wall(0, 0.0, 100.0, 90.0, 2.0, 30.0), wall(1, 10.0, 50.0, -45.0, 3.0, 20.0)];
    let b = folded(&base, 2.0, &fl).unwrap();
    let v = formula(&base, 2.0, &fl);
    b.check().unwrap();
    assert!(rel(b.volume(), v) < 1e-12);
    // mesh: watertight, volume close, finer chord closer
    let mut last = f64::MAX;
    for chord in [0.05, 0.01, 0.002] {
        let m = b.mesh(chord);
        assert_closed(&m);
        let e = rel(mesh_volume(&m), v);
        assert!(e < last && e < 2e-3, "chord {} error {}", chord, e);
        last = e;
        assert!(rel(mesh_area(&m), b.area()) < 5e-3);
    }
    // face_at: flat faces; the top of the plate, the underside, not the wall (not +-z) or the air
    let top = b.face_at([50.0, 30.0, 2.0]).unwrap();
    let bottom = b.face_at([50.0, 30.0, 0.0]).unwrap();
    assert_ne!(top, bottom);
    assert!(b.face_at([50.0, 30.0, 1.0]).is_none());
    assert!(b.face_at([500.0, 30.0, 2.0]).is_none());
    // placed: rigid motion keeps volume
    let m = b.placed([10.0, 20.0, 30.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
    assert!(rel(m.volume(), v) < 1e-12);
    m.check().unwrap();
    judged(&m, "placed", v);
    // combine: flat bodies only; a body with bends is refused as before
    // (since block 11 bodies with cylinders may be combined: a folded body fused with itself
    // is either refused or is the same body again)
    match cadaster_kernel::combine(&b, &b, cadaster_kernel::Combine::Fuse) {
        Ok(same) => {
            println!("folded fused with itself: Ok, volume {}", same.volume());
            assert!(rel(same.volume(), v) < 1e-9);
            same.check().unwrap();
        }
        Err(e) => println!("folded fused with itself: refused {e:?}"),
    }
    // through_hole needs a plate with caps: the folded body has none
    let mut c = b.clone();
    assert!(c.through_hole([50.0, 30.0], 5.0).is_err());
    assert_eq!(c, b);
}

// dense inputs: small plates, tall walls, many flanges, so that collisions are common; whatever is
// accepted must not meet itself in the mesh
#[test]
fn dense_inputs_do_not_meet_themselves() {
    let mut rng = Rng(0x0dd5_eed5_0000_0001);
    let (mut ok, mut over) = (0, 0);
    for _ in 0..4000 {
        let (w, h) = (rng.range(20.0, 80.0), rng.range(20.0, 80.0));
        let base = rect_pts(w, h);
        let t = rng.range(1.0, 4.0);
        let nf = 2 + (rng.next() * 5.0) as usize;
        let mut fl = Vec::new();
        for _ in 0..nf {
            let side = (rng.next() * 4.0) as usize;
            let l = if side % 2 == 0 { w } else { h };
            let from = l * rng.range(0.0, 0.5);
            let to = l * rng.range(0.55, 1.0);
            let angle = [30.0, 45.0, 60.0, 90.0, 110.0, 135.0, -30.0, -60.0, -90.0, -120.0][(rng.next() * 10.0) as usize % 10];
            let hh = rng.range(10.0, 90.0);
            let grow = if rng.next() < 0.4 { rng.range(0.0, 30.0) } else { 0.0 };
            let mut f = flange(side, from, to, angle, rng.range(1.0, 6.0), vec![[from, 0.0], [to, 0.0], [to + grow, hh], [from - grow, hh]], vec![]);
            if rng.next() < 0.4 {
                let far = to - from + 2.0 * grow;
                let (a, b) = (far * rng.range(0.0, 0.3), far * rng.range(0.6, 1.0));
                let ang2 = [45.0, 90.0, -45.0, -90.0, 150.0, -150.0][(rng.next() * 6.0) as usize % 6];
                f.flanges.push(flange(2, a, b, ang2, rng.range(1.0, 5.0), rect_out(a, b, rng.range(5.0, 50.0)), vec![]));
            }
            fl.push(f);
        }
        match folded(&base, t, &fl) {
            Ok(b) => {
                ok += 1;
                b.check().unwrap();
                assert!(rel(b.volume(), formula(&base, t, &fl)) <= 1e-9);
                assert!(!mesh_self_meets(&b), "the mesh meets itself: base {:?} t {} flanges {:?}", base, t, fl);
            }
            Err(Refusal::SelfOverlap) => over += 1,
            Err(_) => {}
        }
    }
    println!("DENSE ok {} overlap {}", ok, over);
    assert!(ok > 100 && over > 50);
}

// a few more shapes, judged: a flange on the slanted side of a trapezoid wall, a hem, a flange on
// the side of a wall that is itself on the side of a wall, a plate that is not a rectangle
#[test]
fn handmade_extra_shapes() {
    let base = plate();
    // the slanted side 1 of the trapezoid, from (80, 0) to (95, 30): length 33.54
    let side_wall = flange(1, 5.0, 25.0, 90.0, 2.0, rect_out(5.0, 25.0, 12.0), vec![]);
    let trap = flange(0, 20.0, 80.0, 90.0, 2.0, vec![[20.0, 0.0], [80.0, 0.0], [95.0, 30.0], [5.0, 30.0]], vec![side_wall]);
    let fl = vec![trap];
    let b = folded(&base, 2.0, &fl).unwrap();
    judged(&b, "slanted_side_flange", formula(&base, 2.0, &fl));
    // a hem: the wall up, its far edge folded back down along the inside
    let mut hem = wall(0, 0.0, 100.0, 90.0, 2.0, 30.0);
    hem.flanges.push(flange(2, 0.0, 100.0, 170.0, 2.0, rect_out(0.0, 100.0, 15.0), vec![]));
    let fl = vec![hem];
    let b = folded(&base, 2.0, &fl).unwrap();
    judged(&b, "hem", formula(&base, 2.0, &fl));
    // a pentagon plate with flanges of several kinds
    let pent: Vec<[f64; 2]> = (0..5).map(|k| {
        let a = 2.0 * PI * k as f64 / 5.0;
        [50.0 * a.cos(), 50.0 * a.sin()]
    }).collect();
    let l01 = side_len(&pent, 0);
    let l23 = side_len(&pent, 2);
    let fl = vec![wall(0, 5.0, l01 - 5.0, 70.0, 3.0, 20.0), wall(2, 0.0, l23, -110.0, 2.0, 25.0)];
    let b = folded(&pent, 3.0, &fl).unwrap();
    judged(&b, "pentagon", formula(&pent, 3.0, &fl));
    // the blank of the pentagon: area formula, one loop
    let bl = develop(&pent, 3.0, &fl, 0.4).unwrap();
    assert!(rel(poly_area_signed(&bl.outline), blank_area(&pent, &fl, 0.4, 3.0)) < 1e-12);
    // a flange on the side of a flange on the side of a flange
    let third = flange(1, 3.0, 13.0, -60.0, 2.0, rect_out(3.0, 13.0, 8.0), vec![]);
    let second = flange(1, 2.0, 22.0, -90.0, 2.0, rect_out(2.0, 22.0, 15.0), vec![third]);
    let first = flange(0, 10.0, 90.0, 90.0, 2.0, vec![[10.0, 0.0], [90.0, 0.0], [90.0, 40.0], [10.0, 40.0]], vec![second]);
    let fl = vec![first];
    let b = folded(&base, 2.0, &fl).unwrap();
    judged(&b, "three_levels", formula(&base, 2.0, &fl));
}
