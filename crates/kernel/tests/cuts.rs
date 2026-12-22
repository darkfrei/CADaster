// changes of bodies with faces and edges that the kernel's own builders do not make (as parts
// read from STEP files have them): a change is right or refused, never wrong
use cadaster_kernel::*;
use std::f64::consts::PI;

const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

fn block(x: f64, y: f64, z: f64) -> Body {
    prism(&Outline::Path(vec![[0.0, 0.0], [x, 0.0], [x, y], [0.0, y]]), &[], z).unwrap()
}

fn circle(x: f64, y: f64, r: f64) -> Outline {
    Outline::Circle { center: [x, y], radius: r }
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Outline {
    Outline::Path(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

// the flat face with the normal n (sign of z) at the height z
fn flat(b: &Body, z: f64, n: f64) -> FaceId {
    let k = b.faces.iter().position(|f| matches!(&f.surface, Surface::Plane { origin, normal } if (origin[2] - z).abs() < 1e-9 && (normal[2] - n).abs() < 1e-9));
    FaceId(k.expect("face") as u32)
}

fn sound(b: &Body) {
    b.check().unwrap();
    let v = b.volume_checked().unwrap();
    let m = b.mesh_checked_rel(0.01, MESH_REL).unwrap();
    let mv: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0).sum();
    assert!((mv / v - 1.0).abs() < 2e-3, "mesh {mv} body {v}");
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} is not {b}");
}

// a change that must be refused with the body untouched, or have the volume `want`
fn right_or_refused(b: &Body, want: f64, f: impl Fn(&mut Body) -> Result<(), Refusal>) {
    let mut w = b.clone();
    match f(&mut w) {
        Ok(()) => {
            sound(&w);
            near(w.volume_checked().unwrap(), want);
        }
        Err(_) => assert_eq!(&w, b),
    }
}

// a wedge 20 long, 10 wide: flat top at z = 0, its underside runs from z = -2 at x = 0 to
// z = -12 at x = 20
fn wedge() -> Body {
    let p = prism(&Outline::Path(vec![[0.0, 0.0], [0.0, -2.0], [20.0, -12.0], [20.0, 0.0]]), &[], 10.0).unwrap();
    // profile x -> x, profile y -> z, height -> -y
    p.placed([0.0, 10.0, 0.0], X, Z, [0.0, -1.0, 0.0]).unwrap()
}

#[test]
fn a_pocket_sees_a_sloped_underside() {
    let b = wedge();
    let v = b.volume();
    near(v, 1400.0);
    let top = flat(&b, 0.0, 1.0);
    // clear of the slope: at x = 9 the wedge is 6.5 deep
    let mut w = b.clone();
    w.pocket(top, &rect(9.0, 3.0, 12.0, 6.0), 6.0).unwrap();
    sound(&w);
    near(w.volume(), v - 54.0);
    let mut w = b.clone();
    w.pocket(top, &circle(12.0, 5.0, 2.0), 6.0).unwrap();
    near(w.volume(), v - 24.0 * PI);
    // through the slope: what is removed ends at the slope. mean depth at x: 2 + x / 2
    right_or_refused(&b, v - 9.0 * 7.25, |w| w.pocket(top, &rect(9.0, 3.0, 12.0, 6.0), 9.0).map(|_| ()));
    right_or_refused(&b, v - 4.0 * PI * 8.0, |w| w.pocket(top, &circle(12.0, 5.0, 2.0), 11.0).map(|_| ()));
}

#[test]
fn a_boss_does_not_grow_into_what_hangs_over_it() {
    // a C seen along y: floor 0..2, back wall, roof 8..10
    let c = Outline::Path(vec![[0.0, 0.0], [20.0, 0.0], [20.0, 2.0], [2.0, 2.0], [2.0, 8.0], [20.0, 8.0], [20.0, 10.0], [0.0, 10.0]]);
    let b = prism(&c, &[], 10.0).unwrap().placed([0.0, 10.0, 0.0], X, Z, [0.0, -1.0, 0.0]).unwrap();
    let v = b.volume();
    let floor = flat(&b, 2.0, 1.0);
    let mut w = b.clone();
    w.boss(floor, &circle(10.0, 5.0, 2.0), 5.0).unwrap();
    sound(&w);
    near(w.volume(), v + 20.0 * PI);
    // up to the roof and through it
    right_or_refused(&b, v + 4.0 * PI * 6.0, |w| w.boss(floor, &circle(10.0, 5.0, 2.0), 7.0).map(|_| ()));
    right_or_refused(&b, v + 4.0 * PI * 7.0, |w| w.boss(floor, &circle(10.0, 5.0, 2.0), 9.0).map(|_| ()));
    // a hole in the roof that is wider: the boss goes through it freely
    let mut h = b.clone();
    h.drill([10.0, 5.0, 7.0], Z, 3.0, 0.0, 5.0).unwrap();
    let v = h.volume();
    h.boss(flat(&h, 2.0, 1.0), &circle(10.0, 5.0, 2.0), 12.0).unwrap();
    sound(&h);
    near(h.volume(), v + 48.0 * PI);
}

// a cone of 45 degrees along x with its tip in the origin, the part with x < 3 and z > 1: the
// flat face z = 1 (looking down) lies between the hyperbola x^2 = y^2 + 1 and the line x = 3
fn cone_slice() -> Body {
    let mut b = Body::empty();
    let w = 8f64.sqrt();
    b.vertices = vec![[3.0, -w, 1.0], [3.0, w, 1.0]];
    let (l, r) = (VertexId(0), VertexId(1));
    b.edges = vec![
        Edge::Hyperbola { from: l, to: r, center: [0.0, 0.0, 1.0], axis: Z, refdir: X, a: 1.0, b: 1.0 },
        Edge::Line { from: l, to: r },
        // over the top: from +y through +z to -y about +x
        Edge::Arc { from: r, to: l, center: [3.0, 0.0, 0.0], axis: X, radius: 3.0 },
    ];
    let (h, s, a) = (EdgeId(0), EdgeId(1), EdgeId(2));
    b.faces = vec![
        Face { surface: Surface::Plane { origin: [0.0, 0.0, 1.0], normal: [0.0, 0.0, -1.0] }, outward: true, outer: vec![(h, false), (s, true)], inner: vec![] },
        Face { surface: Surface::Plane { origin: [3.0, 0.0, 0.0], normal: X }, outward: true, outer: vec![(s, false), (a, false)], inner: vec![] },
        Face { surface: Surface::Cone { origin: [3.0, 0.0, 0.0], axis: X, radius: 3.0, half_angle: PI / 4.0 }, outward: true, outer: vec![(h, true), (a, true)], inner: vec![] },
    ];
    sound(&b);
    b
}

#[test]
fn a_flat_face_with_a_hyperbola_edge_is_not_taken_for_its_chord() {
    let b = cone_slice();
    let v = b.volume_checked().unwrap();
    let f = flat(&b, 1.0, -1.0);
    // the chord of the hyperbola is the line x = 3: seen so the face has no inside at all
    assert_eq!(b.face_at([2.0, 0.0, 1.0]), Some(f));
    assert_eq!(b.face_at([2.0, 1.9, 1.0]), None);
    let mut w = b.clone();
    w.pocket(f, &circle(2.3, 0.0, 0.3), 0.5).unwrap();
    sound(&w);
    near(w.volume_checked().unwrap(), v - 0.045 * PI);
    // over the hyperbola: refused in every form of the outline
    for o in [circle(1.2, 0.0, 0.3), rect(0.8, -0.2, 1.4, 0.2), Outline::Bent { start: [0.9, 0.2], sides: vec![Side::Arc { to: [0.9, -0.2], center: [0.9, 0.0], ccw: true }, Side::Line([1.5, -0.2]), Side::Line([1.5, 0.2]), Side::Line([0.9, 0.2])] }] {
        let mut w = b.clone();
        assert!(w.pocket(f, &o, 0.05).is_err());
        assert!(w.boss(f, &o, 0.05).is_err());
        assert_eq!(w, b);
    }
    // clear of the edges, but too deep: out through the cone above (z = x there)
    let mut w = b.clone();
    assert!(w.pocket(f, &circle(2.3, 0.0, 0.3), 1.7).is_err());
    assert_eq!(w, b);
    // a hole right through: over the disc (r, phi) the height sqrt(x^2 - y^2) - 1
    let hole = 2.0 * PI * 0.09 * simpson(|s| s * simpson(|t| {
        let (y, x) = (2.0 * PI * t).sin_cos();
        ((2.3 + 0.3 * s * x).powi(2) - (0.3 * s * y).powi(2)).sqrt() - 1.0
    }));
    assert_eq!(w.drill([2.3, 0.0, 0.0], Z, 0.3, 0.0, 5.0).unwrap(), 1);
    sound(&w);
    assert!((w.volume_checked().unwrap() - v + hole).abs() < 1e-7);
}

#[test]
fn a_boss_beside_a_leaning_wall_is_not_let_into_it() {
    // a block with a tapered boss that widens upward: stud beside it grows into the overhang
    let mut b = block(30.0, 20.0, 5.0);
    b.boss_tapered(flat(&b, 5.0, 1.0), &rect(10.0, 5.0, 20.0, 15.0), 10.0, -30.0).unwrap();
    sound(&b);
    let v = b.volume();
    let top = flat(&b, 5.0, 1.0);
    let mut w = b.clone();
    w.boss(top, &circle(6.0, 10.0, 1.0), 4.0).unwrap();
    sound(&w);
    near(w.volume(), v + 4.0 * PI);
    // the overhang reaches x = 7 at the height 5.2 above the plate
    let mut w = b.clone();
    if w.boss(top, &circle(6.0, 10.0, 1.0), 9.0).is_ok() {
        sound(&w);
        assert!(w.volume() < v + 9.0 * PI - 0.1);
    }
}

#[test]
fn a_round_chamfer_sees_an_arc_that_reaches_into_its_zone() {
    // a square bar whose underside has a slot with a round end that bulges towards a corner
    let mut b = block(20.0, 20.0, 6.0);
    let slot = Outline::Bent { start: [14.0, 10.0], sides: vec![Side::Line([14.0, 9.0]), Side::Line([18.0, 14.0]), Side::Arc { to: [14.0, 18.0], center: [14.5, 14.5], ccw: true }, Side::Line([14.0, 10.0])] };
    if b.pocket(flat(&b, 0.0, -1.0), &slot, 5.0).is_err() {
        return;
    }
    let v = b.volume();
    let top = flat(&b, 6.0, 1.0);
    let mut w = b.clone();
    if w.round_chamfer(top, [10.0, 10.0], 18.0, 40.0).is_ok() {
        sound(&w);
        assert!(w.volume() < v);
    } else {
        assert_eq!(w, b);
    }
}

#[test]
fn a_hole_sees_round_faces_that_only_the_general_mesher_knows() {
    // the cone slice again, now with holes that pass close to and through the cone's side
    let b = cone_slice();
    let v = b.volume_checked().unwrap();
    // square to the end face x = 3, blind, inside the cone: at x = 2.2 the cone is 2.2 wide
    let mut w = b.clone();
    assert_eq!(w.drill([4.0, 0.0, 1.6], [-1.0, 0.0, 0.0], 0.3, 0.0, 1.8).unwrap(), 1);
    sound(&w);
    near(w.volume_checked().unwrap(), v - 0.09 * PI * 0.8);
    // on to x = 1.7 it comes out through the cone
    let mut w = b.clone();
    if w.drill([4.0, 0.0, 1.6], [-1.0, 0.0, 0.0], 0.3, 0.0, 2.3).is_ok() {
        // from x = sqrt(y^2 + z^2) or from 1.7, whichever is larger, to 3
        sound(&w);
        let hole = 2.0 * PI * 0.09 * simpson(|s| s * simpson(|t| {
            let (y, z) = (2.0 * PI * t).sin_cos();
            3.0 - (0.3 * s * y).hypot(1.6 + 0.3 * s * z).max(1.7)
        }));
        assert!((w.volume_checked().unwrap() - v + hole).abs() < 1e-5);
    } else {
        assert_eq!(w, b);
    }
}

// ---------------------------------------------------------------- the local boolean

fn bar(r: f64, h: f64) -> Body {
    prism(&circle(0.0, 0.0, r), &[], h).unwrap()
}

// all three operations and the sums that must hold; the volume in common
fn three(a: &Body, b: &Body) -> f64 {
    let [cut, common, fuse] = [Combine::Cut, Combine::Common, Combine::Fuse].map(|h| {
        let c = change(a, b, h).unwrap_or_else(|e| panic!("{h:?}: {e}"));
        sound(&c.body);
        assert_eq!((c.faces.len(), c.edges.len(), c.vertices.len()), (c.body.faces.len(), c.body.edges.len(), c.body.vertices.len()));
        c.body.volume_checked().unwrap()
    });
    let (va, vb) = (a.volume_checked().unwrap(), b.volume_checked().unwrap());
    let tol = 1e-7 * (va + vb);
    assert!((cut + common - va).abs() < tol, "cut {cut} + common {common} is not {va}");
    assert!((fuse + common - va - vb).abs() < tol, "fuse {fuse}, common {common}, {va} {vb}");
    common
}

// the integral of f from 0 to 1 (Simpson)
fn simpson(f: impl Fn(f64) -> f64) -> f64 {
    let n = 2000;
    (0..=n).map(|k| f(k as f64 / n as f64) * if k == 0 || k == n { 1.0 } else if k % 2 == 1 { 4.0 } else { 2.0 }).sum::<f64>() / (3 * n) as f64
}

#[test]
fn two_cylinders_that_cross() {
    let a = bar(5.0, 30.0);
    // a thin one square through the thick one
    let b = bar(2.0, 20.0).placed([-10.0, 0.0, 15.0], Y, Z, X).unwrap();
    let got = three(&a, &b);
    // over the disc of the thin one (r, phi) the length inside the thick one
    let want = 4.0 * PI * simpson(|s| 2.0 * s * simpson(|t| 2.0 * (25.0 - (2.0 * s * (2.0 * PI * t).cos()).powi(2)).sqrt()));
    assert!((got - want).abs() < 1e-7 * want, "{got} {want}");
    // beside the axis, at a slant, and one that leaves through the end face too
    three(&a, &bar(2.0, 40.0).placed([-20.0, 1.3, 15.0], Y, Z, X).unwrap());
    let (s, c) = 0.6f64.sin_cos();
    three(&a, &bar(1.7, 60.0).placed([-30.0 * c, 0.4, 15.0 - 30.0 * s], Y, [-s, 0.0, c], [c, 0.0, s]).unwrap());
    three(&a, &bar(3.0, 40.0).placed([-20.0, 0.7, 29.0], Y, Z, X).unwrap());
    // only a dent in the side
    three(&a, &bar(2.0, 40.0).placed([6.0, -20.0, 15.0], Z, X, Y).unwrap());
    // the same size: the curves cross each other; refused, not wrong
    assert!(change(&a, &bar(5.0, 40.0).placed([-20.0, 0.0, 15.0], Y, Z, X).unwrap(), Combine::Cut).is_err());
}

#[test]
fn a_cone_cut_in_every_direction() {
    // r 8 at z = 0, r 3 at z = 10
    let a = revolve(&[[0.0, 0.0], [8.0, 0.0], [3.0, 10.0], [0.0, 10.0]]).unwrap();
    let v = a.volume_checked().unwrap();
    let big = block(40.0, 40.0, 40.0);
    // planes through the axis (straight lines), beside it (hyperbola), at slants (ellipse), and
    // along a generator (parabola: the slope is 1/2)
    let half = three(&a, &big.placed([0.0, -20.0, -20.0], X, Y, Z).unwrap());
    near(half, v / 2.0);
    three(&a, &big.placed([2.0, -20.0, -20.0], X, Y, Z).unwrap());
    for deg in [10.0f64, 25.0, 40.0, 0.5f64.atan().to_degrees(), 80.0] {
        let (s, c) = deg.to_radians().sin_cos();
        // the lower side of the box runs through (0, 0, 5) with the slope deg
        three(&a, &big.placed([-20.0 * c, -20.0, 5.0 - 20.0 * s], [c, 0.0, s], Y, [-s, 0.0, c]).unwrap());
    }
    // a full cone keeps its tip or loses it
    let k = revolve(&[[0.0, 0.0], [5.0, 0.0], [0.0, 10.0]]).unwrap();
    three(&k, &big.placed([-20.0, -20.0, 6.0], X, Y, Z).unwrap());
    three(&k, &big.placed([1.0, -20.0, -20.0], X, Y, Z).unwrap());
    three(&k, &bar(1.0, 40.0).placed([-20.0, 0.3, 3.0], Y, Z, X).unwrap());
}

#[test]
fn both_booleans_agree() {
    // pairs that the older pipelines can do as well
    let plate = block(40.0, 30.0, 10.0);
    let tools = [
        block(10.0, 10.0, 20.0).placed([5.0, 5.0, -5.0], X, Y, Z).unwrap(),
        block(10.0, 50.0, 4.0).placed([15.0, -10.0, 6.0], X, Y, Z).unwrap(),
        bar(4.0, 20.0).placed([20.0, 15.0, 2.0], X, Y, Z).unwrap(),
        bar(4.0, 20.0).placed([20.0, 15.0, 10.0], X, Y, Z).unwrap(),
        bar(4.0, 60.0).placed([-10.0, 15.0, 10.0], Y, Z, X).unwrap(),
        block(40.0, 30.0, 5.0).placed([0.0, 0.0, 10.0], X, Y, Z).unwrap(),
    ];
    for (i, t) in tools.iter().enumerate() {
        for h in [Combine::Cut, Combine::Common, Combine::Fuse] {
            let old = combine(&plate, t, h).map(|b| b.volume());
            let new = change(&plate, t, h).map(|c| c.body.volume_checked().unwrap());
            match (old, new) {
                (Ok(x), Ok(y)) => near(y, x),
                (Err(x), Err(y)) => assert_eq!(x, y.refusal, "tool {i} {h:?}"),
                (x, y) => panic!("tool {i} {h:?}: {x:?} {y:?}"),
            }
        }
    }
}

#[test]
fn what_is_not_touched_goes_through_as_it_is() {
    let b = cone_slice();
    // a round pocket clear of the hyperbola, from the flat face up; the tool begins on it
    let t = bar(0.3, 0.5).placed([2.3, 0.0, 1.0], X, Y, Z).unwrap();
    let c = change(&b, &t, Combine::Cut).unwrap();
    assert_eq!(&c.body.vertices[..2], &b.vertices[..]);
    assert_eq!(&c.body.edges[..3], &b.edges[..]);
    assert_eq!(&c.body.faces[1..3], &b.faces[1..3]);
    assert_eq!(c.faces, vec![Source::Old(0), Source::Old(1), Source::Old(2), Source::Tool(0), Source::Tool(2)]);
    assert_eq!(became(&c.edges, 3), vec![Became::One(0), Became::One(1), Became::One(2)]);
    // cut across: the hyperbola is halved, one flat face, the other half is gone
    let c = change(&b, &block(9.0, 9.0, 9.0).placed([0.0, 0.0, 0.0], X, Y, Z).unwrap(), Combine::Cut).unwrap();
    near(c.body.volume_checked().unwrap(), b.volume_checked().unwrap() / 2.0);
    assert!(c.body.edges.iter().any(|e| matches!(e, Edge::Hyperbola { .. })));
    assert_eq!(became(&c.vertices, 2), vec![Became::One(0), Became::Gone]);
    // a slot through the middle leaves two pieces of the flat face
    let u = block(20.0, 20.0, 10.0);
    let c = change(&u, &block(4.0, 30.0, 5.0).placed([8.0, -5.0, 5.0], X, Y, Z).unwrap(), Combine::Cut).unwrap();
    let top = c.faces.iter().filter(|s| **s == Source::Old(0)).count();
    assert_eq!(top, 2);
    assert!(matches!(became(&c.faces, 6)[0], Became::Pieces(ref l) if l.len() == 2));
}

// a pin: radius 4, height 10, with a half ball on top
fn pin() -> Body {
    let mut b = Body::empty();
    b.vertices = vec![[4.0, 0.0, 0.0], [4.0, 0.0, 10.0]];
    let ring = |z: f64, v: u32| Edge::Circle { center: [0.0, 0.0, z], axis: Z, radius: 4.0, vertex: VertexId(v) };
    b.edges = vec![ring(0.0, 0), ring(10.0, 1)];
    let (low, up) = (EdgeId(0), EdgeId(1));
    b.faces = vec![
        Face { surface: Surface::Plane { origin: [0.0; 3], normal: [0.0, 0.0, -1.0] }, outward: true, outer: vec![(low, true)], inner: vec![] },
        Face { surface: Surface::Cylinder { origin: [0.0; 3], axis: Z, radius: 4.0 }, outward: true, outer: vec![(up, true)], inner: vec![vec![(low, false)]] },
        Face { surface: Surface::Sphere { origin: [0.0, 0.0, 10.0], axis: Z, radius: 4.0 }, outward: true, outer: vec![(up, false)], inner: vec![] },
    ];
    near(b.volume_checked().unwrap(), 160.0 * PI + 128.0 / 3.0 * PI);
    b
}

#[test]
fn a_ball_elsewhere_does_not_stop_a_cut_and_a_ball_in_the_way_is_named() {
    let b = pin();
    let v = b.volume_checked().unwrap();
    // a box off the lower part, a cross hole, a blind hole from below
    let c = change(&b, &block(20.0, 20.0, 6.0).placed([1.0, -10.0, -1.0], X, Y, Z).unwrap(), Combine::Cut).unwrap();
    sound(&c.body);
    assert_eq!(c.body.faces[2], b.faces[2]);
    assert_eq!(c.faces[..3], [Source::Old(0), Source::Old(1), Source::Old(2)]);
    let mut w = b.clone();
    assert_eq!(w.drill([-9.0, 0.0, 5.0], X, 1.0, 0.0, 18.0).unwrap(), 1);
    sound(&w);
    let mut w = b.clone();
    w.pocket(flat(&b, 0.0, -1.0), &circle(1.0, 0.5, 1.5), 9.0).unwrap();
    sound(&w);
    near(w.volume_checked().unwrap(), v - 20.25 * PI);
    // into the ball
    let e = change(&b, &block(20.0, 20.0, 6.0).placed([1.0, -10.0, 9.0], X, Y, Z).unwrap(), Combine::Cut).unwrap_err();
    assert_eq!(e.refusal, Refusal::Unsupported);
    assert!(e.text.contains("face 2 (sphere)"), "{}", e.text);
}

#[test]
fn a_pocket_beside_a_part_of_a_lying_cylinder() {
    // a block with a round groove along y in its underside, r 3 about (10, z = 0)
    let base = block(20.0, 30.0, 10.0);
    let b = combine(&base, &bar(3.0, 50.0).placed([10.0, 40.0, 0.0], X, Z, [0.0, -1.0, 0.0]).unwrap(), Combine::Cut).unwrap();
    let v = b.volume();
    near(v, 6000.0 - 4.5 * PI * 30.0);
    let top = flat(&b, 10.0, 1.0);
    // beside it, above it, and down into it: there the floor is open
    let mut w = b.clone();
    w.pocket(top, &rect(2.0, 5.0, 6.0, 15.0), 9.0).unwrap();
    sound(&w);
    near(w.volume(), v - 360.0);
    let mut w = b.clone();
    w.pocket(top, &circle(10.0, 15.0, 2.0), 6.5).unwrap();
    sound(&w);
    near(w.volume(), v - 26.0 * PI);
    let mut w = b.clone();
    w.pocket(top, &rect(8.0, 5.0, 14.0, 15.0), 8.0).unwrap();
    sound(&w);
    // removed: the box less the part of the groove above z = 2 and x > 8
    let seg = simpson(|t| ((9.0 - (5.0 * t - 2.0).powi(2)).max(0.0).sqrt() - 2.0).max(0.0) * 5.0);
    assert!((v - w.volume() - (480.0 - 10.0 * seg)).abs() < 1e-3, "{} {}", v - w.volume(), 480.0 - 10.0 * seg);
}

#[test]
fn far_and_tiny_and_twisted_bodies_are_refused_plainly() {
    let b = block(10.0, 10.0, 10.0);
    let far = block(1.0, 1.0, 1.0).placed([50.0, 0.0, 0.0], X, Y, Z).unwrap();
    assert_eq!(change(&b, &far, Combine::Cut).unwrap().body.faces, b.faces);
    assert_eq!(change(&b, &far, Combine::Fuse).unwrap_err().refusal, Refusal::Pieces);
    assert_eq!(change(&b, &far, Combine::Common).unwrap_err().refusal, Refusal::Empty);
    assert_eq!(change(&b, &b, Combine::Cut).unwrap_err().refusal, Refusal::Empty);
    assert_eq!(change(&b, &block(1.0, 1.0, 5e6), Combine::Cut).unwrap_err().refusal, Refusal::Unsupported);
    let screw = twisted(&rect(0.0, 0.0, 5.0, 5.0), &[], 20.0, 40.0).unwrap();
    assert!(change(&b, &screw, Combine::Cut).unwrap_err().text.contains("thread"));
    // a slab through the middle: two pieces; touching along an edge only: not one body
    assert_eq!(change(&b, &block(20.0, 20.0, 2.0).placed([-5.0, -5.0, 4.0], X, Y, Z).unwrap(), Combine::Cut).unwrap_err().refusal, Refusal::Pieces);
    assert!(change(&b, &b.placed([10.0, 10.0, 0.0], X, Y, Z).unwrap(), Combine::Fuse).is_err());
}
