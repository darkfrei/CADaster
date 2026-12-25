// block 4: outlines of lines and arcs
mod common;
use cadaster_kernel::{prism, Body, FaceId, Outline, Refusal, Side};
use common::*;
use std::f64::consts::PI;

fn line(x: f64, y: f64) -> Side {
    Side::Line([x, y])
}

fn arc(to: [f64; 2], center: [f64; 2], ccw: bool) -> Side {
    Side::Arc { to, center, ccw }
}

// rounded rectangle, counter-clockwise, corner radius r
fn rounded(x0: f64, y0: f64, w: f64, h: f64, r: f64) -> Outline {
    let (x1, y1) = (x0 + w, y0 + h);
    Outline::Bent {
        start: [x0 + r, y0],
        sides: vec![
            line(x1 - r, y0),
            arc([x1, y0 + r], [x1 - r, y0 + r], true),
            line(x1, y1 - r),
            arc([x1 - r, y1], [x1 - r, y1 - r], true),
            line(x0 + r, y1),
            arc([x0, y1 - r], [x0 + r, y1 - r], true),
            line(x0, y0 + r),
            arc([x0 + r, y0], [x0 + r, y0 + r], true),
        ],
    }
}

// a slot along x between two centres, clockwise
fn slot(xa: f64, xb: f64, y: f64, r: f64) -> Outline {
    Outline::Bent {
        start: [xa, y + r],
        sides: vec![line(xb, y + r), arc([xb, y - r], [xb, y], false), line(xa, y - r), arc([xa, y + r], [xa, y], false)],
    }
}

fn slot_area(len: f64, r: f64) -> f64 {
    len * 2.0 * r + PI * r * r
}

// the same outline walked the other way round
fn reversed(o: &Outline) -> Outline {
    let Outline::Bent { start, sides } = o else { panic!("bent expected") };
    let mut v = vec![*start];
    for s in sides {
        v.push(match s {
            Side::Line(t) => *t,
            Side::Curve(_) => unreachable!("no curves here"),
            Side::Arc { to, .. } => *to,
        });
    }
    let n = sides.len();
    let out = (0..n)
        .rev()
        .map(|i| match &sides[i] {
            Side::Line(_) => Side::Line(v[i]),
            Side::Curve(_) => unreachable!("no curves here"),
            Side::Arc { center, ccw, .. } => Side::Arc { to: v[i], center: *center, ccw: !ccw },
        })
        .collect();
    Outline::Bent { start: v[0], sides: out }
}

// the sheet L: t = 2, r = 2, outside legs 20 and 30; 6 lines and 2 arcs
fn l_sheet() -> Outline {
    Outline::Bent {
        start: [0.0, 0.0],
        sides: vec![
            line(16.0, 0.0),
            arc([20.0, 4.0], [16.0, 4.0], true),
            line(20.0, 30.0),
            line(18.0, 30.0),
            line(18.0, 4.0),
            arc([16.0, 2.0], [16.0, 4.0], false),
            line(0.0, 2.0),
            line(0.0, 0.0),
        ],
    }
}

// t = 3, r = 3, outside width 40, legs 30 high
fn u_sheet() -> Outline {
    Outline::Bent {
        start: [0.0, 30.0],
        sides: vec![
            line(0.0, 6.0),
            arc([6.0, 0.0], [6.0, 6.0], true),
            line(34.0, 0.0),
            arc([40.0, 6.0], [34.0, 6.0], true),
            line(40.0, 30.0),
            line(37.0, 30.0),
            line(37.0, 6.0),
            arc([34.0, 3.0], [34.0, 6.0], false),
            line(6.0, 3.0),
            arc([3.0, 6.0], [6.0, 6.0], false),
            line(3.0, 30.0),
            line(0.0, 30.0),
        ],
    }
}

// t = 3, r = 3: two bends the opposite way, flanges 17 and 20 long
fn z_sheet() -> Outline {
    Outline::Bent {
        start: [0.0, 0.0],
        sides: vec![
            line(17.0, 0.0),
            arc([23.0, 6.0], [17.0, 6.0], true),
            line(23.0, 24.0),
            arc([26.0, 27.0], [26.0, 24.0], false),
            line(46.0, 27.0),
            line(46.0, 30.0),
            line(26.0, 30.0),
            arc([20.0, 24.0], [26.0, 24.0], true),
            line(20.0, 6.0),
            arc([17.0, 3.0], [17.0, 6.0], false),
            line(0.0, 3.0),
            line(0.0, 0.0),
        ],
    }
}

const L_AREA: f64 = 84.0 + 3.0 * PI;
const L_PERIMETER: f64 = 88.0 + 3.0 * PI;
const U_AREA: f64 = 228.0 + 13.5 * PI;
const U_PERIMETER: f64 = 158.0 + 9.0 * PI;
const Z_AREA: f64 = 165.0 + 13.5 * PI;
const Z_PERIMETER: f64 = 116.0 + 9.0 * PI;

fn check_prism(b: &Body, faces: usize, section: f64, perimeter: f64, pull: f64) {
    b.check().expect("closed");
    assert_eq!(b.faces.len(), faces);
    assert!(rel(b.volume(), section * pull) < 1e-12, "volume {} want {}", b.volume(), section * pull);
    assert!(rel(b.area(), 2.0 * section + perimeter * pull) < 1e-12, "area {} want {}", b.area(), 2.0 * section + perimeter * pull);
}

#[test]
fn slot_plate() {
    let b = prism(&rect(60.0, 40.0), &[slot(20.0, 40.0, 20.0, 4.0)], 5.0).unwrap();
    assert_eq!(b.faces.len(), 10);
    let section = 2400.0 - slot_area(20.0, 4.0);
    check_prism(&b, 10, section, 200.0 + 40.0 + 8.0 * PI, 5.0);
}

#[test]
fn rounded_rectangle() {
    let b = prism(&rounded(0.0, 0.0, 40.0, 30.0, 5.0), &[], 10.0).unwrap();
    check_prism(&b, 10, 1200.0 - (4.0 - PI) * 25.0, 100.0 + 10.0 * PI, 10.0);
    // the vertical edges stand at the tangent joints too: 8 + 8 + 8 edges
    assert_eq!(b.edges.len(), 24);
    let outward = b.faces.iter().filter(|f| !f.outward).count();
    assert_eq!(outward, 0);
}

#[test]
fn the_sheet() {
    let b = prism(&l_sheet(), &[], 50.0).unwrap();
    check_prism(&b, 10, L_AREA, L_PERIMETER, 50.0);
    // the outer bend is convex, the inner one concave
    assert_eq!(b.faces.iter().filter(|f| matches!(f.surface, cadaster_kernel::Surface::Cylinder { .. }) && f.outward).count(), 1);
    assert_eq!(b.faces.iter().filter(|f| matches!(f.surface, cadaster_kernel::Surface::Cylinder { .. }) && !f.outward).count(), 1);
}

#[test]
fn z_and_u_sheets() {
    check_prism(&prism(&u_sheet(), &[], 50.0).unwrap(), 14, U_AREA, U_PERIMETER, 50.0);
    check_prism(&prism(&z_sheet(), &[], 50.0).unwrap(), 14, Z_AREA, Z_PERIMETER, 50.0);
}

#[test]
fn both_windings_agree() {
    for o in [l_sheet(), u_sheet(), z_sheet(), rounded(0.0, 0.0, 40.0, 30.0, 5.0)] {
        let a = prism(&o, &[], 7.0).unwrap();
        let b = prism(&reversed(&o), &[], 7.0).unwrap();
        b.check().expect("closed");
        assert!(rel(a.volume(), b.volume()) < 1e-12);
        assert!(rel(a.area(), b.area()) < 1e-12);
    }
    // and as a hole
    let s = slot(20.0, 40.0, 20.0, 4.0);
    let a = prism(&rect(60.0, 40.0), &[s.clone()], 5.0).unwrap();
    let b = prism(&rect(60.0, 40.0), &[reversed(&s)], 5.0).unwrap();
    assert!(rel(a.volume(), b.volume()) < 1e-12);
}

#[test]
fn rounded_hole_in_rounded_plate() {
    let b = prism(&rounded(0.0, 0.0, 80.0, 50.0, 8.0), &[rounded(20.0, 15.0, 30.0, 20.0, 4.0), Outline::Path(vec![[60.0, 10.0], [70.0, 10.0], [70.0, 20.0]]), circle(60.0, 35.0, 5.0)], 6.0).unwrap();
    b.check().expect("closed");
    let outer = 4000.0 - (4.0 - PI) * 64.0;
    let hole = 600.0 - (4.0 - PI) * 16.0;
    assert!(rel(b.volume(), (outer - hole - 50.0 - disc(5.0)) * 6.0) < 1e-12);
}

#[test]
fn boss_and_pocket_with_a_slot() {
    let plate = prism(&rect(60.0, 40.0), &[], 5.0).unwrap();
    let s = slot(20.0, 40.0, 20.0, 4.0);
    let mut b = plate.clone();
    let cap = b.boss(FaceId(0), &s, 3.0).unwrap();
    b.check().expect("closed");
    assert!(rel(b.volume(), 12000.0 + slot_area(20.0, 4.0) * 3.0) < 1e-12);
    assert_eq!(b.faces.len(), 6 + 5);
    assert_eq!(b.face_at([30.0, 20.0, 8.0]), Some(cap));
    let mut p = plate.clone();
    p.pocket(FaceId(0), &s, 2.0).unwrap();
    p.check().expect("closed");
    assert!(rel(p.volume(), 12000.0 - slot_area(20.0, 4.0) * 2.0) < 1e-12);
    // the same on the bottom face, a rounded rectangle, both windings
    for o in [rounded(10.0, 10.0, 30.0, 20.0, 5.0), reversed(&rounded(10.0, 10.0, 30.0, 20.0, 5.0))] {
        let mut q = plate.clone();
        q.boss(FaceId(1), &o, 4.0).unwrap();
        q.check().expect("closed");
        assert!(rel(q.volume(), 12000.0 + (600.0 - (4.0 - PI) * 25.0) * 4.0) < 1e-12);
        let mut q = plate.clone();
        q.pocket(FaceId(1), &o, 4.0).unwrap();
        q.check().expect("closed");
        assert!(rel(q.volume(), 12000.0 - (600.0 - (4.0 - PI) * 25.0) * 4.0) < 1e-12);
    }
    // a slot that leaves the plate, and one on top of the first
    assert_eq!(plate.clone().boss(FaceId(0), &slot(20.0, 40.0, 38.0, 4.0), 3.0), Err(Refusal::TooCloseToEdge));
    assert_eq!(b.pocket(cap, &slot(25.0, 35.0, 20.0, 2.0), 1.0).is_ok(), true);
    assert_eq!(b.clone().pocket(FaceId(0), &slot(25.0, 35.0, 20.0, 2.0), 1.0), Err(Refusal::NotInsideFace));
}

#[test]
fn through_hole_in_the_sheet() {
    let mut b = prism(&l_sheet(), &[], 50.0).unwrap();
    b.through_hole([8.0, 1.0], 0.8).unwrap();
    b.check().expect("closed");
    assert!(rel(b.volume(), (L_AREA - disc(0.8)) * 50.0) < 1e-12);
    // across the bend the circle touches the walls
    assert!(b.through_hole([17.0, 3.0], 0.5).is_err());
    let mut s = prism(&rect(60.0, 40.0), &[slot(20.0, 40.0, 20.0, 4.0)], 5.0).unwrap();
    s.through_hole([10.0, 10.0], 3.0).unwrap();
    assert_eq!(s.through_hole([30.0, 20.0], 1.0), Err(Refusal::NotInsideFace));
    assert_eq!(s.through_hole([20.0, 27.0], 3.5), Err(Refusal::TooCloseToEdge));
    s.check().expect("closed");
}

#[test]
fn refusals() {
    let bad = |sides: Vec<Side>| prism(&Outline::Bent { start: [0.0, 0.0], sides }, &[], 1.0).err();
    // an end off the circle
    assert_eq!(bad(vec![line(10.0, 0.0), arc([10.0, 10.0], [5.0, 4.0], true), line(0.0, 10.0)]), Some(Refusal::BadArc));
    // radius zero, start equal to end
    assert_eq!(bad(vec![line(10.0, 0.0), arc([10.0, 0.0], [10.0, 0.0], true), line(0.0, 5.0), line(0.0, 0.0)]), Some(Refusal::BadArc));
    assert_eq!(bad(vec![line(10.0, 0.0), arc([10.0, 0.0], [10.0, 5.0], true), line(0.0, 5.0), line(0.0, 0.0)]), Some(Refusal::BadArc));
    // does not close
    assert_eq!(bad(vec![line(10.0, 0.0), line(10.0, 10.0), line(0.0, 10.0)]), Some(Refusal::NotClosed));
    assert_eq!(bad(vec![line(10.0, 0.0), line(10.0, 10.0), line(0.0, 10.0), line(0.0, 1.0)]), Some(Refusal::NotClosed));
    // too few sides
    assert_eq!(bad(vec![]), Some(Refusal::TooFewPoints));
    assert_eq!(bad(vec![line(0.0, 0.0)]), Some(Refusal::TooFewPoints));
    assert_eq!(bad(vec![line(5.0, 0.0), line(0.0, 0.0)]), Some(Refusal::TooFewPoints));
    // zero length line
    assert_eq!(bad(vec![line(10.0, 0.0), line(10.0, 0.0), line(10.0, 10.0), line(0.0, 0.0)]), Some(Refusal::ZeroLengthSide));
    assert_eq!(bad(vec![line(f64::NAN, 0.0), line(10.0, 10.0), line(0.0, 0.0)]), Some(Refusal::NotFinite));
    // an arc that crosses a line: the long way round (centre (6,5)) reaches x < 0
    assert_eq!(
        bad(vec![line(10.0, 0.0), arc([10.0, 10.0], [6.0, 5.0], false), line(0.0, 10.0), line(0.0, 0.0)]),
        Some(Refusal::SelfCrossing)
    );
    // a line that runs back along its tangent arc (a cusp)
    assert_eq!(bad(vec![line(10.0, 0.0), arc([10.0, 5.0], [10.0, 2.5], false), line(0.0, 5.0), line(0.0, 0.0)]), Some(Refusal::SelfCrossing));
    // the two arcs of one circle form a disc: refused, use Outline::Circle
    assert!(bad(vec![arc([10.0, 0.0], [5.0, 0.0], true), arc([0.0, 0.0], [5.0, 0.0], true)]).is_some());
    // a figure eight made of arcs
    assert_eq!(
        bad(vec![arc([10.0, 0.0], [5.0, 0.0], true), arc([20.0, 0.0], [15.0, 0.0], false), arc([10.0, 0.0], [15.0, 0.0], false), arc([0.0, 0.0], [5.0, 0.0], true)]),
        Some(Refusal::SelfCrossing)
    );
    // holes
    let plate = rect(60.0, 40.0);
    assert_eq!(prism(&plate, &[slot(20.0, 40.0, 38.0, 4.0)], 5.0).err(), Some(Refusal::HoleOutside));
    assert_eq!(prism(&plate, &[slot(20.0, 40.0, 20.0, 4.0), circle(30.0, 26.0, 3.0)], 5.0).err(), Some(Refusal::HolesTouch));
    assert_eq!(prism(&plate, &[slot(20.0, 40.0, 20.0, 4.0), slot(15.0, 25.0, 26.0, 3.0)], 5.0).err(), Some(Refusal::HolesTouch));
    // a hole inside a hole (the small slot swallowed by the big one)
    assert_eq!(prism(&plate, &[slot(12.0, 48.0, 20.0, 8.0), slot(25.0, 35.0, 20.0, 2.0)], 5.0).err(), Some(Refusal::HolesTouch));
    assert!(prism(&plate, &[slot(20.0, 40.0, 20.0, 4.0), slot(15.0, 25.0, 30.0, 2.0)], 5.0).is_ok());
}

#[test]
fn drafts_and_cones_are_refused() {
    let r = rounded(0.0, 0.0, 40.0, 30.0, 5.0);
    assert_eq!(cadaster_kernel::tapered(&r, 10.0, 5.0).err(), Some(Refusal::Unsupported));
    assert!(cadaster_kernel::tapered(&r, 10.0, 0.0).is_ok());
    let mut b = prism(&rect(60.0, 40.0), &[], 10.0).unwrap();
    assert_eq!(b.boss_tapered(FaceId(0), &rounded(10.0, 10.0, 20.0, 20.0, 3.0), 5.0, 5.0), Err(Refusal::Unsupported));
    assert_eq!(b.pocket_tapered(FaceId(0), &rounded(10.0, 10.0, 20.0, 20.0, 3.0), 5.0, 5.0), Err(Refusal::Unsupported));
    assert!(b.boss_tapered(FaceId(0), &rounded(10.0, 10.0, 20.0, 20.0, 3.0), 5.0, 0.0).is_ok());
    // a chamfer on a body with cylinder walls
    let mut c = prism(&r, &[], 10.0).unwrap();
    assert_eq!(c.round_chamfer(FaceId(0), [20.0, 15.0], 12.0, 30.0), Err(Refusal::Unsupported));
    // a hole with the mesh of an arc is fine, a round chamfer on a plain plate next to it too
    let mut d = prism(&rect(60.0, 40.0), &[slot(20.0, 40.0, 20.0, 4.0)], 5.0).unwrap();
    assert_eq!(d.round_chamfer(FaceId(0), [30.0, 20.0], 10.0, 30.0).is_err(), true);
}

#[test]
fn meshes_are_closed_and_close() {
    for (b, name) in [
        (prism(&l_sheet(), &[], 50.0).unwrap(), "L"),
        (prism(&u_sheet(), &[], 50.0).unwrap(), "U"),
        (prism(&z_sheet(), &[], 50.0).unwrap(), "Z"),
        (prism(&rect(60.0, 40.0), &[slot(20.0, 40.0, 20.0, 4.0)], 5.0).unwrap(), "slot"),
        (prism(&rounded(0.0, 0.0, 40.0, 30.0, 5.0), &[rounded(10.0, 8.0, 20.0, 14.0, 3.0)], 10.0).unwrap(), "rounded"),
    ] {
        let m = b.mesh(0.05);
        assert_closed(&m);
        let (mv, v) = (mesh_volume(&m), b.volume());
        assert!((mv - v).abs() <= 0.01 * v, "{}: mesh {} exact {}", name, mv, v);
        assert!((mesh_area(&m) - b.area()).abs() <= 0.01 * b.area(), "{}", name);
        // every arc edge shows up sampled
        let arcs = b.edges.iter().enumerate().filter(|(_, e)| matches!(e, cadaster_kernel::Edge::Arc { .. }));
        for (k, _) in arcs {
            assert!(m.edges[k].len() >= 3);
        }
    }
    // finer chords sit closer to the exact volume
    let b = prism(&l_sheet(), &[], 50.0).unwrap();
    let e1 = (mesh_volume(&b.mesh(0.2)) - b.volume()).abs();
    let e2 = (mesh_volume(&b.mesh(0.01)) - b.volume()).abs();
    assert!(e2 < e1);
}

#[test]
fn a_hundred_random_rounded_holes() {
    let mut rng = Rng(0x1234_5678_9ABC_DEF1);
    let (mut made, mut refused) = (0, 0);
    for _ in 0..100 {
        let (w, h, t) = (rng.range(60.0, 160.0), rng.range(50.0, 120.0), rng.range(1.0, 20.0));
        let mut holes = Vec::new();
        let mut area = 0.0;
        for _ in 0..rng.range(1.0, 6.0) as usize {
            let (x, y) = (rng.range(5.0, w - 5.0), rng.range(5.0, h - 5.0));
            if rng.next() < 0.5 {
                let (hw, hh) = (rng.range(4.0, 30.0), rng.range(4.0, 30.0));
                let r = rng.range(0.3, 0.5) * hw.min(hh);
                holes.push(rounded(x, y, hw, hh, r));
                area += hw * hh - (4.0 - PI) * r * r;
            } else {
                let (len, r) = (rng.range(2.0, 30.0), rng.range(1.0, 8.0));
                let o = slot(x, x + len, y, r);
                holes.push(if rng.next() < 0.5 { o } else { reversed(&o) });
                area += slot_area(len, r);
            }
        }
        match prism(&rect(w, h), &holes, t) {
            Ok(b) => {
                b.check().expect("closed");
                assert!(rel(b.volume(), (w * h - area) * t) < 1e-9);
                assert!(b.mesh(0.1).triangles.len() > 0);
                made += 1;
            }
            Err(_) => refused += 1,
        }
    }
    assert!(made >= 20, "made {} refused {}", made, refused);
}

#[test]
fn write_step_files() {
    let _ = std::fs::create_dir_all("/tmp/b4");
    let files = [
        ("slot_plate", prism(&rect(60.0, 40.0), &[slot(20.0, 40.0, 20.0, 4.0)], 5.0).unwrap()),
        ("rounded_rect", prism(&rounded(0.0, 0.0, 40.0, 30.0, 5.0), &[], 10.0).unwrap()),
        ("l_sheet", prism(&l_sheet(), &[], 50.0).unwrap()),
        ("z_sheet", prism(&z_sheet(), &[], 50.0).unwrap()),
        ("u_sheet", prism(&u_sheet(), &[], 50.0).unwrap()),
        ("reversed_l", prism(&reversed(&l_sheet()), &[], 50.0).unwrap()),
        ("rounded_plate", prism(&rounded(0.0, 0.0, 80.0, 50.0, 8.0), &[rounded(20.0, 15.0, 30.0, 20.0, 4.0), circle(60.0, 35.0, 5.0)], 6.0).unwrap()),
        ("slot_boss", {
            let mut b = prism(&rect(60.0, 40.0), &[], 5.0).unwrap();
            b.boss(FaceId(0), &slot(20.0, 40.0, 20.0, 4.0), 3.0).unwrap();
            b.pocket(FaceId(1), &rounded(10.0, 10.0, 30.0, 20.0, 5.0), 2.0).unwrap();
            b
        }),
        ("l_hole", {
            let mut b = prism(&l_sheet(), &[], 50.0).unwrap();
            b.through_hole([8.0, 1.0], 0.8).unwrap();
            b
        }),
    ];
    for (name, b) in files {
        b.check().expect("closed");
        std::fs::write(format!("/tmp/b4/{}.step", name), b.step(name)).expect("write");
        eprintln!("kernel {} volume {:?} area {:?} faces {}", name, b.volume(), b.area(), b.faces.len());
    }
}

// every point of an outline turned about the origin, to meet tangent joints that are not
// exact in floating point
fn turned(o: &Outline, a: f64) -> Outline {
    let (s, c) = a.sin_cos();
    let r = |p: [f64; 2]| [c * p[0] - s * p[1], s * p[0] + c * p[1]];
    let Outline::Bent { start, sides } = o else { panic!("bent expected") };
    let sides = sides
        .iter()
        .map(|x| match x {
            Side::Line(t) => Side::Line(r(*t)),
            Side::Curve(_) => unreachable!("no curves here"),
            Side::Arc { to, center, ccw } => Side::Arc { to: r(*to), center: r(*center), ccw: *ccw },
        })
        .collect();
    Outline::Bent { start: r(*start), sides }
}

#[test]
fn turned_outlines_keep_their_tangent_joints() {
    let mut rng = Rng(77);
    for _ in 0..200 {
        let a = rng.range(0.0, 2.0 * PI);
        let (w, h) = (rng.range(10.0, 60.0), rng.range(10.0, 60.0));
        let r = rng.range(0.1, 0.5) * w.min(h);
        let o = turned(&rounded(rng.range(-30.0, 30.0), rng.range(-30.0, 30.0), w, h, r), a);
        let b = prism(&o, &[], 3.0).expect("rounded rectangle");
        b.check().expect("closed");
        assert!(rel(b.volume(), (w * h - (4.0 - PI) * r * r) * 3.0) < 1e-11);
        let s = turned(&l_sheet(), a);
        let b = prism(&s, &[], 3.0).expect("sheet");
        assert!(rel(b.volume(), L_AREA * 3.0) < 1e-11);
        let b = prism(&turned(&z_sheet(), a), &[], 3.0).expect("z sheet");
        assert!(rel(b.volume(), Z_AREA * 3.0) < 1e-11);
        let b = prism(&turned(&u_sheet(), a), &[], 3.0).expect("u sheet");
        assert!(rel(b.volume(), U_AREA * 3.0) < 1e-11);
    }
}
