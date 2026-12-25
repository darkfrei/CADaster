// sweep: volumes by Pappus (the area times the way of its middle), frames with corners, closed splines, a path in space, the deck edge of a hull
use cadaster_kernel::*;
use std::f64::consts::PI;

type P2 = [f64; 2];
type V3 = [f64; 3];
const X: V3 = [1.0, 0.0, 0.0];
const Y: V3 = [0.0, 1.0, 0.0];
const O: V3 = [0.0; 3];

fn near(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs(), "{a} is not {b} ({:.1e})", (a / b - 1.0).abs());
}

fn vol(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}

fn there_and_back(b: &Body, name: &str) {
    let text = write_step(&[b.clone()], name, 1e-6);
    if let Ok(to) = std::env::var("LOFT_DUMP") {
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(format!("{to}/{name}.step"), &text).unwrap();
        println!("KERNEL {name} {:.9}", vol(b));
    }
    let r = read_step(text.as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!((r.solids.len(), r.solids[0].body.faces.len()), (1, b.faces.len()), "{name}");
    near(vol(&r.solids[0].body), vol(b), 1e-8);
}

fn rect(a0: f64, b0: f64, a1: f64, b1: f64) -> Outline {
    Outline::Path(vec![[a0, b0], [a1, b0], [a1, b1], [a0, b1]])
}

/// a rounded bead: a rectangle with a half circle on its right side
fn bead(w: f64, h: f64) -> Outline {
    Outline::Bent { start: [-w, -h], sides: vec![Side::Line([w, -h]), Side::Arc { to: [w, h], center: [w, 0.0], ccw: true }, Side::Line([-w, h]), Side::Line([-w, -h])] }
}

fn make(o: &Outline, p: &[PathPiece], closed: bool, keep: Keep, name: &str) -> Swept {
    let s = sweep(o, &[], p, closed, None, keep).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    println!("SAY {name}: {} walls, {} fitted, {} corners, flat {}, volume {:.6}", s.walls, s.fitted, s.corners, s.flat, vol(&s.body));
    there_and_back(&s.body, name);
    s
}

/// a rectangle with round corners as a path
fn frame(w: f64, h: f64, r: f64) -> Vec<PathPiece> {
    let (a, b) = (w / 2.0, h / 2.0);
    let mut s = vec![];
    for (to, end, c) in [([a - r, -b], [a, -b + r], [a - r, -b + r]), ([a, b - r], [a - r, b], [a - r, b - r]), ([-a + r, b], [-a, b - r], [-a + r, b - r]), ([-a, -b + r], [-a + r, -b], [-a + r, -b + r])] {
        s.push(Side::Line(to));
        s.push(Side::Arc { to: end, center: c, ccw: true });
    }
    path_of_sides([-a + r, -b], &s, O, X, Y)
}

#[test]
fn flat_paths_by_pappus() {
    // a frame round a window with round corners: the middle of the profile stands 0.5 outside
    let s = make(&rect(-1.0, 0.0, 2.0, 1.5), &frame(60.0, 40.0, 8.0), true, Keep::Square, "frame");
    near(vol(&s.body), 4.5 * (2.0 * (44.0 + 24.0) + 2.0 * PI * 8.5), 1e-12);
    assert_eq!((s.walls, s.fitted, s.corners), (32, 0, 0));
    // the same with a bead: cylinders and tori
    let o = bead(1.0, 1.0);
    let (area, mid) = (4.0 + PI / 2.0, (PI / 2.0 + 2.0 / 3.0) / (4.0 + PI / 2.0));
    let s = make(&o, &frame(60.0, 40.0, 8.0), true, Keep::Square, "bead_frame");
    near(vol(&s.body), area * (2.0 * (44.0 + 24.0) + 2.0 * PI * (8.0 + mid)), 1e-12);
    assert_eq!(s.fitted, 0);
    // sharp corners between lines: mitres, the length of the path of the middle
    let l = |s: &[P2]| path_of_sides(s[0], &s[1..].iter().map(|p| Side::Line(*p)).collect::<Vec<_>>(), O, X, Y);
    let sq = l(&[[0.0, 0.0], [50.0, 0.0], [50.0, 30.0], [0.0, 30.0], [0.0, 0.0]]);
    let s = make(&o, &sq, true, Keep::Square, "bead_mitred");
    near(vol(&s.body), area * (160.0 + 8.0 * mid), 1e-12);
    assert_eq!((s.fitted, s.corners), (0, 4));
    // an open rail with a corner of 60 degrees and an arc
    let p = path_of_sides([0.0, 0.0], &[Side::Line([40.0, 0.0]), Side::Line([60.0, 20.0 * 3f64.sqrt()]), Side::Arc { to: [60.0 + 10.0 * 3f64.sqrt(), 20.0 * 3f64.sqrt() + 10.0], center: [60.0 + 10.0 * 3f64.sqrt(), 20.0 * 3f64.sqrt() - 10.0], ccw: false }], O, X, Y);
    let s = make(&rect(-1.5, -1.0, 1.5, 1.0), &p, false, Keep::Square, "rail");
    near(vol(&s.body), 6.0 * (80.0 + 20.0 * PI / 3.0), 1e-9);
    // a pipe
    let c = |r: f64| Outline::Circle { center: [0.0, 0.0], radius: r };
    let s = sweep(&c(3.0), &[c(2.0)], &p[1..], false, None, Keep::Square).unwrap();
    there_and_back(&s.body, "pipe");
    near(vol(&s.body), 5.0 * PI * (40.0 + 20.0 * PI / 3.0), 1e-12);
}

fn wave(n: usize) -> Vec<PathPiece> {
    let p: Vec<P2> = (0..n).map(|k| { let t = 2.0 * PI * k as f64 / n as f64; let r = 30.0 + 4.0 * (3.0 * t).cos(); [r * t.cos(), r * t.sin()] }).collect();
    let mut s = vec![[0.0; 2]; n];
    for _ in 0..200 {
        for i in 0..n {
            let (a, b) = ((i + n - 1) % n, (i + 1) % n);
            s[i] = [0, 1].map(|k| (3.0 * (p[b][k] - p[a][k]) - s[a][k] - s[b][k]) / 4.0);
        }
    }
    let side = |i: usize| { let j = (i + 1) % n; Side::Curve(Span::cubic([p[i], [0, 1].map(|k| p[i][k] + s[i][k] / 3.0), [0, 1].map(|k| p[j][k] - s[j][k] / 3.0), p[j]])) };
    path_of_sides(p[0], &(0..n).map(side).collect::<Vec<_>>(), O, X, Y)
}

fn length(p: &[PathPiece]) -> f64 {
    p.iter().map(|p| match p {
        PathPiece::Curve { curve, range } => { let n = 20000; (0..n).map(|k| { let (_, d) = curve.with_slope(range[0] + (range[1] - range[0]) * (k as f64 + 0.5) / n as f64); (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() }).sum::<f64>() * (range[1] - range[0]).abs() / n as f64 }
        p => { let [a, b] = p.ends(); (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt() }
    }).sum()
}

#[test]
fn along_curves() {
    let p = wave(12);
    let s = make(&bead(0.8, 0.7), &p, true, Keep::Square, "wave");
    let (area, mid) = (4.0 * 0.56 + PI * 0.245, (PI * 0.245 * 0.8 + 2.0 / 3.0 * 0.343) / (4.0 * 0.56 + PI * 0.245));
    near(vol(&s.body), area * (length(&p) + 2.0 * PI * mid), 1e-8);
    // given the other way round it is the same body
    let q: Vec<PathPiece> = p.iter().rev().map(|p| p.reversed()).collect();
    near(vol(&make(&bead(0.8, 0.7), &q, true, Keep::Square, "wave_back").body), vol(&s.body), 1e-9);
    // half an ellipse and the line that closes it: two corners beside a curve
    let e = Span::ellipse([0.0; 2], [30.0, 0.0], [0.0, 18.0], 0.0, PI);
    let sides: Vec<Side> = e.iter().map(|s| Side::Curve(*s)).chain([Side::Line([30.0, 0.0])]).collect();
    let p = path_of_sides(e[0].start(), &sides, O, X, Y);
    let s = make(&rect(-1.0, -1.0, 2.0, 1.0), &p, true, Keep::Square, "half_ellipse");
    assert_eq!(s.corners, 2);
    // the area between the paths moved by 2 outwards and 1 inwards: that of the plan, here by the shoelace of many points
    let ring = |a: f64| {
        let n = 200000;
        // (the ellipse goes on beyond its ends, down to the line moved to y = -a)
        let mut q: Vec<P2> = (0..=n).map(|k| { let t = -0.6 + (PI + 1.2) * k as f64 / n as f64; let (s, c) = t.sin_cos(); let l = (18.0 * c).hypot(30.0 * s); [30.0 * c + a * 18.0 * c / l, 18.0 * s + a * 30.0 * s / l] }).filter(|p| p[1] >= -a).collect();
        let m = q.len() - 1;
        (q[0][1], q[m][1]) = (-a, -a);
        (0..q.len()).map(|i| (q[i], q[(i + 1) % q.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.0
    };
    near(vol(&s.body), 2.0 * (ring(2.0) - ring(-1.0)), 1e-5);
}

#[test]
fn in_space() {
    // a screw line of one turn as a spline through many points, square to it: area times length
    let n = 24;
    let (r, h) = (20.0, 30.0);
    let at = |t: f64| [r * t.cos(), r * t.sin(), h * t / (2.0 * PI)];
    let d = |t: f64| [-r * t.sin(), r * t.cos(), h / (2.0 * PI)];
    let e = 2.0 * PI / n as f64;
    let mut points = vec![at(0.0)];
    for k in 0..n {
        let (a, b) = (e * k as f64, e * (k + 1) as f64);
        points.push(std::array::from_fn(|i| at(a)[i] + e / 3.0 * d(a)[i]));
        points.push(std::array::from_fn(|i| at(b)[i] - e / 3.0 * d(b)[i]));
        points.push(at(b));
    }
    let curve = SplineCurve { degree: 3, points, weights: None, knots: (0..=n).map(|k| k as f64).collect(), mults: (0..=n).map(|k| if k == 0 || k == n { 4 } else { 3 }).collect(), closed: false };
    let p = vec![PathPiece::Curve { curve, range: [0.0, n as f64] }];
    let c = Outline::Circle { center: [0.0, 0.0], radius: 1.5 };
    let s = make(&c, &p, false, Keep::Square, "spring");
    near(vol(&s.body), 2.25 * PI * length(&p), 1e-6);
    let s = make(&rect(-1.0, -0.5, 1.0, 0.5), &p, false, Keep::Upright, "ramp");
    // upright: the plan length times the area
    near(vol(&s.body), 2.0 * 2.0 * PI * r, 1e-4);
    // two lines that climb, with a corner
    let l = |a: V3, b: V3| PathPiece::Line { from: a, to: b };
    let p = vec![l([0.0, 0.0, 0.0], [30.0, 0.0, 6.0]), l([30.0, 0.0, 6.0], [30.0, 25.0, 6.0]), l([30.0, 25.0, 6.0], [0.0, 25.0, 0.0]), l([0.0, 25.0, 0.0], [0.0, 0.0, 0.0])];
    let s = make(&rect(-1.0, -1.0, 1.0, 1.0), &p, true, Keep::Upright, "sloped_frame");
    near(vol(&s.body), 4.0 * 110.0, 1e-6);
}

/// the hull of tests/loft.rs: seven stations, deck edge = the four edges of the deck
fn hull() -> Body {
    let cubic = |a: P2, da: P2, b: P2, db: P2| Span::cubic([a, [a[0] + da[0] / 3.0, a[1] + da[1] / 3.0], [b[0] - db[0] / 3.0, b[1] - db[1] / 3.0], b]);
    let st = [(0.0, 9.0, 7.0, 4.0, 1.0), (12.0, 11.0, 8.5, 4.5, 0.4), (24.0, 11.8, 9.0, 4.0, 0.0), (36.0, 11.0, 9.4, 3.0, 0.1), (46.0, 8.8, 10.0, 0.0, 0.5), (54.0, 5.6, 10.8, 0.0, 1.6), (60.0, 2.2, 11.6, 0.0, 3.4)];
    let s: Vec<Section> = st
        .iter()
        .map(|&(x, half, top, flat, keel): &(f64, f64, f64, f64, f64)| {
            let (a, b) = ([half, top], [flat / 2.0, keel]);
            let h = top - keel;
            let right = cubic(b, [1.1 * half, 0.12 * h], a, [0.16 * half, 1.2 * h]);
            let mut sides = vec![Side::Curve(right), Side::Line([-half, top]), Side::Curve(right.mapped(|p| [-p[0], p[1]]).reversed())];
            if flat > 0.0 {
                sides.push(Side::Line(b));
            }
            Section { outline: Outline::Bent { start: b, sides }, origin: [x, 0.0, 0.0], x: Y, y: [0.0, 0.0, 1.0] }
        })
        .collect();
    loft(&s, &LoftAsk { between: Joining::Smooth, by_length: false, ties: vec![] }).unwrap().body
}

#[test]
fn a_lip_round_a_hull() {
    let h = hull();
    // the edges at the height of the deck: both ends at a corner of the first or the last station
    let deck: Vec<EdgeId> = (0..h.edges.len() as u32)
        .map(EdgeId)
        .filter(|e| { let (a, b) = h.edge_ends(*e, false); [a, b].iter().all(|v| { let p = h.vertices[v.0 as usize]; (p[0] == 0.0 && p[2] == 7.0) || (p[0] == 60.0 && (p[2] - 11.6).abs() < 1e-9) }) })
        .collect();
    assert_eq!(deck.len(), 4);
    let (path, closed) = h.path_along(&deck).unwrap();
    assert!(closed && path.len() == 4);
    // square to a climbing path with corners: refused, with the word that helps
    let e = sweep(&rect(-0.8, -1.2, 1.0, 0.6), &[], &path, true, None, Keep::Square).err().unwrap();
    assert!(e.text.contains("upright"), "{e:?}");
    let s = make(&rect(-0.8, -1.2, 1.0, 0.6), &path, true, Keep::Upright, "lip");
    assert_eq!((s.corners, s.walls), (4, 16));
    // onto the hull
    let f = combine_any(&h, &s.body, Combine::Fuse).unwrap_or_else(|e| panic!("{}", e.text)).body;
    there_and_back(&f, "hull_with_lip");
    assert!(vol(&f) > vol(&h) && vol(&f) < vol(&h) + vol(&s.body));
    let g = combine_any(&h, &s.body, Combine::Cut).unwrap_or_else(|e| panic!("{}", e.text)).body;
    near(vol(&f) - vol(&h), vol(&s.body) - (vol(&h) - vol(&g)), 1e-6);
    // a round bead too
    let s = make(&bead(0.7, 0.6), &path, true, Keep::Upright, "bead_lip");
    let f = combine_any(&h, &s.body, Combine::Fuse).unwrap_or_else(|e| panic!("{}", e.text)).body;
    there_and_back(&f, "hull_with_bead");
}

#[test]
fn what_is_refused() {
    let no = |o: &Outline, p: &[PathPiece], closed: bool| sweep(o, &[], p, closed, None, Keep::Square).err().map(|e| e.text).unwrap_or_else(|| panic!("made"));
    let f = frame(60.0, 40.0, 3.0);
    assert!(no(&rect(-4.0, 0.0, 1.0, 1.0), &f, true).contains("radius of 3.000 mm"));
    assert!(no(&rect(-1.0, 0.0, 1.0, 1.0), &[f[0].clone(), f[3].clone()], false).contains("broken"));
    let l = |s: &[P2]| path_of_sides(s[0], &s[1..].iter().map(|p| Side::Line(*p)).collect::<Vec<_>>(), O, X, Y);
    // a narrow frame, wider inside than there is room
    let t = no(&rect(-6.0, 0.0, 1.0, 1.0), &l(&[[0.0, 0.0], [50.0, 0.0], [50.0, 10.0], [0.0, 10.0], [0.0, 0.0]]), true);
    assert!(t.contains("wider than that piece"), "{t}");
    // a path that crosses itself
    let t = no(&rect(-1.0, 0.0, 1.0, 1.0), &l(&[[0.0, 0.0], [50.0, 0.0], [50.0, 30.0], [20.0, 30.0], [20.0, -20.0]]), false);
    assert!(t.contains("run through itself"), "{t}");
    assert!(in_order(vec![vec![f[0].clone()], vec![f[4].clone()]]).is_err());
    // where it goes squarely through a plane
    let c = path_crossing(&f, true, None, Keep::Square, [0.0, 0.0, 0.0], X, [0.0, -25.0, 0.0]).unwrap().unwrap();
    assert!((c.point[1] + 20.0).abs() < 1e-9 && c.right[1] < -0.999 && c.up[2] > 0.999, "{c:?}");
}
