// What is kept of spline faces (src/face_kept.rs) must give the same numbers to the last bit as working them out anew:
// meshes, volumes, areas and the bodies of a cut, on the vase the faces were kept of and on bodies made from it, whose
// faces are numbered anew, moved or cut.

use cadaster_kernel::*;

fn vase_body(ribs: usize, turn: f64) -> Body {
    let section = star(ribs, 34.0, 28.0, 4.0).expect("section");
    let laws = Vase { height: 60.0, radius: vec![[0.0, 1.0], [30.0, 1.25], [60.0, 0.9]], twist: vec![[0.0, 0.0], [60.0, turn]], between: Between::Smooth, wall: Some(VaseWall { thickness: 2.0, floor: 2.0 }), tolerance: GENERAL_TOLERANCE };
    vase(&section, &laws).expect("vase").body
}

// a pin through the wall: from inside the air outwards, along x turned by `at` degrees, at the height z
fn pin(at: f64, z: f64) -> Body {
    let (s, c) = at.to_radians().sin_cos();
    revolve(&[[0.0, 0.0], [2.5, 0.0], [2.5, 30.0], [0.0, 30.0]]).unwrap().placed([22.0 * c, 22.0 * s, z], [-s, c, 0.0], [0.0, 0.0, 1.0], [c, s, 0.0]).unwrap()
}

/// all that is asked of a body, as numbers to the bit
fn asked(b: &Body) -> String {
    let mut out = String::new();
    // the chords the program uses: the picture, the boolean, the search for what a tool reaches
    for (chord, rel) in [(0.09, MESH_REL), (0.02, f64::INFINITY), (0.05, f64::INFINITY)] {
        let m = b.mesh_checked_rel(chord, rel).expect("mesh");
        out += &format!("{:?} {:?} {:?} {:?}\n", m.points.iter().map(|p| p.map(f64::to_bits)).collect::<Vec<_>>(), m.triangles, m.face_of, m.edges);
    }
    let (v, a) = (b.volume_measured().expect("volume"), b.area_measured().expect("area"));
    out += &format!("{:x} {:x} {:x} {:x} {:x} {:x}", v.value.to_bits(), v.error.to_bits(), v.closing.to_bits(), a.value.to_bits(), a.error.to_bits(), a.closing.to_bits());
    out
}

// the body without anything kept, and then with what `before` left behind
fn same_after(before: &[&Body], b: &Body, what: &str) {
    forget_faces();
    let anew = asked(b);
    forget_faces();
    for x in before {
        asked(x);
    }
    assert_eq!(asked(b), anew, "{what}: with the faces of others kept");
    // everything of it is kept now: nothing is worked out again, and the numbers are the same
    let had = face_work();
    assert_eq!(asked(b), anew, "{what}: asked again");
    assert_eq!(face_work(), had, "{what}: asked again, something was worked out anew");
}

fn cut(a: &Body, tools: &[Body]) -> Body {
    cut_many(a, tools).unwrap_or_else(|e| panic!("cut: {}", e.text)).body
}

#[test]
fn kept_faces_give_the_same_bits() {
    let body = vase_body(5, 40.0);
    same_after(&[], &body, "the vase");
    forget_faces();
    let tools = [pin(0.0, 30.0), pin(137.0, 22.0)];
    let anew = cut(&body, &tools);
    // the same cut when everything of the vase was asked before, and twice over
    forget_faces();
    asked(&body);
    let warm = cut(&body, &tools);
    assert!(warm == anew, "a cut with kept faces gives another body");
    assert!(cut(&body, &tools) == anew, "the same cut again gives another body");
    // the cut body (its faces numbered anew, some cut) after the vase and after another cut
    same_after(&[&body], &anew, "the cut vase after the vase");
    let other = cut(&body, &[pin(10.0, 33.0)]);
    same_after(&[&body, &other], &anew, "the cut vase after another cut");
    // moved by little: nothing of the old place may be taken
    let moved = body.placed([0.0, 0.0, 1e-9], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
    same_after(&[&body], &moved, "the vase moved a little");
}

#[test]
fn only_changed_faces_are_worked_out_again() {
    let body = vase_body(12, 30.0);
    let spline = body.faces.iter().filter(|f| matches!(f.surface, Surface::Spline(_))).count() as u64;
    forget_faces();
    let start = face_work();
    body.mesh_checked(0.02).unwrap();
    body.volume_measured().unwrap();
    let whole = face_work();
    assert_eq!(whole[0] - start[0], spline, "every spline face is followed once");
    assert_eq!(whole[1] - start[1], spline, "and filled once");
    // a first pin through the wall: the proof of the cut has its own chords and tolerance
    cut(&body, &[pin(3.0, 30.0)]);
    // a second one at another place: only the faces it touches are worked out again
    let before = face_work();
    let holed = cut(&body, &[pin(187.0, 24.0)]);
    holed.mesh_checked(0.02).unwrap();
    holed.volume_measured().unwrap();
    let after = face_work();
    let work = [after[0] - before[0], after[1] - before[1], after[2] - before[2]];
    println!("{spline} spline faces; the second pin: {work:?}");
    // (the integrals are not bound: they are taken about the middle of the vertices, which a cut may move)
    assert!(spline >= 60 && work[0] <= 12 && work[1] <= 24, "of {spline} spline faces: {work:?}");
}
