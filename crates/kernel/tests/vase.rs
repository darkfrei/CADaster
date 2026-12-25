// vases: a section pulled up while it turns and grows or shrinks by laws of the height.
// Expected volumes: docs/research-spiral-vase.md, section 7, and the closed formula, integrated here.
// VK67_DUMP=1 writes every body to /tmp/vk67/*.step

use cadaster_kernel::*;
use std::f64::consts::{PI, TAU};

type P = [f64; 2];

// ---- the formula, apart from the code of the kernel

/// a law through points: natural cubic (the equations solved by plain elimination) or straight
struct Curve {
    p: Vec<P>,
    m: Vec<f64>,
}

impl Curve {
    fn new(p: &[P], between: Between) -> Curve {
        let n = p.len();
        let mut a = vec![vec![0.0; n + 1]; n];
        a[0][0] = 1.0;
        a[n - 1][n - 1] = 1.0;
        for i in 1..n - 1 {
            if between == Between::Straight {
                a[i][i] = 1.0;
                continue;
            }
            let (h, l) = (p[i][0] - p[i - 1][0], p[i + 1][0] - p[i][0]);
            a[i][i - 1] = h;
            a[i][i] = 2.0 * (h + l);
            a[i][i + 1] = l;
            a[i][n] = 6.0 * ((p[i + 1][1] - p[i][1]) / l - (p[i][1] - p[i - 1][1]) / h);
        }
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    let f = a[j][i] / a[i][i];
                    for k in 0..=n {
                        a[j][k] -= f * a[i][k];
                    }
                }
            }
        }
        Curve { p: p.to_vec(), m: (0..n).map(|i| a[i][n] / a[i][i]).collect() }
    }

    fn at(&self, z: f64) -> f64 {
        let i = (0..self.p.len() - 2).find(|&i| z < self.p[i + 1][0]).unwrap_or(self.p.len() - 2);
        let ([a, u], [b, v]) = (self.p[i], self.p[i + 1]);
        let (h, x) = (b - a, (z - a) / (b - a));
        let bend = |y: f64, m: f64| (y * y * y - y) * m * h * h / 6.0;
        (1.0 - x) * u + x * v + bend(1.0 - x, self.m[i]) + bend(x, self.m[i + 1])
    }

    /// the integral of f(z) from a to b (Simpson's rule, a thousand steps between two points of the law)
    fn sum(&self, a: f64, b: f64, f: impl Fn(f64) -> f64) -> f64 {
        let mut total = 0.0;
        for w in self.p.windows(2) {
            let (a, b) = (w[0][0].max(a), w[1][0].min(b));
            if b > a {
                let n = 1000;
                let h = (b - a) / n as f64;
                total += (0..=n).map(|i| {
                    // (a step inside: at the joint itself the law changes the piece)
                    let z = (a + h * i as f64).clamp(a + 1e-13, b - 1e-13);
                    f(z) * if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }
                }).sum::<f64>() * h / 3.0;
            }
        }
        total
    }
}

/// the area of an outline of lines and arcs
fn area(o: &Outline) -> f64 {
    let (start, sides) = match o {
        Outline::Circle { radius, .. } => return PI * radius * radius,
        Outline::Path(p) => (p[0], p.iter().skip(1).chain([&p[0]]).map(|q| Side::Line(*q)).collect::<Vec<_>>()),
        Outline::Bent { start, sides } => (*start, sides.clone()),
    };
    let (mut at, mut sum) = (start, 0.0);
    for s in &sides {
        // Green: half the integral of x dy - y dx
        let to = match s {
            Side::Line(q) => *q,
            Side::Curve(_) => unreachable!("no curves here"),
            Side::Arc { to, center: c, ccw } => {
                let (r, a, b) = ((at[0] - c[0]).hypot(at[1] - c[1]), (at[1] - c[1]).atan2(at[0] - c[0]), (to[1] - c[1]).atan2(to[0] - c[0]));
                let turn = if *ccw { (b - a).rem_euclid(TAU) } else { -(a - b).rem_euclid(TAU) };
                sum += 0.5 * (r * r * turn + c[0] * (to[1] - at[1]) - c[1] * (to[0] - at[0]));
                at = *to;
                continue;
            }
        };
        sum += 0.5 * (at[0] * to[1] - to[0] * at[1]);
        at = to;
    }
    sum.abs()
}

/// A0 * the integral of s^2; with a wall: less the areas of the inset sections, each measured as a figure of its own
fn formula(o: &Outline, v: &Vase) -> f64 {
    let flat = [[0.0, 1.0], [v.height, 1.0]];
    let r = Curve::new(if v.radius.is_empty() { &flat } else { &v.radius }, v.between);
    let s = |z: f64| r.at(z) / r.p[0][1];
    let mut all = area(o) * r.sum(0.0, v.height, |z| s(z) * s(z));
    if let Some(w) = v.wall {
        all -= r.sum(w.floor, v.height, |z| area(&inset(&scaled(o, s(z)), w.thickness).unwrap()));
    }
    all
}

// ---- helpers

fn spec(height: f64) -> Vase {
    Vase { height, radius: vec![], twist: vec![], between: Between::Smooth, wall: None, tolerance: GENERAL_TOLERANCE }
}

fn turned(height: f64, degrees: f64) -> Vec<P> {
    vec![[0.0, 0.0], [height, degrees]]
}

fn volume_of(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}

fn mesh_volume(m: &Mesh) -> f64 {
    m.triangles.iter().map(|t| {
        let [a, b, c] = t.map(|i| m.points[i as usize]);
        (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
    }).sum()
}

fn kinds(b: &Body) -> String {
    let mut n = std::collections::BTreeMap::new();
    for f in &b.faces {
        let k = match &f.surface {
            Surface::Plane { .. } => "plane".to_string(),
            Surface::Cylinder { .. } => "cylinder".into(),
            Surface::Cone { .. } => "cone".into(),
            Surface::Spline(s) => format!("spline {}x{} of {}x{}", s.degree[0], s.degree[1], s.points.len() / s.nv, s.nv),
            Surface::Screw { .. } => "screw".into(),
            _ => "other".into(),
        };
        *n.entry(k).or_insert(0) += 1;
    }
    format!("{n:?}")
}

/// builds, proves from outside: check, formula, two closed meshes, through STEP and back
fn good(name: &str, o: &Outline, v: &Vase) -> VaseMade {
    let t = std::time::Instant::now();
    let m = vase(o, v).unwrap_or_else(|e| panic!("{name}: {e}"));
    let made = t.elapsed();
    let b = &m.body;
    b.check().unwrap();
    let want = formula(o, v);
    let got = b.volume_measured().unwrap();
    let off = (got.value - want) / want;
    println!("{name}: {want:.6} got {:.6} rel {off:.1e}, fit {:.1e}, pieces {}, {} in {made:?}", got.value, m.error, m.pieces, kinds(b));
    assert!(off.abs() < 1e-6 * (v.tolerance / 1e-6).max(0.01), "{name}: {off:e}");
    assert!(m.error <= v.tolerance);
    let size = v.height.max(2.0 * reach(o));
    for chord in [2e-3 * size, 7e-4 * size] {
        let mesh = if kinds(b).contains("screw") { b.mesh(chord) } else { b.mesh_checked(chord).unwrap() };
        assert!(mesh.is_closed(), "{name} at {chord}");
        // (a thin wall loses the chord on both sides)
        let thin = v.wall.map_or(1.0, |w| 0.1 * size / w.thickness);
        assert!((mesh_volume(&mesh) / want - 1.0).abs() < 0.03 * thin.max(1.0), "{name}: mesh {}", mesh_volume(&mesh));
    }
    let text = write_step(std::slice::from_ref(b), name, 1e-6);
    let back = read_step(text.as_bytes()).unwrap();
    assert_eq!(back.solids.len(), 1, "{name}");
    let again = volume_of(&back.solids[0].body);
    assert!((again / want - 1.0).abs() < 1e-7, "{name}: read back {again}");
    if std::env::var_os("VK67_DUMP").is_some() {
        std::fs::create_dir_all("/tmp/vk67").unwrap();
        std::fs::write(format!("/tmp/vk67/{name}.step"), text).unwrap();
    }
    m
}

fn refused(o: &Outline, v: &Vase, why: Refusal) -> VaseRefusal {
    let e = vase(o, v).expect_err("made");
    println!("{e} (z {:?})", e.z);
    assert_eq!(e.why, why);
    e
}

/// the outline as arcs round centres on two circles, tangent (section A of the research)
fn waves(n: usize, r0: f64, ra: f64, rb: f64) -> Outline {
    let g = PI / n as f64;
    let d = r0 * g.cos() + ((ra + rb).powi(2) - (r0 * g.sin()).powi(2)).sqrt();
    let c = |i: usize| { let r = if i % 2 == 0 { r0 } else { d }; [r * (g * i as f64).cos(), r * (g * i as f64).sin()] };
    let joint = |i: usize| {
        let (a, b) = (c(i), c((i + 1) % (2 * n)));
        let x = if i % 2 == 0 { ra } else { rb } / (ra + rb);
        [a[0] + x * (b[0] - a[0]), a[1] + x * (b[1] - a[1])]
    };
    Outline::Bent { start: joint(2 * n - 1), sides: (0..2 * n).map(|i| Side::Arc { to: joint(i), center: c(i), ccw: i % 2 == 0 }).collect() }
}

/// a circle with round ribs centred on it (section C); `foot` > 0: the corners at their feet rounded
fn ribs(n: usize, r: f64, rib: f64, foot: f64) -> Outline {
    let on = |r: f64, a: f64| [r * a.cos(), r * a.sin()];
    let (mut start, mut sides) = (None, vec![]);
    // the circle of the foot touches the big one from outside and the rib from outside
    let (big, near) = (r + foot, rib + foot);
    let half = ((big * big + r * r - near * near) / (2.0 * big * r)).acos();
    for i in 0..n {
        let (a, next) = (TAU * i as f64 / n as f64, TAU * (i + 1) as f64 / n as f64);
        let c = on(r, a);
        let foots = [on(big, a - half), on(big, a + half)];
        let touch = |f: P| [c[0] + (f[0] - c[0]) * rib / near, c[1] + (f[1] - c[1]) * rib / near];
        start.get_or_insert(touch(foots[0]));
        sides.push(Side::Arc { to: touch(foots[1]), center: c, ccw: true });
        if foot > 0.0 {
            sides.push(Side::Arc { to: on(r, a + half), center: foots[1], ccw: false });
        }
        sides.push(Side::Arc { to: on(r, next - half), center: [0.0, 0.0], ccw: true });
        if foot > 0.0 {
            let f = on(big, next - half);
            let c = on(r, next);
            sides.push(Side::Arc { to: [c[0] + (f[0] - c[0]) * rib / near, c[1] + (f[1] - c[1]) * rib / near], center: f, ccw: false });
        }
    }
    Outline::Bent { start: start.unwrap(), sides }
}

/// the three vases of the research. His sections are drawn at their largest size; here the drawn section is the foot
fn three() -> [(&'static str, Outline, Vase, f64); 3] {
    let a = Vase { radius: vec![[0.0, 34.0], [60.0, 46.0], [130.0, 26.0], [180.0, 36.0]], twist: turned(180.0, 120.0), ..spec(180.0) };
    let b = Vase { radius: vec![[0.0, 33.0], [70.0, 45.0], [180.0, 30.0]], twist: vec![[0.0, 0.0], [90.0, 60.0], [180.0, 0.0]], ..spec(180.0) };
    let c = Vase { radius: vec![[0.0, 30.0], [60.0, 46.0], [130.0, 27.0], [180.0, 34.0]], twist: turned(180.0, 90.0), ..spec(180.0) };
    [
        ("vase_a", scaled(&waves(6, 34.0, 12.0, 20.0), 34.0 / 46.0), a, 619560.428),
        ("vase_b", star(12, 33.0, 33.0 * 38.0 / 45.0, 0.0).unwrap(), b, 767006.652),
        ("vase_c", scaled(&ribs(8, 42.0, 4.0, 0.0), 30.0 / 46.0), c, 650063.684),
    ]
}

fn his(file: &str) -> Option<f64> {
    let text = std::fs::read_to_string(format!("/home/claude/work/vase/runs/{file}.step")).ok()?;
    let m = read_step(text.as_bytes()).unwrap();
    Some(volume_of(&m.solids[0].body))
}

// ---- the tests

#[test]
fn the_three_vases_of_the_research() {
    for ((name, o, v, want), file) in three().into_iter().zip(["v1_lobes", "v2_star", "v3_ribs"]) {
        let m = good(name, &o, &v);
        let got = volume_of(&m.body);
        assert!((got - want).abs() < 6e-3, "{name}: {got} {want}");
        if let Some(x) = his(file) {
            println!("{name}: his file {x:.6}, ours {got:.6}, apart {:.1e}", got - x);
            assert!((got - x).abs() < 0.01);
        }
    }
}

#[test]
fn the_three_vases_with_a_wall_and_a_floor() {
    let wall = Some(VaseWall { thickness: 1.2, floor: 2.0 });
    for ((name, o, v, _), (want, file)) in three().into_iter().zip([(53982.746, "v1_lobes_wall"), (63486.927, "v2_star_wall")]) {
        let m = good(&format!("{name}_wall"), &o, &Vase { wall, ..v });
        let got = volume_of(&m.body);
        assert!((got - want).abs() < 2e-3, "{name}: {got} {want}");
        assert_eq!(m.inside.len(), m.outside.len());
        assert!(m.floor.is_some());
        if let Some(x) = his(file) {
            println!("{name}: his file {x:.6}, ours {got:.6}, apart {:.1e}", got - x);
            assert!((got - x).abs() < 0.01);
        }
    }
    // the ribs meet the circle in sharp corners: refused, until they are round
    let [_, _, (_, o, v, _)] = three();
    let e = refused(&o, &Vase { wall, ..v.clone() }, Refusal::WallCorner);
    assert!(e.text.contains("round it"));
    let round = scaled(&ribs(8, 42.0, 4.0, 3.0), 30.0 / 46.0);
    good("vase_c_round_foot_wall", &round, &Vase { wall, ..v });
}

#[test]
fn an_even_twist_alone_is_the_old_twisted_pull() {
    let hexagon = Outline::Path((0..6).map(|i| [40.0 * (TAU * i as f64 / 6.0).cos(), 40.0 * (TAU * i as f64 / 6.0).sin()]).collect());
    for (o, deg) in [(hexagon, 120.0), (lobes(8, 40.0, 8.0).unwrap(), -90.0), (Outline::Circle { center: [5.0, 0.0], radius: 10.0 }, 200.0), (star(5, 30.0, 20.0, 2.0).unwrap(), 0.0)] {
        let old = twisted(&o, &[], 180.0, deg).unwrap();
        for radius in [vec![], vec![[0.0, 40.0], [100.0, 40.0], [180.0, 40.0]]] {
            let new = vase(&o, &Vase { twist: turned(180.0, deg), radius, ..spec(180.0) }).unwrap();
            assert!((volume_of(&new.body) / volume_of(&old) - 1.0).abs() < 1e-9);
            // the same body, face by face
            assert_eq!(new.body, old);
            assert_eq!(new.outside.len(), old.faces.len() - 2);
        }
    }
}

#[test]
fn a_round_vase_is_a_turned_body() {
    let o = Outline::Circle { center: [0.0, 0.0], radius: 30.0 };
    let r = vec![[0.0, 30.0], [50.0, 45.0], [90.0, 45.0], [140.0, 20.0], [180.0, 28.0]];
    let v = Vase { radius: r.clone(), twist: turned(180.0, 70.0), between: Between::Straight, ..spec(180.0) };
    let m = good("round_straight", &o, &v);
    let mut profile = r.clone();
    profile.insert(0, [0.0, 0.0]);
    profile.push([0.0, 180.0]);
    let turned = revolve(&profile.iter().enumerate().map(|(i, p)| if i == 0 { [0.0, 0.0] } else if i == profile.len() - 1 { [0.0, 180.0] } else { [p[1], p[0]] }).collect::<Vec<_>>()).unwrap();
    assert!((m.body.volume_checked().unwrap() / turned.volume_checked().unwrap() - 1.0).abs() < 1e-12);
    assert_eq!(kinds(&m.body), kinds(&turned));
    assert_eq!(m.error, 0.0);
    // smooth: one face all round, against the integral
    let m = good("round_smooth", &o, &Vase { between: Between::Smooth, ..v.clone() });
    assert_eq!(m.body.faces.len(), 3);
    good("round_smooth_wall", &o, &Vase { between: Between::Smooth, wall: Some(VaseWall { thickness: 1.2, floor: 2.0 }), ..v.clone() });
    good("round_straight_wall", &o, &Vase { wall: Some(VaseWall { thickness: 1.2, floor: 2.0 }), ..v });
}

#[test]
fn twist_only_radius_only_both_smooth_and_straight() {
    let sections = [("star", star(5, 30.0, 22.0, 0.0).unwrap()), ("roundstar", star(5, 30.0, 22.0, 3.0).unwrap()), ("circle_aside", Outline::Circle { center: [6.0, 2.0], radius: 20.0 })];
    let radius = vec![[0.0, 30.0], [40.0, 38.0], [100.0, 24.0]];
    let twist = vec![[0.0, 0.0], [40.0, 50.0], [100.0, 70.0]];
    for (name, o) in sections {
        for between in [Between::Smooth, Between::Straight] {
            for (what, r, t) in [("twist", vec![], twist.clone()), ("radius", radius.clone(), vec![]), ("both", radius.clone(), twist.clone())] {
                let v = Vase { radius: r, twist: t, between, ..spec(100.0) };
                let m = good(&format!("{name}_{what}_{between:?}"), &o, &v);
                let rings = if between == Between::Straight { 2 } else { 1 };
                assert_eq!(m.outside.len(), rings * match &o { Outline::Bent { sides, .. } => sides.len(), Outline::Path(p) => p.len(), _ => 1 });
                if what == "radius" && between == Between::Straight {
                    // flat sides, slanted cones: exact
                    assert_eq!(m.error, 0.0);
                    assert!(name != "star" || kinds(&m.body) == format!("{{\"plane\": {}}}", 22));
                }
                let wall = Some(VaseWall { thickness: 1.5, floor: if what == "both" { 0.0 } else { 3.0 } });
                good(&format!("{name}_{what}_{between:?}_wall"), &o, &Vase { wall, ..v });
            }
        }
    }
}

#[test]
fn stars_and_lobes() {
    let v = Vase { radius: vec![[0.0, 30.0], [50.0, 40.0], [120.0, 22.0]], twist: turned(120.0, 60.0), ..spec(120.0) };
    let wall = Some(VaseWall { thickness: 1.2, floor: 2.0 });
    for (n, depth) in [(3, 8.0), (6, 6.0), (12, 3.0)] {
        let o = lobes(n, 30.0, depth).unwrap();
        assert!((reach(&o) - 30.0).abs() < 1e-9);
        good(&format!("lobes_{n}"), &o, &v);
        good(&format!("lobes_{n}_wall"), &o, &Vase { wall, ..v.clone() });
    }
    // sharp corners between straight sides: the wall has sharp corners too, and is thicker across them
    good("star_sharp_wall", &star(8, 30.0, 22.0, 0.0).unwrap(), &Vase { wall, ..v.clone() });
    good("star_round_wall", &star(8, 30.0, 22.0, 2.0).unwrap(), &Vase { wall, ..v });
    // the makers
    let s = star(6, 30.0, 20.0, 0.0).unwrap();
    assert!((area(&s) - 6.0 * 30.0 * 20.0 * (PI / 6.0).sin()).abs() < 1e-9);
    assert!(reach(&star(6, 30.0, 20.0, 2.0).unwrap()) < 30.0);
    assert_eq!(star(2, 30.0, 20.0, 0.0), Err(Refusal::TooFewPoints));
    assert_eq!(star(6, 30.0, 40.0, 0.0), Err(Refusal::NotPositive));
    assert_eq!(star(6, 30.0, 20.0, 30.0), Err(Refusal::RoundTooLarge));
    assert_eq!(star(6, 30.0, 20.0, -1.0), Err(Refusal::NotPositive));
    assert_eq!(star(6, f64::NAN, 20.0, 0.0), Err(Refusal::NotFinite));
    assert_eq!(lobes(1, 30.0, 5.0), Err(Refusal::TooFewPoints));
    assert_eq!(lobes(6, 30.0, 30.0), Err(Refusal::NotPositive));
    // waves of every depth: smooth joints, the right smallest and largest radius
    for n in [2, 3, 5, 8, 20] {
        for part in [0.01, 0.1, 0.3, 0.6] {
            let Ok(o) = lobes(n, 30.0, 30.0 * part) else { println!("lobes {n} {part}: refused"); continue };
            let Outline::Bent { sides, .. } = &o else { panic!() };
            assert_eq!(sides.len(), 2 * n);
            let r: Vec<f64> = sides.iter().map(|s| match s { Side::Arc { to, center, .. } => (to[0] - center[0]).hypot(to[1] - center[1]), _ => 0.0 }).collect();
            assert!(r.iter().all(|x| (x - r[0]).abs() < 1e-9));
            let Side::Arc { center, .. } = &sides[1] else { panic!() };
            assert!((center[0].hypot(center[1]) - r[0] - 30.0 * (1.0 - part)).abs() < 1e-9);
        }
    }
}

#[test]
fn twist_and_back_a_slender_neck_and_a_tall_one() {
    let o = lobes(6, 30.0, 6.0).unwrap();
    good("counter_twist", &o, &Vase { twist: vec![[0.0, 0.0], [60.0, 90.0], [120.0, 0.0]], ..spec(120.0) });
    // a neck of 3 mm under a belly of 60
    good("neck", &o, &Vase { radius: vec![[0.0, 30.0], [40.0, 60.0], [100.0, 3.0], [130.0, 12.0]], twist: turned(130.0, 90.0), ..spec(130.0) });
    let tall = Vase { radius: vec![[0.0, 50.0], [120.0, 80.0], [300.0, 35.0], [400.0, 60.0]], twist: turned(400.0, 270.0), ..spec(400.0) };
    let o = lobes(8, 50.0, 8.0).unwrap();
    let m = good("tall", &o, &tall);
    println!("tall: {} pieces", m.pieces);
    good("tall_wall", &o, &Vase { wall: Some(VaseWall { thickness: 1.6, floor: 3.0 }), ..tall });
}

#[test]
fn the_error_goes_with_the_tolerance() {
    let [(_, o, v, _), ..] = three();
    for tolerance in [1e-3, 1e-5, 1e-6, 1e-8] {
        let m = vase(&o, &Vase { tolerance, ..v.clone() }).unwrap();
        println!("tolerance {tolerance:e}: fit {:.1e}, {} pieces, volume off by {:.1e} of {:.0}", m.error, m.pieces, m.volume_gap, m.volume);
        assert!(m.error <= tolerance);
        assert!(m.volume_gap.abs() / m.volume < tolerance);
    }
}

#[test]
fn what_is_refused() {
    let o = lobes(6, 30.0, 6.0).unwrap();
    let v = Vase { radius: vec![[0.0, 30.0], [50.0, 40.0], [120.0, 20.0]], ..spec(120.0) };
    // laws
    for (radius, z) in [
        (vec![[0.0, 30.0]], 0.0),
        (vec![[1.0, 30.0], [120.0, 20.0]], 1.0),
        (vec![[0.0, 30.0], [60.0, 20.0], [60.0, 25.0], [120.0, 20.0]], 60.0),
        (vec![[0.0, 30.0], [70.0, 20.0], [60.0, 25.0], [120.0, 20.0]], 60.0),
        (vec![[0.0, 30.0], [130.0, 20.0]], 130.0),
        (vec![[0.0, 30.0], [100.0, 20.0]], 100.0),
    ] {
        assert_eq!(refused(&o, &Vase { radius: radius.clone(), ..v.clone() }, Refusal::LawPoints).z, Some(z));
        assert_eq!(refused(&o, &Vase { twist: radius, ..v.clone() }, Refusal::LawPoints).z, Some(z));
    }
    assert_eq!(refused(&o, &Vase { radius: vec![[0.0, 30.0], [60.0, 0.0], [120.0, 20.0]], ..v.clone() }, Refusal::RadiusNotPositive).z, Some(60.0));
    // a smooth curve that dives under 0 between positive points; straight it is a vase
    let dive = Vase { radius: vec![[0.0, 60.0], [50.0, 2.0], [70.0, 2.0], [120.0, 60.0]], ..v.clone() };
    let e = refused(&o, &dive, Refusal::RadiusNotPositive);
    assert!((e.z.unwrap() - 60.0).abs() < 1e-6);
    good("dive_straight", &o, &Vase { between: Between::Straight, ..dive });
    refused(&o, &Vase { twist: turned(120.0, f64::NAN), ..v.clone() }, Refusal::NotFinite);
    refused(&o, &Vase { height: -1.0, ..v.clone() }, Refusal::NotPositive);
    refused(&o, &Vase { tolerance: 0.0, ..v.clone() }, Refusal::NotPositive);
    // too fast
    refused(&o, &Vase { twist: turned(120.0, 100000.0), ..v.clone() }, Refusal::LawTooFast);
    refused(&o, &Vase { radius: vec![], twist: turned(120.0, 4000.0), ..v.clone() }, Refusal::LawTooFast);
    // walls
    let wall = |thickness: f64, floor: f64| Some(VaseWall { thickness, floor });
    refused(&o, &Vase { wall: wall(0.0, 2.0), ..v.clone() }, Refusal::NotPositive);
    refused(&o, &Vase { wall: wall(1.0, -2.0), ..v.clone() }, Refusal::NotPositive);
    refused(&o, &Vase { wall: wall(1.0, 120.0), ..v.clone() }, Refusal::NotPositive);
    let neck = Vase { radius: vec![[0.0, 30.0], [50.0, 40.0], [90.0, 10.0], [120.0, 20.0]], ..v.clone() };
    let e = refused(&o, &Vase { wall: wall(5.0, 2.0), ..neck.clone() }, Refusal::WallTooThick);
    assert!((e.z.unwrap() - 93.0).abs() < 6.0, "{:?}", e.z);
    // what the answer calls the most does fit
    let most: f64 = e.text.split(": ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    good("neck_thickest_wall", &o, &Vase { wall: wall(most - 1e-3, 2.0), ..neck.clone() });
    refused(&o, &Vase { wall: wall(most + 2e-3, 2.0), ..neck }, Refusal::WallTooThick);
    // a sharp corner between an arc and a line: fine while the size stays, refused when it changes
    let half = Outline::Bent { start: [20.0, 0.0], sides: vec![Side::Arc { to: [-20.0, 0.0], center: [0.0, 0.0], ccw: true }, Side::Line([20.0, 0.0])] };
    refused(&half, &Vase { wall: wall(1.0, 2.0), ..v.clone() }, Refusal::WallCorner);
    good("half_round_tube", &half, &Vase { wall: wall(1.0, 2.0), radius: vec![], twist: turned(120.0, 40.0), ..v.clone() });
    // the section itself
    refused(&Outline::Path(vec![[0.0, 0.0], [10.0, 10.0], [10.0, 0.0], [0.0, 10.0]]), &v, Refusal::SelfCrossing);
}

#[test]
fn outlines_moved_inwards() {
    // by hand: a square, a circle, an L (its inner corner stays sharp)
    let square = Outline::Path(vec![[0.0, 0.0], [0.0, 10.0], [10.0, 10.0], [10.0, 0.0]]);
    assert!((area(&inset(&square, 2.0).unwrap()) - 36.0).abs() < 1e-12);
    assert_eq!(inset(&square, 5.0), Err(Refusal::WallTooThick));
    assert_eq!(inset(&Outline::Circle { center: [1.0, 2.0], radius: 5.0 }, 2.0), Ok(Outline::Circle { center: [1.0, 2.0], radius: 3.0 }));
    let l = Outline::Path(vec![[0.0, 0.0], [20.0, 0.0], [20.0, 6.0], [6.0, 6.0], [6.0, 20.0], [0.0, 20.0]]);
    assert!((area(&inset(&l, 1.0).unwrap()) - (18.0 * 4.0 + 4.0 * 14.0)).abs() < 1e-9);
    assert_eq!(inset(&l, 3.0), Err(Refusal::WallTooThick));
    // two rooms with a narrow door between them: the door closes first
    let door = Outline::Path(vec![[0.0, 0.0], [20.0, 0.0], [20.0, 9.0], [30.0, 9.0], [30.0, 0.0], [50.0, 0.0], [50.0, 20.0], [30.0, 20.0], [30.0, 11.0], [20.0, 11.0], [20.0, 20.0], [0.0, 20.0]]);
    assert!(inset(&door, 0.9).is_ok());
    assert_eq!(inset(&door, 1.1), Err(Refusal::WallTooThick));
    // a half disc: sharp corners between line and arc. The inner corner lies on the line y = 1 and the circle of 19
    let half = Outline::Bent { start: [20.0, 0.0], sides: vec![Side::Arc { to: [-20.0, 0.0], center: [0.0, 0.0], ccw: true }, Side::Line([20.0, 0.0])] };
    let a = (1.0f64 / 19.0).asin();
    let want = 0.5 * 19.0 * 19.0 * (PI - 2.0 * a) - 19.0 * a.cos();
    assert!((area(&inset(&half, 1.0).unwrap()) - want).abs() < 1e-9);
    // the length of the outline is the slope of the area
    for o in [lobes(5, 30.0, 7.0).unwrap(), ribs(8, 42.0, 4.0, 0.0), star(9, 30.0, 22.0, 1.5).unwrap()] {
        let (a, b, c) = (area(&o), area(&inset(&o, 1e-3).unwrap()), area(&inset(&o, 2e-3).unwrap()));
        assert!(a > b && b > c && ((a - b) - (b - c)).abs() < 1e-3 * (a - b));
    }
}

#[test]
fn the_lean_of_the_wall() {
    // by hand: a cone 30 to 40 on 50, a round section does not feel the twist
    let circle = Outline::Circle { center: [0.0, 0.0], radius: 30.0 };
    let v = Vase { radius: vec![[0.0, 30.0], [50.0, 40.0]], twist: turned(50.0, 300.0), ..spec(50.0) };
    let l = wall_lean(&circle, &v).unwrap();
    assert!((l.degrees - 0.2f64.atan().to_degrees()).abs() < 1e-9 && l.outwards);
    // the hexagon 80 across flats, 120 degrees on 180: 15.05 in the research
    let r = 40.0 / (PI / 6.0).cos();
    let hexagon = Outline::Path((0..6).map(|i| [r * (TAU * i as f64 / 6.0).cos(), r * (TAU * i as f64 / 6.0).sin()]).collect());
    let l = wall_lean(&hexagon, &Vase { twist: turned(180.0, 120.0), ..spec(180.0) }).unwrap();
    assert!((l.degrees - 15.05).abs() < 0.01, "{}", l.degrees);
    // the three vases: the numbers of the research come from a grid of places; and the built faces
    for ((name, o, v, _), his) in three().into_iter().zip([27.788, 29.641, 26.810]) {
        let l = wall_lean(&o, &v).unwrap();
        println!("{name}: lean {:.4} outwards {} at {:?}, side {}, place {:?}", l.degrees, l.outwards, l.point, l.side, l.place);
        assert!((l.degrees - his).abs() < 0.02, "{name}: {}", l.degrees);
        let m = vase(&o, &v).unwrap();
        // the normal of a built face by differences, at 100 places of every face
        let mut most = 0.0f64;
        for f in &m.outside {
            let Surface::Spline(s) = &m.body.faces[f.0 as usize].surface else { panic!() };
            let (hu, hv) = (s.knots[0][s.knots[0].len() - 1], v.height);
            for i in 0..100 {
                let (a, b) = (hu * (0.002 + 0.996 * (i % 10) as f64 / 9.0), hv * (0.002 + 0.996 * (i / 10) as f64 / 9.0));
                most = most.max(normal_lean(normal_at(s, a, b, hu, hv)).abs());
            }
        }
        assert!(most <= l.degrees + 1e-3 && most > 0.7 * l.degrees, "{name}: seen {most}");
        // and at the place it tells
        let at = l.point;
        let near = m.outside.iter().map(|f| {
            let Surface::Spline(s) = &m.body.faces[f.0 as usize].surface else { panic!() };
            let (q, d) = s.nearest(at);
            let (hu, hv) = (s.knots[0][s.knots[0].len() - 1], v.height);
            (d, normal_lean(normal_at(s, q[0].clamp(1e-5 * hu, (1.0 - 1e-5) * hu), q[1].clamp(1e-5 * hv, (1.0 - 1e-5) * hv), hu, hv)))
        });
        let on: Vec<(f64, f64)> = near.filter(|x| x.0 < 1e-5).collect();
        assert!(on.iter().any(|x| (x.1.abs() - l.degrees).abs() < 1e-2 && (x.1 > 0.0) == l.outwards), "{name}: {on:?}");
    }
}

fn normal_at(s: &SplineSurface, a: f64, b: f64, hu: f64, hv: f64) -> Vec3 {
    let (e, g) = (1e-6 * hu, 1e-6 * hv);
    let d = |p: Vec3, q: Vec3| [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
    let (u, w) = (d(s.point(a - e, b), s.point(a + e, b)), d(s.point(a, b - g), s.point(a, b + g)));
    [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]]
}

fn brick(x: [f64; 2], y: [f64; 2], z: [f64; 2]) -> Body {
    let mut b = prism(&Outline::Path(vec![[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]]), &[], z[1] - z[0]).unwrap();
    lift(&mut b, z[0]);
    b
}

fn rod(r: f64, z: [f64; 2]) -> Body {
    let mut b = prism(&Outline::Circle { center: [0.0, 0.0], radius: r }, &[], z[1] - z[0]).unwrap();
    lift(&mut b, z[0]);
    b
}

fn lift(b: &mut Body, z: f64) {
    b.vertices.iter_mut().for_each(|p| p[2] += z);
    for e in &mut b.edges {
        if let Edge::Circle { center, .. } = e {
            center[2] += z;
        }
    }
    for f in &mut b.faces {
        match &mut f.surface {
            Surface::Plane { origin, .. } | Surface::Cylinder { origin, .. } => origin[2] += z,
            _ => {}
        }
    }
}

// booleans: what stays clear of the spline walls goes, what meets a wall does not; on a `twisted` body nothing goes
#[test]
fn cuts_clear_of_the_walls_go() {
    let [(_, a, va, _), (_, s, vs, _), _] = three();
    let wall = Some(VaseWall { thickness: 1.2, floor: 2.0 });
    let solids = [("lobes", vase(&a, &va).unwrap()), ("star", vase(&s, &vs).unwrap())];
    for (name, m) in solids {
        let b = &m.body;
        let was = volume_of(b);
        let tries: [(&str, Body, Combine, Option<f64>); 7] = [
            ("round pocket from the top", rod(10.0, [100.0, 200.0]), Combine::Cut, Some(-PI * 100.0 * 80.0)),
            ("square pocket from the top", brick([-8.0, 8.0], [-7.0, 7.0], [120.0, 200.0]), Combine::Cut, Some(-16.0 * 14.0 * 60.0)),
            ("hole through the middle", rod(8.0, [-10.0, 200.0]), Combine::Cut, Some(-PI * 64.0 * 180.0)),
            ("round boss on the top", rod(10.0, [175.0, 190.0]), Combine::Fuse, Some(PI * 100.0 * 10.0)),
            ("the top sliced off", brick([-99.0, 99.0], [-99.0, 99.0], [150.0, 200.0]), Combine::Cut, None),
            ("a box through the wall", brick([0.0, 99.0], [-5.0, 5.0], [80.0, 100.0]), Combine::Cut, None),
            ("a larger foot plate", rod(60.0, [-3.0, 1.0]), Combine::Fuse, None),
        ];
        for (what, tool, how, change) in tries {
            let t = std::time::Instant::now();
            let got = combine(b, &tool, how);
            println!("{name}, {what}: {:?} in {:?}", got.as_ref().map(|x| volume_of(x) - was), t.elapsed());
            assert_eq!(got.is_ok(), change.is_some(), "{name}, {what}");
            if let (Ok(x), Some(v)) = (got, change) {
                assert!((volume_of(&x) - was - v).abs() < 1e-3, "{name}, {what}");
            }
        }
    }
    // the open vase: a hole in the floor
    let m = vase(&a, &Vase { wall, ..va }).unwrap();
    let got = combine(&m.body, &rod(4.0, [-5.0, 10.0]), Combine::Cut).unwrap();
    assert!((volume_of(&got) - volume_of(&m.body) + PI * 16.0 * 2.0).abs() < 1e-4);
    // the exact twisted body: refused, because of its screw faces
    let t = twisted(&a, &[], 180.0, 120.0).unwrap();
    assert!(combine(&t, &rod(5.0, [100.0, 200.0]), Combine::Cut).is_err());
}

// a look, not a test: fillets, chamfers, meshes and measures with their times (some fillets take minutes).
// VK67_ONLY=<body>:<edge>:<radius> picks what contains these words, CADASTER_TIMES=1 tells the stages of a fillet
#[test]
#[ignore]
fn afterwards_with_times() {
    let wall = Some(VaseWall { thickness: 1.2, floor: 2.0 });
    let thick = Some(VaseWall { thickness: 4.0, floor: 4.0 });
    let mut all = vec![];
    for (name, o, v, _) in three() {
        all.push((name.to_string(), vase(&o, &v).unwrap()));
        if name != "vase_c" {
            all.push((format!("{name}_wall"), vase(&o, &Vase { wall, ..v.clone() }).unwrap()));
            all.push((format!("{name}_wall4"), vase(&o, &Vase { wall: thick, ..v }).unwrap()));
        } else {
            all.push(("vase_c_round_foot".into(), vase(&scaled(&ribs(8, 42.0, 4.0, 3.0), 30.0 / 46.0), &v).unwrap()));
        }
    }
    let small = [("vase_b_round", star(12, 33.0, 28.0, 3.0).unwrap()), ("turned", Outline::Circle { center: [0.0, 0.0], radius: 33.0 }), ("three_arcs", circle_in_three(33.0))];
    let [_, (_, _, vb, _), _] = three();
    for (n, o) in small {
        all.push((n.into(), vase(&o, &vb).unwrap()));
    }
    let time = |t: std::time::Instant| t.elapsed().as_secs_f64();
    let only = std::env::var("VK67_ONLY").unwrap_or_default();
    let mut only = only.split(':').map(str::to_string);
    let mut pick = || only.next().unwrap_or_default();
    let (body, edge, size) = (pick(), pick(), pick());
    for (name, m) in all.iter().filter(|x| x.0.contains(&body)) {
        let b = &m.body;
        for (what, chord, rel) in [("stl 0.01", 0.01, MESH_REL), ("stl 0.05", 0.05, MESH_REL), ("screen", (4e-4 * 200.0f64).max(0.005), MESH_REL)] {
            let t = std::time::Instant::now();
            let n = b.mesh_checked_rel(chord, rel).map(|x| x.triangles.len());
            println!("{name}: mesh {what}: {n:?} triangles, {:.2} s", time(t));
        }
        let t = std::time::Instant::now();
        let v = b.volume_checked();
        println!("{name}: volume_checked {v:?} {:.2} s, measured {:?}", time(t), b.volume_measured());
        let top = &b.faces[m.top.0 as usize];
        let foot = &b.faces[m.bottom.0 as usize];
        let riser = b.edges.iter().position(|e| matches!(e, Edge::Spline { .. })).unwrap() as u32;
        let mut edges = vec![("rim outside", top.outer[0].0), ("foot", foot.outer[0].0), ("spiral edge", EdgeId(riser))];
        if let Some(l) = top.inner.first() {
            edges.push(("rim inside", l[0].0));
        }
        if let Some(f) = m.floor {
            edges.push(("floor inside", b.faces[f.0 as usize].outer[0].0));
        }
        for (what, e) in edges.into_iter().filter(|x| x.0.contains(&edge)) {
            for r in [0.3, 1.0].into_iter().filter(|r| format!("{r:?}").contains(&size)) {
                let t = std::time::Instant::now();
                let f = fillet_with(b, &[e], r, GENERAL_TOLERANCE, true).map(|x| x.edges.len());
                let tf = time(t);
                let t = std::time::Instant::now();
                let c = chamfer_with(b, &[e], r, true, GENERAL_TOLERANCE).map(|x| x.edges.len());
                println!("{name}: {what} {r}: fillet {} {tf:.1} s; chamfer {} {:.1} s", told(&f), told(&c), time(t));
            }
        }
    }
}

/// a circle in three arcs: three wall faces and no seam
fn circle_in_three(r: f64) -> Outline {
    let on = |i: i32| [r * (TAU * f64::from(i) / 3.0).cos(), r * (TAU * f64::from(i) / 3.0).sin()];
    Outline::Bent { start: on(0), sides: (1..=3).map(|i| Side::Arc { to: on(i % 3), center: [0.0; 2], ccw: true }).collect() }
}

fn told<E: std::fmt::Display>(x: &Result<usize, E>) -> String {
    match x {
        Ok(n) => format!("{n} edges"),
        Err(e) => format!("refused {e}"),
    }
}

// random sections, laws and walls: a proven body or a refusal that says why, never "made, but the proof failed"
#[test]
fn random_vases() {
    let mut seed = 0x2545F4914F6CDD1Du64;
    let mut any = |a: f64, b: f64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        a + (b - a) * (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let (mut made, mut not) = (0, std::collections::BTreeMap::new());
    for i in 0..60 {
        let n = any(3.0, 10.0) as usize;
        let r = any(5.0, 60.0);
        let o = match i % 3 {
            0 => star(n, r, r * any(0.5, 1.0), 0.0),
            1 => star(n, r, r * any(0.6, 1.0), r * any(0.0, 0.08)),
            _ => lobes(n, r, r * any(0.05, 0.4)),
        };
        let Ok(o) = o else { continue };
        let h = any(20.0, 300.0);
        let mut law = |lo: f64, hi: f64| {
            let k = any(2.0, 6.0) as usize;
            (0..k).map(|j| [h * j as f64 / (k - 1) as f64, any(lo, hi)]).collect::<Vec<P>>()
        };
        let (radius, twist) = (law(0.4 * r, 1.4 * r), law(-120.0, 120.0));
        let wall = (i % 2 == 0).then(|| VaseWall { thickness: any(0.4, 4.0), floor: any(0.0, 5.0) });
        let v = Vase { radius, twist, between: if any(0.0, 1.0) < 0.6 { Between::Smooth } else { Between::Straight }, wall, ..spec(h) };
        match vase(&o, &v) {
            Ok(m) => {
                let want = formula(&o, &v);
                assert!((volume_of(&m.body) / want - 1.0).abs() < 1e-6, "{i}");
                made += 1;
            }
            Err(e) => {
                assert_ne!(e.why, Refusal::VaseUnproven, "{i}: {e} {o:?} {v:?}");
                *not.entry(format!("{:?}", e.why)).or_insert(0) += 1;
            }
        }
    }
    println!("{made} made, refused {not:?}");
    assert!(made > 40);
}
