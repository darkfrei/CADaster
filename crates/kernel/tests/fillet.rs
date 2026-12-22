// fillets (src/fillet.rs): straight edges between flat faces, circles between a flat face and a
// cylinder. Every volume is compared with a formula written down here on its own.
mod common;
use cadaster_kernel::{combine, edge_faces, fillet_edges, prism, read_step, revolve, write_step, Body, Combine, Edge, EdgeId, FaceId, FilletWarning, Filleted, Outline, Refusal, Surface, Vec3};
use common::{assert_closed, circle, mesh_volume, rect, rel};
use std::f64::consts::PI;

fn at(b: &Body, v: cadaster_kernel::VertexId) -> Vec3 {
    b.vertices[v.0 as usize]
}
fn dist(p: Vec3, q: Vec3) -> f64 {
    (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>().sqrt()
}
/// the straight edge with these two ends
fn line(b: &Body, p: Vec3, q: Vec3) -> EdgeId {
    let i = b.edges.iter().position(|e| match e {
        Edge::Line { from, to } => {
            let (x, y) = (at(b, *from), at(b, *to));
            dist(x, p) + dist(y, q) < 1e-6 || dist(x, q) + dist(y, p) < 1e-6
        }
        _ => false,
    });
    EdgeId(i.unwrap_or_else(|| panic!("no edge {p:?} {q:?}")) as u32)
}
fn ring(b: &Body, c: Vec3, r: f64) -> EdgeId {
    let i = b.edges.iter().position(|e| matches!(e, Edge::Circle { center, radius, .. } if dist(*center, c) < 1e-6 && (radius - r).abs() < 1e-6));
    EdgeId(i.expect("no such circle") as u32)
}
/// between the corner and the arc, for faces whose normals are `phi` apart
fn section(r: f64, phi: f64) -> f64 {
    r * r * ((phi / 2.0).tan() - phi / 2.0)
}
fn square_section(r: f64) -> f64 {
    r * r - PI * r * r / 4.0
}
fn dump(b: &Body, name: &str) {
    if std::env::var_os("FL57_DUMP").is_some() {
        std::fs::create_dir_all("/tmp/fl57").unwrap();
        std::fs::write(format!("/tmp/fl57/{name}.step"), write_step(std::slice::from_ref(b), name, 1e-7)).unwrap();
    }
}
/// closed, the expected volume, both meshers, written and read again
fn good(b: &Body, v: f64, name: &str) {
    b.check().unwrap();
    let got = b.volume_checked().unwrap();
    assert!(rel(got, v) < 1e-9, "{name}: {got} is not {v}");
    assert!(rel(b.volume(), v) < 1e-9, "{name}: old measure {}", b.volume());
    b.area_checked().unwrap();
    for m in [b.mesh_checked(0.01).unwrap(), b.mesh(0.01)] {
        assert_closed(&m);
        assert!(rel(mesh_volume(&m), v) < 3e-3, "{name}: mesh {}", mesh_volume(&m));
    }
    let text = write_step(std::slice::from_ref(b), name, 1e-7);
    let back = read_step(text.as_bytes()).unwrap();
    assert!(rel(back.solids[0].body.volume_checked().unwrap(), v) < 1e-9, "{name}: read again");
    dump(b, name);
}
fn faces_touch(f: &Filleted, r: f64) {
    for id in &f.faces {
        match &f.body.faces[id.0 as usize].surface {
            Surface::Cylinder { radius, .. } => assert_eq!(*radius, r),
            Surface::Torus { minor, .. } => assert_eq!(*minor, r),
            s => panic!("{s:?}"),
        }
    }
}
fn block() -> Body {
    prism(&rect(40.0, 30.0), &[], 20.0).unwrap()
}
const V: f64 = 24000.0;

#[test]
fn one_edge_of_a_box() {
    let b = block();
    let e = line(&b, [0.0, 0.0, 20.0], [40.0, 0.0, 20.0]);
    let q = edge_faces(&b, e).unwrap();
    assert!(q.convex && (q.angle - PI / 2.0).abs() < 1e-12);
    let f = fillet_edges(&b, &[e], 5.0).unwrap();
    assert!(f.warnings.is_empty());
    assert_eq!(f.faces, [FaceId(6)]);
    faces_touch(&f, 5.0);
    good(&f.body, V - square_section(5.0) * 40.0, "box_one");
    // what was there keeps its id and its surface
    for (x, y) in b.faces.iter().zip(&f.body.faces) {
        assert_eq!(x.surface, y.surface);
    }
    // every one of the twelve, one at a time
    for k in 0..12 {
        let (p, q) = b.edge_ends(EdgeId(k), false);
        let f = fillet_edges(&b, &[EdgeId(k)], 3.0).unwrap();
        good(&f.body, V - square_section(3.0) * dist(at(&b, p), at(&b, q)), &format!("box_edge_{k}"));
    }
}

#[test]
fn four_parallel_edges_and_all_twelve() {
    let b = block();
    let up: Vec<EdgeId> = [[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]].iter().map(|p| line(&b, [p[0], p[1], 0.0], [p[0], p[1], 20.0])).collect();
    let f = fillet_edges(&b, &up, 5.0).unwrap();
    assert_eq!(f.faces, [FaceId(6), FaceId(7), FaceId(8), FaceId(9)]);
    good(&f.body, V - 4.0 * square_section(5.0) * 20.0, "box_four");
    // nearly meeting, and meeting
    let v = V - 4.0 * square_section(14.99) * 20.0;
    good(&fillet_edges(&b, &up, 14.99).unwrap().body, v, "box_four_near");
    assert!(fillet_edges(&b, &up, 15.0).is_err());
    let all: Vec<EdgeId> = (0..12).map(EdgeId).collect();
    assert_eq!(fillet_edges(&b, &all, 2.0).err(), Some(Refusal::EdgesShareVertex));
}

fn ell() -> Body {
    prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [10.0, 10.0], [10.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap()
}

#[test]
fn inner_edge_of_an_l() {
    let b = ell();
    let e = line(&b, [10.0, 10.0, 0.0], [10.0, 10.0, 20.0]);
    let q = edge_faces(&b, e).unwrap();
    assert!(!q.convex && (q.angle - 1.5 * PI).abs() < 1e-12);
    let f = fillet_edges(&b, &[e], 5.0).unwrap();
    assert!(f.warnings.is_empty());
    good(&f.body, 600.0 * 20.0 + square_section(5.0) * 20.0, "ell_inner");
    // the inner one together with the outer one across from it
    let g = line(&b, [0.0, 0.0, 0.0], [0.0, 0.0, 20.0]);
    good(&fillet_edges(&b, &[e, g], 5.0).unwrap().body, 600.0 * 20.0, "ell_both");
}

#[test]
fn an_end_at_an_inside_corner_is_flat() {
    // the top edge of one inner wall: at the inner corner the top face turns away from it
    let b = ell();
    let e = line(&b, [10.0, 10.0, 20.0], [40.0, 10.0, 20.0]);
    let f = fillet_edges(&b, &[e], 3.0).unwrap();
    assert!(matches!(f.warnings.as_slice(), [FilletWarning::FlatEnd { edge, .. }] if *edge == e));
    good(&f.body, 600.0 * 20.0 - square_section(3.0) * 30.0, "ell_flat_end");
    // one foot edge of a square boss on a plate: filled, flat at both ends
    let mut p = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    p.boss(FaceId(0), &common::square(20.0, 20.0, 20.0), 15.0).unwrap();
    let e = line(&p, [20.0, 20.0, 10.0], [40.0, 20.0, 10.0]);
    let f = fillet_edges(&p, &[e], 4.0).unwrap();
    assert_eq!(f.warnings.len(), 2);
    good(&f.body, 36000.0 + 6000.0 + square_section(4.0) * 20.0, "boss_foot");
    // an upright edge of the boss runs into the plate: the plate gets the corner back
    let e = line(&p, [20.0, 20.0, 10.0], [20.0, 20.0, 25.0]);
    let f = fillet_edges(&p, &[e], 4.0).unwrap();
    assert!(f.warnings.is_empty());
    good(&f.body, 42000.0 - square_section(4.0) * 15.0, "boss_upright");
}

#[test]
fn wedge_with_60_and_120_degrees() {
    let s = 30.0 * 3f64.sqrt();
    // a rhombus: 60 degrees at the origin and across, 120 at the others
    let b = prism(&Outline::Path(vec![[0.0, 0.0], [60.0, 0.0], [90.0, s], [30.0, s]]), &[], 25.0).unwrap();
    let v = 60.0 * s * 25.0;
    let (sharp, blunt) = (line(&b, [0.0; 3], [0.0, 0.0, 25.0]), line(&b, [60.0, 0.0, 0.0], [60.0, 0.0, 25.0]));
    assert!((edge_faces(&b, sharp).unwrap().angle - PI / 3.0).abs() < 1e-12);
    assert!((edge_faces(&b, blunt).unwrap().angle - PI / 1.5).abs() < 1e-12);
    let (cs, cb) = (section(6.0, PI / 1.5) * 25.0, section(6.0, PI / 3.0) * 25.0);
    good(&fillet_edges(&b, &[sharp], 6.0).unwrap().body, v - cs, "wedge_60");
    good(&fillet_edges(&b, &[blunt], 6.0).unwrap().body, v - cb, "wedge_120");
    good(&fillet_edges(&b, &[blunt, sharp], 6.0).unwrap().body, v - cb - cs, "wedge_both");
}

/// a box cut by a plane: z <= 30 + kx x + ky y over 40 x 30
fn roof(kx: f64, ky: f64) -> Body {
    let b = prism(&rect(40.0, 30.0), &[], 200.0).unwrap();
    // a big box standing on the plane
    let n = [-kx, -ky, 1.0];
    let l = (kx * kx + ky * ky + 1.0).sqrt();
    let n = n.map(|v| v / l);
    let u = [n[2], 0.0, -n[0]];
    let lu = (u[0] * u[0] + u[2] * u[2]).sqrt();
    let u = u.map(|v| v / lu);
    let w = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]];
    let mut big = prism(&rect(400.0, 400.0), &[], 300.0).unwrap();
    let place = |p: Vec3| -> Vec3 { std::array::from_fn(|i| [0.0, 0.0, 30.0][i] + (p[0] - 200.0) * u[i] + (p[1] - 200.0) * w[i] + p[2] * n[i]) };
    let turn = |p: Vec3| -> Vec3 { std::array::from_fn(|i| p[0] * u[i] + p[1] * w[i] + p[2] * n[i]) };
    for v in &mut big.vertices {
        *v = place(*v);
    }
    for f in &mut big.faces {
        if let Surface::Plane { origin, normal } = &mut f.surface {
            (*origin, *normal) = (place(*origin), turn(*normal));
        }
    }
    combine(&b, &big, Combine::Cut).unwrap()
}

#[test]
fn slanted_end_faces() {
    for (i, (kx, ky)) in [(0.5, 0.0), (0.0, -0.4), (0.7, 0.3), (-0.6, 0.9), (3.0, 0.0)].into_iter().enumerate() {
        let b = roof(kx, ky);
        let v = 40.0 * 30.0 * (30.0 + 20.0 * kx + 15.0 * ky);
        let h = |x: f64, y: f64| 30.0 + kx * x + ky * y;
        assert!(rel(b.volume(), v) < 1e-12);
        let e = line(&b, [0.0, 0.0, 0.0], [0.0, 0.0, 30.0]);
        let f = fillet_edges(&b, &[e], 5.0).unwrap();
        assert_eq!(f.body.edges.iter().filter(|e| matches!(e, Edge::EllipseArc { .. })).count(), 1);
        // the centre of area of the section lies this far from both faces
        let c = 5.0 * (5.0 / 6.0 - PI / 4.0) / (1.0 - PI / 4.0);
        good(&f.body, v - square_section(5.0) * h(c, c), &format!("slant_{i}"));
        if i < 4 {
            let g = line(&b, [40.0, 30.0, 0.0], [40.0, 30.0, h(40.0, 30.0)]);
            good(&fillet_edges(&b, &[g, e], 5.0).unwrap().body, v - square_section(5.0) * (h(c, c) + h(40.0 - c, 30.0 - c)), &format!("slant_two_{i}"));
        }
        // the slanted edge itself at the top: its faces are not square to each other and its
        // ends stand oblique
        if kx != 0.0 && ky == 0.0 && kx < 1.0 {
            let t = line(&b, [0.0, 0.0, 30.0], [40.0, 0.0, h(40.0, 0.0)]);
            let f = fillet_edges(&b, &[t], 5.0).unwrap();
            let long = 40.0 * (1.0 + kx * kx).sqrt();
            // both ends lean the same way: the length is the same everywhere
            good(&f.body, v - square_section(5.0) * long, "slant_top");
        }
    }
}

#[test]
fn a_ball_that_rolls_over_the_far_edge() {
    // top edge of a box 20 high, radius 25: the side is used up, the round face ends in the bottom
    let b = block();
    let e = line(&b, [0.0, 0.0, 20.0], [40.0, 0.0, 20.0]);
    let f = fillet_edges(&b, &[e], 25.0).unwrap();
    let side = edge_faces(&b, e).unwrap().faces.into_iter().find(|f| *f != FaceId(0)).unwrap();
    assert_eq!(f.warnings, [FilletWarning::FaceUsedUp { edge: e, face: side }]);
    assert_eq!(f.faces, [side]);
    assert_eq!(f.body.faces.len(), 6);
    // the section goes 25 deep to a centre 5 under the bottom: x from 0 to the arc, over height
    let g = |z: f64| -> f64 { 25.0 * z - (z * (625.0 - z * z).sqrt() + 625.0 * (z / 25.0).asin()) / 2.0 };
    good(&f.body, V - (g(25.0) - g(5.0)) * 40.0, "used_up_outer");
    // the same way in: a step 5 high under a ball of 10
    let s = prism(&Outline::Path(vec![[0.0, 0.0], [50.0, 0.0], [50.0, 10.0], [20.0, 10.0], [20.0, 15.0], [0.0, 15.0]]), &[], 30.0).unwrap();
    let e = line(&s, [20.0, 10.0, 0.0], [20.0, 10.0, 30.0]);
    let f = fillet_edges(&s, &[e], 10.0).unwrap();
    assert!(matches!(f.warnings.as_slice(), [FilletWarning::FaceUsedUp { .. }]));
    let g = |z: f64| -> f64 { 10.0 * z - (z * (100.0 - z * z).sqrt() + 100.0 * (z / 10.0).asin()) / 2.0 };
    good(&f.body, (500.0 + 100.0) * 30.0 + (g(10.0) - g(5.0)) * 30.0, "used_up_inner");
    // slanted ends keep working
    let b = roof(0.0, 0.3);
    let e = line(&b, [40.0, 0.0, 0.0], [40.0, 0.0, 30.0]);
    let f = fillet_edges(&b, &[e], 35.0).unwrap();
    assert_eq!(f.warnings.len(), 1);
    f.body.check().unwrap();
    dump(&f.body, "used_up_slant");
    // so large that nothing sensible is left
    let b = block();
    let e = line(&b, [0.0, 0.0, 20.0], [40.0, 0.0, 20.0]);
    for r in [20.0, 30.0, 31.0, 100.0] {
        assert_eq!(fillet_edges(&b, &[e], r).err(), Some(Refusal::RadiusTooLarge), "{r}");
    }
}

#[test]
fn circles_of_a_boss_a_pin_and_a_hole() {
    let a = square_section(3.0);
    let c = 3.0 * (5.0 / 6.0 - PI / 4.0) / (1.0 - PI / 4.0);
    let way = |r: f64| 2.0 * PI * r;
    let mut p = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    p.boss(FaceId(0), &circle(30.0, 30.0, 10.0), 15.0).unwrap();
    let v = 36000.0 + PI * 100.0 * 15.0;
    let (rim, foot) = (ring(&p, [30.0, 30.0, 25.0], 10.0), ring(&p, [30.0, 30.0, 10.0], 10.0));
    assert!(edge_faces(&p, rim).unwrap().convex && !edge_faces(&p, foot).unwrap().convex);
    let f = fillet_edges(&p, &[rim], 3.0).unwrap();
    faces_touch(&f, 3.0);
    good(&f.body, v - a * way(10.0 - c), "rim");
    good(&fillet_edges(&p, &[foot], 3.0).unwrap().body, v + a * way(10.0 + c), "foot");
    let both = fillet_edges(&p, &[foot, rim], 3.0).unwrap();
    good(&both.body, v + a * (way(10.0 + c) - way(10.0 - c)), "rim_and_foot");
    // both mouths of a hole, the lower one from below, and the floor of a pocket
    let q = prism(&rect(60.0, 60.0), &[circle(30.0, 30.0, 10.0)], 10.0).unwrap();
    let v = 36000.0 - PI * 1000.0;
    let (up, low) = (ring(&q, [30.0, 30.0, 10.0], 10.0), ring(&q, [30.0, 30.0, 0.0], 10.0));
    good(&fillet_edges(&q, &[up], 3.0).unwrap().body, v - a * way(10.0 + c), "mouth");
    good(&fillet_edges(&q, &[low, up], 3.0).unwrap().body, v - 2.0 * a * way(10.0 + c), "mouths");
    let mut k = prism(&rect(60.0, 60.0), &[], 20.0).unwrap();
    k.pocket(FaceId(0), &circle(30.0, 30.0, 10.0), 12.0).unwrap();
    let floor = ring(&k, [30.0, 30.0, 8.0], 10.0);
    assert!(!edge_faces(&k, floor).unwrap().convex);
    good(&fillet_edges(&k, &[floor], 3.0).unwrap().body, 72000.0 - PI * 1200.0 + a * way(10.0 - c), "pocket_floor");
    // refused: up to the axis, higher than the wall, over the plate's side, both mouths meeting
    assert_eq!(fillet_edges(&p, &[rim], 10.0).err(), Some(Refusal::RadiusTooLarge));
    assert_eq!(fillet_edges(&p, &[foot], 15.0).err(), Some(Refusal::RadiusTooLarge));
    assert_eq!(fillet_edges(&p, &[foot], 20.0).err(), Some(Refusal::RadiusTooLarge));
    assert_eq!(fillet_edges(&q, &[low, up], 5.0).err(), Some(Refusal::RadiusTooLarge));
    good(&fillet_edges(&p, &[rim], 9.9).unwrap().body, v + PI * 2500.0 - square_section(9.9) * way(10.0 - 3.3 * c), "rim_deep");
}

#[test]
fn a_pin_across_the_axis_of_space() {
    // a turned pin, laid down: nothing depends on the Z axis
    let mut b = revolve(&[[0.0, 0.0], [8.0, 0.0], [8.0, 20.0], [0.0, 20.0]]).unwrap();
    let turn = |p: Vec3| [p[2], p[0], p[1]];
    b.vertices.iter_mut().for_each(|v| *v = turn(*v));
    for e in &mut b.edges {
        if let Edge::Circle { center, axis, .. } = e {
            (*center, *axis) = (turn(*center), turn(*axis));
        }
    }
    for f in &mut b.faces {
        match &mut f.surface {
            Surface::Plane { origin, normal } => (*origin, *normal) = (turn(*origin), turn(*normal)),
            Surface::Cylinder { origin, axis, .. } => (*origin, *axis) = (turn(*origin), turn(*axis)),
            _ => {}
        }
    }
    let (r, c) = (2.0, 2.0 * (5.0 / 6.0 - PI / 4.0) / (1.0 - PI / 4.0));
    let ends = [ring(&b, [0.0; 3], 8.0), ring(&b, [20.0, 0.0, 0.0], 8.0)];
    let f = fillet_edges(&b, &ends, r).unwrap();
    good(&f.body, PI * 64.0 * 20.0 - 2.0 * square_section(r) * 2.0 * PI * (8.0 - c), "pin");
}

#[test]
fn refusals() {
    let b = block();
    let e = line(&b, [0.0, 0.0, 20.0], [40.0, 0.0, 20.0]);
    let no = |b: &Body, e: &[EdgeId], r: f64| fillet_edges(b, e, r).err();
    assert_eq!(no(&b, &[e], 0.0), Some(Refusal::NotPositive));
    assert_eq!(no(&b, &[e], -2.0), Some(Refusal::NotPositive));
    assert_eq!(no(&b, &[e], f64::NAN), Some(Refusal::NotFinite));
    assert_eq!(no(&b, &[e, e], 2.0), Some(Refusal::EdgeRepeated));
    assert_eq!(no(&b, &[EdgeId(99)], 2.0), Some(Refusal::NoSuchEdge));
    assert_eq!(edge_faces(&b, EdgeId(99)), Err(Refusal::NoSuchEdge));
    let same = fillet_edges(&b, &[], 2.0).unwrap();
    assert_eq!((same.body, same.faces.len()), (b.clone(), 0));

    // a filleted body: the touch line, and an edge that now runs into the round face
    let f = fillet_edges(&b, &[e], 5.0).unwrap().body;
    assert_eq!(no(&f, &[e], 2.0), Some(Refusal::EdgeSmooth));
    assert_eq!(no(&f, &[line(&f, [0.0, 5.0, 20.0], [0.0, 30.0, 20.0])], 2.0), Some(Refusal::EdgeEndCurved));

    // a circle that is cut open
    let slot = prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap();
    let cut = combine(&slot, &prism(&circle(0.0, 15.0, 6.0), &[], 20.0).unwrap(), Combine::Cut);
    let half = cut.unwrap();
    let arc = half.edges.iter().position(|e| matches!(e, Edge::Arc { .. })).unwrap();
    assert_eq!(no(&half, &[EdgeId(arc as u32)], 1.0), Some(Refusal::EdgeKind));

    // four edges at the end vertex: a tent, four sides that meet in one tip
    let tent = tent();
    let tip = tent.vertices.iter().position(|v| v[2] == 20.0).unwrap();
    let up = (0..tent.edges.len()).map(|k| EdgeId(k as u32)).find(|k| {
        let (x, y) = tent.edge_ends(*k, false);
        x.0 as usize == tip || y.0 as usize == tip
    });
    assert_eq!(no(&tent, &[up.unwrap()], 1.0), Some(Refusal::EdgeEndCrowded));

    // a bevel 2 wide beside the end of the edge
    let bevel = prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [38.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap();
    let e2 = line(&bevel, [40.0, 28.0, 20.0], [40.0, 0.0, 20.0]);
    assert_eq!(no(&bevel, &[e2], 5.0), Some(Refusal::NeighbourTooShort));
    assert!(fillet_edges(&bevel, &[e2], 1.9).is_ok());

    // a hole in the face where the touch line runs, and one beside it
    let holed = prism(&rect(40.0, 30.0), &[circle(20.0, 8.0, 4.0)], 20.0).unwrap();
    let e3 = line(&holed, [0.0, 0.0, 20.0], [40.0, 0.0, 20.0]);
    assert_eq!(no(&holed, &[e3], 6.0), Some(Refusal::RadiusTooLarge));
    assert_eq!(no(&holed, &[e3], 4.0), Some(Refusal::RadiusTooLarge));
    good(&fillet_edges(&holed, &[e3], 3.9).unwrap().body, V - PI * 16.0 * 20.0 - square_section(3.9) * 40.0, "beside_a_hole");

    // a cross hole that passes under the edge and shows in neither face
    let mut bored = block();
    bored.drill([0.0, 4.0, 16.0], [1.0, 0.0, 0.0], 1.0, -5.0, 45.0).unwrap();
    let e4 = line(&bored, [0.0, 0.0, 20.0], [40.0, 0.0, 20.0]);
    assert_eq!(no(&bored, &[e4], 13.0), Some(Refusal::FilletBlocked));
    good(&fillet_edges(&bored, &[e4], 5.0).unwrap().body, V - PI * 40.0 - square_section(5.0) * 40.0, "over_a_hole");
    // a blind room behind the edge: no edge of it lies in the end faces
    let mut room = prism(&rect(40.0, 60.0), &[], 20.0).unwrap();
    room.drill([20.0, 60.0, 17.0], [0.0, -1.0, 0.0], 1.5, -1.0, 58.0).unwrap();
    let e5 = line(&room, [0.0, 0.0, 20.0], [40.0, 0.0, 20.0]);
    assert_eq!(no(&room, &[e5], 15.0), Some(Refusal::FilletBlocked));
    assert!(fillet_edges(&room, &[e5], 3.0).is_ok());

    // nearly flat, and an end face that lies along the edge
    let flat = prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [80.0, 0.5], [80.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap();
    assert_eq!(no(&flat, &[line(&flat, [40.0, 0.0, 0.0], [40.0, 0.0, 20.0])], 5.0), Some(Refusal::EdgeAngle));
    let lean = roof(25.0, 0.0);
    assert_eq!(no(&lean, &[line(&lean, [0.0; 3], [0.0, 0.0, 30.0])], 1.0), Some(Refusal::EdgeEndSlanted));
    let both = [line(&b, [0.0, 0.0, 20.0], [40.0, 0.0, 20.0]), line(&b, [0.0, 30.0, 0.0], [40.0, 30.0, 0.0])];
    // two large ones across from each other: they do not meet
    good(&fillet_edges(&b, &both, 19.0).unwrap().body, V - 2.0 * square_section(19.0) * 40.0, "across");
}

/// a pyramid on a square of 40, 20 high, built from its parts
fn tent() -> Body {
    use cadaster_kernel::{Face, VertexId};
    let mut b = Body::empty();
    b.vertices = vec![[0.0, 0.0, 0.0], [40.0, 0.0, 0.0], [40.0, 40.0, 0.0], [0.0, 40.0, 0.0], [20.0, 20.0, 20.0]];
    let l = |a: u32, c: u32| Edge::Line { from: VertexId(a), to: VertexId(c) };
    b.edges = vec![l(0, 1), l(1, 2), l(2, 3), l(3, 0), l(0, 4), l(1, 4), l(2, 4), l(3, 4)];
    let e = |i: u32, r: bool| (EdgeId(i), r);
    let s = 0.5f64.sqrt();
    let flat = |o: Vec3, n: Vec3| Surface::Plane { origin: o, normal: n };
    let face = |surface, outer| Face { surface, outward: true, outer, inner: vec![] };
    b.faces = vec![
        face(flat([0.0; 3], [0.0, 0.0, -1.0]), vec![e(3, true), e(2, true), e(1, true), e(0, true)]),
        face(flat([0.0; 3], [0.0, -s, s]), vec![e(0, false), e(5, false), e(4, true)]),
        face(flat([40.0, 0.0, 0.0], [s, 0.0, s]), vec![e(1, false), e(6, false), e(5, true)]),
        face(flat([0.0, 40.0, 0.0], [0.0, s, s]), vec![e(2, false), e(7, false), e(6, true)]),
        face(flat([0.0; 3], [-s, 0.0, s]), vec![e(3, false), e(4, false), e(7, true)]),
    ];
    b.check().unwrap();
    b
}

/// what the app does next with a filleted body
#[test]
fn go_on_working_with_a_filleted_body() {
    let b = block();
    let e = line(&b, [0.0, 0.0, 20.0], [40.0, 0.0, 20.0]);
    let f = fillet_edges(&b, &[e], 5.0).unwrap().body;
    let v = V - square_section(5.0) * 40.0;
    // another edge; an id read before the first fillet still names it
    let g = line(&b, [0.0, 30.0, 0.0], [40.0, 30.0, 0.0]);
    good(&fillet_edges(&f, &[g], 4.0).unwrap().body, v - square_section(4.0) * 40.0, "then_fillet");

    let moved = |mut t: Body, d: Vec3| {
        let m = |p: &mut Vec3| (0..3).for_each(|i| p[i] += d[i]);
        t.vertices.iter_mut().for_each(m);
        for e in &mut t.edges {
            if let Edge::Circle { center, .. } = e {
                m(center);
            }
        }
        for f in &mut t.faces {
            if let Surface::Plane { origin, .. } | Surface::Cylinder { origin, .. } = &mut f.surface {
                m(origin);
            }
        }
        t
    };
    let cut = |b: &Body, t: &Body| combine(b, t, Combine::Cut);
    // a box away from the fillet, a box across it, one that ends in the middle of the round face
    let small = moved(prism(&rect(10.0, 10.0), &[], 10.0).unwrap(), [15.0, 15.0, 15.0]);
    good(&cut(&f, &small).unwrap(), v - 500.0, "then_box");
    let across = moved(prism(&rect(10.0, 50.0), &[], 50.0).unwrap(), [15.0, -10.0, 12.0]);
    good(&cut(&f, &across).unwrap(), v - (2400.0 - square_section(5.0) * 10.0), "then_box_across");
    // known limit of the booleans: the floor of this one lies exactly 2 r under the top, where the
    // round face, carried on to a whole cylinder, would touch it. Refused, not wrong
    match cut(&f, &moved(prism(&rect(10.0, 50.0), &[], 50.0).unwrap(), [15.0, -10.0, 10.0])) {
        Ok(b) => good(&b, v - (3000.0 - square_section(5.0) * 10.0), "then_box_across_2r"),
        Err(r) => assert_eq!(r, Refusal::Touching),
    }
    let corner = moved(prism(&rect(10.0, 12.0), &[], 50.0).unwrap(), [15.0, -10.0, 13.0]);
    let part = |y: f64| 7.0 * y - (5.0 * y - ((5.0 - y) * -(25.0 - (5.0 - y) * (5.0 - y)).sqrt() + 25.0 * (PI / 2.0 - ((5.0 - y) / 5.0).asin())) / 2.0);
    good(&cut(&f, &corner).unwrap(), v - part(2.0) * 10.0, "then_box_in_the_round");
    // a hole down through the flat top, one through the round face, one along the edge
    let pin = |x: f64, y: f64, r: f64| moved(prism(&circle(0.0, 0.0, r), &[], 60.0).unwrap(), [x, y, -10.0]);
    good(&cut(&f, &pin(20.0, 18.0, 5.0)).unwrap(), v - PI * 25.0 * 20.0, "then_hole");
    // square to the round face: two cylinders that cross. Over the slab under the top, y from 1 to 7,
    // the arc is cut off; the rest is counted by strips
    let t = cut(&f, &pin(20.0, 4.0, 3.0)).unwrap();
    let n = 200_000;
    let gone: f64 = (0..n).map(|i| {
        // y = 4 - 3 cos t takes the roots out of the ends
        let t = PI * (i as f64 + 0.5) / n as f64;
        let y = 4.0 - 3.0 * t.cos();
        let top = if y < 5.0 { 15.0 + (25.0 - (5.0 - y) * (5.0 - y)).sqrt() } else { 20.0 };
        top * 2.0 * 3.0 * t.sin() * 3.0 * t.sin() * PI / n as f64
    }).sum();
    let left = t.volume_measured().unwrap().value;
    assert!(rel(left, v - gone) < 1e-6, "{left} is not {}", v - gone);
    dump(&t, "then_hole_in_the_round");
    let four: Vec<EdgeId> = [[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]].iter().map(|p| line(&b, [p[0], p[1], 0.0], [p[0], p[1], 20.0])).collect();
    let round = fillet_edges(&b, &four, 5.0).unwrap().body;
    let w = V - 4.0 * square_section(5.0) * 20.0;
    good(&cut(&round, &pin(5.0, 5.0, 2.5)).unwrap(), w - PI * 6.25 * 20.0, "then_hole_on_the_axis");
    let top = moved(prism(&rect(60.0, 60.0), &[], 10.0).unwrap(), [-5.0, -5.0, 15.0]);
    good(&cut(&round, &top).unwrap(), w * 0.75, "then_lower");
    // something put on it, whose side goes through the round face
    let on = moved(prism(&rect(10.0, 10.0), &[], 10.0).unwrap(), [15.0, 10.0, 18.0]);
    good(&combine(&f, &on, Combine::Fuse).unwrap(), v + 800.0, "then_fuse");
    let mut own = f.clone();
    own.drill([20.0, 18.0, 20.0], [0.0, 0.0, -1.0], 3.0, -1.0, 21.0).unwrap();
    good(&own, v - PI * 9.0 * 20.0, "then_drill");
}

#[test]
fn go_on_working_beside_a_torus() {
    let mut p = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    p.boss(FaceId(0), &circle(30.0, 30.0, 10.0), 15.0).unwrap();
    let foot = ring(&p, [30.0, 30.0, 10.0], 10.0);
    let f = fillet_edges(&p, &[foot], 3.0).unwrap().body;
    let v = f.volume_checked().unwrap();
    let hole = |x: f64, y: f64, r: f64| prism(&circle(x, y, r), &[], 60.0).unwrap();
    let mut low = hole(8.0, 8.0, 3.0);
    low.vertices.iter_mut().for_each(|p| p[2] -= 5.0);
    for e in &mut low.edges {
        if let Edge::Circle { center, .. } = e {
            center[2] -= 5.0;
        }
    }
    for s in &mut low.faces {
        if let Surface::Plane { origin, .. } | Surface::Cylinder { origin, .. } = &mut s.surface {
            origin[2] -= 5.0;
        }
    }
    good(&combine(&f, &low, Combine::Cut).unwrap(), v - PI * 90.0, "torus_then_hole");
    // through the torus itself: the booleans do not cut one yet, and say so
    assert_eq!(combine(&f, &hole(42.0, 30.0, 3.0), Combine::Cut).err(), Some(Refusal::Unsupported));
    // the plate's upright corner edge is still free
    let e = line(&p, [0.0, 0.0, 0.0], [0.0, 0.0, 10.0]);
    good(&fillet_edges(&f, &[e], 8.0).unwrap().body, v - square_section(8.0) * 10.0, "torus_then_fillet");
}

struct Dice(u64);
impl Dice {
    fn get(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        lo + (hi - lo) * ((self.0 >> 11) as f64 / (1u64 << 53) as f64)
    }
}

/// any edge of any of these bodies with any radius: a whole body or a named reason, and never the
/// catch-all Unsupported (it would mean that the last check caught a wrong body)
#[test]
fn any_edge_any_radius() {
    let mut d = Dice(20261222);
    let (mut done, mut used, mut flat) = (0, 0, 0);
    let mut refused = std::collections::BTreeMap::new();
    for i in 0..60 {
        let b = match i % 4 {
            0 => roof(d.get(-0.5, 2.0), d.get(-0.5, 2.0)),
            1 => ell(),
            2 => {
                let mut p = prism(&rect(60.0, 60.0), &[circle(12.0, 12.0, 5.0)], 10.0).unwrap();
                p.boss(FaceId(0), &common::square(20.0, 20.0, 20.0), 15.0).unwrap();
                p
            }
            _ => {
                let n = 3 + (d.get(0.0, 6.0) as usize);
                let p: Vec<[f64; 2]> = (0..n).map(|k| {
                    let (t, r) = (2.0 * PI * k as f64 / n as f64, d.get(10.0, 40.0));
                    [r * t.cos(), r * t.sin()]
                }).collect();
                match prism(&Outline::Path(p), &[], d.get(5.0, 40.0)) {
                    Ok(b) => b,
                    Err(_) => continue,
                }
            }
        };
        for k in 0..b.edges.len() {
            let r = d.get(0.1, 1.0) * d.get(1.0, 40.0);
            match fillet_edges(&b, &[EdgeId(k as u32)], r) {
                Ok(f) => {
                    done += 1;
                    for w in &f.warnings {
                        match w {
                            FilletWarning::FaceUsedUp { .. } => used += 1,
                            FilletWarning::FlatEnd { .. } => flat += 1,
                        }
                    }
                    let grows = f.body.volume() > b.volume();
                    assert_eq!(grows, !edge_faces(&b, EdgeId(k as u32)).unwrap().convex);
                }
                Err(e) => {
                    assert_ne!(e, Refusal::Unsupported, "body {i} edge {k} radius {r}");
                    assert_ne!(e, Refusal::BrokenModel, "body {i} edge {k} radius {r}");
                    *refused.entry(format!("{e}")).or_insert(0) += 1;
                }
            }
        }
    }
    println!("{done} made ({used} used a face up, {flat} flat ends), refused {refused:?}");
    assert!(done > 300 && used > 10);
}

/// adaptive Simpson rule
fn area(f: &dyn Fn(f64) -> f64, a: f64, b: f64, tol: f64) -> f64 {
    fn go(f: &dyn Fn(f64) -> f64, x: [f64; 3], y: [f64; 3], whole: f64, tol: f64, deep: u32) -> f64 {
        let (l, r) = ((x[0] + x[1]) / 2.0, (x[1] + x[2]) / 2.0);
        let (fl, fr) = (f(l), f(r));
        let h = (x[2] - x[0]) / 12.0;
        let (sl, sr) = (h * (y[0] + 4.0 * fl + y[1]), h * (y[1] + 4.0 * fr + y[2]));
        if deep == 0 || (sl + sr - whole).abs() < 15.0 * tol {
            return sl + sr + (sl + sr - whole) / 15.0;
        }
        go(f, [x[0], l, x[1]], [y[0], fl, y[1]], sl, tol / 2.0, deep - 1) + go(f, [x[1], r, x[2]], [y[1], fr, y[2]], sr, tol / 2.0, deep - 1)
    }
    if b <= a {
        return 0.0;
    }
    // sixteen pieces, so that no kink hides from the first steps
    (0..16).map(|k| {
        let (a, b) = (a + (b - a) * k as f64 / 16.0, a + (b - a) * (k + 1) as f64 / 16.0);
        let m = (a + b) / 2.0;
        let y = [f(a), f(m), f(b)];
        go(f, [a, m, b], y, (b - a) / 6.0 * (y[0] + 4.0 * y[1] + y[2]), tol / 16.0, 30)
    }).sum()
}

/// cuts at places on a grid of half a millimetre, where planes and lines often fall together: as
/// many are taken as without the fillet, and every result has the volume that an integral over the
/// width gives
#[test]
fn cuts_on_a_grid() {
    let mut lost = [[0usize; 3]; 2];
    for (row, rounded) in [(0, true), (1, false)] {
        for kind in 0..3 {
            // the same tools for both bodies
            let mut d = Dice(7 + kind as u64);
            let mut why = std::collections::BTreeMap::new();
            for _ in 0..300 {
                let r = (d.get(2.0, 9.0) * 2.0).round() / 2.0;
                let b = block();
                let e = line(&b, [0.0, 0.0, 20.0], [40.0, 0.0, 20.0]);
                let f = if rounded { fillet_edges(&b, &[e], r).unwrap().body } else { b };
                let mut g = |a: f64, b: f64| (d.get(a, b) * 2.0).round() / 2.0;
                let (x, y, z) = (g(5.0, 25.0), g(-5.0, 20.0), g(1.0, 18.0));
                let size = if kind == 0 { g(3.0, 9.0) } else { g(1.0, 6.0) };
                let mut t = if kind == 0 { prism(&common::square(0.0, 0.0, size), &[], 50.0).unwrap() } else { prism(&circle(0.0, 0.0, size), &[], 50.0).unwrap() };
                let turn = |p: Vec3| if kind == 2 { [p[2], p[0], p[1]] } else { p };
                let o = if kind == 2 { [-5.0, y, z] } else { [x, y, z] };
                let place = |p: Vec3| {
                    let q = turn(p);
                    [q[0] + o[0], q[1] + o[1], q[2] + o[2]]
                };
                t.vertices.iter_mut().for_each(|v| *v = place(*v));
                for e in &mut t.edges {
                    if let Edge::Circle { center, axis, .. } = e {
                        (*center, *axis) = (place(*center), turn(*axis));
                    }
                }
                for s in &mut t.faces {
                    match &mut s.surface {
                        Surface::Plane { origin, normal } => (*origin, *normal) = (place(*origin), turn(*normal)),
                        Surface::Cylinder { origin, axis, .. } => (*origin, *axis) = (place(*origin), turn(*axis)),
                        _ => {}
                    }
                }
                let v = f.volume();
                let got = match combine(&f, &t, Combine::Cut) {
                    Ok(b) => b,
                    Err(x) => {
                        if x != Refusal::Pieces {
                            lost[row][kind] += 1;
                        }
                        *why.entry(format!("{x}")).or_insert(0) += 1;
                        continue;
                    }
                };
                // what the tool takes: along x and over the height, at each y
                let top = |y: f64| if rounded && y < r { 20.0 - r + (r * r - (r - y) * (r - y)).max(0.0).sqrt() } else { 20.0 };
                let half = |u: f64| (size * size - u * u).max(0.0).sqrt();
                let taken = |y: f64| match kind {
                    0 => size * (top(y) - z).max(0.0),
                    1 => (x + half(y - o[1]) - (x - half(y - o[1])).max(0.0)) * (top(y) - z).max(0.0),
                    _ => 40.0 * ((z + half(y - o[1])).min(top(y)) - (z - half(y - o[1])).max(0.0)).max(0.0),
                };
                let (lo, hi) = if kind == 0 { (y, y + size) } else { (y - size, y + size) };
                let (lo, hi) = (lo.max(0.0), hi.min(30.0));
                // y = the middle less a cosine: the roots at both ends come out smooth
                let (m, w) = ((lo + hi) / 2.0, (hi - lo) / 2.0);
                let cut = if hi > lo { area(&|t| taken(m - w * t.cos()) * w * t.sin(), 0.0, PI, 1e-6) } else { 0.0 };
                got.check().unwrap();
                let now = got.volume_measured().unwrap().value;
                assert!((now - (v - cut)).abs() < 1e-4, "tool {kind} size {size} at {o:?}, fillet {r}: {now} is not {}", v - cut);
                assert_closed(&got.mesh_checked(0.02).unwrap());
            }
            println!("CUT {} tool {kind}: {why:?}", if rounded { "round" } else { "plain" });
        }
    }
    println!("refused (round, plain) by tool: {lost:?}");
    // (before the booleans looked at the face and not at its whole cylinder: 13, 27, 15)
    assert_eq!(lost[0][0], 0, "a box");
    assert!(lost[0][1] <= lost[1][1] + 6 && lost[0][2] <= lost[1][2], "a cylinder {lost:?}");
}

/// a corner two thousandths off the plane of its faces, as a STEP file of the ladder has it: the body
/// passes `check`, so BrokenModel is never the answer, and the edges at the corner say EdgeLoose
#[test]
fn a_corner_off_its_faces() {
    let mut b = block();
    b.vertices[0][0] += 2.09e-3;
    b.vertices[0][1] += 1.5e-3;
    assert_eq!(b.check(), Ok(()));
    let mut loose = 0;
    for e in 0..b.edges.len() {
        match fillet_edges(&b, &[EdgeId(e as u32)], 1.0) {
            Ok(_) => {}
            Err(Refusal::EdgeLoose) => loose += 1,
            Err(x) => panic!("edge {e}: {x}"),
        }
    }
    assert!(loose >= 3, "{loose}");
}
