// a leaning pull that goes on where an arc is in the way (lean.rs, `leaning_on`): a round corner whose radius is used up is a sharp
// one from there on, and a line may cut into the arc it touches
use cadaster_kernel::{combine_touching, prism, Combine, leaning, leaning_on, to_roof, Lean, LeanFault, Leaned, LeanedOn, Outline, Side, Surface};
use std::f64::consts::PI;
use Lean::Degrees;

type P2 = [f64; 2];

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} is not {b}");
}

// closed, its volume, a closed mesh that holds it; answers the volume
fn sound(l: &Leaned) -> f64 {
    l.body.check().expect("closed");
    let v = l.body.volume_checked().expect("volume");
    let m = l.body.mesh_checked(0.01).expect("mesh");
    assert!(m.is_closed());
    let s: f64 = m.triangles.iter().map(|t| {
        let [a, b, c] = t.map(|i| m.points[i as usize]);
        (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
    }).sum();
    assert!((s - v).abs() < 0.02 * v + 1e-6, "the mesh holds {s}, the body {v}");
    v
}

// the other kernel reads the STEP text: valid, one solid, the same volume and as many faces
fn judged(l: &Leaned, name: &str) {
    let file = std::env::temp_dir().join(format!("lean-on-{}-{name}.step", std::process::id()));
    std::fs::write(&file, l.body.step(name)).unwrap();
    let tool = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/check_step.py");
    let out = std::process::Command::new("python3").args(["-I", tool]).arg(&file).output().expect("python3");
    let _ = std::fs::remove_file(&file);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let line = text.lines().find(|l| l.starts_with("solids ")).unwrap_or_else(|| panic!("{name}: no answer: {text} {}", String::from_utf8_lossy(&out.stderr)));
    println!("{name}: {line}");
    let w: Vec<&str> = line.split(' ').collect();
    assert!(w[1] == "1" && w[5] == "True", "{name}: {line}");
    assert_eq!(w[3], l.body.faces.len().to_string(), "{name}: {line}");
    near(w[7].parse().unwrap(), l.body.volume_checked().unwrap(), 1e-6);
}

// a polygon drawn counter-clockwise, its corners round: `r` those that turn left, `q` those that turn right. Side 2 i is the line
// that comes to corner i, side 2 i + 1 its arc
fn round(p: &[P2], r: f64, q: f64) -> Outline {
    let n = p.len();
    let unit = |a: P2, b: P2| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    let corner = |i: usize| {
        let (u, w) = (unit(p[(i + n - 1) % n], p[i]), unit(p[i], p[(i + 1) % n]));
        let turn = (u[0] * w[1] - u[1] * w[0]).atan2(u[0] * w[0] + u[1] * w[1]);
        let (s, r) = if turn > 0.0 { (1.0, r) } else { (-1.0, q) };
        let d = r * (turn.abs() / 2.0).tan();
        let a = [p[i][0] - u[0] * d, p[i][1] - u[1] * d];
        (a, [p[i][0] + w[0] * d, p[i][1] + w[1] * d], [a[0] - u[1] * r * s, a[1] + u[0] * r * s], turn > 0.0)
    };
    let sides = (0..n).flat_map(|i| {
        let (a, to, center, ccw) = corner(i);
        [Side::Line(a), Side::Arc { to, center, ccw }]
    }).collect();
    Outline::Bent { start: corner(n - 1).1, sides }
}

// the volume over such a polygon with every side at 45 degrees (k = 1 inwards, -1 outwards) up to the height h, no side gone:
// the area at z is A - k P z + z^2 S less, at every corner that turns by f, R^2 (tan(f / 2) - f / 2) with R its radius there:
// r - k z at one that turns left (none any more below 0), and that much more at one that turns right, R = q + k z. S: the sum of tan(f / 2)
fn frustum(p: &[P2], r: f64, q: f64, k: f64, h: f64) -> f64 {
    let n = p.len();
    let (mut area, mut round, mut s, mut off) = (0.0, 0.0, 0.0, 0.0);
    // the integral of R^2 over the height
    let squares = |r: f64, k: f64| {
        let end = if k < 0.0 { h.min(r) } else { h };
        ((r + k * end).powi(3) - r.powi(3)) / (3.0 * k)
    };
    for i in 0..n {
        let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        area += 0.5 * (b[0] * c[1] - b[1] * c[0]);
        round += (c[0] - b[0]).hypot(c[1] - b[1]);
        let (u, w) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        let f = (u[0] * w[1] - u[1] * w[0]).atan2(u[0] * w[0] + u[1] * w[1]);
        s += (f / 2.0).tan();
        off += ((f / 2.0).tan() - f / 2.0) * if f > 0.0 { squares(r, -k) } else { squares(q, k) };
    }
    area * h - k * round * h * h / 2.0 + s * h.powi(3) / 3.0 - off
}

fn on(o: &Outline, h: f64, l: &[Lean]) -> LeanedOn {
    leaning_on(o, h, l, &vec![false; l.len()]).unwrap_or_else(|e| panic!("{e}"))
}

const SQUARE: [P2; 4] = [[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]];

fn planes(l: &Leaned) -> usize {
    l.body.faces.iter().filter(|f| matches!(f.surface, Surface::Plane { .. })).count()
}

#[test]
fn a_square_with_small_rounds_goes_on_above_them() {
    let o = round(&SQUARE, 0.2, 0.0);
    let all = [Degrees(45.0); 8];
    // the older function still says where
    let e = leaning(&o, 5.0, &all).unwrap_err();
    assert!(matches!(e.fault, LeanFault::Tip { .. }) && (e.z.unwrap() - 0.2).abs() < 1e-9, "{e}");
    let l = on(&o, 5.0, &all).made;
    // by hand: the sharp frustum (20^3 - 10^3) / 6, less 4 (1 - pi / 4) 0.2^3 / 3
    let v = 7000.0 / 6.0 - (4.0 - PI) * 0.008 / 3.0;
    near(frustum(&SQUARE, 0.2, 0.0, 1.0, 5.0), v, 1e-12);
    near(sound(&l), v, 1e-9);
    assert_eq!((l.body.faces.len(), planes(&l), l.gone.len(), l.height), (10, 6, 4, 5.0));
    assert!(l.gone.iter().all(|g| g.0 % 2 == 1 && (g.1 - 0.2).abs() < 1e-7), "{:?}", l.gone);
    judged(&l, "square");
    // just as high as the radius: a top with sharp corners
    let l = on(&o, 0.2, &all).made;
    near(sound(&l), frustum(&SQUARE, 0.2, 0.0, 1.0, 0.2), 1e-9);
    judged(&l, "square-to-the-tip");
    // up to the point, and asked for more
    for h in [10.0, 30.0] {
        let l = on(&o, h, &all).made;
        near(l.height, 10.0, 1e-9);
        near(sound(&l), frustum(&SQUARE, 0.2, 0.0, 1.0, 10.0), 1e-9);
        assert_eq!((l.top, l.body.faces.len()), (None, 9));
        judged(&l, "square-pyramid");
    }
    // where nothing was in the way the body is the same as before
    assert_eq!(on(&o, 0.1, &all).made, leaning(&o, 0.1, &all).unwrap());
    // drawn the other way round
    let Outline::Bent { start, sides } = &o else { panic!() };
    let mut from = vec![*start];
    from.extend(sides.iter().map(|s| match s { Side::Line(p) => *p, Side::Arc { to, .. } => *to, _ => panic!() }));
    let back = sides.iter().enumerate().rev().map(|(i, s)| match s {
        Side::Arc { center, ccw, .. } => Side::Arc { to: from[i], center: *center, ccw: !ccw },
        _ => Side::Line(from[i]),
    }).collect();
    let l = on(&Outline::Bent { start: *start, sides: back }, 5.0, &all).made;
    near(sound(&l), v, 1e-9);
}

#[test]
fn two_sides_lean_and_two_stand() {
    // the lines at y = 0 and y = 20 lean, the others and the round corners stand. The sharp body: 20 (20 h - h^2). What a corner
    // lacks at the distance y from the leaning side is r - sqrt(r^2 - (r - y)^2), over the height y: together r^3 (5 / 6 - pi / 4)
    let o = round(&SQUARE, 0.2, 0.0);
    let (up, lean) = (Degrees(0.0), Degrees(45.0));
    let l = [up, up, lean, up, up, up, lean, up];
    let v = 20.0 * (100.0 - 25.0) - 4.0 * 0.008 * (5.0 / 6.0 - PI / 4.0);
    let upright = on(&o, 5.0, &l).made;
    near(sound(&upright), v, 1e-9);
    assert_eq!((upright.body.faces.len(), planes(&upright), upright.gone.len()), (10, 6, 4));
    judged(&upright, "gable-frustum");
    let r = on(&o, 25.0, &l).made;
    near(r.height, 10.0, 1e-9);
    near(sound(&r), 20.0 * 100.0 - 4.0 * 0.008 * (5.0 / 6.0 - PI / 4.0), 1e-9);
    assert_eq!(r.top, None);
    judged(&r, "gable");
    // corners told to lean by 45 beside a side that stands come apart from it; not told, they stand with it
    let l = [up, lean, lean, lean, up, lean, lean, lean];
    let e = leaning_on(&o, 5.0, &l, &[false; 8]).unwrap_err();
    assert!(matches!(e.fault, LeanFault::NoCorner { .. }), "{e}");
    let free = leaning_on(&o, 5.0, &l, &[false, true, false, true, false, true, false, true]).unwrap();
    assert_eq!(free.taken, [(1, 0.0), (3, 0.0), (5, 0.0), (7, 0.0)]);
    assert_eq!(free.made, upright);
    // one side alone, and three
    for (lean_on, v) in [(vec![2], 20.0 * (100.0 - 12.5)), (vec![0, 2, 6], (0..3).map(|i| [100.0 * 20.0, -25.0 / 2.0 * 60.0, 2.0 * 125.0 / 3.0][i]).sum::<f64>())] {
        let l: Vec<Lean> = (0..8).map(|i| if lean_on.contains(&i) { lean } else { up }).collect();
        let made = on(&o, 5.0, &l).made;
        let r = sound(&made);
        // (a round corner between two sides that stand lacks (1 - pi / 4) r^2 all the way up)
        assert!(r < v && r > v - 0.1, "{r} {v}");
        judged(&made, "some sides");
    }
}

#[test]
fn a_concave_arc_grows_or_is_used_up() {
    let l: [P2; 6] = [[0.0, 0.0], [40.0, 0.0], [40.0, 12.0], [14.0, 12.0], [14.0, 30.0], [0.0, 30.0]];
    let o = round(&l, 0.2, 0.4);
    let made = on(&o, 5.0, &[Degrees(45.0); 12]).made;
    near(sound(&made), frustum(&l, 0.2, 0.4, 1.0, 5.0), 1e-9);
    assert_eq!(made.body.faces.len(), 14);
    judged(&made, "l-inwards");
    // outwards it is the concave one that ends
    let made = on(&o, 5.0, &[Degrees(-45.0); 12]).made;
    near(sound(&made), frustum(&l, 0.2, 0.4, -1.0, 5.0), 1e-9);
    assert!(made.gone.len() == 1 && made.gone[0].0 == 7 && (made.gone[0].1 - 0.4).abs() < 1e-9, "{:?}", made.gone);
    judged(&made, "l-outwards");
    // one of its lines stands: the arc takes the lean of the other, the line cuts it
    let mut leans = [Degrees(0.0); 12];
    leans[6] = Degrees(45.0);
    let made = leaning_on(&o, 5.0, &leans, &[true; 12]).unwrap();
    assert_eq!(made.taken.iter().map(|t| t.0).collect::<Vec<_>>(), [7]);
    sound(&made.made);
    judged(&made.made, "l-one-side");
}

// the numbers of the generator examples/generators/toy-bricks/bricks-star.cdc with its starting values
const WALL: f64 = 0.8;
fn star() -> (f64, f64, f64, f64) {
    let (c15, s15) = (15f64.to_radians().cos(), 15f64.to_radians().sin());
    (c15, s15, 4.7 - 0.1, 8.0)
}

#[test]
fn the_hollows_of_the_brick() {
    let (c15, s15, rc, half) = star();
    // the cell against the shell: a triangle with two corners of 75 and one of 150 degrees, every side leans
    let cout = half * (c15 - s15) + rc + WALL;
    let (x0, edge) = (cout / c15, 16.0 - 0.9);
    let ye = (edge * c15 - cout) / s15;
    let cell = [[x0, 0.0], [edge, -ye], [edge, ye]];
    let depth = edge - x0;
    let inside = depth * ye / (ye + ye.hypot(depth));
    let o = round(&cell, 0.2, 0.4);
    let made = on(&o, 10.0, &[Degrees(45.0); 6]).made;
    near(made.height, inside, 1e-7);
    near(sound(&made), frustum(&cell, 0.2, 0.4, 1.0, inside), 1e-7);
    judged(&made, "cell");
    // the cavity of a stud: the two sides along the axes of the block stand, three faces lean and close over the stud
    let (v, mid, sum, k) = (half + 2f64.sqrt() * rc, (half * (c15 - s15) + rc) / c15, 2.0 * half - 2f64.sqrt() * rc, WALL / 2.0);
    let g = mid + k * s15 / c15;
    let quad = [[sum - k, k], [g, k], [v, v], [k, g], [k, sum - k]];
    let (up, lean) = (Degrees(0.0), Degrees(45.0));
    // (side 2 i comes to corner i)
    let leans = [lean, up, up, up, lean, up, lean, up, up, up];
    let made = on(&round(&quad, 0.2, 0.4), 10.0, &leans).made;
    near(made.height, rc, 1e-7);
    let sharp = leaning(&Outline::Path(quad.to_vec()), 10.0, &[up, lean, lean, up, lean]).unwrap();
    let (a, b) = (sound(&made), sound(&sharp));
    println!("round {a} sharp {b}");
    assert!(a < b && a > b - 0.02);
    judged(&made, "stud cavity");
    // every wall by 45, and the corners of a free `angle`
    let made = on(&round(&quad, 0.2, 0.4), 1.0, &[lean; 10]).made;
    near(sound(&made), frustum(&quad, 0.2, 0.4, 1.0, 1.0), 1e-9);
    judged(&made, "stud cavity all round");
}

// The two ways to lean a pull of the brick's three hollows are two meanings, and neither may change unnoticed: `angle` leans a round
// corner with its two sides (a cone), sides named one by one lean alone and the corner stands (the cylinder of the wall under it, so
// one face with it). What a corner of radius r that turns by f lacks against a sharp one, both sides at 45 degrees:
// cone r^3 (tan(f / 2) - f / 2) / 3, standing r^3 (tan(f / 2) + 2 sin(f / 2) - 3 f / 2) / 3
#[test]
fn a_corner_between_two_leaning_sides_leans_by_angle_and_stands_by_name() {
    let (c15, s15, rc, half) = star();
    let r = 0.2f64;
    let (v, sum, k) = (half + 2f64.sqrt() * rc, 2.0 * half - 2f64.sqrt() * rc, WALL / 2.0);
    let g = (half * (c15 - s15) + rc) / c15 + k * s15 / c15;
    let post = sum - WALL * 2f64.sqrt();
    let cout = half * (c15 - s15) + rc + WALL;
    let (x0, edge) = (cout / c15, 16.0 - 0.9);
    let ye = (edge * c15 - cout) / s15;
    // the corners, the height of the upright part, the sides that stand, the corners between two leaning sides, the faces of the
    // whole tool by `angle` and by name
    let stud: Vec<P2> = vec![[sum - k, k], [g, k], [v, v], [k, g], [k, sum - k]];
    let of: [(Vec<P2>, f64, Vec<usize>, Vec<usize>, [usize; 2]); 3] = [
        (stud, 13.4, vec![1, 4], vec![2], [15, 14]),
        (vec![[post, 0.0], [0.0, post], [-post, 0.0], [0.0, -post]], 12.1, vec![], vec![0, 1, 2, 3], [17, 13]),
        (vec![[x0, 0.0], [edge, -ye], [edge, ye]], 16.2, vec![], vec![0, 1, 2], [13, 10]),
    ];
    for (n, (p, low, stand, between, faces)) in of.iter().enumerate() {
        let (o, m) = (round(p, r, 0.0), p.len());
        // (side 2 i comes to corner i, side 2 i + 1 is its arc)
        let line = |i: usize| if stand.contains(&i) { 0.0 } else { 45.0 };
        let made = [45.0, 0.0].map(|arc| {
            let l: Vec<Lean> = (0..2 * m).map(|i| Degrees(if i % 2 == 0 { line(i / 2) } else { arc })).collect();
            let free: Vec<bool> = (0..2 * m).map(|i| i % 2 == 1).collect();
            leaning_on(&o, 7.0, &l, &free).unwrap().made
        });
        let vol = [0, 1].map(|w| sound(&made[w]));
        let cones = [0, 1].map(|w: usize| made[w].body.faces.iter().filter(|f| matches!(f.surface, Surface::Cone { .. })).count());
        assert_eq!(cones, [between.len(), 0], "hollow {n}");
        let turn = |i: usize| {
            let (a, b, c) = (p[(i + m - 1) % m], p[i], p[(i + 1) % m]);
            let (u, w) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            (u[0] * w[1] - u[1] * w[0]).atan2(u[0] * w[0] + u[1] * w[1])
        };
        let lacks = |way: usize| between.iter().map(|&i| turn(i) / 2.0).map(|h| r.powi(3) / 3.0 * if way == 0 { h.tan() - h } else { h.tan() + 2.0 * h.sin() - 3.0 * h }).sum::<f64>();
        assert!((vol[1] - vol[0] - (lacks(0) - lacks(1))).abs() < 1e-8, "hollow {n}: {vol:?}");
        if stand.is_empty() {
            // (side i of a path leaves corner i)
            let sharp = leaning(&Outline::Path(p.clone()), 7.0, &vec![Degrees(45.0); m]).unwrap().body.volume_checked().unwrap();
            (0..2).for_each(|w| near(vol[w], sharp - lacks(w), 1e-9));
        }
        for (w, name) in ["angle", "names"].iter().enumerate() {
            judged(&made[w], &format!("hollow{n}-{name}"));
            let foot = prism(&o, &[], *low).unwrap();
            let roof = made[w].body.placed([0.0, 0.0, *low], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
            let whole = combine_touching(&foot, &roof, Combine::Fuse).unwrap().body;
            whole.check().unwrap();
            assert_eq!(whole.faces.len(), faces[w], "hollow {n} by {name}");
            near(whole.volume_checked().unwrap(), foot.volume_checked().unwrap() + vol[w], 1e-9);
        }
    }
}

#[test]
fn slots_and_circles_end_too() {
    // a slot 30 long with ends of radius 5: a ridge 20 long, a half cone at either end
    let slot = Outline::Bent { start: [0.0, -5.0], sides: vec![Side::Line([20.0, -5.0]), Side::Arc { to: [20.0, 5.0], center: [20.0, 0.0], ccw: true }, Side::Line([0.0, 5.0]), Side::Arc { to: [0.0, -5.0], center: [0.0, 0.0], ccw: true }] };
    let l = on(&slot, 8.0, &[Degrees(45.0); 4]).made;
    near(l.height, 5.0, 1e-9);
    near(sound(&l), 500.0 + PI * 125.0 / 3.0, 1e-9);
    judged(&l, "slot");
    let l = on(&Outline::Circle { center: [3.0, 4.0], radius: 5.0 }, 8.0, &[Degrees(45.0)]).made;
    near(l.height, 5.0, 1e-9);
    near(sound(&l), PI * 125.0 / 3.0, 1e-9);
    assert_eq!((l.walls.len(), l.gone.len()), (1, 1));
    judged(&l, "point");
}

#[test]
fn random_polygons_with_round_corners() {
    let mut seed = 77u64;
    let mut roll = |lo: f64, hi: f64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        lo + (hi - lo) * (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let (mut done, mut compared) = (0, 0);
    for turn in 0..120 {
        let n = 3 + turn % 5;
        let p: Vec<P2> = (0..n).map(|i| {
            let (a, r) = ((i as f64 + roll(-0.25, 0.25)) * 2.0 * PI / n as f64, roll(8.0, 20.0));
            [r * a.cos(), r * a.sin()]
        }).collect();
        let o = round(&p, roll(0.1, 0.5), roll(0.1, 0.5));
        let h = roll(1.0, 9.0);
        // every line its own lean, every arc that of the line before it, free
        let k: Vec<f64> = (0..n).map(|i| if i % 3 == 2 { 0.0 } else { roll(5.0, 50.0) }).collect();
        let same = turn % 2 == 0;
        let l: Vec<Lean> = (0..2 * n).map(|i| Degrees(if same { 45.0 } else { k[i / 2] })).collect();
        let free: Vec<bool> = (0..2 * n).map(|i| i % 2 == 1).collect();
        let convex = (0..n).all(|i| {
            let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
            (b[0] - a[0]) * (c[1] - b[1]) > (b[1] - a[1]) * (c[0] - b[0])
        });
        // (side i of a path leaves corner i)
        let sharp = leaning(&Outline::Path(p.clone()), h, &(0..n).map(|i| l[2 * ((i + 1) % n)]).collect::<Vec<_>>()).ok().map(|l| l.body.volume());
        match leaning_on(&o, h, &l, &free) {
            Ok(m) => {
                let v = sound(&m.made);
                // (the same with sharp corners: a hair apart, where no concave arc grows)
                if let Some(s) = sharp.filter(|_| convex) { assert!((v - s).abs() < 0.002 * s + 0.2, "{turn}: {v}, sharp {s}"); compared += 1; }
                if turn % 10 < 2 { judged(&m.made, &format!("random{turn}")); }
                done += 1;
            }
            // (the arcs crowd each other out, or the outline falls into two: said, not built)
            Err(e) => println!("{turn}: {e}; sharp: {sharp:?}"),
        }
    }
    println!("{done} of 120, {compared} compared");
    assert!(done == 120 && compared > 90, "{done} of 120");
}

#[test]
fn a_wide_plate_is_no_frame_of_strokes() {
    // its round corners look like the round ends of four strokes: the rim alone was made of them (3.134 of 1166.664)
    assert!(to_roof(&round(&SQUARE, 0.2, 0.0), &[], 5.0, 45.0).is_none());
}
