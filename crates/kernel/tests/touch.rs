// booleans of bodies that touch (src/boolean_touch.rs): faces in faces, edges and corners in faces, tangent faces, and what
// is nearly so. The volumes are worked out by hand here; every body also passes `check`, closes as a mesh at two chords and
// keeps the identities between the three operations. TOUCH_DUMP=<folder> writes every body as STEP with the volume it should
// have (list.txt there), tools/check_touch.py lets OpenCascade judge them and do the same operations by itself.
mod common;
use cadaster_kernel::{combine, combine_touching, prism, revolve, revolve_outline, twisted, write_step, Body, Change, Combine, Edge, Outline, Refusal, Side, Surface, Vec3, CLOSE, SAME};
use common::{assert_closed, circle, Rng};
use std::f64::consts::PI;
use Combine::{Common, Cut, Fuse};

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: Vec3) -> Vec3 {
    let l = dot(a, a).sqrt();
    a.map(|x| x / l)
}

/// a body made about the origin, its z axis laid along `z` and its origin put to `o`
fn placed(mut b: Body, o: Vec3, z: Vec3) -> Body {
    let z = unit(z);
    let x = unit(cross(if z[0].abs() < 0.7 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }, z));
    turned(&mut b, o, x, cross(z, x), z);
    b
}
fn turned(b: &mut Body, o: Vec3, x: Vec3, y: Vec3, z: Vec3) {
    let turn = |p: Vec3| -> Vec3 { std::array::from_fn(|i| p[0] * x[i] + p[1] * y[i] + p[2] * z[i]) };
    let place = |p: Vec3| -> Vec3 { let q = turn(p); std::array::from_fn(|i| q[i] + o[i]) };
    b.vertices.iter_mut().for_each(|v| *v = place(*v));
    for e in &mut b.edges {
        match e {
            Edge::Circle { center, axis, .. } | Edge::Arc { center, axis, .. } => (*center, *axis) = (place(*center), turn(*axis)),
            Edge::Line { .. } => {}
            _ => panic!("not a tool"),
        }
    }
    for f in &mut b.faces {
        match &mut f.surface {
            Surface::Plane { origin, normal } => (*origin, *normal) = (place(*origin), turn(*normal)),
            Surface::Cylinder { origin, axis, .. } | Surface::Cone { origin, axis, .. } | Surface::Sphere { origin, axis, .. } | Surface::Torus { origin, axis, .. } => (*origin, *axis) = (place(*origin), turn(*axis)),
            _ => panic!("not a tool"),
        }
    }
}
/// a box between two corners
fn block(lo: Vec3, hi: Vec3) -> Body {
    let p = prism(&Outline::Path(vec![[0.0, 0.0], [hi[0] - lo[0], 0.0], [hi[0] - lo[0], hi[1] - lo[1]], [0.0, hi[1] - lo[1]]]), &[], hi[2] - lo[2]).unwrap();
    p.placed(lo, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap()
}
/// a cylinder of radius r from `o` along `z`, l long
fn rod(o: Vec3, z: Vec3, r: f64, l: f64) -> Body {
    placed(prism(&circle(0.0, 0.0, r), &[], l).unwrap(), o, z)
}
fn turn(points: &[[f64; 2]], o: Vec3, z: Vec3) -> Body {
    placed(revolve(points).unwrap(), o, z)
}
fn ball(o: Vec3, r: f64) -> Body {
    let half = Outline::Bent { start: [0.0, -r], sides: vec![Side::Arc { to: [0.0, r], center: [0.0, 0.0], ccw: true }, Side::Line([0.0, -r])] };
    placed(revolve_outline(&half).unwrap(), o, [0.1, 0.2, 1.0])
}
fn ring(o: Vec3, z: Vec3, major: f64, minor: f64) -> Body {
    placed(revolve_outline(&circle(major, 0.0, minor)).unwrap(), o, z)
}
fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}

fn dump(name: &str, text: &str, b: &[(&str, &Body)]) {
    use std::io::Write;
    let Some(dir) = std::env::var_os("TOUCH_DUMP").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    for (k, b) in b {
        std::fs::write(dir.join(format!("{name}.{k}.step")), write_step(std::slice::from_ref(*b), name, 1e-6)).unwrap();
    }
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("list.txt")).unwrap();
    writeln!(f, "{name} {text}").unwrap();
}

/// what every result must be
fn sound(name: &str, c: &Change) -> f64 {
    c.body.check().unwrap_or_else(|e| panic!("{name}: check {e}"));
    assert_eq!([c.faces.len(), c.edges.len(), c.vertices.len()], [c.body.faces.len(), c.body.edges.len(), c.body.vertices.len()], "{name}: lists");
    for chord in [0.05, 0.004] {
        assert_closed(&c.body.mesh_checked(chord).unwrap_or_else(|e| panic!("{name}: mesh {e}")));
    }
    volume(&c.body)
}

/// one operation: the volume and the number of faces, or the kind of the refusal
fn expect(name: &str, a: &Body, b: &Body, how: Combine, want: Result<(f64, usize), Refusal>) {
    let op = match how { Cut => "cut", Fuse => "fuse", Common => "common" };
    let name = format!("{name}-{op}");
    match (combine_touching(a, b, how), want) {
        (Ok(c), Ok((v, n))) => {
            let is = sound(&name, &c);
            assert!((is - v).abs() <= 1e-9 * v, "{name}: volume {is} and not {v}, faces {}", c.body.faces.len());
            assert_eq!(c.body.faces.len(), n, "{name}: faces {:?}", c.faces);
            dump(&name, &format!("{op} {v:.12} {n}"), &[("a", a), ("b", b), ("r", &c.body)]);
        }
        (Err(s), Err(k)) => assert_eq!(s.refusal, k, "{name}: {s}"),
        (Ok(c), Err(k)) => panic!("{name}: a body of {} where {k} was due", volume(&c.body)),
        (Err(s), Ok(_)) => panic!("{name}: {:?} {s}", s.refusal),
    }
}

/// the three operations with the common volume: fuse both ways round, and the pieces of a make a again
fn trio(name: &str, a: &Body, b: &Body, shared: f64, faces: [Result<usize, Refusal>; 3]) {
    let (va, vb) = (volume(a), volume(b));
    let with = |f: Result<usize, Refusal>, v: f64| f.map(|n| (v, n));
    expect(name, a, b, Cut, with(faces[0], va - shared));
    expect(name, a, b, Fuse, with(faces[1], va + vb - shared));
    expect(&format!("{name}-turned"), b, a, Fuse, with(faces[1], va + vb - shared));
    expect(name, a, b, Common, with(faces[2], shared));
    if faces[0].is_ok() && faces[2].is_ok() {
        let (x, y) = (combine_touching(a, b, Cut).unwrap().body, combine_touching(a, b, Common).unwrap().body);
        match combine_touching(&x, &y, Fuse) {
            Ok(c) => {
                let v = sound(name, &c);
                assert!((v - va).abs() < 1e-9 * va, "{name}: the two pieces make {v} and not {va}");
                assert_eq!(c.body.faces.len(), a.faces.len(), "{name}: the pieces together");
            }
            // (pieces that fell apart: none here)
            Err(s) => panic!("{name}: the pieces do not go together: {:?} {s}", s.refusal),
        }
    }
}

const NONE: Result<usize, Refusal> = Err(Refusal::Empty);

#[test]
fn faces_against_each_other() {
    let a = block([0.0; 3], [10.0, 10.0, 10.0]);
    // standing in the middle of a face; over its edge; a round one; whole face on whole face
    trio("on-top", &a, &block([3.0, 3.0, 10.0], [7.0, 7.0, 15.0]), 0.0, [Ok(6), Ok(11), NONE]);
    trio("over-the-edge", &a, &block([5.0, 2.0, 10.0], [15.0, 8.0, 15.0]), 0.0, [Ok(6), Ok(12), NONE]);
    trio("rod-on-top", &a, &rod([5.0, 5.0, 10.0], [0.0, 0.0, 1.0], 3.0, 5.0), 0.0, [Ok(6), Ok(8), NONE]);
    trio("rod-over-the-edge", &a, &rod([10.0, 5.0, 10.0], [0.0, 0.0, 1.0], 3.0, 5.0), 0.0, [Ok(6), Ok(9), NONE]);
    trio("same-size", &a, &block([0.0, 0.0, 10.0], [10.0, 10.0, 17.0]), 0.0, [Ok(6), Ok(6), NONE]);
    trio("flush-one-side", &a, &block([0.0, 3.0, 10.0], [5.0, 7.0, 17.0]), 0.0, [Ok(6), Ok(10), NONE]);
    // side by side with a step
    trio("beside", &a, &block([10.0, 0.0, 0.0], [15.0, 10.0, 5.0]), 0.0, [Ok(6), Ok(8), NONE]);
}

#[test]
fn round_faces_in_round_faces() {
    let plate = prism(&Outline::Path(vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]]), &[circle(0.0, 0.0, 3.0)], 5.0).unwrap();
    // a pin in its hole: as long, longer, not quite through
    trio("pin", &plate, &rod([0.0; 3], [0.0, 0.0, 1.0], 3.0, 5.0), 0.0, [Ok(7), Ok(6), NONE]);
    trio("pin-long", &plate, &rod([0.0; 3], [0.0, 0.0, 1.0], 3.0, 9.0), 0.0, [Ok(7), Ok(8), NONE]);
    trio("pin-short", &plate, &rod([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], 3.0, 3.0), 0.0, [Ok(7), Ok(10), NONE]);
    // cones
    let funnel = combine_touching(&block([-10.0, -10.0, 0.0], [10.0, 10.0, 5.0]), &turn(&[[0.0, 0.0], [2.0, 0.0], [4.5, 5.0], [0.0, 5.0]], [0.0; 3], [0.0, 0.0, 1.0]), Cut).unwrap().body;
    trio("plug", &funnel, &turn(&[[0.0, 1.0], [2.5, 1.0], [4.5, 5.0], [0.0, 5.0]], [0.0; 3], [0.0, 0.0, 1.0]), 0.0, [Ok(7), Ok(8), NONE]);
    // half a ball in its hollow, half a ring in its groove
    let cup = combine_touching(&block([-10.0, -10.0, -10.0], [10.0, 10.0, 0.0]), &ball([0.0; 3], 5.0), Cut).unwrap().body;
    let half = combine_touching(&ball([0.0; 3], 5.0), &block([-10.0, -10.0, 0.0], [10.0, 10.0, 10.0]), Cut).unwrap().body;
    assert!((volume(&half) / (2.0 / 3.0 * PI * 125.0) - 1.0).abs() < 1e-9);
    trio("ball-in-cup", &cup, &half, 0.0, [Ok(7), Ok(6), NONE]);
    let groove = combine_touching(&block([-10.0, -10.0, -10.0], [10.0, 10.0, 0.0]), &ring([0.0; 3], [0.0, 0.0, 1.0], 6.0, 2.0), Cut).unwrap().body;
    let bead = combine_touching(&ring([0.0; 3], [0.0, 0.0, 1.0], 6.0, 2.0), &block([-10.0, -10.0, 0.0], [10.0, 10.0, 10.0]), Cut).unwrap().body;
    trio("ring-in-groove", &groove, &bead, 0.0, [Ok(8), Ok(6), NONE]);
    trio("whole-ring-in-groove", &groove, &ring([0.0; 3], [0.0, 0.0, 1.0], 6.0, 2.0), 0.0, [Ok(8), Ok(8), NONE]);
}

#[test]
fn walls_in_walls() {
    let a = block([0.0; 3], [10.0, 10.0, 10.0]);
    // a slot whose side is the side of the part, one with two sides, a corner, a whole slice
    trio("slot-side", &a, &block([0.0, 3.0, 6.0], [4.0, 7.0, 12.0]), 4.0 * 4.0 * 4.0, [Ok(10), Ok(10), Ok(6)]);
    trio("slot-corner", &a, &block([0.0, 0.0, 6.0], [4.0, 4.0, 10.0]), 64.0, [Ok(9), Ok(6), Ok(6)]);
    trio("slice", &a, &block([0.0, 0.0, 6.0], [10.0, 10.0, 12.0]), 400.0, [Ok(6), Ok(6), Ok(6)]);
    trio("pocket-side", &a, &block([0.0, 3.0, 3.0], [4.0, 7.0, 7.0]), 64.0, [Ok(11), Ok(6), Ok(6)]);
    trio("through", &a, &block([0.0, 3.0, 0.0], [10.0, 6.0, 4.0]), 120.0, [Ok(10), Ok(6), Ok(6)]);
    // round walls in round walls
    let r = rod([0.0; 3], [0.0, 0.0, 1.0], 5.0, 20.0);
    trio("rod-end", &r, &rod([0.0, 0.0, 14.0], [0.0, 0.0, 1.0], 5.0, 6.0), PI * 25.0 * 6.0, [Ok(3), Ok(3), Ok(3)]);
    trio("rod-longer", &r, &rod([0.0, 0.0, 14.0], [0.0, 0.0, 1.0], 5.0, 10.0), PI * 25.0 * 6.0, [Ok(3), Ok(3), Ok(3)]);
    // a pin hole that ends exactly on a face
    trio("hole-to-the-face", &a, &rod([5.0, 5.0, 4.0], [0.0, 0.0, 1.0], 2.0, 6.0), PI * 4.0 * 6.0, [Ok(8), Ok(6), Ok(3)]);
    // a half round bar flush with the side (the axis in the wall)
    trio("half-round", &a, &rod([0.0, 5.0, 4.0], [0.0, 0.0, 1.0], 2.0, 6.0), PI * 2.0 * 6.0, [Ok(8), Ok(8), Ok(4)]);
}

#[test]
fn edges_and_corners_in_faces() {
    let a = block([0.0; 3], [10.0, 10.0, 10.0]);
    // a bar on its edge, a corner on a face, corner to corner, edge to edge: not solids; the others stay as they are
    let mut on_edge = prism(&Outline::Path(vec![[0.0, 0.0], [2.0, 2.0], [0.0, 4.0], [-2.0, 2.0]]), &[], 6.0).unwrap();
    turned(&mut on_edge, [2.0, 5.0, 10.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    trio("on-its-edge", &a, &on_edge, 0.0, [Ok(6), Err(Refusal::LineContact), NONE]);
    let tip = turn(&[[0.0, 0.0], [2.0, 4.0], [0.0, 4.0]], [5.0, 5.0, 10.0], [0.0, 0.0, 1.0]);
    trio("on-its-tip", &a, &tip, 0.0, [Ok(6), Err(Refusal::LineContact), NONE]);
    trio("corner-to-corner", &a, &block([10.0; 3], [15.0; 3]), 0.0, [Ok(6), Err(Refusal::LineContact), NONE]);
    trio("edge-to-edge", &a, &block([10.0, 10.0, 0.0], [15.0; 3]), 0.0, [Ok(6), Err(Refusal::LineContact), NONE]);
    trio("edge-to-edge-shorter", &a, &block([10.0, 10.0, 2.0], [15.0, 15.0, 6.0]), 0.0, [Ok(6), Err(Refusal::LineContact), NONE]);
    // the edge of a slanted cut runs along the edge of the box: a wedge off the corner
    let mut wedge = prism(&Outline::Path(vec![[0.0, 0.0], [4.0, 0.0], [0.0, 3.0]]), &[], 10.0).unwrap();
    turned(&mut wedge, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    trio("wedge", &a, &wedge, 60.0, [Ok(7), Ok(6), Ok(5)]);
    // from edge to edge: half of the box
    let half = prism(&Outline::Path(vec![[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]]), &[], 10.0).unwrap();
    trio("half", &a, &half, 500.0, [Ok(5), Ok(6), Ok(5)]);
    // a turned box whose corners lie in the sides
    let diamond = prism(&Outline::Path(vec![[5.0, 0.0], [10.0, 5.0], [5.0, 10.0], [0.0, 5.0]]), &[], 6.0).unwrap().placed([0.0, 0.0, 4.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
    expect("diamond", &a, &diamond, Common, Ok((300.0, 6)));
    expect("diamond", &a, &diamond, Fuse, Ok((1000.0, 6)));
    expect("diamond", &a, &diamond, Cut, Err(Refusal::LineContact));
}

#[test]
fn tangent_faces() {
    let a = block([0.0; 3], [20.0, 20.0, 10.0]);
    let line = Err(Refusal::LineContact);
    trio("lying-rod", &a, &rod([4.0, 10.0, 13.0], [1.0, 0.0, 0.0], 3.0, 10.0), 0.0, [Ok(6), line, NONE]);
    trio("lying-rod-over", &a, &rod([-4.0, 10.0, 13.0], [1.0, 0.0, 0.0], 3.0, 40.0), 0.0, [Ok(6), line, NONE]);
    trio("ball-on-plate", &a, &ball([10.0, 10.0, 14.0], 4.0), 0.0, [Ok(6), line, NONE]);
    trio("ring-on-plate", &a, &ring([10.0, 10.0, 12.0], [0.0, 0.0, 1.0], 5.0, 2.0), 0.0, [Ok(6), line, NONE]);
    let r = rod([0.0; 3], [0.0, 0.0, 1.0], 5.0, 20.0);
    trio("rods-side-by-side", &r, &rod([8.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0, 20.0), 0.0, [Ok(3), line, NONE]);
    trio("rods-side-by-side-2", &r, &rod([8.0, 0.0, 4.0], [0.0, 0.0, 1.0], 3.0, 40.0), 0.0, [Ok(3), line, NONE]);
    trio("rods-crossed", &r, &rod([8.0, -10.0, 10.0], [0.0, 1.0, 0.0], 3.0, 20.0), 0.0, [Ok(3), line, NONE]);
    // from inside: a cut would leave a wall of no thickness; fuse and common are the one or the other body
    let inside = rod([4.0, 10.0, 2.0], [0.0, 0.0, 1.0], 4.0, 8.0);
    expect("hole-to-the-wall", &a, &inside, Cut, Err(Refusal::LineContact));
    expect("hole-to-the-wall", &a, &inside, Fuse, Ok((4000.0, 6)));
    expect("hole-to-the-wall", &a, &inside, Common, Ok((PI * 16.0 * 8.0, 3)));
    let under = rod([3.0, 10.0, 7.0], [1.0, 0.0, 0.0], 3.0, 10.0);
    expect("hole-under-the-top", &a, &under, Cut, Err(Refusal::LineContact));
    expect("hole-under-the-top", &a, &under, Common, Ok((PI * 90.0, 3)));
    expect("ball-under-the-top", &a, &ball([10.0, 10.0, 6.0], 4.0), Cut, Err(Refusal::LineContact));
    expect("ball-under-the-top", &a, &ball([10.0, 10.0, 6.0], 4.0), Common, Ok((4.0 / 3.0 * PI * 64.0, 1)));
}

/// the four joint numbers of this boolean as they were up to 0.0.98: a model can still be given them, and then all is as it was
fn as_before() -> cadaster_kernel::numbers::Scope {
    use cadaster_kernel::numbers::{scope, Numbers, ZERO};
    scope(Some(Numbers::made(ZERO, &["same_point", "lies_on", "same_geometry", "contact"].map(|m| (["length.", m, ".boolean_touch_same"].concat(), 1e-6)).each_ref().map(|x| (x.0.as_str(), x.1)))))
}

/// one length is the precision of zero: nearer is the same, farther is apart, and nothing is refused between
#[test]
fn nothing_lies_between_the_same_and_apart() {
    assert_eq!((SAME, CLOSE), (1e-5, 1e-5));
    let a = block([0.0; 3], [10.0, 10.0, 10.0]);
    for (gap, joins) in [(1e-7, true), (3e-6, true), (8e-6, true), (9.9e-6, true), (1.5e-5, false), (3e-5, false), (1e-4, false)] {
        for d in [gap, -gap] {
            // faces, edges and corners flush but for d: what touches joins; what is farther apart leaves two, or two walls where d is a step
            let beside = block([10.0 + d, 0.0, 0.0], [20.0, 10.0, 10.0]);
            let stepped = block([10.0, d, 0.0], [20.0, 10.0 + d, 10.0]);
            let slot = block([d, 3.0, 6.0], [4.0, 7.0, 12.0]);
            let plate = prism(&common::rect(20.0, 20.0), &[circle(10.0, 10.0, 3.0)], 5.0).unwrap();
            let pin = rod([10.0, 10.0, 0.0], [0.0, 0.0, 1.0], 3.0 + d, 9.0);
            // (the older boolean knows the same length: snap and band; what it is not sure of it leaves to the one above: Touching)
            let older = combine(&a, &beside, Fuse);
            let sure = |faces: usize| match &older { Ok(b) => b.faces.len() == faces, Err(e) => *e == Refusal::Touching };
            let newer = combine_touching(&a, &beside, Fuse);
            // (this one has no place in a strip narrower than about twice zero that is clear of both its edges: refused, never guessed)
            let kept = |c: Result<Change, cadaster_kernel::Stop>, n: usize| match c { Ok(c) => c.body.faces.len() == n, Err(e) => gap < 2.5e-5 && e.refusal == Refusal::Touching };
            match (joins, d > 0.0) {
                (true, _) => {
                    assert!(sure(6), "{d:e}");
                    assert_eq!(newer.unwrap().body.faces.len(), 6, "{d:e}");
                    assert_eq!(combine_touching(&a, &stepped, Fuse).unwrap_or_else(|e| panic!("{d:e} {e:?}")).body.faces.len(), 6, "{d:e}");
                    // (the older one may leave a corner beside a corner to the one above, as it says: Touching)
                    assert!(match combine(&a, &stepped, Fuse) { Ok(b) => b.faces.len() == 6, Err(e) => e == Refusal::Touching }, "{d:e}");
                    assert_eq!(combine_touching(&a, &slot, Cut).unwrap_or_else(|e| panic!("{d:e} {e:?}")).body.faces.len(), 10, "{d:e}");
                    assert_eq!(combine_touching(&plate, &pin, Fuse).unwrap_or_else(|e| panic!("{d:e} {e:?}")).body.faces.len(), 8, "{d:e}");
                }
                (false, true) => {
                    assert_eq!((older.unwrap_err(), newer.unwrap_err().refusal), (Refusal::Pieces, Refusal::Pieces), "{d:e}");
                    assert!(kept(combine_touching(&a, &stepped, Fuse), 10), "{d:e}: the step is there");
                    assert_eq!(combine(&a, &stepped, Fuse).unwrap().faces.len(), 10, "{d:e}: the step is there");
                    assert!(kept(combine_touching(&a, &slot, Cut), 11), "{d:e}: the thin wall is there");
                }
                (false, false) => {
                    // (as above: the strips that overlap are narrower than twice zero; the older boolean, asked first, does it)
                    let v = older.unwrap();
                    assert!((volume(&v) - 2000.0).abs() < 1e-6, "{d:e}");
                    assert!(kept(newer, 6), "{d:e}");
                    // a pin with room round it does not hold the plate
                    assert_eq!(combine_touching(&plate, &pin, Fuse).unwrap_err().refusal, Refusal::Pieces, "{d:e}");
                }
            }
        }
    }
}

#[test]
fn nearly_the_same() {
    let _numbers = as_before();
    let a = block([0.0; 3], [10.0, 10.0, 10.0]);
    for (gap, snaps) in [(0.0, true), (1e-9, true), (1e-7, true), (5e-7, true), (3e-6, false), (8e-6, false)] {
        for s in [1.0, -1.0] {
            let d = s * gap;
            let name = format!("near {d:e}");
            // on top, a slot flush with the side, a pin in its hole
            let top = block([3.0, 3.0, 10.0 + d], [7.0, 7.0, 15.0]);
            let slot = block([d, 3.0, 6.0], [4.0, 7.0, 12.0]);
            let plate = prism(&common::rect(20.0, 20.0), &[circle(10.0, 10.0, 3.0)], 5.0).unwrap();
            let pin = rod([10.0, 10.0, 0.0], [0.0, 0.0, 1.0], 3.0 + d, 9.0);
            for (k, x, y, how, v, n) in [("top", &a, &top, Fuse, 1080.0, 11), ("slot", &a, &slot, Cut, 936.0, 10), ("slot", &a, &slot, Fuse, 1032.0, 10), ("pin", &plate, &pin, Fuse, 2000.0 + PI * 36.0, 8), ("pin", &plate, &pin, Cut, 2000.0 - PI * 45.0, 7)] {
                match combine_touching(x, y, how) {
                    Ok(c) => {
                        assert!(snaps, "{name} {k}: a body");
                        let is = sound(&name, &c);
                        // (as much as the gap times the area it is seen over)
                        assert!((is - v).abs() <= 1e-9 * v + gap * 200.0, "{name} {k}: {is} {v}");
                        assert_eq!(c.body.faces.len(), n, "{name} {k}");
                    }
                    Err(e) => {
                        assert!(!snaps && e.refusal == Refusal::NearlySame, "{name} {k}: {:?} {e}", e.refusal);
                        assert!(e.text.contains("1e-6 mm") && e.text.contains("1e-5 mm"), "{e}");
                    }
                }
            }
        }
    }
    // farther than CLOSE it is what was drawn: the worker's 0.0001 mm
    let slot = block([1e-4, 3.0, 6.0], [4.0, 7.0, 12.0]);
    let v = 1000.0 - (4.0 - 1e-4) * 16.0;
    let c = combine_touching(&a, &slot, Cut).unwrap();
    assert!((sound("a thin wall", &c) - v).abs() < 1e-9 * v);
    assert_eq!(c.body.faces.len(), 11);
}

/// a lying rod that reaches a hair into the plate: a groove from 1e-4 mm on, nothing below SAME; with the numbers of before refused between
#[test]
fn a_hair_deep() {
    let a = block([0.0; 3], [20.0, 20.0, 10.0]);
    let rod_at = |h: f64| rod([-1.0, 10.0, 15.0 - h], [1.0, 0.0, 0.0], 5.0, 22.0);
    let h: f64 = 1e-4;
    let area = 25.0 * (h * (10.0 - h)).sqrt().atan2(5.0 - h) - (5.0 - h) * (h * (10.0 - h)).sqrt();
    let c = combine_touching(&a, &rod_at(h), Cut).unwrap();
    assert!((sound("groove", &c) - 4000.0 + 20.0 * area).abs() < 1e-8);
    assert_eq!(c.body.faces.len(), 8);
    let m = combine_touching(&a, &rod_at(h), Common).unwrap();
    assert!((sound("sliver", &m) / (20.0 * area) - 1.0).abs() < 1e-5);
    expect("deep-3e-6", &a, &rod_at(3e-6), Cut, Ok((4000.0, 6)));
    {
        let _numbers = as_before();
        expect("deep-3e-6-before", &a, &rod_at(3e-6), Cut, Err(Refusal::NearlySame));
    }
    expect("deep-1e-7", &a, &rod_at(1e-7), Cut, Ok((4000.0, 6)));
    expect("deep-1e-7", &a, &rod_at(1e-7), Fuse, Err(Refusal::LineContact));
}

/// a slanted slot wall that is the tangent plane of a half cone (the feed slot of a solder spool)
#[test]
fn a_wall_tangent_to_a_cone() {
    let pin = turn(&[[0.0, 0.0], [5.0, 0.0], [4.0, 80.0], [0.0, 80.0]], [0.0; 3], [0.0, 0.0, 1.0]);
    let mut slot = prism(&Outline::Path(vec![[0.0, 76.0], [0.8, 76.0], [1.925, 81.0], [0.0, 81.0]]), &[], 12.0).unwrap();
    turned(&mut slot, [0.0, 6.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]);
    let funnel = turn(&[[0.0, 76.0], [0.8, 76.0], [1.925, 81.0], [0.0, 81.0]], [0.0; 3], [0.0, 0.0, 1.0]);
    let a = combine_touching(&pin, &slot, Cut).unwrap().body;
    let c = combine_touching(&a, &funnel, Cut).unwrap();
    // the half of the cone that lies in the slot takes nothing: half a cone from 0.8 to 1.7 wide, 4 high
    let half = PI * 4.0 / 6.0 * (0.64 + 0.8 * 1.7 + 1.7 * 1.7);
    assert!((volume(&a) - sound("funnel", &c) - half).abs() < 1e-8);
    dump("funnel", &format!("cut {:.9} {}", volume(&c.body), c.body.faces.len()), &[("a", &a), ("b", &funnel), ("r", &c.body)]);
}

/// free-form walls: only where they are the same net of control points, as after a cut
#[test]
fn walls_of_splines() {
    let hexagon = Outline::Path((0..6).map(|i| { let a = f64::from(i) * PI / 3.0; [20.0 * a.cos(), 20.0 * a.sin()] }).collect());
    let a = twisted(&hexagon, &[], 40.0, 60.0).unwrap();
    let half = block([-50.0, -50.0, 15.0], [50.0, 50.0, 60.0]);
    let low = combine_touching(&a, &half, Cut).unwrap().body;
    let high = combine_touching(&a, &half, Common).unwrap().body;
    let area = 1.5 * 3f64.sqrt() * 400.0;
    for (name, x, y) in [("low-high", &low, &high), ("high-low", &high, &low)] {
        let c = combine_touching(x, y, Fuse).unwrap_or_else(|e| panic!("{name}: {:?} {e}", e.refusal));
        let v = sound(name, &c);
        assert!((v / (area * 40.0) - 1.0).abs() < 1e-7, "{name}: {v}");
        assert_eq!(c.body.faces.len(), 8, "{name}: one face each: {:?}", c.faces);
        dump(name, &format!("fuse {v:.9} 8"), &[("a", x), ("b", y), ("r", &c.body)]);
    }
    // the same wall made anew by another height is another surface: refused, not guessed
    let other = twisted(&hexagon, &[], 41.0, 61.5).unwrap();
    let s = combine_touching(&a, &other, Cut).map(|c| volume(&c.body)).unwrap_err();
    assert!(matches!(s.refusal, Refusal::Touching | Refusal::NearlySame), "{:?} {s}", s.refusal);
}

/// the smallest case of the report: half a ring whose end meets a round bar, and both ends of it in one plane
#[test]
fn ring_and_bar() {
    let half = combine_touching(&ring([0.0; 3], [0.0, 0.0, 1.0], 10.0, 2.0), &block([-20.0, -20.0, -3.0], [20.0, 0.0, 3.0]), Cut).unwrap().body;
    let v = PI * PI * 10.0 * 4.0;
    assert!((volume(&half) / v - 1.0).abs() < 1e-9);
    let bar = rod([10.0, -5.0, 0.0], [0.0, 1.0, 0.0], 2.0, 5.0);
    trio("hook", &half, &bar, 0.0, [Ok(half.faces.len()), Ok(4), NONE]);
    let one = combine_touching(&half, &bar, Fuse).unwrap().body;
    let two = combine_touching(&one, &rod([-10.0, -5.0, 0.0], [0.0, 1.0, 0.0], 2.0, 5.0), Fuse).unwrap();
    assert!((sound("staple", &two) - v - 2.0 * PI * 20.0).abs() < 1e-7);
    assert_eq!(two.body.faces.len(), 5);
}

/// a body far larger than the place of the touch: the time goes into what is near
#[test]
fn many_faces() {
    let holes: Vec<Outline> = (0..400).map(|i| circle(5.0 + 10.0 * f64::from(i % 20), 5.0 + 10.0 * f64::from(i / 20), 3.0)).collect();
    let plate = prism(&common::rect(200.0, 200.0), &holes, 5.0).unwrap();
    let start = std::time::Instant::now();
    let c = combine_touching(&plate, &rod([5.0, 5.0, 0.0], [0.0, 0.0, 1.0], 3.0, 9.0), Fuse).unwrap();
    eprintln!("400 holes, one pin: {:?}", start.elapsed());
    assert!((volume(&c.body) - (200.0 * 200.0 * 5.0 - 400.0 * PI * 45.0 + PI * 81.0)).abs() < 1e-6);
    assert_eq!(c.body.faces.len(), 6 + 400 + 1);
}

/// a body of the random test: flat and round things on a coarse grid, so that nearly every pair has faces, edges or corners
/// in common; some of them moved by a hair
fn some(rng: &mut Rng, hair: f64) -> Body {
    let mut at = |lo: i32, n: i32| f64::from(lo + (rng.next() * f64::from(n)) as i32);
    let axis = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]][at(0, 3) as usize];
    let (o, kind) = ([at(0, 7), at(0, 7), at(0, 7)], at(0, 8) as usize);
    let (w, h, l) = (at(1, 5), at(1, 5), at(1, 6));
    let o = [o[0] + hair, o[1] - hair, o[2] + hair];
    let path = |p: &[[f64; 2]]| Outline::Path(p.to_vec());
    match kind {
        0 | 1 => block(o, [o[0] + w, o[1] + h, o[2] + l]),
        2 | 3 => rod(o, axis, f64::min(w, 3.0), l),
        // a wedge, a six-sided bar, a bar with a round side, a tube
        4 => placed(prism(&path(&[[0.0, 0.0], [w, 0.0], [0.0, h]]), &[], l).unwrap(), o, axis),
        5 => placed(prism(&path(&[[-w, 0.0], [0.0, -h], [w, -h], [2.0 * w, 0.0], [w, h], [0.0, h]]), &[], l).unwrap(), o, axis),
        6 => placed(prism(&Outline::Bent { start: [0.0, -w], sides: vec![Side::Line([h, -w]), Side::Arc { to: [h, w], center: [h, 0.0], ccw: true }, Side::Line([0.0, w])], }, &[], l).unwrap_or_else(|_| prism(&circle(0.0, 0.0, 2.0), &[], l).unwrap()), o, axis),
        _ => placed(prism(&circle(0.0, 0.0, w + 1.0), &[circle(0.0, 0.0, w)], l).unwrap(), o, axis),
    }
}

/// TOUCH_PAIRS=<n> (120), TOUCH_SEED=<first>: with TOUCH_DUMP the volumes are compared with OpenCascade by tools/check_touch.py
#[test]
fn random_pairs() {
    let env = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (n, seed) = (env("TOUCH_PAIRS", 120), env("TOUCH_SEED", 1));
    let mut said: std::collections::BTreeMap<String, usize> = Default::default();
    let (mut good, mut bad) = (0, Vec::new());
    let (mut gained, mut differ, mut only_old) = (0, Vec::new(), Vec::new());
    for i in seed..seed + n {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ (i * 7919 + 13));
        (0..8).for_each(|_| { rng.next(); });
        // one pair in four is off the grid by a hair
        let hair = if i % 4 == 0 { [1e-9, 1e-7, 3e-7, 4e-6, 1e-4, 1e-3][(rng.next() * 6.0) as usize] } else { 0.0 };
        let (a, b) = (some(&mut rng, 0.0), some(&mut rng, hair));
        let name = format!("r{i}");
        let (va, vb) = (volume(&a), volume(&b));
        let mut v = [None; 3];
        let mut gone = [false; 3];
        for (k, how, op) in [(0, Cut, "cut"), (1, Fuse, "fuse"), (2, Common, "common")] {
            // the older boolean, where it knows an answer: the same body, with as many faces
            let old = combine(&a, &b, how);
            match (&old, combine_touching(&a, &b, how)) {
                (Ok(x), Ok(y)) => {
                    let off = (volume(x) - volume(&y.body)).abs();
                    if off > 1e-9 * (va + vb) + if hair <= SAME { hair * 400.0 } else { 0.0 } || x.faces.len() != y.body.faces.len() {
                        differ.push(format!("{name}-{op} hair {hair:e}: {off:e}, faces {} {}", x.faces.len(), y.body.faces.len()));
                    }
                }
                (Ok(_), Err(s)) => only_old.push(format!("{name}-{op} hair {hair:e}: {:?} {}", s.refusal, s.text)),
                (Err(Refusal::Touching | Refusal::Unsupported), Ok(_)) => gained += 1,
                _ => {}
            }
            match combine_touching(&a, &b, how) {
                Ok(c) => {
                    let is = sound(&format!("{name}-{op}"), &c);
                    good += 1;
                    v[k] = Some(is);
                    dump(&format!("{name}-{op}"), &format!("{op} {is:.12} {}", c.body.faces.len()), &[("a", &a), ("b", &b), ("r", &c.body)]);
                }
                Err(s) => {
                    *said.entry(format!("{:?}", s.refusal)).or_default() += 1;
                    if (s.refusal == Refusal::NearlySame && hair != 4e-6) || s.refusal == Refusal::Touching || s.refusal == Refusal::Unsupported {
                        eprintln!("{name}-{op} hair {hair:e}: {:?} {}", s.refusal, s.text);
                    }
                    gone[k] = s.refusal == Refusal::Empty;
                    if gone[k] {
                        v[k] = Some(0.0);
                    }
                    dump(&format!("{name}-{op}"), &format!("{op} {:?} 0", s.refusal), &[("a", &a), ("b", &b)]);
                }
            }
        }
        // (what is snapped may be off by the hair times the faces)
        let slack = 1e-9 * (va + vb) + if hair <= SAME { hair * 400.0 } else { 0.0 };
        let mut must = |ok: bool, what: &str| if !ok { bad.push(format!("{name} {what} {v:?} of {va} {vb} hair {hair}")) };
        if let (Some(x), Some(y)) = (v[0], v[2]) { must((x + y - va).abs() <= slack, "cut + common") }
        if let (Some(x), Some(y)) = (v[1], v[2]) { must((x + y - va - vb).abs() <= slack, "fuse + common") }
        if let (Some(x), Some(y)) = (v[0], v[1]) { must((x + vb - y).abs() <= slack, "cut + tool = fuse") }
    }
    eprintln!("random pairs {n}: {good} bodies, WRONG {}, refused {said:?}", bad.len());
    eprintln!("against combine: {gained} more, other faces or volume {differ:#?}, refused only here {only_old:#?}");
    assert!(bad.is_empty() && differ.is_empty(), "{bad:#?} {differ:#?}");
}

/// a cut that leans by a hair: the wedge it takes is three times the precision of zero thick at its end, and it is taken as sharply as before
#[test]
fn a_wedge_of_a_few_hundred_thousandths() {
    let a = block([0.0; 3], [60.0, 40.0, 2.0]);
    let v: f64 = 0.001f64.to_radians();
    let mut tool = block([0.0, -10.0, 0.0], [90.0, 50.0, 30.0]);
    turned(&mut tool, [60.0, 0.0, 0.0], [v.cos(), 0.0, v.sin()], [0.0, 1.0, 0.0], [-v.sin(), 0.0, v.cos()]);
    let c = combine_touching(&a, &tool, Cut).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(c.body.faces.len(), 6);
    assert!((sound("wedge", &c) - (4800.0 - 40.0 * 0.5 * 2.0 * 2.0 * v.tan())).abs() < 1e-6, "{}", volume(&c.body));
}
