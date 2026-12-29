//! Two spirals of one section: where they lie on each other, and the vase in which their creases are rounded
use cadaster_kernel::*;

const HEIGHT: f64 = 150.0;

fn spiral(twist: f64, wall: Option<VaseWall>) -> Vase {
    Vase { height: HEIGHT, radius: vec![[0.0, 32.0], [60.0, 46.0], [120.0, 28.0], [150.0, 34.0]], twist: vec![[0.0, 0.0], [HEIGHT, twist]], between: Between::Smooth, wall, tolerance: 1e-6 }
}

fn heights(o: &Outline, a: f64, b: f64) -> Vec<f64> {
    two_spirals_rings(o, &spiral(a, None), &spiral(b, None)).unwrap().heights
}

fn near(a: &[f64], b: &[f64]) {
    assert!(a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6), "{a:?} for {b:?}");
}

#[test]
fn sections_lie_on_each_other_after_every_equal_part() {
    let three = lobes(3, 32.0, 9.0).unwrap();
    assert_eq!(equal_parts(&three), 3);
    assert_eq!(equal_parts(&star(5, 32.0, 20.0, 3.0).unwrap()), 5);
    assert_eq!(equal_parts(&rounded(&[[30.0, 0.0], [0.0, 20.0], [-30.0, 0.0], [0.0, -20.0]], 0.0).unwrap()), 2);
    assert_eq!(equal_parts(&Outline::Path(vec![[30.0, 0.0], [0.0, 25.0], [-20.0, -20.0]])), 1);
    // 90 and 90 the other way: 180 degrees over the height, 120 of them at 100 mm
    near(&heights(&three, 90.0, -90.0), &[100.0]);
    near(&heights(&three, 180.0, -180.0), &[50.0, 100.0]);
    // just one part at the top: there it is the rim, no ring
    near(&heights(&three, 60.0, -60.0), &[]);
    near(&heights(&three, 90.0, 90.0), &[]);
    let r = two_spirals_rings(&three, &spiral(90.0, None), &spiral(-90.0, None)).unwrap();
    assert!((r.most * 90.0 - 60.0).abs() < 1e-9 && r.parts == 3);
    // no equal parts: only after a whole turn
    near(&heights(&Outline::Path(vec![[30.0, 0.0], [0.0, 25.0], [-20.0, -20.0]]), 270.0, -270.0), &[100.0]);
    // a turn that goes back: over one part and back through it
    let back = Vase { twist: vec![[0.0, 0.0], [75.0, 90.0], [150.0, 0.0]], between: Between::Straight, ..spiral(0.0, None) };
    let other = Vase { twist: vec![[0.0, 0.0], [75.0, -90.0], [150.0, 0.0]], ..back.clone() };
    near(&two_spirals_rings(&three, &back, &other).unwrap().heights, &[50.0, 100.0]);
}

/// the radius of the outside of a mesh at an angle and a height: the farthest hit of a level ray from the axis
fn radius(m: &Mesh, angle: f64, z: f64) -> f64 {
    let (s, c) = angle.sin_cos();
    let mut far = 0.0f64;
    for t in &m.triangles {
        let p = t.map(|i| m.points[i as usize]);
        if p.iter().all(|q| q[2] < z) || p.iter().all(|q| q[2] > z) {
            continue;
        }
        // the triangle cut at z: two points, then the ray through them
        let mut cut = vec![];
        for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
            if (a[2] - z) * (b[2] - z) < 0.0 {
                let x = (z - a[2]) / (b[2] - a[2]);
                cut.push([a[0] + x * (b[0] - a[0]), a[1] + x * (b[1] - a[1])]);
            }
        }
        let [a, b] = cut[..] else { continue };
        let (u, v) = (c * a[1] - s * a[0], c * b[1] - s * b[0]);
        if u * v <= 0.0 && u != v {
            let x = u / (u - v);
            far = far.max(c * (a[0] + x * (b[0] - a[0])) + s * (a[1] + x * (b[1] - a[1])));
        }
    }
    far
}

/// the largest jump of the slope dr/dz along meridians, from rows of 0.5 mm, between two heights
fn jump(m: &Mesh, from: f64, to: f64) -> f64 {
    let n = ((to - from) / 0.5) as usize;
    let mut worst = 0.0f64;
    for k in 0..24 {
        let angle = 0.013 + std::f64::consts::TAU * k as f64 / 24.0;
        let r: Vec<f64> = (0..=n).map(|i| radius(m, angle, from + 0.5 * i as f64 + 0.0137)).collect();
        worst = worst.max(r.windows(3).map(|w| ((w[2] - 2.0 * w[1] + w[0]) / 0.5).abs()).fold(0.0, f64::max));
    }
    worst
}

fn sound(name: &str, b: &Body) -> Mesh {
    b.check().unwrap();
    let m = b.mesh_checked(0.002).unwrap();
    assert!(m.is_closed(), "{name}");
    if let Some(d) = std::env::var_os("VASE_BLEND_DUMP") {
        std::fs::write(std::path::Path::new(&d).join(format!("{name}.step")), write_step(&[b.clone()], name, 1e-5)).unwrap();
    }
    m
}

#[test]
fn the_waist_of_a_blended_vase_has_no_crease() {
    let o = lobes(3, 32.0, 9.0).unwrap();
    let (a, b) = (spiral(90.0, None), spiral(-90.0, None));
    let made = [&a, &b].map(|v| vase(&without_splits(&o), v).unwrap().body);
    let sharp = combine_crossing_unless(&made[0], &made[1], Combine::Fuse, &|| false).unwrap().unwrap_or_else(|e| panic!("{}", e.text)).body;
    let creased = jump(&sound("creased", &sharp), 95.0, 105.0);
    assert!(creased > 0.3, "{creased}");
    let mut last = sharp.volume_measured().unwrap().value;
    for round in [1.0, 3.0, 8.0] {
        let t = std::time::Instant::now();
        let r = vase_blended(&o, &a, &b, round, 0.01).unwrap_or_else(|e| panic!("{} {}", e.why, e.text));
        println!("round {round}: {:.2} s, error {:.4}, filled {:.3}, volume {:.1}, points {}", t.elapsed().as_secs_f64(), r.error, r.filled, r.volume,
            r.body.faces.iter().map(|f| if let Surface::Spline(s) = &f.surface { s.points.len() } else { 0 }).sum::<usize>());
        let m = sound(&format!("blended{round}"), &r.body);
        let (waist, all) = (jump(&m, 95.0, 105.0), jump(&m, 1.0, 149.0));
        println!("  largest jump of the slope: {creased:.3} before, {waist:.3} at the waist, {all:.3} anywhere");
        assert!(waist < 0.34 / 4.0, "{round}: {waist}");
        assert!(r.error <= 0.01);
        // it only fills creases, the more the larger the radius
        assert!(r.volume > last, "{} {last}", r.volume);
        last = r.volume;
        assert_eq!(r.body.faces.len(), 6);
    }
}

#[test]
fn a_seam_gets_the_radius_that_is_asked() {
    // both upright: the sharpest seam all the way up is the same, and level cuts show its radius (measured with a chord: the arcs of the
    // lobes end near by, so it is a little off)
    let o = lobes(3, 32.0, 9.0).unwrap();
    let still = |turn: f64| Vase { radius: vec![], twist: vec![[0.0, turn], [HEIGHT, turn]], ..spiral(0.0, None) };
    for round in [2.0, 5.0] {
        let r = vase_blended(&o, &still(0.0), &still(-60.0), round, 0.002).unwrap();
        let m = r.body.mesh_checked(0.0005).unwrap();
        // the seams stand where both are equal: at 30 degrees beside a peak
        let at = |w: f64| { let r = radius(&m, w, 70.03); [r * w.cos(), r * w.sin()] };
        let w = 30f64.to_radians();
        let h = 0.15 * round / 25.0;
        let [p, q, s] = [at(w - h), at(w), at(w + h)];
        let len = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        let area = ((q[0] - p[0]) * (s[1] - p[1]) - (q[1] - p[1]) * (s[0] - p[0])) / 2.0;
        let found = len(p, q) * len(q, s) * len(s, p) / (4.0 * area.abs());
        println!("radius {round}: {found:.3}, the wall bends {}", if area < 0.0 { "inwards" } else { "outwards" });
        assert!(area < 0.0 && (found / round - 1.0).abs() < 0.15, "{found} for {round}");
    }
}

#[test]
fn with_a_wall_a_star_a_polygon_and_what_is_refused() {
    let wall = Some(VaseWall { thickness: 2.0, floor: 3.0 });
    let o = lobes(3, 32.0, 9.0).unwrap();
    let r = vase_blended(&o, &spiral(90.0, wall), &spiral(-90.0, wall), 3.0, 0.01).unwrap_or_else(|e| panic!("{} {}", e.why, e.text));
    sound("walled", &r.body);
    let solid = vase_blended(&o, &spiral(90.0, None), &spiral(-90.0, None), 3.0, 0.01).unwrap();
    assert!(r.volume < solid.volume / 3.0);
    for (name, o, a, b) in [("star", star(5, 32.0, 24.0, 4.0).unwrap(), 60.0, -37.0), ("polygon", rounded(&[[32.0, 0.0], [0.0, 32.0], [-32.0, 0.0], [0.0, -32.0]], 6.0).unwrap(), 90.0, -90.0)] {
        let t = std::time::Instant::now();
        let r = vase_blended(&o, &spiral(a, None), &spiral(b, None), 3.0, 0.01).unwrap_or_else(|e| panic!("{name}: {} {}", e.why, e.text));
        println!("{name}: {:.2} s, error {:.4}, filled {:.3}", t.elapsed().as_secs_f64(), r.error, r.filled);
        sound(name, &r.body);
    }
    let why = |o: &Outline, a: f64, b: f64, r: f64| vase_blended(o, &spiral(a, None), &spiral(b, None), r, 0.01).unwrap_err().why;
    assert_eq!(why(&star(5, 32.0, 24.0, 0.0).unwrap(), 60.0, -60.0, 3.0), Refusal::RoundTooLarge);
    assert_eq!(why(&o, 60.0, 60.0, 3.0), Refusal::Empty);
    assert_eq!(why(&o, 60.0, -60.0, 0.0), Refusal::NotPositive);
    assert_eq!(why(&Outline::Circle { center: [40.0, 0.0], radius: 10.0 }, 60.0, -60.0, 3.0), Refusal::SelfOverlap);
}

#[test]
fn the_rim_of_a_drop_is_refused_for_its_corner_and_not_as_an_open_body() {
    // three quarters of a circle and two arcs that run from it, without a corner, to a tip: the rim is one smooth chain that comes back to its start
    let (start, tip) = ([21.0, 0.0], [31.0, 28.0]);
    let arc = |to: [f64; 2], center: [f64; 2], ccw: bool| Side::Arc { to, center, ccw };
    let o = Outline::Bent { start, sides: vec![arc(tip, [65.2, 0.0], false), arc([0.0, 21.0], [0.0, 1304.0 / 14.0], false), arc([0.0, -21.0], [0.0; 2], true), arc(start, [0.0; 2], true)] };
    let b = vase(&o, &Vase { height: 60.0, radius: vec![[0.0, 40.0], [30.0, 50.0], [60.0, 38.0]], twist: vec![[0.0, 0.0], [60.0, 30.0]], ..spiral(0.0, None) }).unwrap().body;
    b.check().unwrap();
    let top = b.faces.iter().find(|f| matches!(&f.surface, Surface::Plane { normal, .. } if normal[2] > 0.9)).unwrap();
    for &(e, _) in &top.outer {
        assert_eq!(fillet_with(&b, &[e], 1.0, GENERAL_TOLERANCE, true).unwrap_err().why, Refusal::EdgesShareVertex);
        assert_eq!(chamfer_with(&b, &[e], 1.0, true, GENERAL_TOLERANCE).unwrap_err().why, Refusal::EdgesShareVertex);
    }
}
