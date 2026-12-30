// Body::mirrored: the image is measured itself. A turned leaf cut by planes, a plate with holes, a rounded block and a loft with a free wall,
// each about the three planes, a plane beside the middle and a tilted one: volume, area, box, a closed mesh that encloses as much; the image of
// the image is the body; fuse, common and cut of images are the images of fuse, common and cut
mod common;
use cadaster_kernel::*;
use common::*;

type Plane = (Vec3, Vec3);

const PLANES: [Plane; 5] = [([0.0; 3], [0.0, 0.0, 1.0]), ([0.0; 3], [0.0, 1.0, 0.0]), ([0.0; 3], [1.0, 0.0, 0.0]), ([7.0, 0.0, 0.0], [-1.0, 0.0, 0.0]), ([1.0, -2.0, 3.0], [0.36, 0.48, -0.8])];

fn vol(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}

fn at(b: Body, o: Vec3) -> Body {
    b.placed(o, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap()
}

fn done(a: &Body, b: &Body, how: Combine) -> Body {
    // (a body and its image have pieces of one wall in common: the program goes on to the way for that, too)
    combine_any(a, b, how).or_else(|_| combine_touching(a, b, how)).unwrap_or_else(|e| panic!("{how:?}: {e:?}")).body
}

/// an arc of radius 15 over a chord of 24, turned about the chord (the Z axis)
fn leaf() -> Body {
    let half = Outline::Bent { start: [0.0, -12.0], sides: vec![Side::Arc { to: [0.0, 12.0], center: [-9.0, 0.0], ccw: true }, Side::Line([0.0, -12.0])] };
    revolve_outline(&half).unwrap()
}

/// the bar that cuts the leaf: along its axis beside the middle, and one end off at a slant
fn bar() -> Body {
    let across = prism(&Outline::Path(vec![[1.5, -8.0], [9.0, -2.0], [9.0, 20.0], [1.5, 20.0]]), &[], 20.0).unwrap();
    across.placed([0.0, 10.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]).unwrap()
}

fn bodies() -> Vec<(&'static str, Body)> {
    let mut plate = prism(&rect(40.0, 30.0), &[], 8.0).unwrap();
    plate.through_hole([9.0, 7.0], 6.0).unwrap();
    plate.pocket(FaceId(0), &circle(28.0, 11.0, 5.0), 3.0).unwrap();
    let block = prism(&rect(30.0, 20.0), &[], 12.0).unwrap();
    let upright = (0..block.edges.len()).find(|&k| matches!(block.edges[k], Edge::Line { from, to } if (block.vertices[from.0 as usize][2] - block.vertices[to.0 as usize][2]).abs() > 1.0)).unwrap();
    let rounded = fillet(&block, &[EdgeId(upright as u32)], 2.5, 1e-6).unwrap().body;
    let level = |o: Outline, z: f64| Section { outline: o, origin: [0.0, 0.0, z], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0] };
    let hull = loft(&[level(rect(20.0, 12.0), 0.0), level(circle(9.0, 7.0, 7.0), 8.0), level(circle(12.0, 5.0, 4.0), 20.0)], &LoftAsk { between: Joining::Smooth, by_length: false, ties: vec![] }).unwrap().body;
    assert!(hull.faces.iter().any(|f| matches!(f.surface, Surface::Spline(_))));
    vec![("leaf", done(&leaf(), &bar(), Combine::Common)), ("plate", plate), ("rounded", rounded), ("loft", hull)]
}

// the two are one body: volume, area, box, faces, and a closed mesh of the same volume
fn same(name: &str, a: &Body, b: &Body) {
    assert_eq!(b.check(), Ok(()), "{name}");
    assert_eq!(a.faces.len(), b.faces.len(), "{name}");
    // (1e-8: two bodies that reach the same shape by another order of steps differ in the last digits of the sums;
    // "fused and cut" measured 177.81104425 against 177.81104452, 1.5e-9 apart)
    assert!(rel(vol(a), vol(b)) < 1e-8, "{name}: {} {}", vol(a), vol(b));
    assert!(rel(a.area_measured().unwrap().value, b.area_measured().unwrap().value) < 1e-8, "{name}");
    let ((p, e), (q, f)) = (extent(a).unwrap(), extent(b).unwrap());
    assert!(p.iter().flatten().zip(q.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-5 + e + f), "{name}: {p:?} {q:?}");
    let (m, n) = (a.mesh_checked_rel(0.05, 0.005).unwrap(), b.mesh_checked_rel(0.05, 0.005).unwrap());
    assert_closed(&n);
    assert!(rel(mesh_volume(&n), vol(b)) < 3e-3 && rel(mesh_volume(&n), mesh_volume(&m)) < 1e-3, "{name}: mesh {} {}", mesh_volume(&n), mesh_volume(&m));
}

#[test]
fn the_image_is_measured_and_its_image_is_the_body() {
    for (name, b) in bodies() {
        for (o, n) in PLANES {
            let m = b.mirrored(o, n).unwrap_or_else(|e| panic!("{name} {n:?}: {e:?}"));
            assert!(rel(vol(&m), vol(&b)) < 1e-9, "{name} {n:?}");
            assert_closed(&m.mesh_checked_rel(0.05, 0.005).unwrap());
            same(name, &b, &m.mirrored(o, n).unwrap());
            // in a plane of the axes the box is the image of the box
            if let Some(k) = (0..3).find(|&k| n[k].abs() == 1.0) {
                let ((p, e), (q, f)) = (extent(&b).unwrap(), extent(&m).unwrap());
                for i in 0..3 {
                    let want = if i == k { [2.0 * o[k] - p[1][i], 2.0 * o[k] - p[0][i]] } else { [p[0][i], p[1][i]] };
                    assert!((q[0][i] - want[0]).abs() < 1e-5 + e + f && (q[1][i] - want[1]).abs() < 1e-5 + e + f, "{name} {n:?}: {p:?} {q:?}");
                }
            }
        }
    }
}

#[test]
fn cut_and_then_mirrored_is_mirrored_and_then_cut() {
    let half = done(&leaf(), &bar(), Combine::Common);
    for (o, n) in PLANES {
        let first = done(&leaf().mirrored(o, n).unwrap(), &bar().mirrored(o, n).unwrap(), Combine::Common);
        same("leaf", &half.mirrored(o, n).unwrap(), &first);
    }
    // both together, and a wedge that cuts them: the image made after the cut against the image that was cut
    let (o, n) = PLANES[0];
    let image = half.mirrored(o, n).unwrap();
    let first = done(&leaf().mirrored(o, n).unwrap(), &bar().mirrored(o, n).unwrap(), Combine::Common);
    let both = [&image, &first].map(|m| done(&half, m, Combine::Fuse));
    assert!(rel(vol(&both[0]), 2.0 * vol(&half) - vol(&done(&half, &image, Combine::Common))) < 1e-8);
    same("fused", &both[0], &both[1]);
    let wedge = at(prism(&rect(30.0, 9.0), &[], 24.0).unwrap(), [-5.0, -8.0, -9.0]);
    for how in [Combine::Common, Combine::Cut] {
        same("fused and cut", &done(&both[0], &wedge, how), &done(&both[1], &wedge, how));
    }
}
