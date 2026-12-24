// a pull whose sides lean each by its own angle (lean.rs)
use cadaster_kernel::{leaning, prism, tapered, Combine, Edge, Lean, LeanFault, Leaned, Outline, Side, Surface};
use Lean::{Degrees, Reach};

type P2 = [f64; 2];

fn path(p: &[P2]) -> Outline {
    Outline::Path(p.to_vec())
}

fn rect(a: f64, b: f64) -> Outline {
    path(&[[0.0, 0.0], [a, 0.0], [a, b], [0.0, b]])
}

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} is not {b}");
}

// a body in order: closed, its triangles too, and the mesh holds the volume (from inside, so a hair less or more)
fn sound(l: &Leaned) -> f64 {
    l.body.check().expect("closed");
    let v = l.body.volume_checked().expect("volume");
    let m = l.body.mesh_checked(0.01).expect("mesh");
    assert!(m.is_closed());
    let mut s = 0.0;
    for t in &m.triangles {
        let [a, b, c] = t.map(|i| m.points[i as usize]);
        s += (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
    }
    assert!((s - v).abs() < 0.02 * v + 1e-6, "the mesh holds {s}, the body {v}");
    v
}

// OpenCascade, a stranger to this kernel, reads the STEP text: valid, one solid, the same volume and as many faces
fn judged(l: &Leaned, name: &str) {
    let file = std::env::temp_dir().join(format!("lean-{}-{name}.step", std::process::id()));
    std::fs::write(&file, l.body.step(name)).unwrap();
    let tool = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/check_step.py");
    let out = std::process::Command::new("python3").args(["-I", tool]).arg(&file).output().expect("python3");
    let _ = std::fs::remove_file(&file);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let line = text.lines().find(|l| l.starts_with("solids ")).unwrap_or_else(|| panic!("{name}: no answer: {text} {}", String::from_utf8_lossy(&out.stderr)));
    let w: Vec<&str> = line.split(' ').collect();
    assert!(w[1] == "1" && w[5] == "True", "{name}: {line}");
    assert_eq!(w[3], l.body.faces.len().to_string(), "{name}: {line}");
    near(w[7].parse().unwrap(), l.body.volume_checked().unwrap(), 1e-6);
}

fn deg(v: f64) -> f64 {
    v.to_radians().tan()
}

#[test]
fn a_frustum_with_four_leans() {
    // a rectangle 40 x 30 whose sides go inwards by k z each: V = integral of (40 - (k1 + k3) z)(30 - (k0 + k2) z)
    let (a, b, h) = (40.0, 30.0, 12.0);
    for d in [[5.0, 12.0, 0.0, 25.0], [-10.0, 3.0, 20.0, -7.5], [0.0, 0.0, 0.0, 30.0], [-20.0, -5.0, -1.0, -40.0]] {
        let l = leaning(&rect(a, b), h, &d.map(Degrees)).unwrap();
        let (x, y) = (deg(d[1]) + deg(d[3]), deg(d[0]) + deg(d[2]));
        let v = a * b * h - (a * y + b * x) * h * h / 2.0 + x * y * h * h * h / 3.0;
        near(sound(&l), v, 1e-12);
        assert_eq!((l.body.faces.len(), l.height, l.top.is_some(), l.gone.len()), (6, h, true, 0));
        judged(&l, "frustum");
    }
    // the walls stand as they were told, whichever way round the outline is drawn
    let back = path(&[[0.0, 0.0], [0.0, b], [a, b], [a, 0.0]]);
    let l = leaning(&back, h, &[Degrees(25.0), Degrees(0.0), Degrees(12.0), Degrees(5.0)]).unwrap();
    let m = leaning(&rect(a, b), h, &[Degrees(5.0), Degrees(12.0), Degrees(0.0), Degrees(25.0)]).unwrap();
    near(l.body.volume(), m.body.volume(), 1e-12);
    let normal = |l: &Leaned, i: usize| match &l.body.faces[l.walls[i].0 as usize].surface {
        Surface::Plane { normal, .. } => *normal,
        _ => panic!(),
    };
    // (the side along x = 0 leans by 25 degrees: its normal has -cos 25 along x and sin 25 up)
    for n in [normal(&l, 0), normal(&m, 3)] {
        near(n[0], -25f64.to_radians().cos(), 1e-12);
        near(n[2], 25f64.to_radians().sin(), 1e-12);
    }
}

#[test]
fn roofs_and_a_pyramid() {
    // a gable roof 40 x 20, the long sides at 45 degrees: a prism with a triangle 20 x 10
    for (asked, height) in [(10.0, 10.0), (30.0, 10.0)] {
        let l = leaning(&rect(40.0, 20.0), asked, &[Degrees(45.0), Degrees(0.0), Degrees(45.0), Degrees(0.0)]).unwrap();
        near(sound(&l), 4000.0, 1e-12);
        near(l.height, height, 1e-12);
        assert_eq!((l.body.faces.len(), l.body.edges.len(), l.body.vertices.len(), l.top), (5, 9, 6, None));
        judged(&l, "gable");
        // a hip roof: (40 - 2 z)(20 - 2 z) from 0 to 10
        let l = leaning(&rect(40.0, 20.0), asked, &[Degrees(45.0); 4]).unwrap();
        near(sound(&l), 8000.0 - 120.0 * 50.0 + 4.0 * 1000.0 / 3.0, 1e-12);
        assert_eq!((l.body.faces.len(), l.body.vertices.len(), l.top), (5, 6, None));
        judged(&l, "hip");
        // a pyramid: the four sides meet in one point
        let l = leaning(&rect(20.0, 20.0), asked, &[Degrees(45.0); 4]).unwrap();
        near(sound(&l), 4000.0 / 3.0, 1e-12);
        assert_eq!((l.body.faces.len(), l.body.edges.len(), l.body.vertices.len()), (5, 8, 5));
        judged(&l, "pyramid");
    }
    // the roof of a house with a wing: 40 x 20 with its gables, the wing 20 wide and 20 long with a gable end, and what its
    // roof stands over the slope of the first: the integral of (10 - |t|)^2 / 2 over t from -10 to 10
    let wing = path(&[[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [30.0, 20.0], [30.0, 40.0], [10.0, 40.0], [10.0, 20.0], [0.0, 20.0]]);
    let l = leaning(&wing, 25.0, &[Degrees(45.0), Degrees(0.0), Degrees(45.0), Degrees(45.0), Degrees(0.0), Degrees(45.0), Degrees(45.0), Degrees(0.0)]);
    let l = l.unwrap_or_else(|e| panic!("{e}"));
    near(sound(&l), 4000.0 + 2000.0 + 1000.0 / 3.0, 1e-9);
    assert_eq!((l.top, l.body.faces.len()), (None, 9));
    judged(&l, "wing");
    // an L with one lean: the hips and the valley run into the ridges
    let l = path(&[[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [10.0, 10.0], [10.0, 30.0], [0.0, 30.0]]);
    let r = leaning(&l, 9.0, &[Degrees(45.0); 6]).unwrap();
    near(r.height, 5.0, 1e-12);
    // the area at z: (10 - 2 z)(60 - 2 z)
    near(sound(&r), 3000.0 - 1750.0 + 500.0 / 3.0, 1e-9);
    judged(&r, "l-roof");
}

#[test]
fn the_boss_of_the_dovetail_joint() {
    // dovetail-report.md, part 4: 12 high, the first side reaches 20 mm, the last leans outwards by the wall of the tail
    let wall = -((1.0 / 3.0) / 1f64.hypot(0.2)).atan().to_degrees();
    near(wall, -18.1005, 1e-5);
    let back = path(&[[8.0, 0.0], [20.0, 0.0], [20.0, 20.0], [12.0, 20.0]]);
    let l = leaning(&back, 12.0, &[Reach(20.0), Degrees(0.0), Degrees(0.0), Degrees(wall)]).unwrap();
    near(sound(&l), 1280.0, 1e-9);
    assert_eq!((l.body.faces.len(), l.top, l.height), (5, None, 12.0));
    judged(&l, "back-boss");
    // the top is the line (8, 20) to (20, 20)
    let mut peak: Vec<P2> = l.body.vertices.iter().filter(|v| v[2] > 11.0).map(|v| [v[0], v[1]]).collect();
    peak.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(peak.len(), 2);
    for (p, q) in peak.iter().zip([[8.0, 20.0], [20.0, 20.0]]) {
        assert!((p[0] - q[0]).hypot(p[1] - q[1]) < 1e-9, "{p:?}");
    }
    let front = path(&[[12.0, -20.0], [20.0, -20.0], [20.0, 0.0], [16.0, 0.0]]);
    let l = leaning(&front, 12.0, &[Degrees(0.0), Degrees(0.0), Reach(20.0), Degrees(wall)]).unwrap();
    near(sound(&l), 960.0, 1e-9);
    judged(&l, "front-boss");
    // in degrees the line is not hit: 59.04 closes a hair below the height, 59.03 leaves a top 0.008 wide
    let l = leaning(&back, 12.0, &[Degrees(59.04), Degrees(0.0), Degrees(0.0), Degrees(wall)]).unwrap();
    assert!(l.top.is_none() && l.height < 12.0 && l.height > 11.99, "{}", l.height);
    sound(&l);
    let l = leaning(&back, 12.0, &[Degrees(59.03), Degrees(0.0), Degrees(0.0), Degrees(wall)]).unwrap();
    assert!(l.top.is_some() && l.height == 12.0);
    sound(&l);
}

struct Dice(u64);
impl Dice {
    fn roll(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (hi - lo) * (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
fn equal_leans_are_the_draft_of_before() {
    let mut d = Dice(0x9e37_79b9_7f4a_7c15);
    let (mut same, mut tried) = (0, 0);
    while same < 20 {
        tried += 1;
        assert!(tried < 400);
        // a star of 3 to 10 corners
        let n = d.roll(3.0, 11.0) as usize;
        let p: Vec<P2> = (0..n).map(|i| {
            let (a, r) = ((i as f64 + d.roll(-0.3, 0.3)) / n as f64 * std::f64::consts::TAU, d.roll(12.0, 40.0));
            [r * a.cos(), r * a.sin()]
        }).collect();
        let (h, a) = (d.roll(2.0, 15.0), d.roll(-35.0, 35.0));
        // (what the draft of before refuses is another matter: there the roofs begin)
        let Ok(old) = tapered(&path(&p), h, a) else { continue };
        let new = leaning(&path(&p), h, &vec![Degrees(a); n]).unwrap_or_else(|e| panic!("{n} corners, {h} high, {a} degrees: {e}"));
        near(sound(&new), old.volume(), 1e-9);
        assert_eq!((new.body.faces.len(), new.body.edges.len(), new.body.vertices.len()), (old.faces.len(), old.edges.len(), old.vertices.len()));
        assert_eq!(new.gone, vec![]);
        same += 1;
    }
    // and no lean at all is the plain pull
    let l = leaning(&rect(20.0, 10.0), 5.0, &[Degrees(0.0); 4]).unwrap();
    assert_eq!((l.body.volume(), l.body.faces.len()), (prism(&rect(20.0, 10.0), &[], 5.0).unwrap().volume(), 6));
}

// a convex outline at height z, by cutting a large square with every moved line: nothing of the kernel is in it
fn cut_area(p: &[P2], k: &[f64], z: f64) -> f64 {
    let mut q: Vec<P2> = vec![[-1e4, -1e4], [1e4, -1e4], [1e4, 1e4], [-1e4, 1e4]];
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let n = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
        let f = |x: P2| n[0] * (x[0] - a[0]) + n[1] * (x[1] - a[1]) - k[i] * z;
        let mut r = vec![];
        for j in 0..q.len() {
            let (s, t) = (q[j], q[(j + 1) % q.len()]);
            let (u, v) = (f(s), f(t));
            if u >= 0.0 {
                r.push(s);
            }
            if (u >= 0.0) != (v >= 0.0) {
                r.push([s[0] + (t[0] - s[0]) * u / (u - v), s[1] + (t[1] - s[1]) * u / (u - v)]);
            }
        }
        q = r;
    }
    (0..q.len()).map(|i| q[i][0] * q[(i + 1) % q.len()][1] - q[i][1] * q[(i + 1) % q.len()][0]).sum::<f64>() / 2.0
}

#[test]
fn sides_that_go_leave_the_right_body() {
    let mut d = Dice(77);
    let (mut roofs, mut lids, mut lost) = (0, 0, 0);
    for round in 0..120 {
        let n = d.roll(3.0, 9.0) as usize;
        let p: Vec<P2> = (0..n).map(|i| {
            let a = (i as f64 + d.roll(-0.35, 0.35)) / n as f64 * std::f64::consts::TAU;
            [30.0 * a.cos(), 20.0 * a.sin()]
        }).collect();
        let a: Vec<f64> = (0..n).map(|_| d.roll(-30.0, 65.0)).collect();
        let h = d.roll(5.0, 30.0);
        let l = leaning(&path(&p), h, &a.iter().map(|a| Degrees(*a)).collect::<Vec<_>>()).unwrap_or_else(|e| panic!("round {round}: {e}: {p:?} {a:?} {h}"));
        let k: Vec<f64> = a.iter().map(|a| deg(*a)).collect();
        // Simpson over 20000 pieces: exact between the events, a hair off where one falls into a piece
        let m = 20000;
        let s = h / m as f64;
        let v: f64 = (0..m).map(|i| (cut_area(&p, &k, s * i as f64) + 4.0 * cut_area(&p, &k, s * (i as f64 + 0.5)) + cut_area(&p, &k, s * (i + 1) as f64)) * s / 6.0).sum();
        near(sound(&l), v, 1e-6);
        if l.top.is_none() { roofs += 1 } else { lids += 1 }
        lost += usize::from(!l.gone.is_empty() && l.top.is_some());
        if round % 12 == 0 {
            judged(&l, &format!("random{round}"));
        }
    }
    assert!(roofs > 10 && lids > 10 && lost > 5, "{roofs} roofs, {lids} with a top, {lost} of them with a side less");
}

fn arc(to: P2, center: P2, ccw: bool) -> Side {
    Side::Arc { to, center, ccw }
}

// a rectangle a x b with round corners r, from the lower left; sides: line, arc, line, arc ...
fn rounded(a: f64, b: f64, r: f64) -> Outline {
    Outline::Bent {
        start: [r, 0.0],
        sides: vec![
            Side::Line([a - r, 0.0]),
            arc([a, r], [a - r, r], true),
            Side::Line([a, b - r]),
            arc([a - r, b], [a - r, b - r], true),
            Side::Line([r, b]),
            arc([0.0, b - r], [r, b - r], true),
            Side::Line([0.0, r]),
            arc([r, 0.0], [r, r], true),
        ],
    }
}

const PI: f64 = std::f64::consts::PI;

#[test]
fn arcs_lean_as_cones() {
    // a rounded plate, all sides by 20 degrees: at z the rectangle less the four corners (4 - pi) r^2, all smaller by k z
    let k = deg(20.0);
    let l = leaning(&rounded(40.0, 30.0, 8.0), 10.0, &[Degrees(20.0); 8]).unwrap();
    let f = |z: f64| (40.0 - 2.0 * k * z) * (30.0 - 2.0 * k * z) - (4.0 - PI) * (8.0 - k * z).powi(2);
    near(sound(&l), 10.0 / 6.0 * (f(0.0) + 4.0 * f(5.0) + f(10.0)), 1e-9);
    assert_eq!(l.body.faces.len(), 10);
    assert!(l.body.edges.iter().filter(|e| matches!(e, Edge::Line { .. })).count() == 16, "smooth joints run straight");
    judged(&l, "rounded");
    // outwards
    let l = leaning(&rounded(40.0, 30.0, 8.0), 10.0, &[Degrees(-20.0); 8]).unwrap();
    let f = |z: f64| (40.0 + 2.0 * k * z) * (30.0 + 2.0 * k * z) - (4.0 - PI) * (8.0 + k * z).powi(2);
    near(sound(&l), 10.0 / 6.0 * (f(0.0) + 4.0 * f(5.0) + f(10.0)), 1e-9);
    judged(&l, "rounded-out");

    // a D: the line x = 8 cuts the circle of radius 10. area of the piece x < c of a circle R
    let piece = |c: f64, r: f64| r * r * (PI - (c / r).acos()) + c * (r * r - c * c).max(0.0).sqrt();
    let d = Outline::Bent { start: [8.0, 6.0], sides: vec![arc([8.0, -6.0], [0.0, 0.0], true), Side::Line([8.0, 6.0])] };
    let sum = |ka: f64, kl: f64, h: f64| -> f64 {
        let n = 200_000;
        (0..n).map(|i| (i as f64 + 0.5) * h / n as f64).map(|z| piece(8.0 - kl * z, 10.0 - ka * z)).sum::<f64>() * h / n as f64
    };
    // (arc, line): an ellipse on a cylinder and on a cone, a hyperbola, a parabola, a cylinder cut upright
    for (a, b, name) in [(0.0, 30.0, "ellipse"), (10.0, 35.0, "cone ellipse"), (30.0, 0.0, "hyperbola"), (35.0, 10.0, "leaning hyperbola"), (25.0, 25.0, "parabola"), (-15.0, 40.0, "wide cone"), (20.0, -10.0, "against")] {
        let h = 3.0;
        let l = leaning(&d, h, &[Degrees(a), Degrees(b)]).unwrap_or_else(|e| panic!("{name}: {e}"));
        near(sound(&l), sum(deg(a), deg(b), h), 1e-6);
        assert_eq!(l.body.faces.len(), 4);
        assert!(!l.body.edges.iter().any(|e| matches!(e, Edge::Spline { .. })), "{name}: exact curves");
        judged(&l, name);
    }
    // all by 45: the D closes in one point, where the line touches the circle: 8 - z = -(10 - z)
    let l = leaning(&d, 20.0, &[Degrees(45.0); 2]).unwrap();
    near(l.height, 9.0, 1e-9);
    near(sound(&l), sum(1.0, 1.0, 9.0), 1e-6);
    assert_eq!((l.top, l.body.faces.len()), (None, 3));
    judged(&l, "closed-d");

    // an arc that bites into the plate: leaning inwards its radius grows
    let bite = Outline::Bent { start: [0.0, 0.0], sides: vec![Side::Line([10.0, 0.0]), arc([30.0, 0.0], [20.0, 0.0], false), Side::Line([40.0, 0.0]), Side::Line([40.0, 30.0]), Side::Line([0.0, 30.0]), Side::Line([0.0, 0.0])] };
    let l = leaning(&bite, 6.0, &[Degrees(0.0), Degrees(30.0), Degrees(0.0), Degrees(0.0), Degrees(0.0), Degrees(0.0)]).unwrap();
    let (k, r) = (deg(30.0), |z: f64, k: f64| 10.0 + k * z);
    near(sound(&l), 7200.0 - PI / 2.0 / 3.0 * (r(6.0, k).powi(3) - 1000.0) / k, 1e-9);
    assert!(l.body.faces.iter().any(|f| matches!(f.surface, Surface::Cone { .. }) && !f.outward));
    judged(&l, "bite");
}

#[test]
fn two_arcs_with_different_leans() {
    // a lens of two circles of radius 10, their centres 12 apart; one leans, the other stands
    let lens = Outline::Bent { start: [6.0, -8.0], sides: vec![arc([6.0, 8.0], [0.0, 0.0], true), arc([6.0, -8.0], [12.0, 0.0], true)] };
    let part = |r: f64, a: f64| r * r * (a / r).acos() - a * (r * r - a * a).max(0.0).sqrt();
    let area = |r: f64, q: f64| {
        let a = (144.0 + r * r - q * q) / 24.0;
        part(r, a) + part(q, 12.0 - a)
    };
    let sum = |k: [f64; 2], h: f64| (0..100_000).map(|i| (i as f64 + 0.5) * h / 1e5).map(|z| area(10.0 - k[0] * z, 10.0 - k[1] * z)).sum::<f64>() * h / 1e5;
    for (a, b, name) in [(15.0, 15.0, "even"), (20.0, 0.0, "one"), (20.0, 5.0, "both"), (-10.0, 25.0, "against")] {
        let l = leaning(&lens, 7.0, &[Degrees(a), Degrees(b)]).unwrap_or_else(|e| panic!("{name}: {e}"));
        near(sound(&l), sum([deg(a), deg(b)], 7.0), 1e-6);
        judged(&l, name);
    }
    // both by 45: 10 - z = 6
    let l = leaning(&lens, 7.0, &[Degrees(45.0); 2]).unwrap();
    near(l.height, 4.0, 1e-9);
    near(sound(&l), sum([1.0, 1.0], 4.0), 1e-6);
    judged(&l, "closed lens");
}

#[test]
fn what_is_refused_says_where() {
    let fault = |o: &Outline, h: f64, l: &[Lean]| leaning(o, h, l).map(|l| l.body.volume()).unwrap_err();
    let r = rect(20.0, 10.0);
    let e = fault(&r, 5.0, &[Degrees(0.0), Degrees(90.0), Degrees(0.0), Degrees(0.0)]);
    assert_eq!(e.fault, LeanFault::TooFlat { side: 1 });
    assert_eq!(fault(&r, 5.0, &[Degrees(0.0); 3]).fault, LeanFault::Count(4));
    assert!(matches!(fault(&r, 0.0, &[Degrees(0.0); 4]).fault, LeanFault::Input(_)));
    assert!(matches!(fault(&r, 1.0, &[Degrees(f64::NAN); 4]).fault, LeanFault::Input(_)));
    // one straight line drawn as two
    let two = path(&[[0.0, 0.0], [10.0, 0.0], [20.0, 0.0], [20.0, 10.0], [0.0, 10.0]]);
    let mut l = vec![Degrees(10.0), Degrees(20.0), Degrees(0.0), Degrees(0.0), Degrees(0.0)];
    assert_eq!(fault(&two, 3.0, &l).fault, LeanFault::NoCorner { sides: [0, 1] });
    l[1] = l[0];
    near(sound(&leaning(&two, 3.0, &l).unwrap()), 600.0 - 20.0 * deg(10.0) * 4.5, 1e-12);
    // a round corner that leans otherwise than its lines
    let mut l = vec![Degrees(10.0); 8];
    l[1] = Degrees(20.0);
    assert!(matches!(fault(&rounded(40.0, 30.0, 8.0), 5.0, &l).fault, LeanFault::NoCorner { .. }));
    // its radius is used up at 8
    let e = fault(&rounded(40.0, 30.0, 8.0), 12.0, &[Degrees(45.0); 8]);
    assert!(matches!(e.fault, LeanFault::Tip { .. }) && (e.z.unwrap() - 8.0).abs() < 1e-9, "{e}");
    // a circle and the line that leaves it
    let d = Outline::Bent { start: [8.0, 6.0], sides: vec![arc([8.0, -6.0], [0.0, 0.0], true), Side::Line([8.0, 6.0])] };
    let e = fault(&d, 5.0, &[Degrees(45.0), Degrees(0.0)]);
    assert!(matches!(e.fault, LeanFault::Apart { .. }) && (e.z.unwrap() - 2.0).abs() < 1e-9, "{e}");
    // a U whose inner end runs through the bottom: 3 mm of material there, two sides that are no neighbours
    let u = path(&[[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [20.0, 20.0], [20.0, 3.0], [10.0, 3.0], [10.0, 20.0], [0.0, 20.0]]);
    let mut l = vec![Degrees(0.0); 8];
    l[4] = Degrees(45.0);
    let e = fault(&u, 5.0, &l);
    assert!(matches!(e.fault, LeanFault::Meet { .. }) && (e.z.unwrap() - 3.0).abs() < 1e-9, "{e}");
    let text = e.text(&|i| format!("line {i}"));
    assert!(text.contains("line 0") && text.contains("height 3") && text.contains("not built"), "{text}");
    // less high it is a body
    near(sound(&leaning(&u, 2.0, &l).unwrap()), 2.0 * (600.0 - 170.0) - 10.0 * 2.0, 1e-12);
    // a notch that grows until it cuts the plate
    let v = path(&[[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [18.0, 20.0], [15.0, 5.0], [12.0, 20.0], [0.0, 20.0]]);
    let e = fault(&v, 20.0, &[Degrees(0.0), Degrees(0.0), Degrees(0.0), Degrees(30.0), Degrees(30.0), Degrees(0.0), Degrees(0.0)]);
    assert!(matches!(e.fault, LeanFault::Meet { .. }), "{e}");
}

#[test]
fn the_joint_of_four_bosses() {
    // the blue half: a block 40 x 40 x 14 and four bosses: 22400 + 2 x 1280 + 2 x 960 = 26880
    let wall = Degrees(-((1.0 / 3.0) / 1f64.hypot(0.2)).atan().to_degrees());
    let (up, ramp) = (Degrees(0.0), Reach(20.0));
    let turned = |p: &[P2]| path(&p.iter().map(|q| [-q[0], q[1]]).collect::<Vec<_>>());
    let back = [[8.0, 0.0], [20.0, 0.0], [20.0, 20.0], [12.0, 20.0]];
    let front = [[12.0, -20.0], [20.0, -20.0], [20.0, 0.0], [16.0, 0.0]];
    let mut blue = prism(&path(&[[-20.0, -20.0], [20.0, -20.0], [20.0, 20.0], [-20.0, 20.0]]), &[], 14.0).unwrap();
    for (o, l) in [(path(&back), [ramp, up, up, wall]), (turned(&back), [ramp, up, up, wall]), (path(&front), [up, up, ramp, wall]), (turned(&front), [up, up, ramp, wall])] {
        let boss = leaning(&o, 12.0, &l).unwrap().body.placed([0.0, 0.0, 14.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
        blue = cadaster_kernel::combine(&blue, &boss, Combine::Fuse).or_else(|_| cadaster_kernel::combine_any(&blue, &boss, Combine::Fuse).map(|c| c.body)).unwrap_or_else(|e| panic!("{e}"));
    }
    blue.check().unwrap();
    near(blue.volume_checked().unwrap(), 26880.0, 1e-9);
    let block = prism(&path(&[[-20.0, -20.0], [20.0, -20.0], [20.0, 20.0], [-20.0, 20.0]]), &[], 40.0).unwrap();
    let yellow = cadaster_kernel::combine(&block, &blue, Combine::Cut).or_else(|_| cadaster_kernel::combine_any(&block, &blue, Combine::Cut).map(|c| c.body)).unwrap_or_else(|e| panic!("{e}"));
    near(yellow.volume_checked().unwrap(), 37120.0, 1e-9);
}
