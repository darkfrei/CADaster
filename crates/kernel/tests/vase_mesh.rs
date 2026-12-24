// the regular net of a vase (src/vase_mesh.rs): closed, on the true surface, within the chord, of even triangles
// (the names, sizes and laws of the 36 vases are those of the owner's set)
use cadaster_kernel::*;

#[derive(Clone, Copy)]
enum Kind {
    Lobes(usize, f64),
    Star(usize, f64, f64),
    Polygon(usize, f64),
    Round,
}
use Kind::*;

type Row = (&'static str, Kind, f64, &'static [[f64; 2]], &'static [[f64; 2]]);

const VASES: [Row; 36] = [
    ("01-lobes3-belly-straight", Lobes(3, 7.0), 28.0, &[[0.0, 28.0], [55.0, 46.0], [115.0, 26.0], [160.0, 34.0]], &[]),
    ("02-lobes3-cone-tm240", Lobes(3, 6.5), 26.0, &[[0.0, 26.0], [140.0, 46.0]], &[[0.0, 0.0], [140.0, -240.0]]),
    ("03-lobes3-trumpet-tm90", Lobes(3, 7.5), 30.0, &[[0.0, 30.0], [100.0, 24.0], [150.0, 34.0], [170.0, 48.0]], &[[0.0, 0.0], [170.0, -90.0]]),
    ("04-lobes4-tulip-t120", Lobes(4, 4.4), 22.0, &[[0.0, 22.0], [50.0, 40.0], [110.0, 34.0], [150.0, 46.0]], &[[0.0, 0.0], [150.0, 120.0]]),
    ("05-lobes4-bottle-straight", Lobes(4, 7.2), 36.0, &[[0.0, 36.0], [90.0, 38.0], [140.0, 18.0], [180.0, 20.0]], &[]),
    ("06-lobes5-cone-wave", Lobes(5, 5.2), 26.0, &[[0.0, 26.0], [140.0, 46.0]], &[[0.0, 0.0], [70.0, 50.0], [140.0, 0.0]]),
    ("07-lobes5-trumpet-t120", Lobes(5, 6.0), 30.0, &[[0.0, 30.0], [100.0, 24.0], [150.0, 34.0], [170.0, 48.0]], &[[0.0, 0.0], [170.0, 120.0]]),
    ("08-lobes5-hourglass-straight", Lobes(5, 8.0), 40.0, &[[0.0, 40.0], [80.0, 24.0], [160.0, 42.0]], &[]),
    ("09-lobes8-hourglass-t60", Lobes(8, 6.0), 40.0, &[[0.0, 40.0], [80.0, 24.0], [160.0, 42.0]], &[[0.0, 0.0], [160.0, 60.0]]),
    ("10-star5-hourglass-tm90", Star(5, 28.0, 2.0), 40.0, &[[0.0, 40.0], [80.0, 24.0], [160.0, 42.0]], &[[0.0, 0.0], [160.0, -90.0]]),
    ("11-star5-tulip-t180", Star(5, 15.4, 2.0), 22.0, &[[0.0, 22.0], [50.0, 40.0], [110.0, 34.0], [150.0, 46.0]], &[[0.0, 0.0], [150.0, 180.0]]),
    ("12-star6-belly-tm90", Star(6, 22.4, 1.5), 28.0, &[[0.0, 28.0], [55.0, 46.0], [115.0, 26.0], [160.0, 34.0]], &[[0.0, 0.0], [160.0, -90.0]]),
    ("13-star6-cone-zigzag", Star(6, 20.8, 1.5), 26.0, &[[0.0, 26.0], [140.0, 46.0]], &[[0.0, 0.0], [47.0, 40.0], [93.0, -40.0], [140.0, 0.0]]),
    ("14-star8-barrel-straight", Star(8, 27.2, 0.0), 32.0, &[[0.0, 32.0], [75.0, 46.0], [150.0, 32.0]], &[]),
    ("15-star8-bottle-tm90", Star(8, 30.6, 0.0), 36.0, &[[0.0, 36.0], [90.0, 38.0], [140.0, 18.0], [180.0, 20.0]], &[[0.0, 0.0], [180.0, -90.0]]),
    ("16-star12-belly-t120", Star(12, 25.2, 0.0), 28.0, &[[0.0, 28.0], [55.0, 46.0], [115.0, 26.0], [160.0, 34.0]], &[[0.0, 0.0], [160.0, 120.0]]),
    ("17-star12-cone-straight", Star(12, 23.4, 0.0), 26.0, &[[0.0, 26.0], [140.0, 46.0]], &[]),
    ("18-star16-tulip-wave", Star(16, 20.2, 0.0), 22.0, &[[0.0, 22.0], [50.0, 40.0], [110.0, 34.0], [150.0, 46.0]], &[[0.0, 0.0], [75.0, 50.0], [150.0, 0.0]]),
    ("19-star16-bottle-t120", Star(16, 33.1, 0.0), 36.0, &[[0.0, 36.0], [90.0, 38.0], [140.0, 18.0], [180.0, 20.0]], &[[0.0, 0.0], [180.0, 120.0]]),
    ("20-star16-amphora-straight", Star(16, 16.6, 0.0), 18.0, &[[0.0, 18.0], [60.0, 48.0], [130.0, 22.0], [180.0, 30.0]], &[]),
    ("21-tri-cone-t60", Polygon(3, 8.0), 26.0, &[[0.0, 26.0], [140.0, 46.0]], &[[0.0, 0.0], [140.0, 60.0]]),
    ("22-tri-trumpet-wave", Polygon(3, 8.0), 30.0, &[[0.0, 30.0], [100.0, 24.0], [150.0, 34.0], [170.0, 48.0]], &[[0.0, 0.0], [85.0, 50.0], [170.0, 0.0]]),
    ("23-tri-hourglass-t120", Polygon(3, 8.0), 40.0, &[[0.0, 40.0], [80.0, 24.0], [160.0, 42.0]], &[[0.0, 0.0], [160.0, 120.0]]),
    ("24-square-bottle-t180", Polygon(4, 6.0), 36.0, &[[0.0, 36.0], [90.0, 38.0], [140.0, 18.0], [180.0, 20.0]], &[[0.0, 0.0], [180.0, 180.0]]),
    ("25-square-amphora-t60", Polygon(4, 6.0), 18.0, &[[0.0, 18.0], [60.0, 48.0], [130.0, 22.0], [180.0, 30.0]], &[[0.0, 0.0], [180.0, 60.0]]),
    ("26-square-bulb-wave", Polygon(4, 6.0), 24.0, &[[0.0, 24.0], [40.0, 50.0], [100.0, 30.0], [130.0, 26.0]], &[[0.0, 0.0], [65.0, 50.0], [130.0, 0.0]]),
    ("27-penta-hourglass-t180", Polygon(5, 4.0), 40.0, &[[0.0, 40.0], [80.0, 24.0], [160.0, 42.0]], &[[0.0, 0.0], [160.0, 180.0]]),
    ("28-penta-barrel-t60", Polygon(5, 4.0), 32.0, &[[0.0, 32.0], [75.0, 46.0], [150.0, 32.0]], &[[0.0, 0.0], [150.0, 60.0]]),
    ("29-hexa-amphora-tm90", Polygon(6, 0.0), 18.0, &[[0.0, 18.0], [60.0, 48.0], [130.0, 22.0], [180.0, 30.0]], &[[0.0, 0.0], [180.0, -90.0]]),
    ("30-hexa-belly-t180", Polygon(6, 0.0), 28.0, &[[0.0, 28.0], [55.0, 46.0], [115.0, 26.0], [160.0, 34.0]], &[[0.0, 0.0], [160.0, 180.0]]),
    ("31-octa-hourglass-tm240", Polygon(8, 0.0), 40.0, &[[0.0, 40.0], [80.0, 24.0], [160.0, 42.0]], &[[0.0, 0.0], [160.0, -240.0]]),
    ("32-octa-barrel-tm90", Polygon(8, 0.0), 32.0, &[[0.0, 32.0], [75.0, 46.0], [150.0, 32.0]], &[[0.0, 0.0], [150.0, -90.0]]),
    ("33-octa-tulip-zigzag", Polygon(8, 0.0), 22.0, &[[0.0, 22.0], [50.0, 40.0], [110.0, 34.0], [150.0, 46.0]], &[[0.0, 0.0], [50.0, 40.0], [100.0, -40.0], [150.0, 0.0]]),
    ("34-round-bulb-t60", Round, 24.0, &[[0.0, 24.0], [40.0, 50.0], [100.0, 30.0], [130.0, 26.0]], &[[0.0, 0.0], [130.0, 60.0]]),
    ("35-round-belly-tm240", Round, 28.0, &[[0.0, 28.0], [55.0, 46.0], [115.0, 26.0], [160.0, 34.0]], &[[0.0, 0.0], [160.0, -240.0]]),
    ("36-round-cone-tm90", Round, 26.0, &[[0.0, 26.0], [140.0, 46.0]], &[[0.0, 0.0], [140.0, -90.0]]),
];

fn section(kind: Kind, r: f64) -> Outline {
    match kind {
        Lobes(n, depth) => lobes(n, r, depth).unwrap(),
        Star(n, inner, round) => {
            let o = star(n, r, inner, round).unwrap();
            scaled(&o, r / reach(&o))
        }
        Polygon(n, round) => {
            let at = |i: usize| (std::f64::consts::TAU * i as f64 / n as f64).sin_cos();
            let o = rounded(&(0..n).map(|i| [r * at(i).1, r * at(i).0]).collect::<Vec<_>>(), round).unwrap();
            scaled(&o, r / reach(&o))
        }
        Round => Outline::Circle { center: [0.0; 2], radius: r },
    }
}

fn numbers(row: &Row, wall: Option<VaseWall>) -> (Outline, Vase) {
    let height = row.3[row.3.len() - 1][0];
    (section(row.1, row.2), Vase { height, radius: row.3.to_vec(), twist: row.4.to_vec(), between: Between::Smooth, wall, tolerance: GENERAL_TOLERANCE })
}

// everything that must hold for a net; its shape on the walls and altogether
fn good(name: &str, o: &Outline, v: &Vase, net: &VaseNet, chord: f64, exact: f64) -> (Shape, Shape) {
    let m = &net.mesh;
    let all = shape_of(&m.points, &m.triangles, &|_| true);
    let walls = shape_of(&m.points, &m.triangles, &|t| m.face_of[t] < 2);
    println!("{name:32} {:7} tri {:4} x {:3}  edge {:.2}  wall: aspect {:.2} {:.2} {:.2} edges {:.2}..{:.2} at a point {}  all: {:.2} {:.2} {:.2} {:.2}..{:.2} at a point {}  off {:.4}  volume {:+.1e}",
        all.triangles, net.columns, net.rings, net.edge, walls.aspect_median, walls.aspect_p99, walls.aspect_max, walls.edge_min, walls.edge_max, walls.most_at_a_point,
        all.aspect_median, all.aspect_p99, all.aspect_max, all.edge_min, all.edge_max, all.most_at_a_point, net.off, all.volume / exact - 1.0);
    assert!(all.closed, "{name}: open");
    assert!(all.area_min > 1e-9, "{name}: a triangle without area");
    assert!(net.off <= chord, "{name}: {} off", net.off);
    for inner in [false, true] {
        let on: Vec<[f64; 3]> = m.triangles.iter().zip(&m.face_of).filter(|x| *x.1 == inner as u32).flat_map(|x| x.0.map(|k| m.points[k as usize])).collect();
        let worst = vase_surface_distance(o, v, inner, &on).unwrap().into_iter().fold(0.0, f64::max);
        // (the border of a cut is as exact as the kernel cuts: its splines hold the wall within 1e-6)
        assert!(worst < if net.openings > 0 { 2e-6 } else { 1e-9 }, "{name}: a corner {worst} off");
    }
    (all, walls)
}

#[test]
fn all_36_vases_have_an_even_net() {
    for row in &VASES {
        let (o, v) = numbers(row, None);
        let net = vase_mesh(&o, &v, 0.3, 0.0).unwrap_or_else(|e| panic!("{}: {e}", row.0));
        let exact = vase(&o, &v).unwrap().volume;
        let (all, walls) = good(row.0, &o, &v, &net, 0.3, exact);
        assert!((all.volume / exact - 1.0).abs() < 1e-3, "{}: volume {} of {exact}", row.0, all.volume);
        assert!(walls.aspect_p99 < 3.0 && walls.aspect_max < 6.0, "{}: {walls:?}", row.0);
        assert!(all.aspect_p99 < 3.0 && all.aspect_max < 6.0, "{}: {all:?}", row.0);
        assert!(all.edge_max < 3.0 * net.edge && all.most_at_a_point <= 9, "{}: {all:?}", row.0);
    }
}

/// the triangles of the faces, as they were written before: how far they are off the true wall
#[test]
#[ignore = "a table for a person"]
fn the_faces_before() {
    for row in &VASES {
        let (o, v) = numbers(row, None);
        let m = vase(&o, &v).unwrap().body.mesh_checked_rel(0.3, MESH_REL);
        let Ok(m) = m else { println!("{:32} (screw walls)", row.0); continue };
        let mut off = [0.0f64; 2];
        for t in &m.triangles {
            let p = t.map(|k| m.points[k as usize]);
            if p.iter().all(|q| q[2] < 1e-9) || p.iter().all(|q| q[2] > v.height - 1e-9) {
                continue;
            }
            let mid = |a: [f64; 3], b: [f64; 3]| std::array::from_fn(|i| 0.5 * (a[i] + b[i]));
            let middles = [std::array::from_fn(|i| (p[0][i] + p[1][i] + p[2][i]) / 3.0), mid(p[0], p[1]), mid(p[1], p[2]), mid(p[2], p[0])];
            for (o2, q) in off.iter_mut().zip([&p[..], &middles[..]]) {
                *o2 = vase_surface_distance(&o, &v, false, q).unwrap().into_iter().fold(*o2, f64::max);
            }
        }
        println!("{:32} corners {:.6} middles {:.4}", row.0, off[0], off[1]);
    }
}

fn row(name: &str) -> &'static Row {
    VASES.iter().find(|r| r.0.starts_with(name)).unwrap()
}

#[test]
fn a_fine_chord_a_wall_and_straight_laws() {
    // the chord of the settings: the widest spacing follows it
    for name in ["02", "10", "16", "36"] {
        let (o, v) = numbers(row(name), None);
        let net = vase_mesh(&o, &v, 0.01, 0.0).unwrap();
        let (all, walls) = good(&format!("{name} chord 0.01"), &o, &v, &net, 0.01, vase(&o, &v).unwrap().volume);
        assert!(walls.aspect_p99 < 3.5 && all.aspect_max < 6.0, "{name}: {walls:?}");
    }
    // open vases: a floor, a tube, a thin wall
    for (name, thickness, floor) in [("04", 1.2, 2.0), ("16", 1.2, 0.0), ("33", 2.0, 3.0), ("36", 0.8, 2.0), ("14", 1.2, 2.0)] {
        let (o, v) = numbers(row(name), Some(VaseWall { thickness, floor }));
        let net = vase_mesh(&o, &v, 0.1, 0.0).unwrap();
        let exact = vase(&o, &v).unwrap().volume;
        let (all, walls) = good(&format!("{name} wall {thickness} floor {floor}"), &o, &v, &net, 0.1, exact);
        // (of a wall this thin both skins count)
        assert!((all.volume / exact - 1.0).abs() < 2e-3 && walls.aspect_p99 < 3.0 && walls.aspect_max < 6.0, "{name}: {walls:?}");
    }
    // a law with kinks: a ring stands at every one; a wished edge
    let (o, mut v) = numbers(row("13"), None);
    v.between = Between::Straight;
    let net = vase_mesh(&o, &v, 0.1, 2.0).unwrap();
    good("13 straight, edge 2", &o, &v, &net, 0.1, vase(&o, &v).unwrap().volume);
    assert!(net.spacing <= 2.0 + 1e-9 && net.mesh.points.iter().any(|p| (p[2] - 47.0).abs() < 1e-12));
    // refused as the vase itself is
    v.radius[1][1] = -1.0;
    assert_eq!(vase_mesh(&o, &v, 0.1, 0.0).unwrap_err().why, Refusal::RadiusNotPositive);
}

// a cut vase: the net opened round the cuts holds the volume that the kernel measures on the body
fn cut(name: &str, o: &Outline, v: &Vase, tools: &[Body], chord: f64, openings: usize) -> VaseNet {
    let made = vase(o, v).unwrap().body;
    let now = cut_many(&made, tools).unwrap_or_else(|e| panic!("{name}: {e:?}")).body;
    let old = now.mesh_checked(chord).unwrap();
    let net = vase_mesh_cut(o, v, &made, &now, &old, chord, 0.0).unwrap_or_else(|e| panic!("{name}: {e}"));
    let exact = now.volume_measured().unwrap().value;
    let before = shape_of(&old.points, &old.triangles, &|_| true);
    println!("{name}: before {} triangles, aspect {:.2} {:.2} {:.2}, volume {:+.1e}", before.triangles, before.aspect_median, before.aspect_p99, before.aspect_max, before.volume / exact - 1.0);
    let (all, walls) = good(name, o, v, &net, chord, exact);
    assert_eq!(net.openings, openings, "{name}");
    assert!((all.volume / exact - 1.0).abs() < 2e-3 && walls.aspect_p99 < 3.0, "{name}: {all:?}");
    net
}

fn rod(at: [f64; 3], out: [f64; 3], r: f64, long: f64) -> Body {
    let side = if out[2].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let x: [f64; 3] = std::array::from_fn(|i| side[i] - dot(side, out) * out[i]);
    let l = dot(x, x).sqrt();
    let x = x.map(|v| v / l);
    let y = [out[1] * x[2] - out[2] * x[1], out[2] * x[0] - out[0] * x[2], out[0] * x[1] - out[1] * x[0]];
    let b = prism(&Outline::Circle { center: [0.0; 2], radius: r }, &[], long).unwrap();
    placed_any(&b, at, x, y, out).unwrap()
}

#[test]
fn cuts_are_joined_into_the_net() {
    // a hole square to a round wall, through both skins, and drains in the floor
    let (o, v) = numbers(row("36"), Some(VaseWall { thickness: 2.0, floor: 3.0 }));
    let holes: Vec<Body> = (0..5).map(|i| { let (s, c) = (1.25 * f64::from(i)).sin_cos(); rod([20.0 * c, 20.0 * s, 60.0 + 5.0 * f64::from(i)], [c, s, 0.0], 3.0, 40.0) }).collect();
    cut("36 holes", &o, &v, &holes, 0.1, 10);
    let drains: Vec<Body> = (0..4).map(|i| { let (s, c) = (1.5 * f64::from(i)).sin_cos(); rod([9.0 * c, 9.0 * s, -5.0], [0.0, 0.0, 1.0], 2.0, 20.0) }).collect();
    cut("36 drains", &o, &v, &drains, 0.1, 8);
    // blind holes that cross the sharp ridges of a star and the start of the section, one in a flank
    let (o, v) = numbers(row("16"), None);
    let on_ridge: Vec<Body> = (0..3).map(|i| {
        let z = 30.0 + 35.0 * f64::from(i);
        // (even twist: the ridge that starts on +X)
        let (s, c) = (120.0f64.to_radians() * z / 160.0).sin_cos();
        rod([15.0 * c, 15.0 * s, z], [c, s, 0.0], 2.5, 60.0)
    }).collect();
    cut("16 ridges", &o, &v, &on_ridge, 0.1, 3);
}

#[test]
fn a_cut_through_the_rim_is_said() {
    let (o, v) = numbers(row("36"), None);
    let made = vase(&o, &v).unwrap().body;
    let now = combine_any(&made, &rod([30.0, 0.0, 140.0], [1.0, 0.0, 0.0], 4.0, 40.0), Combine::Cut).unwrap().body;
    let e = vase_mesh_cut(&o, &v, &made, &now, &now.mesh_checked(0.1).unwrap(), 0.1, 0.0).unwrap_err();
    assert!(e.contains("rim"), "{e}");
}

#[test]
fn flat_faces_are_filled_evenly_and_the_body_stays() {
    let hole = |x: f64, y: f64, radius: f64| Outline::Circle { center: [x, y], radius };
    let plate = Outline::Path(vec![[0.0, 0.0], [80.0, 0.0], [80.0, 50.0], [0.0, 50.0]]);
    for (name, b) in [
        ("disc", prism(&hole(0.0, 0.0, 30.0), &[], 5.0).unwrap()),
        ("plate", prism(&plate, &[hole(15.0, 15.0, 4.0), hole(60.0, 30.0, 10.0)], 6.0).unwrap()),
        ("ring", prism(&hole(0.0, 0.0, 30.0), &[hole(0.0, 0.0, 20.0)], 5.0).unwrap()),
    ] {
        let mut m = b.mesh(0.05);
        let flat: Vec<Option<[f64; 3]>> = b.faces.iter().map(|f| if let Surface::Plane { normal, .. } = f.surface { Some(normal) } else { None }).collect();
        let ends = |m: &Mesh| shape_of(&m.points, &m.triangles, &|t| flat[m.face_of[t] as usize].is_some_and(|n| n[2].abs() > 0.5));
        let old = ends(&m);
        assert!(even_flats(&mut m, &flat) >= 2, "{name}");
        let new = ends(&m);
        println!("{name}: {} triangles, aspect {:.1} {:.1} {:.1} at a point {} -> {}, {:.2} {:.2} {:.2} at a point {}", old.triangles, old.aspect_median, old.aspect_p99, old.aspect_max, old.most_at_a_point, new.triangles, new.aspect_median, new.aspect_p99, new.aspect_max, new.most_at_a_point);
        assert!(new.closed && (new.volume - old.volume).abs() < 1e-9 * old.volume, "{name}: {new:?}");
        // (the sides of the plate stay undivided: 80 mm of border in one piece)
        assert!(new.aspect_median < 2.0 && new.aspect_max < 15.0 && new.aspect_max < old.aspect_max / 5.0, "{name}: {new:?}");
    }
}

// the net for the screen: its normals are those of the surface, asked in two ways that know nothing of each other: from the laws
// (vase_skin) and from the spline faces of the body (surface_normals)
fn skin(name: &str, o: &Outline, v: &Vase, cut: Option<&[Body]>, chord: f64) -> VaseSkin {
    let made = vase(o, v).unwrap().body;
    let now = cut.map(|t| cut_many(&made, t).unwrap().body);
    let old = now.as_ref().map(|n| n.mesh_checked(chord).unwrap());
    let time = std::time::Instant::now();
    let k = vase_skin(o, v, &made, now.as_ref().zip(old.as_ref()), chord, 0.0).unwrap_or_else(|e| panic!("{name}: {e}"));
    let first = time.elapsed().as_secs_f64() * 1e3;
    let body = now.as_ref().unwrap_or(&made);
    assert!(k.mesh.is_closed() && k.mesh.edges.len() == body.edges.len() && k.normals.len() == k.mesh.triangles.len(), "{name}");
    let time = std::time::Instant::now();
    let asked = surface_normals(body, &k.mesh);
    let second = time.elapsed().as_secs_f64() * 1e3;
    let (mut worst, mut both, mut flat_off) = (0.0f64, 0, 0.0f64);
    for (i, t) in k.mesh.triangles.iter().enumerate() {
        let [a, b, c] = t.map(|p| k.mesh.points[p as usize]);
        let (d, e) = ([0, 1, 2].map(|j| b[j] - a[j]), [0, 1, 2].map(|j| c[j] - a[j]));
        let f = [d[1] * e[2] - d[2] * e[1], d[2] * e[0] - d[0] * e[2], d[0] * e[1] - d[1] * e[0]];
        let l = (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt();
        if let Some(n) = k.normals[i] {
            for n in n {
                assert!((n.iter().map(|x| x * x).sum::<f64>() - 1.0).abs() < 1e-9);
                flat_off = flat_off.max(1.0 - (0..3).map(|j| n[j] * f[j] / l).sum::<f64>());
            }
            if let Some(m) = asked[i] {
                both += 1;
                for (n, m) in n.iter().zip(&m) {
                    worst = worst.max((0..3).map(|j| (n[j] - m[j]).powi(2)).sum::<f64>().sqrt());
                }
            }
        }
    }
    println!("{name:28} {:7} triangles in {first:.0} ms, normals from the faces {second:.0} ms; {both} compared, {worst:.1e} apart; from the flat triangle at most {:.1} deg", k.mesh.triangles.len(), (1.0 - flat_off).acos().to_degrees());
    assert!(both > 100 && worst < 2e-3, "{name}: {worst}");
    k
}

#[test]
fn the_net_for_the_screen_has_the_normals_of_the_surface() {
    for r in ["01", "12", "15", "24", "30", "33", "34"] {
        let (o, v) = numbers(row(r), None);
        let k = skin(r, &o, &v, None, 0.08);
        // the rounded tips and corners of the straight sides, not the lobes
        let ridges = match r { "12" => 12, "24" => 4, _ => 0 };
        assert!(k.ridges.len() == ridges, "{r}: {}", k.ridges.len());
    }
    let (o, v) = numbers(row("16"), Some(VaseWall { thickness: 1.2, floor: 2.0 }));
    skin("16 wall", &o, &v, None, 0.08);
    let (o, mut v) = numbers(row("13"), Some(VaseWall { thickness: 1.0, floor: 0.0 }));
    v.between = Between::Straight;
    skin("13 straight, a tube", &o, &v, None, 0.08);
    let (o, v) = numbers(row("16"), None);
    let holes: Vec<Body> = (0..3).map(|i| { let (s, c) = (1.9 * f64::from(i)).sin_cos(); rod([15.0 * c, 15.0 * s, 40.0 + 30.0 * f64::from(i)], [c, s, 0.0], 2.5, 60.0) }).collect();
    skin("16 holes", &o, &v, Some(&holes), 0.08);
    // coarse, as for a vase that is small on the screen
    let (o, v) = numbers(row("24"), None);
    assert!(skin("24 coarse", &o, &v, None, 1.3).mesh.triangles.len() < 4000);
}

#[test]
fn the_normals_of_balls_rings_and_screws() {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let square = Outline::Path(vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]]);
    let bodies = [
        ("twisted square", twisted(&square, &[], 40.0, 90.0).unwrap(), 0.02),
        ("twisted, off the axis", twisted(&Outline::Circle { center: [8.0, 0.0], radius: 5.0 }, &[], 40.0, -200.0).unwrap(), 0.02),
        ("helix", helix(&[[10.0, 0.0], [14.0, 1.0], [14.0, 2.0], [10.0, 3.0]], 5.0, 2.3).unwrap(), 0.005),
    ];
    for (name, b, chord) in bodies {
        let m = b.mesh(chord);
        let n = surface_normals(&b, &m);
        let (mut said, mut worst) = (0, 1.0f64);
        for (t, n) in m.triangles.iter().zip(&n).filter_map(|x| Some((x.0, (*x.1)?))) {
            let [p, q, r] = t.map(|i| m.points[i as usize]);
            let (d, e) = ([0, 1, 2].map(|j| q[j] - p[j]), [0, 1, 2].map(|j| r[j] - p[j]));
            let f = [d[1] * e[2] - d[2] * e[1], d[2] * e[0] - d[0] * e[2], d[0] * e[1] - d[1] * e[0]];
            said += 1;
            worst = n.iter().fold(worst, |w, v| w.min(dot(*v, f) / dot(f, f).sqrt()));
        }
        println!("{name}: {said} of {} triangles, {:.1} deg at most from the flat one", m.triangles.len(), worst.acos().to_degrees());
        assert!(said * 2 > m.triangles.len() && worst > 0.98, "{name}: {said} {worst}");
    }
}
