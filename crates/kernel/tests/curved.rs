// outlines with curves: pulled and turned, exact, against closed formulas
use cadaster_kernel::*;
use std::f64::consts::PI;

fn chain(start: [f64; 2], sides: Vec<Side>) -> Outline {
    Outline::Bent { start, sides }
}

fn volume(b: &Body) -> f64 {
    b.volume_checked().expect("a volume")
}

fn near(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs(), "{a} is not {b} ({:.1e})", (a / b - 1.0).abs());
}

fn dump(b: &Body, name: &str) {
    // CURVED_DUMP=<folder>: the bodies as files, for another program to judge
    if let Ok(to) = std::env::var("CURVED_DUMP") {
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(format!("{to}/{name}.step"), write_step(&[b.clone()], name, 2e-6)).unwrap();
    }
}

/// out to STEP, back again, the same volume and as many faces
fn there_and_back(b: &Body, name: &str) -> Body {
    dump(b, name);
    let m = read_step(write_step(&[b.clone()], name, 2e-6).as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(m.solids.len(), 1);
    let r = m.solids[0].body.clone();
    assert_eq!(r.faces.len(), b.faces.len());
    near(volume(&r), volume(b), 1e-9);
    r
}

/// the paraboloid z = r^2 / (4 f) up to the height h
fn paraboloid(f: f64, h: f64) -> Outline {
    let r = (4.0 * f * h).sqrt();
    chain([0.0, 0.0], vec![Side::Curve(Span::conic([0.0, 0.0], [r / 2.0, 0.0], [r, h], 1.0)), Side::Line([0.0, h]), Side::Line([0.0, 0.0])])
}

#[test]
fn a_parabola_turned_is_a_paraboloid() {
    let b = revolve_outline(&paraboloid(3.0, 200.0)).unwrap();
    assert_eq!(b.faces.len(), 2);
    near(volume(&b), PI * 2400.0 * 200.0 / 2.0, 1e-12);
    // pi r / (6 h^2) ((r^2 + 4 h^2)^1.5 - r^3), and the lid
    let r = 2400f64.sqrt();
    let skin = PI * r / (6.0 * 200.0 * 200.0) * ((r * r + 4.0 * 200.0 * 200.0f64).powf(1.5) - r.powi(3));
    near(b.area_checked().unwrap(), skin + PI * 2400.0, 1e-9);
    assert!(b.edges.iter().any(|e| matches!(e, Edge::Parabola { focal, .. } if (focal - 3.0).abs() < 1e-12)));
    there_and_back(&b, "paraboloid");
    for chord in [0.5, 0.05] {
        assert!(b.mesh_checked(chord).unwrap().is_closed());
        assert!(!b.mesh(chord).triangles.is_empty());
    }
}

#[test]
fn an_ellipse_pulled_and_turned() {
    let o = |c: [f64; 2], a: f64, b: f64, turn: f64| {
        let (s, k) = turn.sin_cos();
        let v = Span::ellipse(c, [a * k, a * s], [-b * s, b * k], 0.0, 2.0 * PI);
        chain(v[0].start(), v.into_iter().map(Side::Curve).collect())
    };
    let b = prism(&o([5.0, 3.0], 20.0, 8.0, 0.4), &[], 12.0).unwrap();
    near(volume(&b), PI * 160.0 * 12.0, 1e-11);
    assert_eq!(b.faces.len(), 4);
    assert_eq!(b.edges.iter().filter(|e| matches!(e, Edge::EllipseArc { .. })).count(), 4);
    there_and_back(&b, "ellipse");
    // a hole in it, and a round one beside
    let b = prism(&o([0.0, 0.0], 20.0, 8.0, 0.4), &[o([-6.0, -2.0], 5.0, 2.0, 1.0), Outline::Circle { center: [8.0, 3.0], radius: 2.0 }], 12.0).unwrap();
    near(volume(&b), PI * (160.0 - 10.0 - 4.0) * 12.0, 1e-11);
    there_and_back(&b, "ellipse_holes");
    // turned beside the axis: Pappus
    let b = revolve_outline(&o([30.0, 3.0], 9.0, 4.0, 0.7)).unwrap();
    near(volume(&b), PI * 36.0 * 2.0 * PI * 30.0, 1e-9);
    there_and_back(&b, "ellipse_ring");
    // half of one from pole to pole: an ellipsoid
    let v = Span::ellipse([0.0, 0.0], [9.0, 0.0], [0.0, 5.0], -PI / 2.0, PI / 2.0);
    let mut sides: Vec<Side> = v.iter().map(|s| Side::Curve(*s)).collect();
    sides.push(Side::Line(v[0].start()));
    let b = revolve_outline(&chain(v[0].start(), sides)).unwrap();
    near(volume(&b), 4.0 / 3.0 * PI * 81.0 * 5.0, 1e-9);
    assert_eq!(b.faces.len(), 1);
    there_and_back(&b, "ellipsoid");
}

/// cubic spans of one spline with these control points on the knots 0, 1, 2, ... (uniform inside, open ends)
fn spline_sides(points: &[[f64; 2]]) -> (Outline, f64) {
    // two spans that run on with the same curvature: Bezier points from the condition of equal first and second derivative
    let (a, b, c, d) = (points[0], points[1], points[2], points[3]);
    let e = points[4];
    // the joint is the middle of the inner control points
    let m = [0, 1].map(|k| 0.25 * (b[k] + 2.0 * c[k] + d[k]));
    let l = [0, 1].map(|k| 0.5 * (b[k] + c[k]));
    let r = [0, 1].map(|k| 0.5 * (c[k] + d[k]));
    let (s, t) = (Span::cubic([a, b, l, m]), Span::cubic([m, r, d, e]));
    let o = chain(a, vec![Side::Curve(s), Side::Curve(t), Side::Line(a)]);
    (o, (s.area(a) + t.area(a)).abs())
}

#[test]
fn a_spline_is_one_wall() {
    let (o, area) = spline_sides(&[[10.0, 0.0], [25.0, 4.0], [32.0, 18.0], [16.0, 30.0], [10.0, 41.0]]);
    let b = prism(&o, &[], 7.0).unwrap();
    near(volume(&b), area * 7.0, 1e-12);
    assert_eq!(b.faces.len(), 4);
    let Some(Edge::Spline { curve, .. }) = b.edges.iter().find(|e| matches!(e, Edge::Spline { .. })) else { panic!("no spline edge") };
    assert_eq!((curve.degree, curve.points.len(), curve.mults.clone()), (3, 5, vec![4, 1, 4]));
    there_and_back(&b, "spline");
    let t = revolve_outline(&o).unwrap();
    assert_eq!(t.faces.len(), 2);
    there_and_back(&t, "spline_turned");
    // a bore through it from top to foot, a box cut off, a boss of an ellipse
    let mut d = b.clone();
    d.drill([16.0, 15.0, 10.0], [0.0, 0.0, -1.0], 2.0, 0.0, 20.0).unwrap();
    near(volume(&d), volume(&b) - PI * 4.0 * 7.0, 1e-9);
    let tool = prism(&Outline::Path(vec![[0.0, 20.0], [40.0, 20.0], [40.0, 50.0], [0.0, 50.0]]), &[], 20.0).unwrap().placed([0.0, 0.0, -5.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
    let c = combine_any(&b, &tool, Combine::Cut).unwrap().body;
    assert!(volume(&c) < volume(&b));
    there_and_back(&c, "spline_cut");
    let round = fillet(&b, &[EdgeId(1)], 0.5, 1e-6);
    println!("fillet along a rim of the spline wall: {:?}", round.map(|f| volume(&f.body)));
}

#[test]
fn a_hyperbola_and_mixed_sides() {
    // from (0, 0) over a hyperbola to (20, 10), an arc round (20, 15) to (20, 20), a line back
    let h = Span::conic([0.0, 0.0], [12.0, 0.0], [20.0, 10.0], 2.5);
    let o = chain([0.0, 0.0], vec![Side::Curve(h), Side::Arc { to: [20.0, 20.0], center: [20.0, 15.0], ccw: true }, Side::Line([0.0, 0.0])]);
    let b = prism(&o, &[], 5.0).unwrap();
    assert!(b.edges.iter().any(|e| matches!(e, Edge::Hyperbola { .. })));
    there_and_back(&b, "hyperbola");
    // cut in three spans it is the same body
    let (p, q) = h.split(0.3);
    let (q, r) = q.split(0.5);
    let o = chain([0.0, 0.0], vec![Side::Curve(p), Side::Curve(q), Side::Curve(r), Side::Arc { to: [20.0, 20.0], center: [20.0, 15.0], ccw: true }, Side::Line([0.0, 0.0])]);
    let c = prism(&o, &[], 5.0).unwrap();
    assert_eq!(c.faces.len(), b.faces.len());
    near(volume(&c), volume(&b), 1e-12);
}

#[test]
fn what_is_refused() {
    let p = |o: &Outline| prism(o, &[], 5.0).err();
    // the curve crosses the line under it
    let w = Side::Curve(Span::cubic([[0.0, 0.0], [10.0, 20.0], [20.0, -20.0], [30.0, 0.0]]));
    assert_eq!(p(&chain([0.0, 0.0], vec![w.clone(), Side::Line([0.0, 0.0])])), Some(Refusal::SelfCrossing));
    // a loop
    let l = Side::Curve(Span::cubic([[0.0, 0.0], [30.0, 20.0], [-10.0, 20.0], [20.0, 0.0]]));
    assert_eq!(p(&chain([0.0, 0.0], vec![l, Side::Line([20.0, -9.0]), Side::Line([0.0, 0.0])])), Some(Refusal::SelfCrossing));
    assert_eq!(p(&chain([0.0, 1.0], vec![w.clone(), Side::Line([0.0, 1.0])])), Some(Refusal::NotClosed));
    // over the axis, along the axis
    let c = |a, m, b| Side::Curve(Span::conic(a, m, b, 1.0));
    assert_eq!(revolve_outline(&chain([5.0, 0.0], vec![c([5.0, 0.0], [-9.0, 10.0], [5.0, 20.0]), Side::Line([5.0, 0.0])])).err(), Some(Refusal::NotPositive));
    assert_eq!(revolve_outline(&chain([0.0, 0.0], vec![c([0.0, 0.0], [0.005, 10.0], [8.0, 20.0]), Side::Line([0.0, 20.0]), Side::Line([0.0, 0.0])])).err(), Some(Refusal::Unsupported));
    // what does not know curves says so
    let e = chain([0.0, 0.0], vec![c([0.0, 0.0], [10.0, 9.0], [20.0, 0.0]), Side::Line([0.0, 0.0])]);
    assert_eq!(tapered(&e, 5.0, 3.0).err(), Some(Refusal::Unsupported));
    assert_eq!(twisted(&e, &[], 5.0, 30.0).err(), Some(Refusal::Unsupported));
    let mut b = prism(&Outline::Path(vec![[-50.0, -50.0], [50.0, -50.0], [50.0, 50.0], [-50.0, 50.0]]), &[], 5.0).unwrap();
    let f = b.face_at([0.0, 0.0, 5.0]).unwrap();
    assert_eq!(b.boss(f, &e, 5.0).err(), Some(Refusal::Unsupported));
}

#[test]
fn a_paraboloid_cuts() {
    let tool = revolve_outline(&paraboloid(3.0, 200.0)).unwrap();
    let block = prism(&Outline::Path(vec![[-40.0, -40.0], [40.0, -40.0], [40.0, 40.0], [-40.0, 40.0]]), &[], 30.0).unwrap();
    // the tip 10 mm under the top: a dish of pi r^2 h / 2 with r^2 = 12 h
    let t = tool.placed([3.0, 4.0, 20.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
    let c = combine_any(&block, &t, Combine::Cut).unwrap().body;
    near(volume(&c), 80.0 * 80.0 * 30.0 - PI * 120.0 * 10.0 / 2.0, 1e-9);
    there_and_back(&c, "dish");
    // and leaning
    let (s, k) = (0.5f64.sin(), 0.5f64.cos());
    let t = tool.placed([0.0, 0.0, 12.0], [k, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, k]).unwrap();
    let c = combine_any(&block, &t, Combine::Cut).unwrap().body;
    there_and_back(&c, "dish_leaning");
}

/// a wall over an arc whose centre lies beyond the axis (a lemon), cut so that a patch of it is left: its sense in STEP is that of the
/// standard (OpenCascade read the file of before with a negative volume); the files of before are still read as they were meant
#[test]
fn a_patch_of_a_lemon_has_the_sense_of_the_standard() {
    let arc = Side::Arc { to: [0.0, 4.0], center: [-3.0, 0.0], ccw: true };
    let lemon = revolve_outline(&Outline::Bent { start: [0.0, -4.0], sides: vec![arc, Side::Line([0.0, -4.0])] }).unwrap();
    let t = prism(&Outline::Path(vec![[-0.7, -9.0], [9.0, -9.0], [9.0, 9.0], [-0.7, 9.0]]), &[], 9.0).unwrap().placed([0.0, 0.0, -1.0], [0.96, 0.28, 0.0], [-0.28, 0.96, 0.0], [0.0, 0.0, 1.0]).unwrap();
    let c = combine_any(&lemon, &t, Combine::Cut).unwrap().body;
    let r = there_and_back(&c, "lemon_patch");
    assert!(matches!(r.faces.iter().find(|f| matches!(f.surface, Surface::Torus { .. })), Some(f) if f.outward));
    let text = write_step(&[c.clone()], "old", 2e-6);
    let line = text.lines().position(|l| l.contains("DEGENERATE_TOROIDAL_SURFACE") && l.contains(".F.")).unwrap();
    let id = text.lines().nth(line).unwrap().split('=').next().unwrap().to_string();
    let old: Vec<String> = text.lines().map(|l| if l.contains("ADVANCED_FACE") && l.contains(&format!("),{id},.F.")) { l.replace(",.F.)", ",.T.)") } else { l.replace("'CADaster'", "'cadaster-kernel'") }).collect();
    let o = &read_step(old.join("\n").as_bytes()).unwrap().solids[0].body;
    near(volume(o), volume(&c), 1e-9);
}

/// the edges of a lid as spans: they close, enclose the area of the lid, and pull to the same body again
#[test]
fn edges_as_spans() {
    let e = Span::ellipse([0.0, 0.0], [9.0, 2.0], [-1.0, 5.0], 0.3, 2.9);
    let (o, _) = spline_sides(&[[10.0, 0.0], [25.0, 4.0], [32.0, 18.0], [16.0, 30.0], [10.0, 41.0]]);
    let h = Span::conic([0.0, 0.0], [12.0, 0.0], [20.0, 10.0], 2.5);
    let p = Span::conic([0.0, 0.0], [12.0, 0.0], [20.0, 10.0], 1.0);
    let mut sides: Vec<Side> = e.iter().map(|s| Side::Curve(*s)).collect();
    sides.push(Side::Line(e[0].start()));
    let bow = |s: Span| chain([0.0, 0.0], vec![Side::Curve(s), Side::Arc { to: [20.0, 20.0], center: [20.0, 15.0], ccw: true }, Side::Line([0.0, 0.0])]);
    for o in [chain(e[0].start(), sides), o, bow(h), bow(p)] {
        let b = prism(&o, &[], 5.0).unwrap();
        for (f, turn) in [(0usize, 1.0), (1, -1.0)] {
            let v: Vec<Span> = b.faces[f].outer.iter().flat_map(|(e, r)| b.edge_spans(*e, *r, &|p| [p[0], turn * p[1]]).unwrap()).collect();

            assert!(v.iter().zip(v.iter().cycle().skip(1)).all(|(a, b)| (a.end()[0] - b.start()[0]).hypot(a.end()[1] - b.start()[1]) < 1e-12));
            let area: f64 = v.iter().map(|s| s.area([0.0; 2])).sum();
            near(area * 5.0, volume(&b), 1e-11);

        }
    }
}

/// the rim of an ellipse goes round as one chain: what the ball takes away is its corner area times the length of the rim, less what
/// the bend of the rim takes (Pappus: the whole bend is one turn)
#[test]
fn a_fillet_and_a_chamfer_round_an_ellipse() {
    for (a, c, r) in [(20.0f64, 8.0f64, 0.05f64), (20.0, 8.0, 1.0), (20.0, 14.0, 2.0), (9.0, 5.0, 0.7)] {
        let v = Span::ellipse([0.0, 0.0], [a, 0.0], [0.0, c], 0.0, 2.0 * PI);
        let b = prism(&chain(v[0].start(), v.into_iter().map(Side::Curve).collect()), &[], 5.0).unwrap();
        let n = 20000;
        let rim: f64 = (0..n).map(|k| { let t = (k as f64 + 0.5) / n as f64 * 2.0 * PI; (a * t.sin()).hypot(c * t.cos()) * 2.0 * PI / n as f64 }).sum();
        let f = fillet(&b, &[EdgeId(2)], r, 1e-6).unwrap().body;
        near(volume(&b) - volume(&f), (1.0 - PI / 4.0) * r * r * rim - 2.0 * PI * r.powi(3) * (5.0 / 6.0 - PI / 4.0), 1e-5);
        let s = chamfer(&b, &[EdgeId(2)], r).unwrap().body;
        near(volume(&b) - volume(&s), r * r / 2.0 * rim - 2.0 * PI * r.powi(3) / 6.0, 1e-5);
        there_and_back(&f, &format!("ellipse_fillet_{a}_{r}"));
    }
}

/// a plane cuts a paraboloid and an ellipsoid in conics that are held as such: every way the plane can lie, also right beside the tip,
/// where the angle of the surface turns round within a hair
#[test]
fn planes_cut_turned_conics_in_conics() {
    let block = |w: f64| prism(&Outline::Path(vec![[-w, -w], [w, -w], [w, w], [-w, w]]), &[], 30.0).unwrap();
    let lay = |t: &Body, at: [f64; 3], lean: f64, round: f64| {
        let ((s, k), (sr, kr)) = (lean.sin_cos(), round.sin_cos());
        t.placed(at, [k * kr, k * sr, -s], [-sr, kr, 0.0], [s * kr, s * sr, k]).unwrap()
    };
    let conics = |b: &Body| b.edges.iter().filter(|e| matches!(e, Edge::Ellipse { .. } | Edge::EllipseArc { .. } | Edge::Circle { .. } | Edge::Arc { .. } | Edge::Parabola { .. })).count();
    let bowl = revolve_outline(&paraboloid(3.0, 200.0)).unwrap();
    let v = Span::ellipse([0.0, 0.0], [9.0, 0.0], [0.0, 5.0], -PI / 2.0, PI / 2.0);
    let mut sides: Vec<Side> = v.iter().map(|s| Side::Curve(*s)).collect();
    sides.push(Side::Line(v[0].start()));
    let egg = revolve_outline(&chain(v[0].start(), sides)).unwrap();
    // the tip just under, in and over the lower face
    for k in 0..40 {
        let dz = -0.06 + 0.0031 * k as f64;
        for w in [25.0, 40.0] {
            let c = combine_any(&block(w), &lay(&bowl, [16.8, -16.8, dz], 0.83, -0.78), Combine::Cut).unwrap_or_else(|e| panic!("{dz} {w}: {}", e.text)).body;
            let flat = c.faces.iter().filter(|f| matches!(f.surface, Surface::Plane { .. })).flat_map(|f| f.inner.iter().chain([&f.outer])).flatten();
            assert!(flat.map(|e| &c.edges[e.0 .0 as usize]).all(|e| !matches!(e, Edge::Spline { .. })), "{dz} {w}: a plane cut that is a spline");
        }
    }
    // an ellipsoid half in the top: straight and leaning (lying its tips are in the plane: refused)
    for lean in [0.0, 0.4, 1.2] {
        let c = combine_any(&block(20.0), &lay(&egg, [1.0, 2.0, 30.0], lean, 0.3), Combine::Cut).unwrap().body;
        near(volume(&c), 1600.0 * 30.0 - 2.0 / 3.0 * PI * 81.0 * 5.0, 1e-9);
        assert!(conics(&c) >= 1);
        there_and_back(&c, &format!("egg_{lean:.1}"));
    }
    // the side of a block 1 mm beside the axis of the paraboloid: a parabola in the side
    let c = combine_any(&block(40.0), &lay(&bowl, [39.0, 0.0, 18.0], 0.0, 0.0), Combine::Cut).unwrap().body;
    // what is left of the round body: slices at the height h, a circle of r^2 = 12 h cut off at x = 1
    let n = 200000;
    let slice = |h: f64| { let r = (12.0 * h).sqrt(); if r <= 1.0 { PI * r * r } else { PI * r * r - (r * r * (1.0 / r).acos() - (r * r - 1.0).sqrt()) } };
    let dish: f64 = (0..n).map(|k| slice((k as f64 + 0.5) * 12.0 / n as f64) * 12.0 / n as f64).sum();
    near(volume(&c), 6400.0 * 30.0 - dish, 1e-9);
    assert!(c.edges.iter().any(|e| matches!(e, Edge::Parabola { focal, .. } if (focal - 3.0).abs() < 1e-9)));
    there_and_back(&c, "half_dish");
}
