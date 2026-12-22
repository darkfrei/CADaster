// fillets on circles between any two coaxial faces of revolution (src/fillet_ring.rs)
mod common;
use cadaster_kernel::{edge_faces, fillet_edges, prism, read_step, revolve, revolve_outline, write_step, Body, Edge, EdgeId, FaceId, Outline, Refusal, Side, Surface};
use common::{assert_closed, circle, mesh_volume, rect, rel};
use std::f64::consts::{PI, TAU};

/// the circle of this radius at this height
fn ring(b: &Body, r: f64, z: f64) -> EdgeId {
    let i = b.edges.iter().position(|e| matches!(e, Edge::Circle { center, radius, .. } if (center[2] - z).abs() < 1e-6 && (radius - r).abs() < 1e-6));
    EdgeId(i.unwrap_or_else(|| panic!("no circle {r} at {z}")) as u32)
}

fn good(b: &Body, v: f64, name: &str) {
    b.check().unwrap();
    let got = b.volume_checked().unwrap();
    assert!(rel(got, v) < 1e-9, "{name}: {got} is not {v}");
    for m in [b.mesh_checked(0.01).unwrap(), b.mesh(0.01)] {
        assert_closed(&m);
        assert!(rel(mesh_volume(&m), v) < 3e-3, "{name}: mesh {}", mesh_volume(&m));
    }
    let text = write_step(std::slice::from_ref(b), name, 1e-7);
    let back = read_step(text.as_bytes()).unwrap();
    assert!(rel(back.solids[0].body.volume_checked().unwrap(), v) < 1e-9, "{name}: read again");
    if std::env::var_os("FL57_DUMP").is_some() {
        std::fs::create_dir_all("/tmp/fl57").unwrap();
        std::fs::write(format!("/tmp/fl57/{name}.step"), text).unwrap();
    }
}

/// the ring between a corner `p` of a turned outline of straight sides (from a, on to c) and a ball
/// of radius r: two right-angled triangles less a piece of a disc, times the ways of their centres
/// (Pappus). Not how the kernel does it.
fn corner(a: [f64; 2], p: [f64; 2], c: [f64; 2], r: f64) -> f64 {
    let unit = |q: [f64; 2]| {
        let d = [q[0] - p[0], q[1] - p[1]];
        let l = d[0].hypot(d[1]);
        [d[0] / l, d[1] / l]
    };
    let (u, w) = (unit(a), unit(c));
    let half = (u[0] * w[0] + u[1] * w[1]).acos() / 2.0;
    let turn = PI - 2.0 * half;
    let t = r / half.tan();
    // the bisector, out of the corner towards the ball
    let m = [(u[0] + w[0]) / (2.0 * half.cos()), (u[1] + w[1]) / (2.0 * half.cos())];
    let ball = p[0] + m[0] * r / half.sin();
    let kite = t * r;
    // the centre of each triangle p, touch point, ball centre
    let kite_at = (2.0 * p[0] + 2.0 * ball + (2.0 * p[0] + t * (u[0] + w[0]))) / 6.0;
    let disc = r * r * turn / 2.0;
    let disc_at = ball - m[0] * 4.0 * r * (turn / 2.0).sin() / (3.0 * turn);
    TAU * (kite * kite_at - disc * disc_at)
}

/// turns an outline and rounds each named corner alone, then all that share no face, by the formula
fn corners(points: &[[f64; 2]], which: &[(usize, bool)], r: f64, name: &str) {
    let b = revolve(points).unwrap();
    let v = b.volume_checked().unwrap();
    let n = points.len();
    let mut sum = 0.0;
    let mut all = Vec::new();
    for &(i, outer) in which {
        let (a, p, c) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n]);
        let e = ring(&b, p[0], p[1]);
        let q = edge_faces(&b, e).unwrap();
        assert_eq!(q.convex, outer, "{name} {i}");
        let u = |q: [f64; 2]| (q[1] - p[1]).atan2(q[0] - p[0]);
        assert!((q.angle - (u(a) - u(c)).rem_euclid(TAU)).abs() < 1e-9, "{name} {i} {}", q.angle);
        let d = corner(a, p, c, r) * if outer { -1.0 } else { 1.0 };
        let f = fillet_edges(&b, &[e], r).unwrap_or_else(|x| panic!("{name} {i}: {x}"));
        assert!(matches!(&f.body.faces[f.faces[0].0 as usize].surface, Surface::Torus { minor, .. } if *minor == r));
        good(&f.body, v + d, &format!("{name}_{i}"));
        all.push(e);
        sum += d;
    }
    good(&fillet_edges(&b, &all, r).unwrap().body, v + sum, &format!("{name}_all"));
}

#[test]
fn frustum_and_chamfered_shaft() {
    // the ladder's first refusal: plane and cone, 1 mm, both ends
    corners(&[[0.0, 0.0], [20.0, 0.0], [10.0, 30.0], [0.0, 30.0]], &[(1, true), (2, true)], 1.0, "frustum");
    corners(&[[0.0, 0.0], [20.0, 0.0], [10.0, 30.0], [0.0, 30.0]], &[(1, true), (2, true)], 6.0, "frustum_6");
    // cylinder and cone, cone and plane
    corners(&[[0.0, 0.0], [20.0, 0.0], [20.0, 30.0], [15.0, 35.0], [0.0, 35.0]], &[(1, true), (2, true), (3, true)], 2.0, "shaft_end");
}

#[test]
fn inner_corners_of_a_shaft() {
    // a cone that grows out of a cylinder, a cone that stands on a plate, a neck of two cones
    corners(&[[0.0, 0.0], [20.0, 0.0], [10.0, 15.0], [10.0, 40.0], [0.0, 40.0]], &[(1, true), (2, false), (3, true)], 3.0, "cone_foot");
    corners(&[[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [20.0, 10.0], [12.0, 30.0], [0.0, 30.0]], &[(2, true), (3, false), (4, true)], 3.0, "cone_on_plate");
    corners(&[[0.0, 0.0], [20.0, 0.0], [10.0, 20.0], [18.0, 45.0], [0.0, 45.0]], &[(1, true), (2, false), (3, true)], 3.0, "neck");
    // an overhanging cone: the material's corner is sharper than 90 degrees; and a waist grown thick
    corners(&[[0.0, 0.0], [10.0, 0.0], [20.0, 25.0], [12.0, 50.0], [0.0, 50.0]], &[(1, true), (2, true), (3, true)], 3.0, "barrel");
}

#[test]
fn holes_with_cones() {
    // a countersunk hole: plane and cone, cone and cylinder, from the hole's side
    corners(&[[5.0, 0.0], [40.0, 0.0], [40.0, 20.0], [12.0, 20.0], [5.0, 13.0]], &[(3, true), (4, true)], 2.0, "countersink");
    // the bottom of a hole that widens inwards, and one that narrows: corners of air
    corners(&[[8.0, 0.0], [30.0, 0.0], [30.0, 30.0], [8.0, 30.0], [15.0, 15.0]], &[(3, true), (4, false)], 2.0, "undercut");
    corners(&[[0.0, 0.0], [30.0, 0.0], [30.0, 30.0], [15.0, 30.0], [10.0, 10.0], [0.0, 10.0]], &[(3, true), (4, false)], 2.0, "tapered_pocket");
    corners(&[[0.0, 0.0], [30.0, 0.0], [30.0, 30.0], [10.0, 30.0], [10.0, 12.0], [0.0, 6.0]], &[(4, false)], 2.0, "drilled_floor");
    // a countersink that the kernel's own operations make in a plate
    let mut b = prism(&rect(60.0, 60.0), &[], 20.0).unwrap();
    b.bore([30.0, 30.0, 20.0], [0.0, 0.0, -1.0], &[[-1.0, 13.0], [7.0, 5.0], [21.0, 5.0]]).unwrap();
    let v = b.volume_checked().unwrap();
    let (m, l) = (ring(&b, 12.0, 20.0), ring(&b, 5.0, 13.0));
    let f = fillet_edges(&b, &[m, l], 2.0).unwrap();
    let (one, two) = (corner([5.0, 13.0], [12.0, 20.0], [40.0, 20.0], 2.0), corner([5.0, 0.0], [5.0, 13.0], [12.0, 20.0], 2.0));
    good(&f.body, v - one - two, "countersunk_plate");
}

fn arc(to: [f64; 2], center: [f64; 2], ccw: bool) -> Side {
    Side::Arc { to, center, ccw }
}
fn turned(start: [f64; 2], mut sides: Vec<Side>) -> Body {
    sides.push(Side::Line(start));
    revolve_outline(&Outline::Bent { start, sides }).unwrap()
}

/// the sharp body and the body with the same outline but the round corner drawn into it
fn same(sharp: &Body, e: EdgeId, r: f64, round: &Body, name: &str) {
    assert!(edge_faces(sharp, e).is_ok(), "{name}");
    let f = fillet_edges(sharp, &[e], r).unwrap_or_else(|x| panic!("{name}: {x}"));
    good(&f.body, round.volume_checked().unwrap(), name);
    let (a, b) = (f.body.area_checked().unwrap(), round.area_checked().unwrap());
    assert!(rel(a, b) < 1e-9, "{name}: area {a} {b}");
}

#[test]
fn spheres_and_tori() {
    let line = |x: f64, z: f64| Side::Line([x, z]);
    let on = |c: [f64; 2], o: [f64; 2], q: f64| {
        let d = [c[0] - o[0], c[1] - o[1]];
        let l = d[0].hypot(d[1]);
        [o[0] + d[0] * q / l, o[1] + d[1] * q / l]
    };
    let r = 2.0;
    // a ball of 20 about the origin cut flat at 12, resting on a flat at 0
    let x = (400f64 - 144.0).sqrt();
    let sharp = turned([0.0, 0.0], vec![line(20.0, 0.0), arc([x, 12.0], [0.0; 2], true), line(0.0, 12.0)]);
    let c = [((20.0 - r) * (20.0 - r) - (12.0 - r) * (12.0 - r) as f64).sqrt(), 12.0 - r];
    let round = turned([0.0, 0.0], vec![line(20.0, 0.0), arc(on(c, [0.0; 2], 20.0), [0.0; 2], true), arc([c[0], 12.0], c, true), line(0.0, 12.0)]);
    same(&sharp, ring(&sharp, x, 12.0), r, &round, "ball_plane");
    // a domed pin: cylinder and ball
    let z = (900f64 - 100.0).sqrt();
    let sharp = turned([0.0, 0.0], vec![line(10.0, 0.0), line(10.0, z), arc([0.0, 30.0], [0.0; 2], true)]);
    let c = [10.0 - r, ((30.0 - r) * (30.0 - r) - (10.0 - r) * (10.0 - r) as f64).sqrt()];
    let round = turned([0.0, 0.0], vec![line(10.0, 0.0), line(10.0, c[1]), arc(on(c, [0.0; 2], 30.0), c, true), arc([0.0, 30.0], [0.0; 2], true)]);
    same(&sharp, ring(&sharp, 10.0, z), r, &round, "ball_cylinder");
    // a ball sunk into a plate: an inner corner
    let x = (400f64 - 144.0).sqrt();
    let sharp = turned([0.0, 0.0], vec![line(40.0, 0.0), line(40.0, 10.0), line(x, 10.0), arc([0.0, 42.0], [0.0, 22.0], true)]);
    let c = [((20.0 + r) * (20.0 + r) - (12.0 - r) * (12.0 - r) as f64).sqrt(), 10.0 + r];
    let round = turned([0.0, 0.0], vec![line(40.0, 0.0), line(40.0, 10.0), line(c[0], 10.0), arc(on(c, [0.0, 22.0], 20.0), c, false), arc([0.0, 42.0], [0.0, 22.0], true)]);
    same(&sharp, ring(&sharp, x, 10.0), r, &round, "ball_on_plate");
    // a lens: two balls
    let x = (900f64 - 400.0).sqrt();
    let sharp = turned([0.0, -10.0], vec![arc([x, 0.0], [0.0, 20.0], true), arc([0.0, 10.0], [0.0, -20.0], true)]);
    let c = [((30.0 - r) * (30.0 - r) - 400.0 as f64).sqrt(), 0.0];
    let round = turned([0.0, -10.0], vec![arc(on(c, [0.0, 20.0], 30.0), [0.0, 20.0], true), arc(on(c, [0.0, -20.0], 30.0), c, true), arc([0.0, 10.0], [0.0, -20.0], true)]);
    same(&sharp, ring(&sharp, x, 0.0), r, &round, "lens");
    // a round groove in a shaft: cylinder and torus
    let sharp = turned([0.0, 0.0], vec![line(20.0, 0.0), line(20.0, 16.0), arc([20.0, 24.0], [20.0, 20.0], false), line(20.0, 40.0), line(0.0, 40.0)]);
    let c = [20.0 - r, 20.0 - ((4.0 + r) * (4.0 + r) - r * r as f64).sqrt()];
    let round = turned([0.0, 0.0], vec![line(20.0, 0.0), line(20.0, c[1]), arc(on(c, [20.0, 20.0], 4.0), c, true), arc([20.0, 24.0], [20.0, 20.0], false), line(20.0, 40.0), line(0.0, 40.0)]);
    same(&sharp, ring(&sharp, 20.0, 16.0), r, &round, "groove");
    // a half round bead on a flat face: plane and torus, an inner corner
    let sharp = turned([0.0, 0.0], vec![line(40.0, 0.0), line(40.0, 10.0), line(25.0, 10.0), arc([15.0, 10.0], [20.0, 10.0], true), line(0.0, 10.0)]);
    let c = [20.0 - ((5.0 + r) * (5.0 + r) - r * r as f64).sqrt(), 10.0 + r];
    let round = turned([0.0, 0.0], vec![line(40.0, 0.0), line(40.0, 10.0), line(25.0, 10.0), arc(on(c, [20.0, 10.0], 5.0), [20.0, 10.0], true), arc([c[0], 10.0], c, false), line(0.0, 10.0)]);
    same(&sharp, ring(&sharp, 15.0, 10.0), r, &round, "bead");
}

#[test]
fn a_body_filleted_twice_and_what_is_refused() {
    let b = revolve(&[[0.0, 0.0], [20.0, 0.0], [10.0, 30.0], [0.0, 30.0]]).unwrap();
    let top = ring(&b, 10.0, 30.0);
    let no = |b: &Body, e: EdgeId, r: f64| fillet_edges(b, &[e], r).err();
    // up to where the touch circle on the flat end reaches the axis: 10 = t = r / tan(half the corner)
    let half = (PI - 3f64.atan()) / 2.0;
    let most = 10.0 * half.tan();
    assert!(fillet_edges(&b, &[top], 0.999 * most).is_ok());
    assert_eq!(no(&b, top, 1.001 * most), Some(Refusal::RadiusTooLarge));
    // longer than the cone is
    assert_eq!(no(&b, ring(&b, 20.0, 0.0), 25.0), Some(Refusal::RadiusTooLarge));
    // the touch circles of a fillet run smoothly into it
    let f = fillet_edges(&b, &[top], 3.0).unwrap().body;
    assert_eq!(no(&f, top, 1.0), Some(Refusal::EdgeSmooth));
    assert_eq!(edge_faces(&f, top), Err(Refusal::EdgeSmooth));
    good(&fillet_edges(&f, &[ring(&b, 20.0, 0.0)], 3.0).unwrap().body, b.volume_checked().unwrap() - corner([0.0, 30.0], [10.0, 30.0], [20.0, 0.0], 3.0) - corner([0.0, 0.0], [20.0, 0.0], [10.0, 30.0], 3.0), "frustum_in_two_steps");
    // nearly a cylinder: less than a degree
    let flat = revolve(&[[0.0, 0.0], [20.0, 0.0], [20.0, 30.0], [19.7, 60.0], [0.0, 60.0]]).unwrap();
    assert_eq!(no(&flat, ring(&flat, 20.0, 30.0), 3.0), Some(Refusal::EdgeAngle));
    // a hole beside the axis comes in the way of the touch circle on a flat face
    let mut p = prism(&circle(0.0, 0.0, 30.0), &[circle(20.0, 0.0, 5.0)], 20.0).unwrap();
    assert_eq!(no(&p, ring(&p, 30.0, 20.0), 5.0), Some(Refusal::RadiusTooLarge));
    assert!(fillet_edges(&p, &[ring(&p, 30.0, 20.0)], 4.9).is_ok());
    // a round hole under the rim that shows in neither face
    p = prism(&circle(0.0, 0.0, 30.0), &[], 40.0).unwrap();
    p.boss(FaceId(0), &circle(0.0, 0.0, 20.0), 20.0).unwrap();
    assert!(fillet_edges(&p, &[ring(&p, 20.0, 40.0)], 9.0).is_ok());
    assert_eq!(no(&p, ring(&p, 20.0, 40.0), 10.0), Some(Refusal::RadiusTooLarge));
}
