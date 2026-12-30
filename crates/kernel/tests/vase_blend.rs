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

/// the largest jump of the slope along a level circle, by steps of a quarter degree, and its angle in degrees
fn level(m: &Mesh, z: f64) -> (f64, f64) {
    let step = 0.25f64.to_radians();
    let r: Vec<f64> = (0..=1441).map(|i| radius(m, 0.0007 + step * i as f64, z)).collect();
    (1..=1440).map(|i| ((r[i + 1] - 2.0 * r[i] + r[i - 1]).abs() / (step * r[i]), 0.25 * i as f64)).fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a })
}

/// how far two walls are apart at most between two heights
fn apart(a: &Mesh, b: &Mesh, from: f64, to: f64) -> f64 {
    (0..=12).flat_map(|j| (0..180).map(move |i| (from + 0.0173 + (to - from - 0.04) * j as f64 / 12.0, 0.0031 + std::f64::consts::TAU * i as f64 / 180.0))).map(|(z, w)| (radius(a, w, z) - radius(b, w, z)).abs()).fold(0.0, f64::max)
}

fn united(o: &Outline, a: &Vase, b: &Vase) -> Body {
    let made = [a, b].map(|v| vase(&without_splits(o), v).unwrap().body);
    combine_crossing_unless(&made[0], &made[1], Combine::Fuse, &|| false).unwrap().unwrap_or_else(|e| panic!("{}", e.text)).body
}

#[test]
fn only_the_ring_goes_and_the_seams_stay() {
    let o = lobes(3, 32.0, 9.0).unwrap();
    let (a, b) = (spiral(90.0, None), spiral(-90.0, None));
    let old = sound("creased", &united(&o, &a, &b));
    let t = std::time::Instant::now();
    let r = vase_ringed(&o, &a, &b, 3.0, None, &[], 0.005).unwrap_or_else(|e| panic!("{} {}", e.why, e.text));
    println!("rings: {:.2} s, error {:.4}, filled {:.3}, bands {:?}, points {}", t.elapsed().as_secs_f64(), r.error, r.filled, r.bands, r.body.faces.iter().map(|f| if let Surface::Spline(s) = &f.surface { s.points.len() } else { 0 }).sum::<usize>());
    let m = sound("rings", &r.body);
    // six seams: six faces under the band, six in it, six over it, the foot and the top
    assert_eq!(r.body.faces.len(), 20);
    let [low, high] = r.bands[0];
    let reach = |f: &Face| if let Surface::Spline(s) = &f.surface { s.points.iter().fold([f64::MAX, f64::MIN], |m, p| [m[0].min(p[2]), m[1].max(p[2])]) } else { [0.0; 2] };
    assert_eq!(r.body.faces.iter().filter(|f| { let z = reach(f); (z[0] - low).abs() < 1e-9 && (z[1] - high).abs() < 1e-9 }).count(), 6);
    assert!(r.bands.len() == 1 && (low + high - 200.0).abs() < 1e-6 && high - low > 20.0 && high - low < 45.0);
    let (was, now) = (jump(&old, low - 2.0, high + 2.0), jump(&m, low - 2.0, high + 2.0));
    println!("  slope up and down: {was:.4} before, {now:.4} in the band and beside it");
    // (the triangles lie within 0.002 mm: that alone is up to 0.016 of a slope over half a millimetre; on the true surface it is 0.015)
    assert!(was > 0.3 && now < 0.03);
    // nothing changes outside the band, and a seam there is as sharp as it was
    let far = apart(&old, &m, 0.5, low).max(apart(&old, &m, high, 149.5));
    println!("  the walls outside the band are {far:.4} mm apart at most");
    assert!(far < 0.015);
    for z in [20.03, 50.03, 70.03, 130.03] {
        let (x, y) = (level(&old, z), level(&m, z));
        println!("  z {z}: seam {:.4} before, {:.4} now", x.0, y.0);
        assert!(x.0 > 0.3 && (y.0 / x.0 - 1.0).abs() < 0.02, "{x:?} {y:?}");
    }
    // in the band no seam is sharper than before; at the ring there is none
    for by in [0.03, 1.0, 2.0, 4.0, 8.0, 12.0, 15.0] {
        let (x, y) = (level(&old, 100.0 + by).0, level(&m, 100.0 + by).0);
        println!("  {by} mm over the ring: {x:.4} before, {y:.4} now");
        assert!(y < x.max(0.025) + 0.002, "{by}: {y} {x}");
    }
    // a band of another height
    let wide = vase_ringed(&o, &a, &b, 3.0, Some(60.0), &[], 0.005).unwrap();
    assert!((wide.bands[0][0] - 70.0).abs() < 1e-9 && (wide.bands[0][1] - 130.0).abs() < 1e-9 && wide.filled > r.filled);
    sound("rings60", &wide.body);
}

#[test]
fn rings_that_are_many_near_an_end_walled_and_none() {
    let o = lobes(3, 32.0, 9.0).unwrap();
    let make = |o: &Outline, a: f64, b: f64, band: Option<f64>, wall: Option<VaseWall>| vase_ringed(o, &spiral(a, wall), &spiral(b, wall), 3.0, band, &[], 0.005);
    let say = |name: &str, r: VaseBlended| { println!("{name}: bands {:?}, error {:.4}, filled {:.3}, {} faces", r.bands, r.error, r.filled, r.body.faces.len()); sound(name, &r.body); r };
    let two = say("tworings", make(&o, 180.0, -180.0, None, None).unwrap());
    assert!(two.bands.len() == 2 && two.bands[0][1] <= two.bands[1][0] + 1e-9);
    let full = say("bandstouch", make(&o, 180.0, -180.0, Some(80.0), None).unwrap());
    assert!((full.bands[0][1] - 75.0).abs() < 1e-9 && (full.bands[1][0] - 75.0).abs() < 1e-9);
    // just under the top, and just over the foot
    let top = say("neartop", make(&o, 62.0, -62.0, None, None).unwrap());
    assert!(top.bands[0][1] == HEIGHT);
    let late = |s: f64| Vase { twist: vec![[0.0, s * 55.0], [HEIGHT, s * 90.0]], ..spiral(0.0, None) };
    let foot = say("nearfoot", vase_ringed(&o, &late(1.0), &late(-1.0), 3.0, Some(60.0), &[], 0.005).unwrap());
    assert!(foot.bands[0][0] == 0.0 && foot.bands[0][1] > 40.0);
    let wall = Some(VaseWall { thickness: 2.0, floor: 3.0 });
    let r = say("walledrings", make(&o, 90.0, -90.0, None, wall).unwrap());
    assert!(r.volume < 100_000.0);
    // the seams wander with two different turns; other sections
    say("ratio", make(&o, 120.0, -74.2, None, None).unwrap());
    say("starrings", make(&star(5, 32.0, 24.0, 4.0).unwrap(), 60.0, -37.0, None, None).unwrap());
    say("polygonrings", make(&rounded(&[[32.0, 0.0], [0.0, 32.0], [-32.0, 0.0], [0.0, -32.0]], 6.0).unwrap(), 90.0, -90.0, None, None).unwrap());
    assert_eq!(make(&o, 60.0, -60.0, None, None).unwrap_err().why, Refusal::Empty);
    assert_eq!(make(&o, 90.0, -90.0, Some(0.0), None).unwrap_err().why, Refusal::NotPositive);
    assert_eq!(make(&star(5, 32.0, 24.0, 0.0).unwrap(), 60.0, -60.0, None, None).unwrap_err().why, Refusal::RoundTooLarge);
}

#[test]
fn one_ring_of_two_keeps_its_crease() {
    let o = lobes(3, 32.0, 9.0).unwrap();
    let (a, b) = (spiral(180.0, None), spiral(-180.0, None));
    let old = sound("tworingscreased", &united(&o, &a, &b));
    let r = vase_ringed(&o, &a, &b, 3.0, None, &[52.0], 0.005).unwrap();
    let m = sound("oneleft", &r.body);
    assert!(r.bands.len() == 1 && r.bands[0][0] > 90.0);
    let at = |m: &Mesh, z: f64| jump(m, z - 2.0, z + 2.0);
    println!("left: {:.3} at 50, {:.3} at 100; before {:.3} and {:.3}", at(&m, 50.0), at(&m, 100.0), at(&old, 50.0), at(&old, 100.0));
    assert!((at(&m, 50.0) - at(&old, 50.0)).abs() < 0.03 && at(&m, 50.0) > 0.3 && at(&m, 100.0) < 0.08 && at(&old, 100.0) > 0.3);
    let far = apart(&old, &m, 0.5, 90.0);
    println!("  under the band {far:.4} mm apart");
    assert!(far < 0.015);
    // under the crease, over it to the band, the band, over it
    assert_eq!(r.body.faces.len(), 26);
    assert_eq!(vase_ringed(&o, &a, &b, 3.0, None, &[52.0, 99.0], 0.005).unwrap_err().why, Refusal::Empty);
}
