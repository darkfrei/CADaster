// chamfers on edges (src/chamfer_edges.rs) against closed formulas written out here. Terms: s the size, T = s * s / 2 the
// triangle at a square corner; between faces at the angle phi the triangle with both legs s has the area s * s * sin(phi) / 2;
// PAPPUS: a figure turned about an axis has the volume area x 2 pi x distance of its centre from the axis, and the
// centre of a triangle is the mean of its corners (a third of the leg from the square corner).
// CK63_DUMP=1 writes the bodies to /tmp/ck63/*.step
mod common;
use cadaster_kernel::*;
use common::{assert_closed, circle, mesh_volume, rect, rel};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use std::fmt::Write as _;

const TOL: f64 = GENERAL_TOLERANCE;

fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}

fn uses(b: &Body, f: FaceId) -> Vec<EdgeId> {
    let f = &b.faces[f.0 as usize];
    std::iter::once(&f.outer).chain(f.inner.iter()).flatten().map(|u| u.0).collect()
}

fn ends(b: &Body, e: EdgeId) -> [Vec3; 2] {
    let (x, y) = b.edge_ends(e, false);
    [b.vertices[x.0 as usize], b.vertices[y.0 as usize]]
}

/// the edges whose two ends hold
fn edges(b: &Body, f: impl Fn(Vec3) -> bool) -> Vec<EdgeId> {
    (0..b.edges.len() as u32).map(EdgeId).filter(|e| ends(b, *e).into_iter().all(&f)).collect()
}

fn at(x: f64, y: f64) -> bool {
    (x - y).abs() < 1e-6
}

fn moved(b: &Body, by: Vec3) -> Body {
    b.placed(by, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap()
}

/// a result looked at from all sides; the change of volume (above 0: gained)
fn looked(b: &Body, e: &[EdgeId], m: &ChamferMade, name: &str) -> f64 {
    let f = &m.chamfered;
    f.body.check().unwrap();
    assert!(m.edges.len() == f.faces.len() && m.fits.len() == f.faces.len());
    assert_eq!(&m.edges[..e.len()], e);
    let v = volume(&f.body);
    let grown = v - volume(b);
    let mesh = f.body.mesh_checked(0.002).unwrap();
    assert_closed(&mesh);
    assert!(rel(mesh_volume(&mesh), v) < 1e-3, "{name}: mesh {} {v}", mesh_volume(&mesh));
    let text = write_step(std::slice::from_ref(&f.body), name, 2e-6);
    let back = read_step(text.as_bytes()).unwrap_or_else(|x| panic!("{name}: {x:?}"));
    assert!(rel(volume(&back.solids[0].body), v) < 1e-8, "{name}: read again");
    // old ids: the same surfaces under the same numbers, new faces behind them, each with its old edge as a border
    assert!(b.faces.iter().zip(&f.body.faces).all(|(x, y)| x.surface == y.surface), "{name}: a face changed its number");
    for (e, g) in m.edges.iter().zip(&f.faces) {
        assert!(g.0 as usize >= b.faces.len() && uses(&f.body, *g).contains(e), "{name}: face of edge {}", e.0);
    }
    let grown_by_rooms: f64 = m.fits.iter().map(|x| x.grown).sum();
    println!("{name}: {} edges, volume {v:.9}, grown {grown:.9}, rooms {grown_by_rooms:.9}, error {:.1e}, pieces {}", m.edges.len(), m.fits.iter().map(|x| x.error).fold(0.0, f64::max), m.fits.iter().map(|x| x.pieces).max().unwrap_or(0));
    if std::env::var_os("CK63_DUMP").is_some() {
        std::fs::create_dir_all("/tmp/ck63").unwrap();
        std::fs::write(format!("/tmp/ck63/{name}.step"), text).unwrap();
    }
    grown
}

fn sized(b: &Body, e: &[EdgeId], size: ChamferSize, name: &str) -> (ChamferMade, f64) {
    let t0 = std::time::Instant::now();
    let m = chamfer_sized(b, e, size, true, TOL).unwrap_or_else(|x| panic!("{name}: {x}"));
    let took = t0.elapsed();
    let g = looked(b, e, &m, name);
    println!("    {took:?}");
    (m, g)
}

fn good(b: &Body, e: &[EdgeId], s: f64, name: &str) -> (ChamferMade, f64) {
    sized(b, e, ChamferSize::Equal(s), name)
}

fn kinds(m: &ChamferMade) -> String {
    let mut k: Vec<char> = m.chamfered.faces.iter().map(|f| match m.chamfered.body.faces[f.0 as usize].surface {
        Surface::Plane { .. } => 'p',
        Surface::Cylinder { .. } => 'c',
        Surface::Cone { .. } => 'k',
        _ => 's',
    }).collect();
    k.sort();
    k.dedup();
    k.into_iter().collect()
}

#[track_caller]
fn near(x: f64, want: f64, by: f64) {
    assert!((x - want).abs() < by, "{x} wanted {want}, off {:e}", x - want);
}

/// a triangle in the half plane through an axis (distance from it, height) turned by `turn`: Pappus
fn turned(p: [[f64; 2]; 3], turn: f64) -> f64 {
    let area = ((p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1])).abs() / 2.0;
    area * turn * (p[0][0] + p[1][0] + p[2][0]) / 3.0
}

/// the square corner at the distance c from the axis, one leg along the axis, the other towards it (`out`: away from it)
fn round(c: f64, s: f64, out: bool, turn: f64) -> f64 {
    let k = if out { 1.0 } else { -1.0 };
    s * s / 2.0 * turn * (c + k * s / 3.0)
}

/// w x d with corners of radius c, from the origin
fn round_rect(w: f64, d: f64, c: f64) -> Outline {
    let arc = |x: f64, y: f64, cx: f64, cy: f64| Side::Arc { to: [x, y], center: [cx, cy], ccw: true };
    let mut sides = vec![Side::Line([w - c, 0.0]), arc(w, c, w - c, c)];
    if d > 2.0 * c {
        sides.push(Side::Line([w, d - c]));
    }
    sides.extend([arc(w - c, d, w - c, d - c), Side::Line([c, d]), arc(0.0, d - c, c, d - c)]);
    if d > 2.0 * c {
        sides.push(Side::Line([0.0, c]));
    }
    sides.push(arc(c, 0.0, c, c));
    Outline::Bent { start: [c, 0.0], sides }
}

fn upright(b: &Body) -> Vec<EdgeId> {
    (0..b.edges.len() as u32).map(EdgeId).filter(|e| { let [p, q] = ends(b, *e); at(p[0], q[0]) && at(p[1], q[1]) && !at(p[2], q[2]) }).collect()
}

fn on_x(b: &Body, y: f64, z: f64) -> EdgeId {
    edges(b, |p| at(p[1], y) && at(p[2], z))[0]
}

// ---------------------------------------------------------------- straight edges

#[test]
fn edges_of_a_box() {
    let b = prism(&rect(40.0, 30.0), &[], 20.0).unwrap();
    for e in (0..12).map(EdgeId) {
        let [p, q] = ends(&b, e);
        let long = (0..3).map(|k| (p[k] - q[k]).abs()).sum::<f64>();
        let first = edge_faces_any(&b, e).unwrap().faces;
        for s in [0.5, 3.0, 12.0] {
            // a prism: the triangle s * s / 2 along the edge
            let (m, g) = good(&b, &[e], s, &format!("box_{}_s{s}", e.0));
            near(g, -s * s / 2.0 * long, 1e-9);
            assert!(kinds(&m) == "p" && m.fits[0].pieces == 0);
            // the old edge id is the border in the first face; the other border is the first new edge
            assert!(uses(&m.chamfered.body, first[0]).contains(&e) && !uses(&m.chamfered.body, first[1]).contains(&e));
            assert!(uses(&m.chamfered.body, first[1]).contains(&EdgeId(12)));
            assert_eq!(chamfer(&b, &[e], s).unwrap(), m.chamfered);
        }
    }
    // four parallel edges in one call
    let (_, g) = good(&b, &upright(&b), 4.0, "box_four");
    near(g, -4.0 * 8.0 * 20.0, 1e-9);
}

#[test]
fn an_inner_edge_and_other_angles() {
    // the inner corner of an L gains the same triangle
    let l = prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [10.0, 10.0], [10.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap();
    let e = edges(&l, |p| at(p[0], 10.0) && at(p[1], 10.0))[0];
    let (_, g) = good(&l, &[e], 3.0, "l_inner");
    near(g, 4.5 * 20.0, 1e-9);
    // inner and outer in one call
    let far = edges(&l, |p| at(p[0], 40.0) && at(p[1], 0.0))[0];
    let (_, g) = good(&l, &[far, e], 3.0, "l_inner_and_outer");
    near(g, 0.0, 1e-9);
    // a wedge: both legs s, the angle phi between them: s * s * sin(phi) / 2
    for phi in [60.0f64, 120.0, 20.0, 160.0] {
        let (n, c) = phi.to_radians().sin_cos();
        let b = prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0 * c, 40.0 * n]]), &[], 15.0).unwrap();
        let e = edges(&b, |p| at(p[0], 0.0) && at(p[1], 0.0))[0];
        let (m, g) = good(&b, &[e], 5.0, &format!("wedge_{phi}"));
        near(g, -25.0 * n / 2.0 * 15.0, 1e-9);
        assert_eq!(kinds(&m), "p");
        // a distance and an angle: the third angle of the triangle is pi - phi - w, the second leg by the law of sines
        let w = 0.4f64;
        let two = 5.0 * w.sin() / (phi.to_radians() + w).sin();
        if two > 0.0 && two < 30.0 {
            let (_, g) = sized(&b, &[e], ChamferSize::Angle(5.0, w), &format!("wedge_{phi}_angle"));
            near(g, -5.0 * two * n / 2.0 * 15.0, 1e-9);
        }
    }
}

#[test]
fn two_distances_and_an_angle() {
    let b = prism(&rect(40.0, 30.0), &[], 20.0).unwrap();
    for e in (0..12).map(EdgeId) {
        let [p, q] = ends(&b, e);
        let long = (0..3).map(|k| (p[k] - q[k]).abs()).sum::<f64>();
        let (m, g) = sized(&b, &[e], ChamferSize::Two(4.0, 1.0), &format!("two_{}", e.0));
        near(g, -2.0 * long, 1e-9);
        // 4 along the first face (it keeps the edge's id), 1 along the second
        let gap = |x: EdgeId| { let [a, _] = ends(&m.chamfered.body, x); let t: Vec3 = std::array::from_fn(|k| (q[k] - p[k]) / long); let v: Vec3 = std::array::from_fn(|k| a[k] - p[k]); let h: f64 = (0..3).map(|k| v[k] * t[k]).sum(); (v.iter().map(|x| x * x).sum::<f64>() - h * h).sqrt() };
        near(gap(e), 4.0, 1e-9);
        near(gap(EdgeId(12)), 1.0, 1e-9);
        let w = (0.25f64).atan();
        let (a, _) = sized(&b, &[e], ChamferSize::Angle(4.0, w), &format!("angle_{}", e.0));
        near(volume(&a.chamfered.body), volume(&m.chamfered.body), 1e-9);
    }
    // a chain: the first edge named says which side is the first one, in a rim that is always the top or always the wall
    let b = prism(&round_rect(40.0, 24.0, 6.0), &[], 12.0).unwrap();
    let rim = edges(&b, |p| p[2] > 11.0);
    let straight = 2.0 * (28.0 + 12.0);
    for e in &rim {
        let top = edge_faces_any(&b, *e).unwrap().faces[0] == FaceId(0);
        let (_, g) = sized(&b, &[*e], ChamferSize::Two(3.0, 1.0), &format!("chain_two_{}", e.0));
        let (inward, down) = if top { (3.0, 1.0) } else { (1.0, 3.0) };
        near(g, -(1.5 * straight + turned([[6.0, 0.0], [6.0 - inward, 0.0], [6.0, -down]], 2.0 * PI)), 1e-8);
        let (_, a) = sized(&b, &[*e], ChamferSize::Angle(3.0, (1.0f64 / 3.0).atan()), &format!("chain_angle_{}", e.0));
        near(a, g, 1e-8);
    }
    // a pin: the flat face keeps the edge whichever is the first
    let b = prism(&circle(0.0, 0.0, 10.0), &[], 15.0).unwrap();
    let e = edges(&b, |p| p[2] > 14.0)[0];
    let flat = matches!(b.faces[edge_faces_any(&b, e).unwrap().faces[0].0 as usize].surface, Surface::Plane { .. });
    let (inward, down) = if flat { (2.0, 5.0) } else { (5.0, 2.0) };
    let (m, g) = sized(&b, &[e], ChamferSize::Two(2.0, 5.0), "pin_two");
    near(g, -turned([[10.0, 0.0], [10.0 - inward, 0.0], [10.0, -down]], 2.0 * PI), 1e-9);
    let Edge::Circle { radius, .. } = m.chamfered.body.edges[e.0 as usize] else { panic!() };
    near(radius, 10.0 - inward, 1e-12);
}

// ---------------------------------------------------------------- circles

#[test]
fn rims_and_mouths() {
    let b = prism(&circle(0.0, 0.0, 10.0), &[], 30.0).unwrap();
    for (e, s) in [(0, 1.0), (1, 1.0), (0, 6.0), (1, 9.9)] {
        let (m, g) = good(&b, &[EdgeId(e)], s, &format!("pin_{e}_s{s}"));
        near(g, -round(10.0, s, false, 2.0 * PI), 1e-9);
        assert_eq!(kinds(&m), "k");
    }
    let (_, g) = good(&b, &[EdgeId(0), EdgeId(1)], 2.0, "pin_both");
    near(g, -2.0 * round(10.0, 2.0, false, 2.0 * PI), 1e-9);
    // the mouth of a hole, through and through: both ends
    let b = prism(&rect(60.0, 40.0), &[circle(30.0, 20.0, 8.0)], 10.0).unwrap();
    let rims: Vec<EdgeId> = (0..b.edges.len() as u32).map(EdgeId).filter(|e| matches!(b.edges[e.0 as usize], Edge::Circle { .. })).collect();
    let (m, g) = good(&b, &rims[..1], 2.0, "hole_mouth");
    near(g, -round(8.0, 2.0, true, 2.0 * PI), 1e-9);
    assert_eq!(kinds(&m), "k");
    let (_, g) = good(&b, &rims, 2.0, "hole_mouths");
    near(g, -2.0 * round(8.0, 2.0, true, 2.0 * PI), 1e-9);
    // the foot of a boss: an inner edge, gains
    let mut b = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    b.boss(FaceId(0), &circle(30.0, 30.0, 12.0), 15.0).unwrap();
    let foot = edges(&b, |p| at(p[2], 10.0)).into_iter().find(|e| matches!(b.edges[e.0 as usize], Edge::Circle { .. })).unwrap();
    let (_, g) = good(&b, &[foot], 3.0, "boss_foot");
    near(g, round(12.0, 3.0, true, 2.0 * PI), 1e-9);
}

#[test]
fn coaxial_faces_of_every_kind() {
    // a cylinder of radius 10 that runs into cones and flat faces: the corner (10, 10) of an outline turned about z,
    // the next corners on both sides: legs s along the two sides
    let s = 1.5;
    let leg = |c: [f64; 2], to: [f64; 2]| { let l = (to[0] - c[0]).hypot(to[1] - c[1]); [c[0] + s * (to[0] - c[0]) / l, c[1] + s * (to[1] - c[1]) / l] };
    for (name, below, above, want) in [
        ("cone_on_cylinder", [10.0, 0.0], [4.0, 18.0], "k"),
        ("wide_cone", [10.0, 0.0], [16.0, 14.0], "k"),
        ("cone_and_flat", [6.0, 2.0], [3.0, 10.0], "k"),
        ("two_cones_alike", [5.0, 4.0], [5.0, 16.0], "c"),
        ("two_cones_flat_chamfer", [7.0, 2.0], [13.0, 2.0], "p"),
        ("two_cones", [5.0, 2.0], [8.0, 18.0], "k"),
    ] {
        let c = [10.0, 10.0];
        let outline: Vec<[f64; 2]> = if name == "two_cones_flat_chamfer" { vec![[0.0, 2.0], [7.0, 2.0], c, [13.0, 2.0], [13.0, 30.0], [0.0, 30.0]] } else { vec![[0.0, below[1]], below, c, above, [0.0, above[1]]] };
        // (no corner on a straight line)
        let outline: Vec<[f64; 2]> = outline.into_iter().filter(|p| !(name == "cone_and_flat" && *p == above)).collect();
        let b = revolve(&outline).unwrap();
        let e = (0..b.edges.len() as u32).map(EdgeId).find(|e| { let [p, _] = ends(&b, *e); at(p[0].hypot(p[1]), 10.0) && at(p[2], 10.0) }).unwrap();
        let (m, g) = good(&b, &[e], s, name);
        near(g.abs(), turned([c, leg(c, below), leg(c, above)], 2.0 * PI), 1e-9);
        assert_eq!(kinds(&m), want, "{name}");
        assert_eq!(g < 0.0, edge_faces_any(&b, e).unwrap().convex);
    }
    // half a ball: a flat leg to (R - s, 0), the other ALONG the ball: the angle a = s / R. The room: the triangle and the
    // piece of the disc over its chord (area R^2 (a - sin a) / 2, its centre at 4 R sin^3(a / 2) / 3 (a - sin a) from the middle)
    let r = 10.0;
    let b = revolve_outline(&Outline::Bent { start: [0.0, 0.0], sides: vec![Side::Line([r, 0.0]), Side::Arc { to: [0.0, r], center: [0.0, 0.0], ccw: true }, Side::Line([0.0, 0.0])] }).unwrap();
    let e = edges(&b, |p| at(p[2], 0.0) && at(p[0].hypot(p[1]), r))[0];
    for s in [1.0, 5.0] {
        let a = s / r;
        let (sn, cs) = a.sin_cos();
        let tri = turned([[r, 0.0], [r - s, 0.0], [r * cs, r * sn]], 2.0 * PI);
        let cap = r * r * (a - a.sin()) / 2.0;
        let way = 4.0 * r * (a / 2.0).sin().powi(3) / (3.0 * (a - a.sin())) * (a / 2.0).cos();
        let (m, g) = good(&b, &[e], s, &format!("half_ball_s{s}"));
        near(g, -(tri + cap * 2.0 * PI * way), 1e-8);
        assert_eq!(kinds(&m), "k");
    }
}

/// a circle in pieces that end at these angles (degrees)
fn pieces(r: f64, at: &[f64]) -> Outline {
    let p = |a: f64| [r * a.to_radians().cos(), r * a.to_radians().sin()];
    let sides = (1..=at.len()).map(|i| Side::Arc { to: p(at[i % at.len()]), center: [0.0; 2], ccw: true }).collect();
    Outline::Bent { start: p(at[0]), sides }
}

/// the circle e (its vertex at the angle 0) cut into arcs that end at these angles; the faces stay whole
fn split_rim(b: &Body, e: EdgeId, cuts: &[f64]) -> Body {
    let mut b = b.clone();
    let Edge::Circle { center, axis, radius, vertex } = b.edges[e.0 as usize].clone() else { panic!() };
    let mut v = vec![vertex];
    for a in &cuts[1..] {
        b.vertices.push([center[0] + radius * a.to_radians().cos(), center[1] + radius * a.to_radians().sin(), center[2]]);
        v.push(VertexId(b.vertices.len() as u32 - 1));
    }
    let n = cuts.len();
    let mut ids = vec![e];
    for i in 0..n {
        let arc = Edge::Arc { from: v[i], to: v[(i + 1) % n], center, axis, radius };
        if i == 0 {
            b.edges[e.0 as usize] = arc;
        } else {
            b.edges.push(arc);
            ids.push(EdgeId(b.edges.len() as u32 - 1));
        }
    }
    for l in b.faces.iter_mut().flat_map(|f| std::iter::once(&mut f.outer).chain(f.inner.iter_mut())) {
        if let Some(i) = l.iter().position(|u| u.0 == e) {
            let back = l[i].1;
            let mut new: Vec<(EdgeId, bool)> = ids.iter().map(|x| (*x, back)).collect();
            if back {
                new.reverse();
            }
            l.splice(i..=i, new);
        }
    }
    b
}

#[test]
fn a_circle_in_pieces_is_the_whole_circle() {
    let whole = prism(&circle(0.0, 0.0, 10.0), &[], 15.0).unwrap();
    let rim = edges(&whole, |p| p[2] > 14.0);
    for s in [1.0, 4.0] {
        let want = volume(&chamfer(&whole, &rim, s).unwrap().body);
        near(volume(&whole) - want, round(10.0, s, false, 2.0 * PI), 1e-9);
        for cuts in [vec![0.0, 180.0], vec![0.0, 300.0], vec![0.0, 200.0, 210.0], vec![0.0, 90.0, 180.0, 270.0]] {
            // a wall for every piece (an outline of two arcs is no prism), and one wall with a rim in pieces
            let walls = if cuts.len() > 2 { Some(prism(&pieces(10.0, &cuts), &[], 15.0).unwrap()) } else { None };
            for (what, b) in [("circle", walls), ("rim", Some(split_rim(&whole, rim[0], &cuts)))] {
                let Some(b) = b else { continue };
                b.check().unwrap();
                let top = edges(&b, |p| p[2] > 14.0);
                let (m, _) = good(&b, &top[..1], s, &format!("{what}_in_{}_{}_s{s}", cuts.len(), cuts[1]));
                assert!(m.edges.len() == cuts.len() && kinds(&m) == "k");
                assert!(rel(volume(&m.chamfered.body), want) < 1e-9);
            }
        }
    }
}

// ---------------------------------------------------------------- chains

#[test]
fn the_rim_of_a_slot_and_of_a_rounded_rectangle() {
    // s * s / 2 along the straight pieces; the arcs together are one full turn of the same triangle
    for (name, w, d, c, sizes) in [("slot", 40.0, 10.0, 5.0, vec![1.0, 3.0]), ("rounded_rectangle", 50.0, 30.0, 6.0, vec![2.0, 5.0])] {
        let b = prism(&round_rect(w, d, c), &[], 12.0).unwrap();
        let top = edges(&b, |p| p[2] > 11.0);
        let straight = 2.0 * (w - 2.0 * c) + 2.0 * (d - 2.0 * c);
        for s in sizes {
            let want = s * s / 2.0 * straight + round(c, s, false, 2.0 * PI);
            let (m, g) = good(&b, &top[..1], s, &format!("{name}_s{s}"));
            assert_eq!(m.edges.len(), top.len());
            near(g, -want, 1e-8);
            assert_eq!(kinds(&m), "kp");
            // whichever edge is named, and in whatever order: the same body
            for e in &top {
                assert_eq!(chamfer(&b, &[*e], s).unwrap().body, m.chamfered.body);
            }
            let mut other = top.clone();
            other.reverse();
            let all = chamfer_with(&b, &other, s, false, TOL).unwrap();
            assert!(all.edges == other && all.chamfered.body == m.chamfered.body);
            let low = edges(&b, |p| p[2] < 1.0);
            let (_, g) = good(&b, &[top[0], low[0]], s, &format!("{name}_both_s{s}"));
            near(g, -2.0 * want, 1e-8);
        }
        let no = chamfer_with(&b, &top[..1], 1.0, false, TOL).unwrap_err();
        assert_eq!((no.why, no.edge), (Refusal::EdgeRunsOn, Some(top[0])));
        for s in [c, 1.2 * c, 20.0] {
            let no = chamfer_with(&b, &top[..1], s, true, TOL).unwrap_err();
            println!("{name} s {s}: {no}");
            assert!(matches!(no.why, Refusal::RadiusTooLarge | Refusal::NeighbourTooShort));
        }
    }
}

#[test]
fn a_pocket_and_a_boss_with_round_corners() {
    let (w, d, c, s) = (30.0, 20.0, 5.0, 2.0);
    let straight = 2.0 * (w - 2.0 * c) + 2.0 * (d - 2.0 * c);
    let block = moved(&prism(&rect(60.0, 50.0), &[], 20.0).unwrap(), [-15.0, -15.0, 0.0]);
    let tool = prism(&round_rect(w, d, c), &[], 20.0).unwrap();
    let hollow = combine(&block, &moved(&tool, [0.0, 0.0, 8.0]), Combine::Cut).unwrap();
    let inside = |p: Vec3| p[0] > -1.0 && p[0] < 31.0 && p[1] > -1.0 && p[1] < 21.0;
    let mouth = edges(&hollow, |p| inside(p) && p[2] > 19.0);
    let floor = edges(&hollow, |p| inside(p) && p[2] < 9.0);
    // the mouth: the triangles lie outside the corner circles; the floor: inside, material is added
    let m0 = s * s / 2.0 * straight + round(c, s, true, 2.0 * PI);
    let f0 = s * s / 2.0 * straight + round(c, s, false, 2.0 * PI);
    near(good(&hollow, &mouth[..1], s, "pocket_mouth").1, -m0, 1e-8);
    near(good(&hollow, &floor[..1], s, "pocket_floor").1, f0, 1e-8);
    near(good(&hollow, &[floor[2], mouth[3]], s, "pocket_mouth_and_floor").1, f0 - m0, 1e-8);
    let on = combine(&block, &moved(&tool, [0.0, 0.0, 15.0]), Combine::Fuse).unwrap();
    let foot = edges(&on, |p| inside(p) && at(p[2], 20.0));
    near(good(&on, &foot[..1], s, "rounded_boss_foot").1, m0, 1e-8);
}

#[test]
fn open_chains() {
    // two of the four corners are round: line, arc, line, arc, line, out through a flat face at each end
    let (w, d, c) = (50.0, 30.0, 8.0);
    let o = Outline::Bent {
        start: [0.0, 0.0],
        sides: vec![Side::Line([w - c, 0.0]), Side::Arc { to: [w, c], center: [w - c, c], ccw: true }, Side::Line([w, d - c]), Side::Arc { to: [w - c, d], center: [w - c, d - c], ccw: true }, Side::Line([0.0, d]), Side::Line([0.0, 0.0])],
    };
    let b = prism(&o, &[], 14.0).unwrap();
    let run: Vec<EdgeId> = edges(&b, |p| p[2] > 13.0).into_iter().filter(|e| ends(&b, *e).iter().any(|p| p[0] > 1.0)).collect();
    for s in [1.5, 5.0] {
        let want = s * s / 2.0 * (2.0 * (w - c) + d - 2.0 * c) + round(c, s, false, PI);
        for e in &run {
            let (m, g) = good(&b, &[*e], s, &format!("open_chain_{}_s{s}", e.0));
            assert_eq!(m.edges.len(), 5);
            near(g, -want, 1e-8);
        }
    }
    // an S: an outer and an inner turn of the same edge
    let o = Outline::Bent {
        start: [0.0, 0.0],
        sides: vec![Side::Line([20.0, 0.0]), Side::Arc { to: [30.0, 10.0], center: [20.0, 10.0], ccw: true }, Side::Arc { to: [40.0, 20.0], center: [40.0, 10.0], ccw: false }, Side::Line([60.0, 20.0]), Side::Line([60.0, 40.0]), Side::Line([0.0, 40.0]), Side::Line([0.0, 0.0])],
    };
    let b = prism(&o, &[], 10.0).unwrap();
    let e = edges(&b, |p| p[2] > 9.0).into_iter().find(|e| !matches!(b.edges[e.0 as usize], Edge::Line { .. })).unwrap();
    let (m, g) = good(&b, &[e], 3.0, "s_bend");
    assert_eq!(m.edges.len(), 4);
    near(g, -(4.5 * 40.0 + round(10.0, 3.0, false, FRAC_PI_2) + round(10.0, 3.0, true, FRAC_PI_2)), 1e-8);
}

// ---------------------------------------------------------------- with fillets, and ends in round faces

#[test]
fn chamfers_and_fillets_on_one_body() {
    let b = prism(&rect(40.0, 30.0), &[], 20.0).unwrap();
    let (front, back) = (on_x(&b, 0.0, 20.0), on_x(&b, 30.0, 20.0));
    let (s, r) = (3.0, 4.0);
    let nook = (1.0 - FRAC_PI_4) * r * r * 40.0;
    // side by side, either first: the same volume, and the same as both rooms
    let one = fillet(&chamfer(&b, &[front], s).unwrap().body, &[back], r, TOL).unwrap().body;
    let rounded = fillet(&b, &[back], r, TOL).unwrap();
    let (m, g) = good(&rounded.body, &[front], s, "chamfer_beside_fillet");
    near(g, -4.5 * 40.0, 1e-9);
    near(volume(&one), volume(&m.chamfered.body), 1e-9);
    near(volume(&one), 24000.0 - 180.0 - nook, 1e-9);
    // the borders of a fillet are smooth: nothing to chamfer
    for e in uses(&rounded.body, rounded.faces[0]).into_iter().filter(|e| matches!(rounded.body.edges[e.0 as usize], Edge::Line { .. })) {
        assert_eq!(chamfer_with(&rounded.body, &[e], 1.0, true, TOL).unwrap_err(), FilletRefusal { why: Refusal::EdgeSmooth, edge: Some(e) });
    }
    // the edge that runs over a fillet: up a flat wall, round the fillet, along the top; both outer pieces end in flat faces
    let side = edges(&rounded.body, |p| at(p[0], 0.0) && p[1] > 20.0);
    let e = side.into_iter().find(|e| matches!(rounded.body.edges[e.0 as usize], Edge::Arc { .. })).unwrap();
    let (m, g) = good(&rounded.body, &[e], 1.5, "over_a_fillet");
    assert!(m.edges.len() == 3 && kinds(&m) == "kp");
    near(g, -(1.125 * (16.0 + 26.0) + round(r, 1.5, false, FRAC_PI_2)), 1e-8);
    // and the edge over a chamfer: they meet in corners, each edge on its own
    let cut = chamfer(&b, &[back], r).unwrap();
    let slope = edges(&cut.body, |p| at(p[0], 0.0) && p[1] > 25.9 && p[2] > 15.9).into_iter().find(|e| uses(&cut.body, cut.faces[0]).contains(e)).unwrap();
    good(&cut.body, &[slope], 0.5, "edge_of_a_chamfer");
}

/// the integral of sqrt(r^2 - y^2) from 0 to s, and that of y sqrt(r^2 - y^2)
fn discs(r: f64, s: f64) -> (f64, f64) {
    let w = (r * r - s * s).sqrt();
    ((s * w + r * r * (s / r).asin()) / 2.0, (r.powi(3) - w.powi(3)) / 3.0)
}

#[test]
fn ends_in_round_faces() {
    // an upright hole of radius 5 stands on the edge y = 0: at the depth y the edge is cut off at x = 20 - sqrt(25 - y^2), and the
    // triangle is s - y high there
    let (s, r) = (2.0, 5.0);
    let block = prism(&rect(40.0, 30.0), &[], 20.0).unwrap();
    let drill = moved(&prism(&circle(20.0, 0.0, r), &[], 40.0).unwrap(), [0.0, 0.0, -10.0]);
    let b = combine(&block, &drill, Combine::Cut).unwrap();
    let straight = |b: &Body| -> Vec<EdgeId> { edges(b, |p| at(p[1], 0.0) && at(p[2], 20.0)).into_iter().filter(|e| matches!(b.edges[e.0 as usize], Edge::Line { .. })).collect() };
    let e = straight(&b);
    assert_eq!(e.len(), 2);
    let (one, two) = discs(r, s);
    let want = 20.0 * s * s / 2.0 - (s * one - two);
    let (m, g) = good(&b, &e[..1], s, "ends_in_a_hole");
    near(g, -want, 1e-8);
    assert_eq!(kinds(&m), "p");
    // its end in the hole is an arc of an ellipse (the plane through a cylinder), exactly
    assert!(uses(&m.chamfered.body, m.chamfered.faces[0]).iter().any(|e| matches!(m.chamfered.body.edges[e.0 as usize], Edge::EllipseArc { .. })));
    near(good(&b, &e, s, "both_ends_in_a_hole").1, -2.0 * want, 1e-8);
    // a post there in place of the hole: the edge comes down on it
    let b = combine(&block, &drill, Combine::Fuse).unwrap();
    let e = straight(&b);
    near(good(&b, &e[..1], s, "ends_at_a_post").1, -want, 1e-8);
    // slanted flat ends: a wedge of 60 degrees at one end shortens the edge by y / tan(60) at the depth y
    let b = prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0 - 30.0 / 3f64.sqrt(), 30.0], [0.0, 30.0]]), &[], 20.0).unwrap();
    let e = on_x(&b, 0.0, 20.0);
    near(good(&b, &[e], s, "slanted_end").1, -(40.0 * s * s / 2.0 - s.powi(3) / 6.0 / 3f64.sqrt()), 1e-8);
    // a round edge that ends in a flat face that does not hold its axis: a half disc cut off lower
    let o = Outline::Bent { start: [-8.0, -6.0], sides: vec![Side::Line([8.0, -6.0]), Side::Arc { to: [-8.0, -6.0], center: [0.0, 0.0], ccw: true }] };
    let b = prism(&o, &[], 9.0).unwrap();
    let e = edges(&b, |p| at(p[2], 9.0)).into_iter().find(|e| matches!(b.edges[e.0 as usize], Edge::Arc { .. })).unwrap();
    let (m, g) = good(&b, &[e], 1.0, "arc_with_slanted_ends");
    assert_eq!(kinds(&m), "k");
    // at the depth t under the top the disc has the radius q = 10 - (1 - t), cut off at y = -6: the area lost there is that of two discs
    let area = |q: f64| q * q * (PI - (6.0 / q).acos()) + 6.0 * (q * q - 36.0).sqrt();
    let n = 2000;
    let sum: f64 = (0..=n).map(|i| { let q = 9.0 + i as f64 / n as f64; let w = if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }; w * (area(10.0) - area(q)) }).sum::<f64>() / (3 * n) as f64;
    near(g, -sum, 1e-7);
}

// ---------------------------------------------------------------- no closed form: splines

/// a big block over the plane through (0, 0, z) that leans by `a` about the x axis
fn over_plane(z: f64, a: f64) -> Body {
    let (s, c) = a.sin_cos();
    let b = moved(&prism(&rect(200.0, 200.0), &[], 100.0).unwrap(), [-100.0, -100.0, 0.0]);
    b.placed([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]).unwrap()
}

#[test]
fn free_edges_as_splines() {
    let slanted = |b: &Body| -> Vec<EdgeId> { (0..b.edges.len() as u32).map(EdgeId).filter(|e| matches!(b.edges[e.0 as usize], Edge::Ellipse { .. } | Edge::EllipseArc { .. })).collect() };
    let whole = prism(&circle(0.0, 0.0, 10.0), &[], 40.0).unwrap();
    for (a, s) in [(10.0f64, 2.0), (35.0, 1.0), (35.0, 3.0)] {
        // a pin cut off at a slant: two tolerances, and the change against the room integrated apart
        let one = combine(&whole, &over_plane(20.0, a.to_radians()), Combine::Cut).unwrap();
        let (m, g) = good(&one, &slanted(&one)[..1], s, &format!("slanted_pin_{a}_s{s}"));
        assert_eq!(kinds(&m), "s");
        near(g, m.fits[0].grown, 1e-5);
        let rough = chamfer_with(&one, &slanted(&one)[..1], s, true, 1e-4).unwrap();
        near(volume(&rough.chamfered.body), volume(&m.chamfered.body), 1e-2);
        // the same pin in pieces, with a wall for every piece: the lines between them lean against the sections
        for cuts in [vec![0.0, 90.0, 180.0, 270.0], vec![20.0, 130.0, 260.0]] {
            let b = combine(&prism(&pieces(10.0, &cuts), &[], 40.0).unwrap(), &over_plane(20.0, a.to_radians()), Combine::Cut).unwrap();
            let (p, _) = good(&b, &slanted(&b)[..1], s, &format!("slanted_pin_{a}_s{s}_in_{}", cuts.len()));
            assert!(p.edges.len() == slanted(&b).len() && p.edges.len() > 1);
            near(volume(&p.chamfered.body), volume(&m.chamfered.body), 2e-5);
        }
    }
    // a round hole across a round bar: a closed edge on two cylinders
    let bar = prism(&circle(0.0, 0.0, 10.0), &[], 40.0).unwrap();
    let across = prism(&circle(0.0, 0.0, 4.0), &[], 40.0).unwrap().placed([-20.0, 0.0, 20.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap();
    match combine(&bar, &across, Combine::Cut) {
        Err(x) => println!("cross hole: {x}"),
        Ok(b) => {
            let e: Vec<EdgeId> = (0..b.edges.len() as u32).map(EdgeId).filter(|e| matches!(b.edges[e.0 as usize], Edge::Spline { .. })).collect();
            let (m, g) = good(&b, &e[..1], 0.8, "cross_hole");
            near(g, m.fits.iter().map(|f| f.grown).sum(), 1e-5);
        }
    }
}

/// a rounded rectangle with draft: at the height 0 w x d with corners of radius c about fixed axes, at the height h all
/// walls moved in by h tan(draft). Flat walls and cones, built by hand
fn drafted(w: f64, d: f64, c: f64, h: f64, draft: f64) -> Body {
    let mut b = Body::empty();
    let axes = [[w - c, c], [w - c, d - c], [c, d - c], [c, c]];
    let up = [0.0, 0.0, 1.0];
    let radius = [c, c - h * draft.tan()];
    // corner k: from the angle 90 (k - 1) to 90 k degrees; its two points on both levels
    let dir = |q: i32| [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]][q.rem_euclid(4) as usize];
    for l in 0..2 {
        for k in 0..4 {
            for q in 0..2 {
                let u = dir(k + q - 1);
                b.vertices.push([axes[k as usize][0] + radius[l] * u[0], axes[k as usize][1] + radius[l] * u[1], h * l as f64]);
            }
        }
    }
    let v = |l: usize, i: usize| VertexId((8 * l + i % 8) as u32);
    // edges 0 to 7 below, 8 to 15 above (even: arcs, odd: lines), 16 to 23 upwards
    for l in 0..2 {
        for i in 0..8 {
            let (from, to) = (v(l, i), v(l, i + 1));
            b.edges.push(if i % 2 == 0 { Edge::Arc { from, to, center: [axes[i / 2][0], axes[i / 2][1], h * l as f64], axis: up, radius: radius[l] } } else { Edge::Line { from, to } });
        }
    }
    for i in 0..8 {
        b.edges.push(Edge::Line { from: v(0, i), to: v(1, i) });
    }
    let e = |i: usize| EdgeId(i as u32);
    let mut face = |surface: Surface, outer: Loop| b.faces.push(Face { surface, outward: true, outer, inner: vec![] });
    face(Surface::Plane { origin: [0.0, 0.0, h], normal: up }, (0..8).map(|i| (e(8 + i), false)).collect());
    face(Surface::Plane { origin: [0.0; 3], normal: [0.0, 0.0, -1.0] }, (0..8).rev().map(|i| (e(i), true)).collect());
    for i in 0..8 {
        let walls = vec![(e(i), false), (e(16 + (i + 1) % 8), false), (e(8 + i), true), (e(16 + i), true)];
        let (x, u) = (axes[i / 2], dir(i as i32 / 2));
        face(if i % 2 == 0 { Surface::Cone { origin: [x[0], x[1], 0.0], axis: [0.0, 0.0, -1.0], radius: c, half_angle: draft } } else { Surface::Plane { origin: [x[0] + c * u[0], x[1] + c * u[1], 0.0], normal: [u[0] * draft.cos(), u[1] * draft.cos(), draft.sin()] } }, walls);
    }
    b.check().unwrap();
    b
}

#[test]
fn a_chain_round_a_leaning_wall() {
    // flat walls and cones, the joints lie square to the rim. Top or bottom and wall meet at 90 degrees +- draft: the triangle
    // with both legs s, one inwards, the other along the wall: s cos(draft) up or down, s sin(draft) out or in
    let (w, d, c, h, draft, s) = (50.0, 30.0, 8.0, 15.0, 10.0f64.to_radians(), 2.0);
    let b = drafted(w, d, c, h, draft);
    for (name, l, first) in [("top", 1.0, EdgeId(8)), ("bottom", 0.0, EdgeId(0))] {
        let (m, g) = good(&b, &[first], s, &format!("draft_{name}"));
        assert!(m.edges.len() == 8 && kinds(&m) == "kp");
        let r = c - l * h * draft.tan();
        let straight = 2.0 * (w - 2.0 * c) + 2.0 * (d - 2.0 * c);
        let k = 2.0 * l - 1.0;
        near(g, -(s * s * draft.cos() / 2.0 * straight + turned([[r, 0.0], [r - s, 0.0], [r + k * s * draft.sin(), s * draft.cos()]], 2.0 * PI)), 1e-8);
    }
    // under a slanted roof the lines between the walls lean, and the walls bend differently on both sides of them: refused by name
    let b = combine(&moved(&prism(&round_rect(40.0, 24.0, 7.0), &[], 40.0).unwrap(), [-20.0, -12.0, 0.0]), &over_plane(20.0, 0.3), Combine::Cut).unwrap();
    let e = (0..b.edges.len() as u32).map(EdgeId).find(|e| matches!(b.edges[e.0 as usize], Edge::EllipseArc { .. })).unwrap();
    println!("slanted roof: {:?}", chamfer_with(&b, &[e], 2.0, true, TOL).map(|m| m.edges));
}

// ---------------------------------------------------------------- refusals

#[test]
fn refusals_by_name() {
    let b = prism(&rect(40.0, 30.0), &[], 5.0).unwrap();
    let why = |b: &Body, e: &[EdgeId], s: f64| chamfer_with(b, e, s, true, TOL).unwrap_err();
    let e = on_x(&b, 0.0, 5.0);
    for s in [5.0, 6.0, 29.0, 200.0] {
        let x = why(&b, &[e], s);
        assert!(matches!(x.why, Refusal::RadiusTooLarge | Refusal::NeighbourTooShort) && x.edge == Some(e), "{x}");
    }
    assert_eq!(why(&b, &[e], 0.0).why, Refusal::NotPositive);
    assert_eq!(why(&b, &[e], f64::NAN).why, Refusal::NotFinite);
    assert_eq!(why(&b, &[EdgeId(99)], 1.0).why, Refusal::NoSuchEdge);
    assert_eq!(why(&b, &[e, e], 1.0).why, Refusal::EdgeRepeated);
    let up = upright(&b)[0];
    let on = (0..12).map(EdgeId).find(|x| *x != up && { let (p, q) = (b.edge_ends(*x, false), b.edge_ends(up, false)); p.0 == q.0 || p.1 == q.0 || p.0 == q.1 || p.1 == q.1 }).unwrap();
    assert_eq!(why(&b, &[up, on], 1.0).why, Refusal::EdgesShareVertex);
    let s = |x| chamfer_sized(&b, &[e], x, true, TOL).unwrap_err().why;
    assert_eq!(s(ChamferSize::Angle(1.0, PI)), Refusal::EdgeAngle);
    assert_eq!(s(ChamferSize::Angle(1.0, FRAC_PI_2)), Refusal::EdgeAngle);
    assert_eq!(s(ChamferSize::Two(1.0, -1.0)), Refusal::NotPositive);
    // a hole in the way, on the face; a wall in the way, over it
    let holed = prism(&rect(40.0, 30.0), &[circle(20.0, 5.0, 2.0)], 5.0).unwrap();
    assert_eq!(why(&holed, &[on_x(&holed, 0.0, 5.0)], 3.5).why, Refusal::RadiusTooLarge);
    // the rim of a pin may not reach its axis
    let pin = prism(&circle(0.0, 0.0, 3.0), &[], 20.0).unwrap();
    assert!(matches!(why(&pin, &[EdgeId(0)], 3.0).why, Refusal::RadiusTooLarge));
    assert!(matches!(why(&pin, &[EdgeId(0)], 4.0).why, Refusal::RadiusTooLarge));
    // nothing named, nothing done
    assert_eq!(chamfer(&b, &[], 1.0).unwrap().body, b);
}

// ---------------------------------------------------------------- the ladder

fn made() -> Vec<(String, Body)> {
    let mut boss = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    boss.boss(FaceId(0), &circle(30.0, 30.0, 12.0), 15.0).unwrap();
    let mut square = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    square.boss(FaceId(0), &common::square(20.0, 20.0, 20.0), 15.0).unwrap();
    vec![
        ("01 box".into(), prism(&rect(40.0, 30.0), &[], 20.0).unwrap()),
        ("02 wedge (three sided prism)".into(), prism(&Outline::Path(vec![[0.0, 0.0], [60.0, 0.0], [20.0, 35.0]]), &[], 30.0).unwrap()),
        ("03 L".into(), prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [10.0, 10.0], [10.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap()),
        ("04 stair".into(), prism(&Outline::Path(vec![[0.0, 0.0], [60.0, 0.0], [60.0, 10.0], [40.0, 10.0], [40.0, 20.0], [20.0, 20.0], [20.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap()),
        ("05 six sided prism".into(), prism(&Outline::Path((0..6).map(|i| { let a = f64::from(i) * PI / 3.0; [20.0 * a.cos(), 20.0 * a.sin()] }).collect()), &[], 15.0).unwrap()),
        ("06 pin (cylinder)".into(), prism(&circle(0.0, 0.0, 10.0), &[], 30.0).unwrap()),
        ("07 plate with a round hole".into(), prism(&rect(60.0, 40.0), &[circle(30.0, 20.0, 8.0)], 10.0).unwrap()),
        ("08 plate with a square hole".into(), prism(&rect(60.0, 40.0), &[common::square(20.0, 10.0, 20.0)], 10.0).unwrap()),
        ("09 plate with a round boss".into(), boss),
        ("10 plate with a square boss".into(), square),
        ("11 stepped shaft (revolved)".into(), revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [15.0, 20.0], [15.0, 50.0], [8.0, 50.0], [8.0, 70.0], [0.0, 70.0]]).unwrap()),
        ("12 cone frustum (revolved)".into(), revolve(&[[0.0, 0.0], [20.0, 0.0], [10.0, 30.0], [0.0, 30.0]]).unwrap()),
    ]
}

/// a chamfer of 1 mm on every edge, one edge at a time, of the made bodies and of the STEP files in CHAMFER_LADDER_DIRS (folders
/// with `:` between them); a chain counts for all its edges. As in the fillet ladder: at most 80 edges of a body, 3 bodies of a
/// file, CHAMFER_LADDER_SEC (40) seconds for a body. Every result is checked, measured, written, read back and meshed: WRONG where
/// that does not agree. CHAMFER_LADDER=<out file>, CHAMFER_LADDER_PART=k/n: every n-th body from the k-th on,
/// CHAMFER_LADDER_ONLY: part of a name, CHAMFER_LADDER_SIZE (1). It fails only for WRONG and PANIC
#[test]
#[ignore = "long: run with CHAMFER_LADDER_DIRS and CHAMFER_LADDER"]
fn ladder() {
    let env = |k: &str| std::env::var(k).ok();
    let number = |k: &str, d: f64| env(k).and_then(|x| x.parse().ok()).unwrap_or(d);
    let (seconds, size) = (number("CHAMFER_LADDER_SEC", 40.0), number("CHAMFER_LADDER_SIZE", 1.0));
    let mut rungs: Vec<(String, Body, f64)> = made().into_iter().map(|(n, b)| (n, b, 2e-6)).collect();
    for dir in env("CHAMFER_LADDER_DIRS").unwrap_or_default().split(':').filter(|d| !d.is_empty()) {
        let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("step") || e.eq_ignore_ascii_case("stp"))).map(|p| (std::fs::metadata(&p).map_or(0, |m| m.len()), p)).collect();
        files.sort();
        for (kb, p) in files {
            let name = format!("{} ({} kB)", p.file_name().unwrap().to_string_lossy(), kb / 1024);
            if env("CHAMFER_LADDER_ONLY").is_some_and(|only| !name.contains(only.split(" solid").next().unwrap())) {
                continue;
            }
            let Ok(m) = read_step(&std::fs::read(&p).unwrap()) else { continue };
            for (i, s) in m.solids.iter().enumerate().take(3) {
                rungs.push((format!("{name} solid {} of {}", i + 1, m.solids.len()), s.body.clone(), (2.0 * m.max_gap).max(m.uncertainty).max(2e-6)));
            }
        }
    }
    if let Some((k, n)) = env("CHAMFER_LADDER_PART").and_then(|p| p.split_once('/').map(|(a, b)| (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()))) {
        rungs = rungs.into_iter().skip(k).step_by(n).collect();
    }
    if let Some(only) = env("CHAMFER_LADDER_ONLY") {
        rungs.retain(|x| x.0.contains(&only));
    }
    let (mut text, mut wrong) = (String::new(), Vec::new());
    let mut total: BTreeMap<String, usize> = BTreeMap::new();
    for (name, b, unc) in &rungs {
        let n = b.edges.len();
        let t0 = std::time::Instant::now();
        let (mut here, mut known): (BTreeMap<String, usize>, BTreeMap<u32, String>) = Default::default();
        let mut tried = 0;
        for e in (0..n as u32).step_by(n.div_ceil(80).max(1)) {
            if t0.elapsed().as_secs_f64() > seconds {
                break;
            }
            tried += 1;
            if !known.contains_key(&e) {
                let t1 = std::time::Instant::now();
                let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| chamfer_with(b, &[EdgeId(e)], size, true, TOL)));
                let took = t1.elapsed().as_secs_f64();
                let (word, all) = match made {
                    Err(_) => {
                        wrong.push(format!("PANIC {name} edge {e}"));
                        ("PANIC".to_string(), vec![EdgeId(e)])
                    }
                    Ok(Err(x)) => {
                        if matches!(x.why, Refusal::FilletUnproven) {
                            writeln!(text, "UNPROVEN {name} edge {e}").unwrap();
                        }
                        (format!("{:?}", x.why), tangent_chain(b, EdgeId(e)).unwrap_or(vec![EdgeId(e)]))
                    }
                    Ok(Ok(m)) => {
                        let f = &m.chamfered.body;
                        let v = f.volume_closed().map_or(f64::NAN, |x| x.value);
                        let back = read_step(write_step(std::slice::from_ref(f), "x", *unc).as_bytes()).ok().and_then(|x| x.solids[0].body.volume_closed().ok()).map(|x| x.value);
                        let mesh = f.mesh_checked(0.01).map(|m| mesh_volume(&m));
                        if !(f.check().is_ok() && back.is_some_and(|x| rel(x, v) < 1e-6) && mesh.as_ref().is_ok_and(|x| rel(*x, v) < 2e-2)) {
                            wrong.push(format!("WRONG {name} edge {e}: read back {back:?} mesh {mesh:?} volume {v}"));
                        }
                        let k = kinds(&m);
                        let how = if m.edges.len() > 1 { "chain" } else { "alone" };
                        (format!("ok {how}{}{}", if k.contains('s') { " spline" } else { "" }, if m.chamfered.warnings.is_empty() { "" } else { " +FlatEnd" }), m.edges)
                    }
                };
                if took > 10.0 {
                    writeln!(text, "SLOW {name} edge {e}: {took:.1} s, {} edges: {word}", all.len()).unwrap();
                }
                known.extend(all.iter().map(|x| (x.0, word.clone())));
                known.entry(e).or_insert(word);
            }
            let k = known[&e].clone();
            *here.entry(k.clone()).or_default() += 1;
            *total.entry(k).or_default() += 1;
        }
        let k: Vec<String> = here.iter().map(|(k, c)| format!("{k} {c}")).collect();
        writeln!(text, "{name}\tfaces {}\tedges {n}\ttried {tried}\t{:.1}s\t{}", b.faces.len(), t0.elapsed().as_secs_f64(), k.join(", ")).unwrap();
        if let Some(out) = env("CHAMFER_LADDER") {
            std::fs::write(out, &text).unwrap();
        }
    }
    for w in &wrong {
        writeln!(text, "{w}").unwrap();
    }
    writeln!(text, "TOTAL\t{}", total.iter().map(|(k, c)| format!("{k} {c}")).collect::<Vec<_>>().join(", ")).unwrap();
    match env("CHAMFER_LADDER") {
        Some(out) => std::fs::write(out, &text).unwrap(),
        None => println!("{text}"),
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
