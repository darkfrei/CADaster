// booleans of a body and its mirror image (src/boolean_saddle.rs): walls that are tangent in a place and cross there. The volumes are
// worked out here from the sections (`shared`), apart from the kernel; for the pipes they are known in closed form.
mod common;
use cadaster_kernel::{combine, combine_any, combine_crossing, combine_touching, lobes, prism, revolve, star, vase, Between, Body, Combine, Outline, Refusal, Vase, VaseWall};
use common::assert_closed;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use Combine::{Common, Cut, Fuse};

const RADII: [[f64; 2]; 3] = [[0.0, 30.0], [50.0, 40.0], [100.0, 28.0]];

fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}
fn ngon(n: usize, r: f64, a: f64) -> Outline {
    Outline::Path((0..n).map(|i| { let t = a + TAU * i as f64 / n as f64; [r * t.cos(), r * t.sin()] }).collect())
}
fn block(lo: [f64; 3], hi: [f64; 3]) -> Body {
    let p = prism(&Outline::Path(vec![[0.0, 0.0], [hi[0] - lo[0], 0.0], [hi[0] - lo[0], hi[1] - lo[1]], [0.0, hi[1] - lo[1]]]), &[], hi[2] - lo[2]).unwrap();
    p.placed(lo, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap()
}
/// a rod of radius 5, 40 long, its middle in `o`, its axis in the plane z = o.z at the angle a
fn rod(o: [f64; 3], a: f64) -> Body {
    let z = [a.cos(), a.sin(), 0.0];
    let from = [o[0] - 20.0 * z[0], o[1] - 20.0 * z[1], o[2]];
    revolve(&[[0.0, 0.0], [5.0, 0.0], [5.0, 40.0], [0.0, 40.0]]).unwrap().placed(from, [0.0, 0.0, 1.0], [a.sin(), -a.cos(), 0.0], z).unwrap()
}
fn pulled(o: &Outline, turn: f64, wall: Option<VaseWall>, between: Between) -> Body {
    vase(o, &Vase { height: 100.0, radius: RADII.to_vec(), twist: vec![[0.0, 0.0], [100.0, turn]], between, wall, tolerance: 1e-6 }).unwrap().body
}
fn pair(o: &Outline, turn: f64, wall: Option<VaseWall>, between: Between) -> [Body; 2] {
    [pulled(o, turn, wall.clone(), between), pulled(o, -turn, wall, between)]
}

/// what a wavy vase (`lobes n 30 6`) shares with its mirror image: the section on a ray at the angle p is r(p - t) for the one and r(p + t)
/// for the other; the smaller of the two, squared and halved, over all rays and heights
fn shared(n: usize, turn: f64) -> f64 {
    let half = PI / n as f64;
    let (c, low) = (half.cos(), 24.0);
    let m = 0.5 * (900.0 + low * low - 60.0 * low * c);
    let b = (1.0 + c) * 6.0;
    let x = 2.0 * m / (b + (b * b + 4.0 * (1.0 - c) * m).sqrt());
    let (out, inn) = (30.0 - x, low + x);
    // the angle at which the two arcs touch
    let joint = (0.5 * inn * half.sin()).atan2(0.5 * (out + inn * half.cos()));
    let r = |p: f64| {
        let p = ((p + half).rem_euclid(2.0 * half) - half).abs();
        if p <= joint { out * p.cos() + (x * x - (out * p.sin()).powi(2)).sqrt() } else { let q = half - p; inn * q.cos() - (x * x - (inn * q.sin()).powi(2)).max(0.0).sqrt() }
    };
    // the natural cubic through the three radii
    let bend = 6.0 * ((28.0 - 40.0) / 50.0 - (40.0 - 30.0) / 50.0) / 200.0 * 2500.0 / 6.0;
    let size = |z: f64| {
        let (u, a, b, up) = if z < 50.0 { (z / 50.0, 30.0, 40.0, true) } else { (z / 50.0 - 1.0, 40.0, 28.0, false) };
        let v = if up { u } else { 1.0 - u };
        ((1.0 - u) * a + u * b + (v.powi(3) - v) * bend) / 30.0
    };
    let (nz, np) = (1600, 1600);
    let mut sum = 0.0;
    for i in 0..nz {
        let z = 100.0 * (i as f64 + 0.5) / nz as f64;
        let t = (turn * z / 100.0).to_radians();
        let s: f64 = (0..np).map(|k| { let p = half * (k as f64 + 0.5) / np as f64; r(p - t).min(r(p + t)).powi(2) }).sum();
        // (2 n halves of a wave, all alike)
        sum += size(z).powi(2) * 0.5 * s * (half / np as f64) * 2.0 * n as f64 * 100.0 / nz as f64;
    }
    sum
}

fn near(a: f64, b: f64, part: f64, what: &str) {
    assert!((a - b).abs() < part * b, "{what}: {a:.6} and not {b:.6}");
}
/// fuse and common by the new way: sound, and with these volumes
fn both(a: &Body, b: &Body, shared: Option<(f64, f64)>, what: &str) -> [Body; 2] {
    let made = [Fuse, Common].map(|how| {
        let c = combine_crossing(a, b, how).unwrap_or_else(|e| panic!("{what} {how:?}: {} {}", e.refusal, e.text));
        assert_eq!((c.faces.len(), c.edges.len(), c.vertices.len()), (c.body.faces.len(), c.body.edges.len(), c.body.vertices.len()), "{what}");
        c.body.check().unwrap();
        assert_closed(&c.body.mesh_checked(0.05).unwrap());
        c.body
    });
    near(volume(&made[0]) + volume(&made[1]), volume(a) + volume(b), 1e-9, what);
    if let Some((s, part)) = shared {
        near(volume(&made[1]), s, part, what);
    }
    made
}

/// the smallest examples of what was thought to be refused and was not: flat ends in one plane with outlines that cross, an edge through an edge
#[test]
fn outlines_that_cross_in_one_plane_were_never_refused() {
    let s = 0.5f64.sqrt();
    let bar = block([-3.0, -3.0, -3.0], [3.0, 0.0, 3.0]).placed([10.0, 5.0, 10.0], [s, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, s]).unwrap();
    for (a, b, fuse) in [
        (prism(&ngon(6, 10.0, 0.0), &[], 10.0).unwrap(), prism(&ngon(6, 10.0, PI / 6.0), &[], 10.0).unwrap(), 2784.609_690_826_527),
        (block([0.0; 3], [10.0, 4.0, 5.0]), block([3.0, -3.0, 0.0], [7.0, 7.0, 5.0]), 320.0),
        (block([0.0; 3], [10.0; 3]), bar, 1081.0),
    ] {
        let made = combine(&a, &b, Fuse).or_else(|_| combine_any(&a, &b, Fuse).map(|c| c.body)).or_else(|_| combine_touching(&a, &b, Fuse).map(|c| c.body)).unwrap();
        near(volume(&made), fuse, 1e-9, "fuse");
        // nothing is tangent there: the new way says so at once
        assert_eq!(combine_crossing(&a, &b, Fuse).unwrap_err().refusal, Refusal::Touching);
    }
}

/// the smallest example of what was refused: two pipes of one radius whose axes cross (Archimedes: 16/3 r^3 in common)
#[test]
fn pipes_of_one_radius() {
    for a in [FRAC_PI_2, 1.0, 2.5] {
        let (x, y) = (rod([0.0; 3], 0.0), rod([0.0; 3], a));
        assert_eq!(combine_touching(&x, &y, Fuse).unwrap_err().refusal, Refusal::Touching);
        both(&x, &y, Some((16.0 / 3.0 * 125.0 / a.sin(), 1e-7)), "pipes");
        // four wedges would be left that touch in two points
        assert_eq!(combine_crossing(&x, &y, Cut).unwrap_err().refusal, Refusal::LineContact);
    }
}

/// not quite in the middle: never a wrong body
#[test]
fn pipes_nearly_in_one_plane() {
    let x = rod([0.0; 3], 0.0);
    for d in [1e-9, 1e-7, 3e-6, 1e-5, 1e-4, 1e-3, 1e-2] {
        let y = rod([0.0, 0.0, d], FRAC_PI_2);
        for how in [Fuse, Common] {
            match combine_crossing(&x, &y, how) {
                Ok(c) => near(volume(&c.body), if how == Fuse { 2000.0 * PI - 2000.0 / 3.0 } else { 2000.0 / 3.0 }, 1e-3, "pipes"),
                Err(e) => assert!(d > 1e-7 && matches!(e.refusal, Refusal::NearlySame | Refusal::Touching | Refusal::Unsupported), "{d}: {}", e.text),
            }
        }
    }
}

#[test]
fn a_vase_and_its_mirror_image() {
    // (3 lobes, 60 degrees: the flat tops lie on each other whole; 5 lobes, 60: a whole section is common at 60 mm)
    // (4 lobes, 7 degrees: near the foot the walls stay within 0.00001 mm of each other for a while)
    for (n, turn) in [(3, 60.0), (5, 60.0), (5, 30.0), (4, 7.0)] {
        let o = lobes(n, 30.0, 6.0).unwrap();
        let [a, b] = pair(&o, turn, None, Between::Smooth);
        assert_eq!(combine_touching(&a, &b, Fuse).unwrap_err().refusal, Refusal::Touching);
        both(&a, &b, Some((shared(n, turn), 2e-6)), &format!("{n} lobes, {turn} degrees"));
    }
}

#[test]
fn a_hollow_vase_and_its_mirror_image() {
    let o = lobes(5, 30.0, 6.0).unwrap();
    let [a, b] = pair(&o, 60.0, Some(VaseWall { thickness: 2.0, floor: 2.0 }), Between::Smooth);
    // (the number: integrated along rays, by a script apart from the kernel)
    both(&a, &b, Some((14_769.829_0, 1e-5)), "hollow");
}

#[test]
fn other_sections_and_laws() {
    let four = lobes(4, 30.0, 5.0).unwrap();
    for (what, o, turn, between) in [("polygon", ngon(5, 30.0, 0.0), 50.0, Between::Smooth), ("round star", star(6, 30.0, 21.0, 1.5).unwrap(), 40.0, Between::Smooth), ("straight between", four, 50.0, Between::Straight)] {
        let [a, b] = pair(&o, turn, None, between);
        both(&a, &b, None, what);
    }
}

/// what one vase leaves of the other
#[test]
fn a_vase_cut_out_of_its_mirror_image() {
    let o = lobes(5, 30.0, 6.0).unwrap();
    let [a, b] = pair(&o, 30.0, None, Between::Smooth);
    // five slivers, each by itself
    assert_eq!(combine_crossing(&a, &b, Cut).unwrap_err().refusal, Refusal::Pieces);
    // a disc through them holds them together
    let disc = prism(&Outline::Circle { center: [0.0; 2], radius: 45.0 }, &[], 5.0).unwrap().placed([0.0, 0.0, 40.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
    let held = combine_any(&a, &disc, Fuse).unwrap().body;
    let [cut, common] = [Cut, Common].map(|how| combine_crossing(&held, &b, how).unwrap().body);
    cut.check().unwrap();
    assert_closed(&cut.mesh_checked(0.05).unwrap());
    near(volume(&cut) + volume(&common), volume(&held), 1e-9, "cut and common");
    // where a whole section is common the slivers touch each other in points
    let [a, b] = pair(&o, 60.0, None, Between::Smooth);
    assert_eq!(combine_crossing(&a, &b, Cut).unwrap_err().refusal, Refusal::LineContact);
}

/// a peg whose flat foot is tangent to a twisted wall in a point of its ridge, the ridge through the middle of the foot: the wall comes up
/// through the foot on one side and the ridge only touches it there
#[test]
fn a_peg_on_the_ridge_of_a_twisted_prism() {
    let (h, turn) = (120.0, FRAC_PI_2);
    let vase = cadaster_kernel::twisted(&ngon(6, 30.0 / (PI / 6.0).cos(), 0.0), &[], h, 90.0).unwrap();
    let r = 30.0 / (PI / 6.0).cos();
    for part in [0.25, 0.5] {
        let t = turn * part;
        let p = [r * t.cos(), r * t.sin(), h * part];
        let unit = |v: [f64; 3]| { let l = v.iter().map(|x| x * x).sum::<f64>().sqrt(); v.map(|x| x / l) };
        let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        // along the ridge, along the side that begins there, and out
        let climb = unit([-p[1] * turn / h, p[0] * turn / h, 1.0]);
        let side = [(2.0 * PI / 3.0 + t).cos(), (2.0 * PI / 3.0 + t).sin(), 0.0];
        let out = unit(cross(side, climb));
        let peg = prism(&Outline::Circle { center: [0.0; 2], radius: 1.0 }, &[], 3.0).unwrap().placed(p, climb, cross(out, climb), out).unwrap();
        both(&vase, &peg, None, "peg");
        let [cut, common] = [Cut, Common].map(|how| combine_crossing(&vase, &peg, how).unwrap().body);
        assert_closed(&cut.mesh_checked(0.05).unwrap());
        near(volume(&cut) + volume(&common), volume(&vase), 1e-9, "peg");
    }
}
