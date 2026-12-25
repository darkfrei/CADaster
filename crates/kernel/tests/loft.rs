// loft: volumes against formulas, sections with different numbers and kinds of sides, a hull, tilted planes, STEP there and back, refusals
use cadaster_kernel::*;
use std::f64::consts::PI;

type P2 = [f64; 2];

fn near(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs(), "{a} is not {b} ({:.1e})", (a / b - 1.0).abs());
}

fn vol(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}

/// out to STEP, back again, the same volume and as many faces. LOFT_DUMP=<folder>: the files, for another program to judge
fn there_and_back(b: &Body, name: &str) {
    let text = write_step(&[b.clone()], name, 1e-6);
    if let Ok(to) = std::env::var("LOFT_DUMP") {
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(format!("{to}/{name}.step"), &text).unwrap();
        println!("KERNEL {name} {:.9}", vol(b));
    }
    let r = read_step(text.as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(r.solids.len(), 1, "{name}");
    assert_eq!(r.solids[0].body.faces.len(), b.faces.len(), "{name}");
    near(vol(&r.solids[0].body), vol(b), 1e-9);
}

fn level(outline: Outline, z: f64) -> Section {
    Section { outline, origin: [0.0, 0.0, z], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0] }
}

fn rect(w: f64, h: f64) -> Outline {
    Outline::Path(vec![[-w / 2.0, -h / 2.0], [w / 2.0, -h / 2.0], [w / 2.0, h / 2.0], [-w / 2.0, h / 2.0]])
}

fn ngon(n: usize, r: f64, turn: f64) -> Outline {
    Outline::Path((0..n).map(|k| { let a = turn + 2.0 * PI * k as f64 / n as f64; [r * a.cos(), r * a.sin()] }).collect())
}

fn round(w: f64, h: f64, r: f64) -> Outline {
    let (a, b) = (w / 2.0, h / 2.0);
    let mut sides = vec![];
    for (to, end, c) in [([a - r, -b], [a, -b + r], [a - r, -b + r]), ([a, b - r], [a - r, b], [a - r, b - r]), ([-a + r, b], [-a, b - r], [-a + r, b - r]), ([-a, -b + r], [-a + r, -b], [-a + r, -b + r])] {
        sides.push(Side::Line(to));
        sides.push(Side::Arc { to: end, center: c, ccw: true });
    }
    Outline::Bent { start: [-a + r, -b], sides }
}

fn circle(r: f64) -> Outline {
    Outline::Circle { center: [0.0, 0.0], radius: r }
}

fn ellipse(a: f64, b: f64) -> Outline {
    let v = Span::ellipse([0.0; 2], [a, 0.0], [0.0, b], 0.0, 2.0 * PI);
    Outline::Bent { start: v[0].start(), sides: v.into_iter().map(Side::Curve).collect() }
}

/// a cubic through its ends with given slopes there
fn cubic(a: P2, da: P2, b: P2, db: P2) -> Span {
    Span::cubic([a, [a[0] + da[0] / 3.0, a[1] + da[1] / 3.0], [b[0] - db[0] / 3.0, b[1] - db[1] / 3.0], b])
}

fn ask(between: Joining) -> LoftAsk {
    LoftAsk { between, by_length: false, ties: vec![] }
}

fn make(s: &[Section], j: Joining, name: &str) -> Loft {
    let l = loft(s, &ask(j)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    if std::env::var_os("LOFT_SAY").is_some() {
        println!("SAY {name}: walls {} fitted {} faces {} volume {}", l.walls, l.fitted, l.body.faces.len(), vol(&l.body));
    }
    there_and_back(&l.body, name);
    l
}

#[test]
fn frusta_by_formula() {
    for j in [Joining::Smooth, Joining::Ruled] {
        let l = make(&[level(rect(40.0, 40.0), 0.0), level(rect(20.0, 20.0), 30.0)], j, "pyramid");
        near(vol(&l.body), 30.0 / 3.0 * (1600.0 + 800.0 + 400.0), 1e-12);
        assert!(l.body.faces.len() == 6 && l.body.faces.iter().all(|f| matches!(f.surface, Surface::Plane { .. })));
        let l = make(&[level(circle(20.0), 5.0), level(circle(8.0), 30.0)], j, "cone");
        near(vol(&l.body), PI * 25.0 / 3.0 * (400.0 + 160.0 + 64.0), 1e-12);
        assert!(l.body.faces.len() == 4 && l.body.faces.iter().filter(|f| matches!(f.surface, Surface::Cone { .. })).count() == 2);
        let l = make(&[level(circle(20.0), 5.0), level(circle(20.0), 30.0)], j, "tube");
        near(vol(&l.body), PI * 25.0 * 400.0, 1e-12);
        // round corners of 2 and of 6 mm: between levels every line and every arc runs straight, the areas are a square function of the height
        let l = make(&[level(round(40.0, 30.0, 2.0), 0.0), level(round(40.0, 30.0, 6.0), 12.0)], j, "corners");
        let area = |r: f64| 1200.0 - (4.0 - PI) * r * r;
        near(vol(&l.body), 12.0 / 6.0 * (area(2.0) + 4.0 * area(4.0) + area(6.0)), if j == Joining::Ruled { 1e-12 } else { 2e-3 });
        assert_eq!(l.body.faces.len(), if j == Joining::Ruled { 10 } else { 4 });
    }
}

#[test]
fn through_one_family_exactly() {
    // sections of a solid whose half widths are straight in the height, seven of them: the smooth loft is that solid
    let s: Vec<Section> = (0..7).map(|k| k as f64 * 5.0).map(|z| level(ellipse(20.0 - 0.3 * z, 10.0 + 0.2 * z), z)).collect();
    let l = make(&s, Joining::Smooth, "ellipses");
    let f = |z: f64| PI * (200.0 * z + (4.0 - 3.0) * z * z / 2.0 - 0.06 * z * z * z / 3.0);
    near(vol(&l.body), f(30.0), 1e-9);
    assert_eq!((l.fitted, l.body.faces.len()), (0, 4));
    // a barrel r = 20 - z^2 / 40 between -20 and 20: nearer with every section more (the walls between are ours to choose)
    let want = PI * (2.0 * (400.0 * 20.0 - 40.0 / 40.0 * 8000.0 / 3.0 + 3.2e6 / 5.0 / 1600.0));
    let off = |n: usize| {
        let s: Vec<Section> = (0..=n).map(|k| -20.0 + 40.0 * k as f64 / n as f64).map(|z| level(circle(20.0 - z * z / 40.0), z)).collect();
        (vol(&make(&s, Joining::Smooth, "barrel").body) / want - 1.0).abs()
    };
    let (a, b, c) = (off(4), off(8), off(16));
    assert!(a < 3e-3 && b < a / 6.0 && c < b / 6.0, "{a:e} {b:e} {c:e}");
}

/// the mean of the volume by slices: what a mesh of the body gives, against the exact number
fn mesh_volume(b: &Body, chord: f64) -> f64 {
    let m = b.mesh_checked(chord).unwrap();
    m.triangles.iter().map(|t| { let [a, b, c] = t.map(|i| m.points[i as usize]); (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0 }).sum()
}

#[test]
fn different_numbers_of_sides() {
    let all: Vec<(&str, Outline)> = vec![
        ("tri", ngon(3, 20.0, 0.3)),
        ("rect", rect(36.0, 24.0)),
        ("hex", ngon(6, 18.0, 0.0)),
        ("66", ngon(66, 19.0, 0.01)),
        ("round", round(38.0, 26.0, 5.0)),
        ("circle", circle(17.0)),
        ("ellipse", ellipse(22.0, 12.0)),
        ("drop", Outline::Bent { start: [18.0, 0.0], sides: vec![Side::Curve(cubic([18.0, 0.0], [-20.0, 20.0], [-14.0, 0.0], [0.0, -40.0])), Side::Curve(cubic([-14.0, 0.0], [0.0, -40.0], [18.0, 0.0], [20.0, 20.0]))] }),
    ];
    for (n, a) in all.iter().filter(|a| std::env::var("ONLY").map_or(true, |o| o == a.0)) {
        for (m, b) in &all {
            for j in [Joining::Smooth, Joining::Ruled] {
                let name = format!("{n}_{m}_{j:?}");
                let l = make(&[level(a.clone(), 0.0), level(b.clone(), 25.0)], j, &name);
                near(mesh_volume(&l.body, 0.01), vol(&l.body), 3e-3);
            }
            // and on to a third one
            let name = format!("{n}_{m}_back");
            let l = make(&[level(a.clone(), 0.0), level(b.clone(), 20.0), level(a.clone(), 45.0)], Joining::Smooth, &name);
            near(mesh_volume(&l.body, 0.01), vol(&l.body), 3e-3);
        }
    }
}

/// a boat's hull of our own: stations along X from the stern to near the stem, each a deck line, two topsides (splines) and a flat of the
/// keel that is not there on the last stations (4 sides, then 3)
fn hull() -> Vec<Section> {
    let st = [(0.0, 9.0, 7.0, 4.0, 1.0), (12.0, 11.0, 8.5, 4.5, 0.4), (24.0, 11.8, 9.0, 4.0, 0.0), (36.0, 11.0, 9.4, 3.0, 0.1), (46.0, 8.8, 10.0, 0.0, 0.5), (54.0, 5.6, 10.8, 0.0, 1.6), (60.0, 2.2, 11.6, 0.0, 3.4)];
    st.iter()
        .map(|&(x, half, top, flat, keel)| {
            let (a, b) = ([half, top], [flat / 2.0, keel]);
            let h = top - keel;
            let right = cubic(b, [1.1 * half, 0.12 * h], a, [0.16 * half, 1.2 * h]);
            let left = right.mapped(|p| [-p[0], p[1]]).reversed();
            let mut sides = vec![Side::Curve(right), Side::Line([-half, top]), Side::Curve(left)];
            if flat > 0.0 {
                sides.push(Side::Line(b));
            }
            // the plane x = const: Y to the side, Z up
            Section { outline: Outline::Bent { start: b, sides }, origin: [x, 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] }
        })
        .collect()
}

#[test]
fn a_hull() {
    let l = make(&hull(), Joining::Smooth, "hull");
    // stern, stem, deck, two topsides, and the bottom in two halves (the keel of the last stations runs on through its middle)
    assert_eq!(l.body.faces.len(), 7);
    let r = make(&hull(), Joining::Ruled, "hull_ruled");
    assert!((vol(&l.body) / vol(&r.body) - 1.0).abs() < 0.03, "{} {}", vol(&l.body), vol(&r.body));
    // the same on both sides, though the flat of the keel runs out into one corner
    let v = &l.body.vertices;
    assert!(v.iter().all(|p| v.iter().any(|q| (p[0] - q[0]).abs() + (p[1] + q[1]).abs() + (p[2] - q[2]).abs() < 1e-6)), "{v:?}");
    // the edge between deck and side goes on being an edge that tools work on
    let long = (0..l.body.edges.len()).filter(|e| { let (a, b) = l.body.edge_ends(EdgeId(*e as u32), false); (v[a.0 as usize], v[b.0 as usize]) == ([0.0, 9.0, 7.0], [60.0, 2.2, 11.6]) }).collect::<Vec<_>>();
    let c = chamfer(&l.body, &[EdgeId(long[0] as u32)], 0.5).unwrap();
    assert!(vol(&c.body) < vol(&l.body));
}

/// any sections in any row: what is made has passed its proof and comes back from STEP; refusals are few
#[test]
fn random_rows_of_sections() {
    let mut seed = 77u64;
    let mut r = |a: f64, b: f64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a + (b - a) * ((seed >> 33) as f64 / (1u64 << 31) as f64)
    };
    let mut no = vec![];
    for i in 0..60 {
        let n = 2 + r(0.0, 4.0) as usize;
        let s: Vec<Section> = (0..n)
            .map(|k| {
                let (a, b) = (r(10.0, 20.0), r(10.0, 20.0));
                let outline = match r(0.0, 5.0) as usize {
                    0 => rect(a, b),
                    1 => ngon(3 + r(0.0, 6.0) as usize, a / 2.0, r(0.0, 1.0)),
                    2 => round(a, b, r(0.5, 4.5)),
                    3 => circle(a / 2.0),
                    _ => ellipse(a / 2.0, b / 2.0 + 5.1),
                };
                let (t, w) = (r(-0.25, 0.25), r(-0.25, 0.25));
                let x = [t.cos(), 0.0, t.sin()];
                let y0 = [0.0, w.cos(), w.sin()];
                let d = x[2] * y0[2];
                let y = [y0[0] - d * x[0], y0[1], y0[2] - d * x[2]];
                let l = (y[0] * y[0] + y[1] * y[1] + y[2] * y[2]).sqrt();
                Section { outline, origin: [r(-4.0, 4.0), r(-4.0, 4.0), 14.0 * k as f64], x, y: y.map(|v| v / l) }
            })
            .collect();
        for j in [Joining::Smooth, Joining::Ruled] {
            match loft(&s, &ask(j)) {
                Ok(l) => {
                    there_and_back(&l.body, &format!("random_{i}_{j:?}"));
                    near(mesh_volume(&l.body, 0.01), vol(&l.body), 5e-3);
                }
                Err(e) => no.push(format!("{i} {j:?}: {}", e.text)),
            }
        }
    }
    println!("refused {}: {}", no.len(), no.join("\n"));
    assert!(no.len() <= 6, "{}", no.join("\n"));
}

#[test]
fn planes_that_turn() {
    // a quarter of a ring through seven discs: near the torus, 2 pi^2 R r^2 / 4
    let s: Vec<Section> = (0..7).map(|k| PI / 2.0 * k as f64 / 6.0).map(|a| Section { outline: circle(5.0), origin: [30.0 * a.cos(), 30.0 * a.sin(), 0.0], x: [a.cos(), a.sin(), 0.0], y: [0.0, 0.0, 1.0] }).collect();
    let l = make(&s, Joining::Smooth, "bend");
    near(vol(&l.body), PI * PI * 30.0 * 25.0 / 2.0, 2e-4);
    // the same with every second sketch seen from behind
    let t: Vec<Section> = s.iter().enumerate().map(|(k, s)| if k % 2 == 1 { Section { x: s.x.map(|v| -v), ..s.clone() } } else { s.clone() }).collect();
    near(vol(&make(&t, Joining::Smooth, "bend_seen_from_behind").body), vol(&l.body), 1e-6);
    // from a square lying to a hexagon that stands
    let l = make(&[level(rect(20.0, 20.0), 0.0), Section { outline: ngon(6, 9.0, 0.2), origin: [6.0, 0.0, 22.0], x: [0.8, 0.0, -0.6], y: [0.0, 1.0, 0.0] }], Joining::Smooth, "tilted");
    assert!(vol(&l.body) > 0.0);
}

#[test]
fn ties_turn_the_body() {
    // a square on a square, every corner sent to the next one: less volume, walls that are not flat
    let s = [level(rect(20.0, 20.0), 0.0), level(rect(20.0, 20.0), 30.0)];
    let c = [[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]];
    let ties = |k: usize| (0..4).map(|i| vec![c[i], c[(i + k) % 4]]).collect::<Vec<_>>();
    let l = loft(&s, &LoftAsk { ties: ties(0), ..ask(Joining::Smooth) }).unwrap().body;
    near(vol(&l), 12000.0, 1e-12);
    let l = loft(&s, &LoftAsk { ties: ties(1), ..ask(Joining::Smooth) }).unwrap().body;
    // areas 400, 200 half way up, 400: 30 / 6 (400 + 800 + 400)
    near(vol(&l), 8000.0, 1e-12);
    there_and_back(&l, "quarter_turn");
}

#[test]
fn what_is_refused() {
    let no = |s: &[Section], a: &LoftAsk| loft(s, a).err().map(|e| (e.section, e.text)).unwrap_or_else(|| panic!("made"));
    let (a, sq) = (ask(Joining::Smooth), rect(20.0, 20.0));
    assert!(no(&[level(sq.clone(), 0.0)], &a).1.contains("two sections"));
    assert!(no(&[level(sq.clone(), 0.0), level(sq.clone(), 0.0)], &a).1.contains("same place"));
    assert!(no(&[level(sq.clone(), 0.0), level(sq.clone(), 20.0), level(sq.clone(), 10.0)], &a).1.contains("runs back"));
    let side = Section { outline: sq.clone(), origin: [0.0, 0.0, 30.0], x: [1.0, 0.0, 0.0], y: [0.0, 0.0, 1.0] };
    assert!(no(&[level(sq.clone(), 0.0), side], &a).1.contains("runs along the way"));
    let bow = Outline::Path(vec![[0.0, 0.0], [10.0, 10.0], [10.0, 0.0], [0.0, 10.0]]);
    assert!(no(&[level(sq.clone(), 0.0), level(bow, 9.0)], &a).1.contains("crosses"));
    // planes that cut each other inside the body
    let lean = Section { outline: rect(20.0, 20.0), origin: [0.0, 0.0, 4.0], x: [0.6, 0.0, 0.8], y: [0.0, 1.0, 0.0] };
    let t = no(&[level(sq.clone(), 0.0), lean], &a).1;
    assert!(t.contains("runs through another") || t.contains("folds"), "{t}");
    let t = no(&[level(sq.clone(), 0.0), level(sq.clone(), 9.0)], &LoftAsk { ties: vec![vec![[-10.0, -10.0], [0.0, 0.0]]], ..a.clone() });
    assert!(t.0 == Some(1) && t.1.contains("beside the outline"), "{t:?}");
}
