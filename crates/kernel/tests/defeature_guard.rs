// deleting faces, the guard (src/defeature_guard.rs): a sound body that is not what was asked for is not handed on. Every body is made here by the
// kernel; the volumes are by hand.
mod common;
use cadaster_kernel::*;
use common::{assert_closed, circle, rect};
use std::f64::consts::PI;

const Z: Vec3 = [0.0, 0.0, 1.0];

fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}
fn cone(r: f64, s: f64, h: f64) -> f64 {
    PI * h / 3.0 * (r * r + r * s + s * s)
}
/// the faces whose surface is so
fn those(b: &Body, is: impl Fn(&Surface) -> bool) -> Vec<FaceId> {
    (0..b.faces.len()).filter(|f| is(&b.faces[*f].surface)).map(|f| FaceId(f as u32)).collect()
}
fn round(r: f64) -> impl Fn(&Surface) -> bool {
    move |s| matches!(s, Surface::Cylinder { radius, .. } if (radius - r).abs() < 1e-9)
}
fn is_cone(s: &Surface) -> bool {
    matches!(s, Surface::Cone { .. })
}
fn cut(b: &Body, f: &[FaceId]) -> Result<(Body, String), String> {
    let was = b.clone();
    let made = delete_faces(b, f).map_err(|e| e.text);
    assert_eq!(*b, was, "the body itself is not touched");
    let made = made?;
    let r = made.change.body;
    r.check().unwrap();
    assert_closed(&r.mesh_checked(0.05).unwrap());
    let told: f64 = made.groups.iter().map(|g| g.volume).sum();
    assert!((volume(&r) - volume(b) - told).abs() < 1e-6 * volume(b), "the volume told is the volume there");
    Ok((r, made.groups.iter().map(|g| format!("{}; {}", g.what, g.now)).collect::<Vec<_>>().join(" & ")))
}
/// a circle as three arcs: every wall over it comes in three pieces of one surface
fn thirds(x: f64, y: f64, r: f64) -> Outline {
    let p = |k: f64| { let a = k * 2.0 * PI / 3.0; [x + r * a.cos(), y + r * a.sin()] };
    let to = |k: f64| Side::Arc { to: p(k), center: [x, y], ccw: true };
    Outline::Bent { start: p(0.0), sides: vec![to(1.0), to(2.0), Side::Arc { to: p(0.0), center: [x, y], ccw: true }] }
}

/// a pin 20 wide with a chamfer at both ends: without its wall the chamfers meet 118 wide
#[test]
fn a_body_that_runs_away_is_refused() {
    let pin = revolve(&[[0.0, 0.0], [9.0, 0.0], [10.0, 1.0], [10.0, 99.0], [9.0, 100.0], [0.0, 100.0]]).unwrap();
    let e = cut(&pin, &those(&pin, round(10.0))).unwrap_err();
    assert!(e.contains("118 mm long in one direction where it is 20 now"), "{e}");
    // with one of the chamfers the other one would grow over the whole length
    let f: Vec<FaceId> = those(&pin, round(10.0)).into_iter().chain(those(&pin, is_cone).into_iter().take(1)).collect();
    let e = cut(&pin, &f).unwrap_err();
    assert!(e.contains("218 mm long in one direction where it is 20 now"), "{e}");
    // a low blunt cone closes in its tip: longer, and next to nothing heavier
    let low = revolve(&[[0.0, 0.0], [10.0, 0.0], [4.0, 6.0], [0.0, 6.0]]).unwrap();
    let top = low.face_at([1.0, 1.0, 6.0]).unwrap();
    let (r, _) = cut(&low, &[top]).unwrap();
    assert!((volume(&r) - cone(10.0, 0.0, 10.0)).abs() < 1e-6);
}

/// two groups at once, each a little
#[test]
fn two_groups_that_do_not_run_away() {
    // a bar whose ends are blunt: each end grows by 0.3 of the length, and by 0.17 of the volume
    let p = |l: &[[f64; 2]]| Outline::Path(l.to_vec());
    let bar = prism(&p(&[[0.0, 0.0], [20.0, 0.0], [26.0, 8.0], [26.0, 12.0], [20.0, 20.0], [0.0, 20.0], [-6.0, 12.0], [-6.0, 8.0]]), &[], 5.0).unwrap();
    let ends = those(&bar, |s| matches!(s, Surface::Plane { normal, .. } if normal[0].abs() > 0.99));
    assert_eq!(ends.len(), 2);
    // (32 long, 35 long then: this is no runaway)
    let (r, _) = cut(&bar, &ends).unwrap();
    assert!((volume(&r) - volume(&bar) - 2.0 * 0.5 * 4.0 * 1.5 * 5.0).abs() < 1e-6);
}

/// one piece of a wall, hole or chamfer is cut: the other pieces are the same wall for a person, and goes too
#[test]
fn a_piece_of_a_split_surface() {
    let mut plate = prism(&rect(40.0, 30.0), &[thirds(12.0, 15.0, 4.0)], 10.0).unwrap();
    plate.drill([30.0, 15.0, 0.0], Z, 3.0, -1.0, 11.0).unwrap();
    let hole = those(&plate, round(4.0));
    assert_eq!(hole.len(), 3);
    let small = PI * 9.0 * 10.0;
    for h in &hole {
        let (r, t) = cut(&plate, &[*h]).unwrap();
        assert!((volume(&r) - (12000.0 - small)).abs() < 1e-6, "{t}");
        assert!(t.contains("the hole of diameter 8") && t.contains("2 more pieces of the same surface"), "{t}");
        assert!(those(&r, round(4.0)).is_empty());
    }
    // all pieces named, and one piece together with another hole
    let (r, t) = cut(&plate, &hole).unwrap();
    assert!((volume(&r) - (12000.0 - small)).abs() < 1e-6 && !t.contains("more pieces"), "{t}");
    let (r, _) = cut(&plate, &[hole[1], those(&plate, round(3.0))[0]]).unwrap();
    assert!((volume(&r) - 12000.0).abs() < 1e-6);
    // a piece of a chamfer round a disc
    let disc = prism(&thirds(0.0, 0.0, 10.0), &[], 8.0).unwrap();
    let rim: Vec<EdgeId> = (0..disc.edges.len() as u32).map(EdgeId).filter(|e| {
        let (a, b) = disc.edge_ends(*e, false);
        disc.vertices[a.0 as usize][2] > 7.9 && disc.vertices[b.0 as usize][2] > 7.9
    }).collect();
    let blunt = chamfer(&disc, &rim, 1.0).unwrap().body;
    let edge = those(&blunt, is_cone);
    assert_eq!(edge.len(), 3);
    let (r, t) = cut(&blunt, &edge[..1]).unwrap();
    assert!((volume(&r) - PI * 800.0).abs() < 1e-6 && t.contains("sharp again"), "{t}");
}

/// a groove between two flanks: without the one flank the other one has no width left, and goes too
#[test]
fn a_face_that_shrinks_to_nothing() {
    let b = revolve(&[[0.0, 0.0], [6.0, 0.0], [7.0, 1.0], [8.0, 0.0], [12.0, 0.0], [12.0, 9.0], [0.0, 9.0]]).unwrap();
    let flanks = those(&b, is_cone);
    assert_eq!(flanks.len(), 2);
    for f in flanks {
        let (r, t) = cut(&b, &[f]).unwrap();
        assert!((volume(&r) - PI * 144.0 * 9.0).abs() < 1e-6, "{t}");
        assert!(t.contains("nothing was left of it") && those(&r, is_cone).is_empty(), "{t}");
        assert!(r.faces.len() <= 4, "{}", r.faces.len());
    }
}

/// the box round a body with a cone up to its tip: a foot on the cone past the tip is not on the body
#[test]
fn the_box_round_a_tip() {
    let b = revolve(&[[0.0, 0.0], [1.1, 0.0], [0.0, 2.2]]).unwrap();
    let ([lo, hi], _) = extent(&b).unwrap();
    assert!((hi[2] - 2.2).abs() < 1e-6 && lo[2].abs() < 1e-6 && (hi[0] - 1.1).abs() < 1e-6, "{lo:?} {hi:?}");
    let pin = prism(&circle(0.0, 0.0, 1.1), &[], 3.0).unwrap();
    let c = extent(&pin).unwrap().0;
    assert!((c[1][2] - 3.0).abs() < 1e-9);
}
