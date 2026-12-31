//! Which exact surfaces a net is made of (src/mesh_surfaces.rs). THE TRUTH COMES FROM THE BODIES: they are built here with known faces, turned
//! into triangles, their coordinates rounded to a grid as files have them, read back; then every triangle knows its true face.
//! SURFACES_SHOW=1 prints the tables.
mod common;
use cadaster_kernel::{combine_any, Combine, fillet_with, find_surfaces, find_surfaces_unless, loft, prism, revolve_outline, Body, EdgeId, Joining, LoftAsk, Net, NetSurfaces, Outline, RegularAsk, Section, Side, Span, Surface, SurfaceAsk, Vec3, GENERAL_TOLERANCE};

type P2 = [f64; 2];
type V3 = Vec3;

const ASK: SurfaceAsk = SurfaceAsk { within: None, bend_deg: 40.0 };

fn show() -> bool {
    std::env::var_os("SURFACES_SHOW").is_some()
}

fn dot(a: V3, b: V3) -> f64 {
    (0..3).map(|k| a[k] * b[k]).sum()
}
fn sub(a: V3, b: V3) -> V3 {
    [0, 1, 2].map(|k| a[k] - b[k])
}
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}

// ---------------------------------------------------------------- the bodies

/// lines and arcs from corner to corner; an arc: its middle and whether it turns left
fn bent(start: P2, sides: &[(P2, Option<(P2, bool)>)]) -> Outline {
    Outline::Bent { start, sides: sides.iter().map(|(to, a)| match a { None => Side::Line(*to), Some((c, ccw)) => Side::Arc { to: *to, center: *c, ccw: *ccw } }).collect() }
}

/// the upright edges rounded with `side`, then all others with 3: the corners are pieces of rings
fn rounded_block(side: f64) -> Body {
    let b = prism(&common::rect(40.0, 30.0), &[], 20.0).unwrap();
    let upright = |b: &Body, yes: bool| -> Vec<EdgeId> {
        (0..b.edges.len() as u32).map(EdgeId).filter(|e| { let (x, y) = b.edge_ends(*e, false); let z = [x, y].map(|v| b.vertices[v.0 as usize][2]); (z[0] != z[1]) == yes }).collect()
    };
    let b = fillet_with(&b, &upright(&b, true), side, GENERAL_TOLERANCE, true).unwrap().filleted.body;
    fillet_with(&b, &upright(&b, false), 3.0, GENERAL_TOLERANCE, true).unwrap().filleted.body
}

/// a cylinder that runs smoothly into two half balls
fn rod() -> Body {
    revolve_outline(&bent([0.0, 0.0], &[([6.0, 6.0], Some(([0.0, 6.0], true))), ([6.0, 26.0], None), ([0.0, 32.0], Some(([0.0, 26.0], true))), ([0.0, 0.0], None)])).unwrap()
}

/// a round plate, a post on it, a fillet of 4 at its foot
fn post() -> Body {
    revolve_outline(&bent([0.0, 0.0], &[([30.0, 0.0], None), ([30.0, 5.0], None), ([14.0, 5.0], None), ([10.0, 9.0], Some(([14.0, 9.0], false))), ([10.0, 25.0], None), ([0.0, 25.0], None), ([0.0, 0.0], None)])).unwrap()
}

fn cone() -> Body {
    revolve_outline(&bent([0.0, 0.0], &[([20.0, 0.0], None), ([8.0, 30.0], None), ([0.0, 30.0], None), ([0.0, 0.0], None)])).unwrap()
}

fn ball() -> Body {
    revolve_outline(&bent([0.0, -15.0], &[([0.0, 15.0], Some(([0.0, 0.0], true))), ([0.0, -15.0], None)])).unwrap()
}

fn ring() -> Body {
    revolve_outline(&bent([26.0, 0.0], &[([14.0, 0.0], Some(([20.0, 0.0], true))), ([26.0, 0.0], Some(([20.0, 0.0], true)))])).unwrap()
}

/// a plate with a slot through it
fn slot() -> Body {
    let hole = bent([13.0, 10.0], &[([37.0, 10.0], None), ([37.0, 20.0], Some(([37.0, 15.0], true))), ([13.0, 20.0], None), ([13.0, 10.0], Some(([13.0, 15.0], true)))]);
    prism(&common::rect(50.0, 30.0), &[hole], 8.0).unwrap()
}

/// two arcs of radius 10 and 14 that run into each other, closed by straight sides
fn two_cylinders() -> Body {
    // about (0, 0) with 10 from 0 to 90 degrees, then about (0, -4) with 14 from 90 to 170 degrees
    let a = 170f64.to_radians();
    let end = [14.0 * a.cos(), -4.0 + 14.0 * a.sin()];
    prism(&bent([10.0, 0.0], &[([0.0, 10.0], Some(([0.0, 0.0], true))), (end, Some(([0.0, -4.0], true))), ([end[0], -20.0], None), ([10.0, -20.0], None), ([10.0, 0.0], None)]), &[], 30.0).unwrap()
}

/// a loft of three different sections: no wall of it is an exact round surface
fn free_loft() -> Body {
    let level = |o: Outline, z: f64| Section { outline: o, origin: [0.0, 0.0, z], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0] };
    let round = |w: f64, h: f64, r: f64| {
        let (a, b) = (w / 2.0, h / 2.0);
        bent([-a + r, -b], &[([a - r, -b], None), ([a, -b + r], Some(([a - r, -b + r], true))), ([a, b - r], None), ([a - r, b], Some(([a - r, b - r], true))), ([-a + r, b], None), ([-a, b - r], Some(([-a + r, b - r], true))), ([-a, -b + r], None), ([-a + r, -b], Some(([-a + r, -b + r], true)))])
    };
    let s = [level(round(40.0, 30.0, 6.0), 0.0), level(Outline::Circle { center: [2.0, 0.0], radius: 14.0 }, 18.0), level(round(30.0, 36.0, 12.0), 40.0)];
    loft(&s, &LoftAsk { between: Joining::Smooth, by_length: true, ties: vec![] }).unwrap().body
}

// ---- bodies that were never looked at while the rules were made

/// a barrel: an arc turned about an axis on its hollow side, flat ends
fn barrel() -> Body {
    // the arc of radius 50 about (-35, 15) from (r, 0) to (r, 30)
    let r = -35.0 + (50.0f64 * 50.0 - 15.0 * 15.0).sqrt();
    revolve_outline(&bent([0.0, 0.0], &[([r, 0.0], None), ([r, 30.0], Some(([-35.0, 15.0], true))), ([0.0, 30.0], None), ([0.0, 0.0], None)])).unwrap()
}

fn six_sides() -> Body {
    prism(&Outline::Path((0..6).map(|k| { let a = f64::from(k) * std::f64::consts::TAU / 6.0; [12.0 * a.cos(), 12.0 * a.sin()] }).collect()), &[], 9.0).unwrap()
}

/// a plate whose edge is bevelled by 10 degrees: flat faces that meet at a small angle
fn bevelled() -> Body {
    let d = 8.0 * 10f64.to_radians().tan();
    prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [32.0, 10.0 + d], [8.0, 10.0 + d], [0.0, 10.0]]), &[], 25.0).unwrap()
}

/// a round bar with another one of a smaller radius through it
fn cross() -> Body {
    let bar = |r: f64, l: f64| prism(&Outline::Circle { center: [0.0, 0.0], radius: r }, &[], l).unwrap();
    let a = bar(10.0, 60.0);
    let b = bar(6.0, 50.0).placed([-25.0, 0.0, 30.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap();
    combine_any(&a, &b, Combine::Fuse).unwrap().body
}

/// the free loft with a round hole through its free walls
fn drilled_loft() -> Body {
    let b = prism(&Outline::Circle { center: [0.0, 0.0], radius: 4.0 }, &[], 80.0).unwrap().placed([-40.0, 0.0, 20.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap();
    combine_any(&free_loft(), &b, Combine::Cut).unwrap().body
}

/// a wall over an ellipse
fn oval() -> Body {
    let v = Span::ellipse([0.0; 2], [20.0, 0.0], [0.0, 11.0], 0.0, std::f64::consts::TAU);
    prism(&Outline::Bent { start: v[0].start(), sides: v.into_iter().map(Side::Curve).collect() }, &[], 15.0).unwrap()
}

/// so that no wall stands along an axis
fn leaning(b: &Body) -> Body {
    let (a, c) = (0.31f64, 0.52f64);
    let (x, y) = ([a.cos(), a.sin(), 0.0], [-a.sin() * c.cos(), a.cos() * c.cos(), c.sin()]);
    let z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
    b.placed([3.7, -2.9, 1.3], x, y, z).unwrap()
}

// ---------------------------------------------------------------- the file and the comparison

/// the triangles as a file has them (32 bits, rounded to a grid), and the face of the body each came from
/// `chord` above 0: long triangles as far as the surface allows; below 0: even ones with sides of -chord
fn as_file(b: &Body, chord: f64, grid: f64) -> (Net, Vec<u32>) {
    let m = if chord > 0.0 { b.mesh_checked(chord).unwrap() } else { b.mesh_regular(&RegularAsk { chord: 0.01, edge: -chord, grade: 2.0 }).unwrap().0 };
    let put = |v: f64| f64::from(if grid > 0.0 { (v / grid).round() * grid } else { v } as f32) + 0.0;
    let tris: Vec<[V3; 3]> = m.triangles.iter().map(|t| t.map(|k| m.points[k as usize].map(put))).collect();
    let faces = tris.iter().zip(&m.face_of).filter(|(t, _)| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]).map(|x| *x.1).collect();
    (Net::welded(tris.into_iter()), faces)
}

fn kind(s: &Option<Surface>) -> &'static str {
    match s {
        None => "free",
        Some(Surface::Plane { .. }) => "plane",
        Some(Surface::Cylinder { .. }) => "cylinder",
        Some(Surface::Cone { .. }) => "cone",
        Some(Surface::Sphere { .. }) => "sphere",
        Some(Surface::Torus { .. }) => "torus",
        Some(_) => "other",
    }
}

/// how far the numbers of two surfaces of one kind lie apart (mm; directions as the sine times 10 mm)
fn apart(a: &Surface, b: &Surface) -> f64 {
    let way = |x: V3, y: V3| 10.0 * (1.0 - dot(x, y).powi(2)).max(0.0).sqrt();
    let from_axis = |p: V3, o: V3, d: V3| { let q = sub(p, o); let z = dot(q, d); len([0, 1, 2].map(|k| q[k] - z * d[k])) };
    match (a, b) {
        (Surface::Plane { origin: o, normal: n }, Surface::Plane { origin: p, normal: m }) => way(*n, *m).max(dot(sub(*o, *p), *m).abs()),
        (Surface::Cylinder { origin: o, axis: d, radius: r }, Surface::Cylinder { origin: p, axis: e, radius: q }) => way(*d, *e).max(from_axis(*o, *p, *e)).max((r - q).abs()),
        (Surface::Sphere { origin: o, radius: r, .. }, Surface::Sphere { origin: p, radius: q, .. }) => len(sub(*o, *p)).max((r - q).abs()),
        (Surface::Torus { origin: o, axis: d, major: r, minor: s }, Surface::Torus { origin: p, axis: e, major: q, minor: t }) => way(*d, *e).max(len(sub(*o, *p))).max((r - q).abs()).max((s - t).abs()),
        (Surface::Cone { origin: o, axis: d, radius: r, half_angle: h }, Surface::Cone { origin: p, axis: e, radius: q, half_angle: g }) => {
            // the radius of the true cone at the middle of the found one
            let z = dot(sub(*o, *p), *e);
            way(*d, *e).max(from_axis(*o, *p, *e)).max((r - (q + z * g.tan())).abs()).max(10.0 * (h - g).abs())
        }
        _ => f64::MAX,
    }
}

struct Seen {
    /// for every true face: kind, found kind, the share of its area with the main patch, how far the numbers are off
    faces: Vec<(&'static str, &'static str, f64, f64)>,
    /// parts of the whole area: with a patch of a wrong kind (free counts apart), free
    wrong: f64,
    free: f64,
    /// true face, found kind, area: what went to a wrong kind
    mixed: Vec<(usize, &'static str, f64)>,
    found: NetSurfaces,
    took: f64,
}

fn compare(b: &Body, chord: f64, grid: f64) -> Seen {
    let (n, face_of) = as_file(b, chord, grid);
    let t0 = std::time::Instant::now();
    let r = find_surfaces(&n, &ASK);
    let took = t0.elapsed().as_secs_f64();
    assert_eq!(r.patch_of.len(), n.triangles.len());
    let area = |t: usize| { let [a, b, c] = n.corners(t); let (u, v) = (sub(b, a), sub(c, a)); len([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]) / 2.0 };
    let truth = |f: usize| match &b.faces[f].surface { Surface::Spline(_) | Surface::Screw { .. } => None, s => Some(s.clone()) };
    let (mut wrong, mut free, mut all) = (0.0, 0.0, 0.0);
    let mut mixed = vec![];
    let mut on = vec![std::collections::HashMap::<u32, f64>::new(); b.faces.len()];
    for t in 0..n.triangles.len() {
        let (f, k, a) = (face_of[t] as usize, r.patch_of[t], area(t));
        *on[f].entry(k).or_default() += a;
        all += a;
        let (x, y) = (kind(&truth(f)), kind(&r.patches[k as usize].surface));
        if y == "free" { free += a } else if x != y { wrong += a; mixed.push((f, y, a)) }
    }
    let faces = on.iter().enumerate().map(|(f, m)| {
        let whole: f64 = m.values().sum();
        let (k, a) = m.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|x| (*x.0, *x.1)).unwrap();
        let s = &r.patches[k as usize].surface;
        (kind(&truth(f)), kind(s), a / whole, truth(f).zip(s.as_ref()).map_or(0.0, |(t, s)| apart(s, &t)))
    }).collect();
    Seen { faces, wrong: wrong / all, free: free / all, mixed, took, found: r }
}

fn told(name: &str, s: &Seen) {
    if !show() {
        return;
    }
    let n = &s.found.noise;
    println!("{name}: {} triangles, {} patches; grid {:?} flat {:?} within {:.5}; wrong kind {:.3} %, free {:.3} %, {:.2} s", s.found.patch_of.len(), s.found.patches.len(), n.grid, n.flat, n.within, 100.0 * s.wrong, 100.0 * s.free, s.took);
    for f in &s.faces {
        println!("    {:9} found {:9} {:5.1} % of it, numbers off {:.5}", f.0, f.1, 100.0 * f.2, f.3);
    }
    if std::env::var_os("ONE").is_some() { for p in &s.found.patches { println!("PATCH {} area {:.2} tris {} pts {} most {:.5} mean {:.5} {:?}", kind(&p.surface), p.area, p.triangles, p.points, p.most, p.mean, p.surface); } }
    if std::env::var_os("ONE").is_some() { println!("{:?}", s.mixed); }
}

fn bodies() -> Vec<(&'static str, Body)> {
    vec![("rounded block", rounded_block(8.0)), ("block with small rings", rounded_block(4.0)), ("rod with round ends", rod()), ("post with a fillet", post()), ("cone", cone()), ("ball", ball()), ("ring", ring()), ("slot", slot()), ("two cylinders", two_cylinders())]
}

/// every combination; what is wrong
fn faults(bodies: Vec<(&'static str, Body)>, grids: &[f64], chords: &[f64]) -> Vec<String> {
    let mut bad = vec![];
    for (name, b) in bodies {
        for (pose, b) in [("", b.clone()), (" leaning", leaning(&b))] {
            for &grid in grids {
                for &chord in chords {
                    let s = compare(&b, chord, grid);
                    let name = format!("{name}{pose}, grid {grid}, chord {chord}");
                    told(&name, &s);
                    // the numbers: a grid of 0.01 mm leaves them known to about 0.15 mm on small rounds. Where a round runs smoothly into its
                    // neighbour the two lie nearer to each other than the grid for a strip on both sides: up to 6 % of a round of radius 3
                    let (off, share) = (0.02 + 15.0 * grid, if grid > 0.005 { 0.88 } else { 0.97 });
                    for f in &s.faces {
                        if f.0 != f.1 || f.2 < share || f.3 > off {
                            bad.push(format!("{name}: {f:?}"));
                        }
                    }
                    if s.wrong > 0.01 {
                        bad.push(format!("{name}: wrong {}", s.wrong));
                    }
                }
            }
        }
    }
    bad
}

fn none(bad: Vec<String>) {
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
}

/// a regular shape with n sides, as planes and cylinders are counted in it
fn sides(n: usize, bend_deg: f64) -> (usize, usize) {
    let b = prism(&Outline::Path((0..n).map(|k| { let a = k as f64 * std::f64::consts::TAU / n as f64; [12.0 * a.cos(), 12.0 * a.sin()] }).collect()), &[], 9.0).unwrap();
    let r = find_surfaces(&as_file(&b, 0.05, 0.002).0, &SurfaceAsk { bend_deg, ..ASK });
    let of = |k: &str| r.patches.iter().filter(|p| kind(&p.surface) == k).count();
    (of("plane"), of("cylinder"))
}

#[test]
fn many_flat_sides_are_a_cylinder_unless_the_bend_says_otherwise() {
    assert_eq!([sides(6, 40.0), sides(8, 40.0), sides(12, 40.0), sides(12, 20.0)], [(8, 0), (10, 0), (2, 1), (14, 0)]);
}

#[test]
fn it_can_be_stopped_and_takes_a_tolerance_that_is_given() {
    let (n, _) = as_file(&cone(), 0.05, 0.002);
    assert!(find_surfaces_unless(&n, &ASK, &|| true).is_none());
    let r = find_surfaces(&n, &SurfaceAsk { within: Some(0.05), ..ASK });
    assert!(r.noise.given && r.noise.within == 0.05 && r.patches.len() == 3);
    assert!(find_surfaces(&Net::default(), &ASK).patches.is_empty());
}

/// chord below 0: even triangles
const ALL: (&[f64], &[f64]) = (&[0.0, 0.002, 0.01], &[0.05, 0.01, -1.0]);

#[test]
fn faces_are_found_with_their_kind_and_their_numbers() {
    none(faults(bodies(), &[0.002, 0.01], &[0.05]));
}

#[test]
#[ignore = "slow"]
fn every_face_is_found_with_its_kind_and_its_numbers_on_every_grid_and_net() {
    none(faults(bodies(), ALL.0, ALL.1));
}

#[test]
#[ignore = "slow"]
fn a_free_wall_is_free_and_no_pile_of_small_tori() {
    none(faults(vec![("loft", free_loft())], ALL.0, ALL.1));
}

#[test]
fn a_free_wall_is_free() {
    none(faults(vec![("loft", free_loft())], &[0.002], &[0.05]));
}

#[test]
#[ignore = "slow"]
fn bodies_that_were_not_looked_at_before() {
    none(faults(vec![("barrel", barrel()), ("six sides", six_sides()), ("bevelled plate", bevelled()), ("cross", cross()), ("drilled loft", drilled_loft()), ("oval", oval())], ALL.0, ALL.1));
}

#[test]
#[ignore = "one case to look at"]
fn one() {
    let v = std::env::var("ONE").unwrap(); let w: Vec<&str> = v.split(',').collect();
    let b = if w[0] == "loft" { free_loft() } else if w[0] == "oval" { oval() } else if w[0] == "barrel" { barrel() } else { bodies().into_iter().find(|b| b.0 == w[0]).unwrap().1 };
    let b = if w[1] == "l" { leaning(&b) } else { b };
    told(w[0], &compare(&b, w[2].parse().unwrap(), w[3].parse().unwrap()));
}
