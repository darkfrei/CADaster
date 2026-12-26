// nets of other programs (STL): read, cut by a plane, compared; the smallest distance of two things against formulas
use cadaster_kernel::*;

fn stl(m: &Mesh) -> Vec<u8> {
    let mut b = vec![0u8; 80];
    b.extend((m.triangles.len() as u32).to_le_bytes());
    for t in &m.triangles {
        b.extend([0u8; 12]);
        t.iter().flat_map(|k| m.points[*k as usize]).for_each(|v| b.extend((v as f32).to_le_bytes()));
        b.extend([0u8; 2]);
    }
    b
}
fn cube(x: f64, y: f64, z: f64) -> Body {
    prism(&Outline::Path(vec![[0.0, 0.0], [x, 0.0], [x, y], [0.0, y]]), &[], z).unwrap()
}
fn disc(r: f64, h: f64) -> Body {
    prism(&Outline::Circle { center: [0.0, 0.0], radius: r }, &[], h).unwrap()
}
fn at(b: &Body, s: Vec3) -> Body {
    b.placed(s, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap()
}
fn turned(b: &Body, s: Vec3, deg: f64) -> Body {
    let (n, c) = deg.to_radians().sin_cos();
    b.placed(s, [c, 0.0, n], [0.0, 1.0, 0.0], [-n, 0.0, c]).unwrap()
}
fn area(l: &NetLine) -> f64 {
    let n = l.points.len();
    (0..n).map(|i| (l.points[i], l.points[(i + 1) % n])).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>() / 2.0
}
const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

#[test]
fn an_stl_file_is_read_binary_and_as_text() {
    let b = cube(10.0, 6.0, 4.0);
    let n = read_stl(&stl(&b.mesh(0.01))).unwrap();
    assert_eq!((n.points.len(), n.triangles.len(), n.open_sides(), n.empty), (8, 12, 0, 0));
    assert!((n.volume() - 240.0).abs() < 1e-9 && (n.area() - 248.0).abs() < 1e-9);
    assert_eq!(n.bounds().unwrap(), [[0.0; 3], [10.0, 6.0, 4.0]]);
    let mut t = String::from("solid box\n");
    for k in 0..n.triangles.len() {
        t += "facet normal 0 0 0\n outer loop\n";
        n.corners(k).iter().for_each(|p| t += &format!("  vertex {} {} {:e}\n", p[0], p[1], p[2]));
        t += " endloop\nendfacet\n";
    }
    let m = read_stl((t.clone() + "endsolid\n").as_bytes()).unwrap();
    assert_eq!(m, n);
    // what is wrong is said
    assert!(read_stl(b"solid x\nendsolid").unwrap_err().contains("no triangle"));
    assert!(read_stl(&stl(&b.mesh(0.01))[..400]).unwrap_err().contains("ends after"));
    assert!(read_stl(b"hm").unwrap_err().contains("too short"));
    let bad = t.replacen("vertex 10", "vertex nan", 1);
    assert!(read_stl(bad.as_bytes()).unwrap_err().contains("three numbers"));
}

#[test]
fn a_plane_cuts_a_net_in_closed_lines() {
    let b = cube(10.0, 6.0, 4.0);
    let n = read_stl(&stl(&b.mesh(0.01))).unwrap();
    // in the middle, at the floor (the points count as above: nothing just below it), and there with the other rule
    let l = n.section([0.0, 0.0, 1.5], X, Y, false);
    assert!(l.len() == 1 && l[0].closed && (area(&l[0]) - 60.0).abs() < 1e-9, "{l:?}");
    assert!(n.section([0.0; 3], X, Y, false).is_empty());
    assert!((area(&n.section([0.0; 3], X, Y, true)[0]) - 60.0).abs() < 1e-9);
    assert!((area(&n.section([0.0, 0.0, 4.0], X, Y, false)[0]) - 60.0).abs() < 1e-9);
    // seen from the other side it runs counter-clockwise too
    assert!((area(&n.section([0.0, 0.0, 1.5], Y, X, false)[0]) - 60.0).abs() < 1e-9);
    // a slanted plane through corners: the middle plane from edge to edge
    let s = 116f64.sqrt();
    let l = n.section([0.0; 3], [10.0 / s, 0.0, 4.0 / s], Y, false);
    assert!(l.len() == 1 && (area(&l[0]) - 6.0 * s).abs() < 1e-6, "{l:?}");
    // a pipe: outside counter-clockwise, the hole clockwise
    let p = prism(&Outline::Circle { center: [3.0, 0.0], radius: 10.0 }, &[Outline::Circle { center: [3.0, 0.0], radius: 6.0 }], 5.0).unwrap();
    let mut a: Vec<f64> = read_stl(&stl(&p.mesh(0.001))).unwrap().section([0.0, 0.0, 2.0], X, Y, false).iter().map(area).collect();
    a.sort_by(f64::total_cmp);
    assert!(a.len() == 2 && (a[0] / 36.0 + std::f64::consts::PI).abs() < 1e-2 && (a[1] / 100.0 - std::f64::consts::PI).abs() < 1e-2, "{a:?}");
    // an open net has open lines
    let mut o = n.clone();
    o.triangles.retain(|t| !t.iter().all(|k| o.points[*k as usize][0] == 0.0));
    assert!(o.open_sides() > 0);
    let l = o.section([0.0, 0.0, 1.5], X, Y, false);
    assert!(l.len() == 1 && !l[0].closed && l[0].points.first().unwrap()[0] == 0.0 && l[0].points.last().unwrap()[0] == 0.0);
}

#[test]
fn nets_are_compared() {
    let a = read_stl(&stl(&cube(10.0, 6.0, 4.0).mesh(0.01))).unwrap();
    let (a, b) = (NetTree::new(a.clone()), NetTree::new(a.placed([0.25, 0.0, 0.0], [X, Y, Z])));
    let o = a.off(&b, 5000, 0.2).unwrap();
    assert!((o.most.0 - 0.25).abs() < 1e-9 && (o.outside.unwrap().0 - 0.25).abs() < 1e-9 && (o.inside.unwrap().0 - 0.25).abs() < 1e-9);
    // the two ends lie 0.25 off, the sides run on but for the strip at one end
    // (the end that lies inside is nearer to the sides along its border)
    let h = 0.25f64;
    let want = (2.0 * 24.0 * h + 20.0 * h * h / 2.0 - (10.0 * h * h - 8.0 * h * h * h / 6.0)) / 248.0;
    assert!((o.mean - want).abs() < 2e-3 * want.max(0.1), "{} {want}", o.mean);
    // (of the end that lies inside what is 0.2 from its border, and 0.05 of the sides)
    assert!((o.over - (24.0 + 5.6 * 3.6 + 1.0) / 248.0).abs() < 1e-3, "{}", o.over);
    // a point in every place: outside or inside, by corners and sides too
    for i in 0..2000 {
        let f = |k: f64| (f64::from(i) * k).fract();
        let p = [f(0.618) * 14.0 - 2.0, f(0.7548) * 10.0 - 2.0, f(0.5698) * 8.0 - 2.0];
        let n = a.nearest(p).unwrap();
        let q = [p[0].clamp(0.0, 10.0), p[1].clamp(0.0, 6.0), p[2].clamp(0.0, 4.0)];
        let out = p != q;
        let d = if out { ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt() } else { p[0].min(10.0 - p[0]).min(p[1]).min(6.0 - p[1]).min(p[2]).min(4.0 - p[2]) };
        // (a point on the wall itself is neither)
        assert!((n.far - d).abs() < 1e-9 && (d == 0.0 || a.outside(p, &n) == out), "{p:?} {n:?} {d}");
    }
}

fn near(a: Thing, b: Thing, want: f64, tol: f64) -> Apart {
    let [x, y] = [apart(a, b).unwrap(), apart(b, a).unwrap()];
    assert!((x.far - want).abs() < tol && (y.far - want).abs() < tol && x.within == 0.0, "{x:?} {y:?} want {want}");
    let l = (0..3).map(|k| (x.at[0][k] - x.at[1][k]).powi(2)).sum::<f64>().sqrt();
    assert!((l - x.far).abs() < 1e-9);
    x
}

#[test]
fn the_smallest_distance_is_what_the_formula_says() {
    let c = cube(10.0, 6.0, 4.0);
    // a point over a face, beside an edge, beside a corner, inside
    near(Thing::Point([5.0, 3.0, 9.0]), Thing::Body(&c), 5.0, 1e-12);
    near(Thing::Point([13.0, 3.0, 8.0]), Thing::Body(&c), 5.0, 1e-12);
    near(Thing::Point([13.0, 8.0, 10.0]), Thing::Body(&c), 7.0, 1e-12);
    near(Thing::Point([5.0, 3.0, 1.0]), Thing::Body(&c), 1.0, 1e-12);
    // a cylinder: a point beside it, one over its rim, a plate that is turned below it
    let d = disc(5.0, 8.0);
    near(Thing::Point([9.0, 12.0, 3.0]), Thing::Body(&d), 10.0, 1e-10);
    near(Thing::Point([9.0, 12.0, 32.0]), Thing::Body(&d), 26.0, 1e-10);
    let r = 0.25;
    for gap in [3.0, 0.1, 1e-3] {
        let e = at(&disc(r, 8.0), [5.0 + r + gap, 0.0, 0.0]);
        near(Thing::Body(&d), Thing::Body(&e), gap, 1e-9);
    }
    // two cylinders square to each other, close together: one place only
    let q = disc(5.0, 40.0).placed([0.0, 20.0, 40.0], X, [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]).unwrap();
    let l = disc(4.0, 60.0).placed([-30.0, 0.0, 30.0], [0.0, 0.0, -1.0], Y, X).unwrap();
    near(Thing::Body(&q), Thing::Body(&l), 1.0, 1e-9);
    // a ball over a slanted plate: from its middle along the normal
    let ball = revolve_outline(&Outline::Bent { start: [0.0, -3.0], sides: vec![Side::Arc { to: [0.0, 3.0], center: [0.0, 0.0], ccw: true }, Side::Line([0.0, -3.0])] }).unwrap();
    let plate = turned(&cube(60.0, 60.0, 2.0), [-30.0, -30.0, 0.0], 20.0);
    let (n, co) = 20f64.to_radians().sin_cos();
    // (the normal of the plate is (-n, 0, co); its top goes through (-30, -30, 0) and 2 of it)
    let h = 30.0 * -n + 30.0 * co - 2.0;
    near(Thing::Body(&at(&ball, [0.0, 0.0, 30.0])), Thing::Body(&plate), h - 3.0, 1e-9);
    // edges: two that pass each other, an edge and a face
    let f = at(&cube(4.0, 4.0, 4.0), [20.0, 1.0, 9.0]);
    near(Thing::Body(&c), Thing::Body(&f), (100.0f64 + 25.0).sqrt(), 1e-12);
    // touching, and through each other
    assert_eq!(apart(Thing::Body(&c), Thing::Body(&at(&c, [10.0, 0.0, 0.0]))).unwrap().far, 0.0);
    assert_eq!(apart(Thing::Body(&c), Thing::Body(&at(&c, [5.0, 1.0, 1.0]))).unwrap().far, 0.0);
    let e = apart(Thing::Body(&d), Thing::Body(&at(&d, [9.0, 0.0, 1.0]))).unwrap();
    assert!(e.far < 1e-9, "{e:?}");
    // single faces: the top of one and the bottom of the other, though their sides are nearer
    let top = |b: &Body, z: f64| FaceId(b.faces.iter().position(|f| matches!(&f.surface, Surface::Plane { origin, normal } if normal[2].abs() > 0.5 && (origin[2] - z).abs() < 1e-9)).unwrap() as u32);
    let g = at(&c, [11.0, 0.0, 0.0]);
    near(Thing::Face(&c, top(&c, 4.0)), Thing::Face(&g, top(&g, 0.0)), 17f64.sqrt(), 1e-12);
    // a circle and a point on its axis: every place of it is as near
    let rim = (0..d.edges.len()).find(|i| matches!(d.edges[*i], Edge::Circle { center, .. } if center[2] == 8.0)).unwrap();
    near(Thing::Point([0.0, 0.0, 20.0]), Thing::Edge(&d, EdgeId(rim as u32)), 13.0, 1e-9);
}

#[test]
fn free_surfaces_are_measured_too() {
    // an elliptic column: beside its flat side and beside its end
    let e = Outline::Bent { start: [20.0, 0.0], sides: Span::ellipse([0.0, 0.0], [20.0, 0.0], [0.0, 8.0], 0.0, std::f64::consts::TAU).into_iter().map(Side::Curve).collect() };
    let b = prism(&e, &[], 30.0).unwrap();
    near(Thing::Point([0.0, 13.0, 10.0]), Thing::Body(&b), 5.0, 1e-9);
    near(Thing::Point([27.0, 0.0, 10.0]), Thing::Body(&b), 7.0, 1e-9);
    // on the normal of a point of the ellipse
    let (s, c) = 0.7f64.sin_cos();
    let (p, n) = ([20.0 * c, 8.0 * s], [8.0 * c, 20.0 * s]);
    let l = n[0].hypot(n[1]);
    near(Thing::Point([p[0] + 4.0 * n[0] / l, p[1] + 4.0 * n[1] / l, 10.0]), Thing::Body(&b), 4.0, 1e-9);
    let r = at(&disc(1.0, 10.0), [p[0] + 1.5 * n[0] / l, p[1] + 1.5 * n[1] / l, 5.0]);
    near(Thing::Body(&r), Thing::Body(&b), 0.5, 1e-9);
}

#[test]
fn the_box_of_a_body_is_exact() {
    let is = |b: &Body, lo: Vec3, hi: Vec3| {
        let (e, within) = extent(b).unwrap();
        assert!(within == 0.0 && (0..3).all(|k| (e[0][k] - lo[k]).abs() < 1e-9 && (e[1][k] - hi[k]).abs() < 1e-9), "{e:?} {within} {lo:?} {hi:?}");
    };
    is(&at(&cube(10.0, 6.0, 4.0), [1.0, 2.0, 3.0]), [1.0, 2.0, 3.0], [11.0, 8.0, 7.0]);
    is(&disc(7.0, 3.0), [-7.0, -7.0, 0.0], [7.0, 7.0, 3.0]);
    // a cylinder that leans 30 degrees about Y: its rims reach r cos up and l sin along
    let (n, c) = 30f64.to_radians().sin_cos();
    is(&turned(&disc(7.0, 30.0), [0.0; 3], 30.0), [-7.0 * c - 30.0 * n, -7.0, -7.0 * n], [7.0 * c, 7.0, 30.0 * c + 7.0 * n]);
    let ball = revolve_outline(&Outline::Bent { start: [0.0, -3.0], sides: vec![Side::Arc { to: [0.0, 3.0], center: [0.0, 0.0], ccw: true }, Side::Line([0.0, -3.0])] }).unwrap();
    is(&turned(&ball, [5.0, 0.0, 0.0], 17.0), [2.0, -3.0, -3.0], [8.0, 3.0, 3.0]);
}

#[test]
fn a_net_is_measured_to() {
    let n = NetTree::new(read_stl(&stl(&cube(10.0, 6.0, 4.0).mesh(0.01))).unwrap());
    near(Thing::Point([13.0, 8.0, 10.0]), Thing::Net(&n), 7.0, 1e-12);
    // a cylinder beside its wall: the true one, not its triangles
    near(Thing::Body(&at(&disc(3.0, 8.0), [15.0, 2.0, 0.0])), Thing::Net(&n), 2.0, 1e-9);
}
