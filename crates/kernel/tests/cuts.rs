// changes of bodies with faces and edges that the kernel's own builders do not make (as parts
// read from STEP files have them): a change is right or refused, never wrong
use cadaster_kernel::*;
use std::f64::consts::PI;

const X: Vec3 = [1.0, 0.0, 0.0];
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
    assert!(w.pocket(f, &circle(2.3, 0.0, 0.3), 1.2).is_err());
    assert!(w.drill([2.3, 0.0, 0.0], Z, 0.3, 0.0, 5.0).is_err());
    assert_eq!(w, b);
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
    assert!(w.drill([4.0, 0.0, 1.6], [-1.0, 0.0, 0.0], 0.3, 0.0, 2.3).is_err());
    assert_eq!(w, b);
}
