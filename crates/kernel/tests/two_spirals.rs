//! Vases of two spirals: the union against the volumes of its halves, the hollow, the lean of the outside, the section without splits.
use cadaster_kernel::{combine_crossing_unless, hollowed, lobes, normal_lean, star, surface_normals, two_spirals_lean, vase, vase_hollow, vase_mesh, without_splits, Between, Body, Combine, Outline, Side, Vase, VaseWall};

const H: f64 = 100.0;
fn law(turn: f64, wall: Option<VaseWall>) -> Vase {
    Vase { height: H, radius: vec![[0.0, 30.0], [50.0, 40.0], [100.0, 28.0]], twist: vec![[0.0, 0.0], [H, turn]], between: Between::Smooth, wall, tolerance: 1e-6 }
}
fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}
fn union(a: &Body, b: &Body) -> Body {
    combine_crossing_unless(a, b, Combine::Fuse, &|| false).unwrap().unwrap_or_else(|e| panic!("{} {}", e.refusal, e.text)).body
}

#[test]
fn a_joint_in_an_arc_goes() {
    let whole = lobes(4, 30.0, 5.0).unwrap();
    let Outline::Bent { start, sides } = &whole else { panic!() };
    // the first lobe parted at its peak, and an outline that begins there
    let Side::Arc { to, center, ccw } = sides[0].clone() else { panic!() };
    let peak = [30.0, 0.0];
    let mut split = vec![Side::Arc { to: peak, center, ccw }, Side::Arc { to, center, ccw }];
    split.extend(sides[1..].iter().cloned());
    assert_eq!(without_splits(&Outline::Bent { start: *start, sides: split.clone() }), whole);
    split.rotate_left(1);
    let Outline::Bent { start: s, sides: k } = without_splits(&Outline::Bent { start: peak, sides: split }) else { panic!() };
    assert_eq!((k.len(), s), (8, *start));
    assert_eq!(k[0], sides[0]);
    assert_eq!(without_splits(&whole), whole);
    let half = |x: f64| Side::Arc { to: [x, 0.0], center: [0.0; 2], ccw: true };
    assert_eq!(without_splits(&Outline::Bent { start: [5.0, 0.0], sides: vec![half(-5.0), half(5.0)] }), Outline::Circle { center: [0.0; 2], radius: 5.0 });
}

#[test]
fn a_union_with_a_wall_is_hollow_all_through() {
    let o = star(5, 30.0, 24.0, 3.0).unwrap();
    let wall = || Some(VaseWall { thickness: 1.6, floor: 2.0 });
    let (r, l) = (50.0, -50.0 / 1.618_033_988_749_895);
    let solid = union(&vase(&o, &law(r, None)).unwrap().body, &vase(&o, &law(l, None)).unwrap().body);
    let [a, b] = [r, l].map(|t| vase_hollow(&o, &law(t, wall())).unwrap());
    // the hollow is the solid vase less the vase with a wall
    let alone = vase(&o, &law(r, None)).unwrap().volume - vase(&o, &law(r, wall())).unwrap().volume;
    assert!((volume(&a) - alone).abs() < 1e-3, "{} {alone}", volume(&a));
    let hollow = union(&a, &b);
    let made = hollowed(&solid, &hollow, H).unwrap_or_else(|e| panic!("{}", e.text));
    println!("{:?} {:?} {:?}", solid.volume_measured(), hollow.volume_measured(), made.volume_measured());
    assert!((volume(&made) - (volume(&solid) - volume(&hollow))).abs() < 1e-3);
    let m = made.mesh_checked(0.05).unwrap();
    assert!(m.is_closed());
}

#[test]
fn told_to_stop() {
    let o = lobes(5, 30.0, 6.0).unwrap();
    let [a, b] = [60.0, -37.0].map(|t| vase(&o, &law(t, None)).unwrap().body);
    let asked = std::cell::Cell::new(0);
    let t = std::time::Instant::now();
    assert!(combine_crossing_unless(&a, &b, Combine::Fuse, &|| { asked.set(asked.get() + 1); asked.get() > 3 }).is_none());
    assert!(t.elapsed().as_secs_f64() < 2.0);
}

#[test]
fn the_lean_of_the_outside() {
    for (o, r, l) in [(lobes(5, 30.0, 6.0).unwrap(), 60.0, -60.0), (lobes(3, 30.0, 6.0).unwrap(), 60.0, -37.0), (star(6, 30.0, 22.0, 2.0).unwrap(), 40.0, -80.0)] {
        let [a, b] = [r, l].map(|t| law(t, None));
        let (said, exact) = two_spirals_lean(&o, &a, &b).unwrap();
        let body = union(&vase(&o, &a).unwrap().body, &vase(&o, &b).unwrap().body);
        // by its triangles: the normals of the walls at their corners
        let m = body.mesh_checked(0.01).unwrap();
        let most = surface_normals(&body, &m).into_iter().flatten().flatten().map(|n| normal_lean(n).abs()).fold(0.0, f64::max);
        println!("{r} {l}: {:.3} exact {exact}, triangles {most:.3}", said.degrees);
        assert!((said.degrees - most).abs() < 0.05, "{} {most} {exact}", said.degrees);
    }
}

/// how long a coarse net of one spiral takes (the preview of the program)
#[test]
fn a_coarse_net_is_quick() {
    for n in [3, 8, 24] {
        let o = lobes(n, 30.0, 4.0).unwrap();
        for (chord, edge) in [(0.2, 0.0), (0.5, 6.0), (1.0, 10.0)] {
            let t = std::time::Instant::now();
            let m = vase_mesh(&o, &law(60.0, None), chord, edge).unwrap();
            println!("{n} lobes, chord {chord}, edge {edge}: {} triangles, {:?}", m.mesh.triangles.len(), t.elapsed());
        }
    }
}
