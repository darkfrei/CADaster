// outer (convex) and inner (concave) edges in one body and in one call; volumes by hand
mod common;
use cadaster_kernel::{edge_faces, fillet_edges, prism, read_step, write_step, Body, Edge, EdgeId, Outline, Vec3};
use common::{assert_closed, mesh_volume, rel};
use std::f64::consts::PI;

fn dist(p: Vec3, q: Vec3) -> f64 {
    (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f64>().sqrt()
}
fn line(b: &Body, p: Vec3, q: Vec3) -> EdgeId {
    let at = |v: cadaster_kernel::VertexId| b.vertices[v.0 as usize];
    let i = b.edges.iter().position(|e| match e {
        Edge::Line { from, to } => dist(at(*from), p) + dist(at(*to), q) < 1e-6 || dist(at(*from), q) + dist(at(*to), p) < 1e-6,
        _ => false,
    });
    EdgeId(i.unwrap_or_else(|| panic!("no edge {p:?} {q:?}")) as u32)
}
fn sq(r: f64) -> f64 {
    r * r - PI * r * r / 4.0
}
fn good(b: &Body, v: f64, name: &str) {
    b.check().unwrap();
    let got = b.volume_checked().unwrap();
    assert!(rel(got, v) < 1e-9, "{name}: {got} is not {v}");
    let m = b.mesh_checked(0.01).unwrap();
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), v) < 3e-3, "{name}: mesh {}", mesh_volume(&m));
    let text = write_step(std::slice::from_ref(b), name, 1e-7);
    assert!(rel(read_step(text.as_bytes()).unwrap().solids[0].body.volume_checked().unwrap(), v) < 1e-9);
    std::fs::create_dir_all("/tmp/flmix").unwrap();
    std::fs::write(format!("/tmp/flmix/{name}.step"), text).unwrap();
}
const P: [[f64; 2]; 8] = [[0.0, 0.0], [60.0, 0.0], [60.0, 10.0], [40.0, 10.0], [40.0, 20.0], [20.0, 20.0], [20.0, 30.0], [0.0, 30.0]];
const INNER: [usize; 2] = [3, 5];
fn stair() -> Body {
    prism(&Outline::Path(P.to_vec()), &[], 20.0).unwrap()
}
fn upright(b: &Body, i: usize) -> EdgeId {
    line(b, [P[i][0], P[i][1], 0.0], [P[i][0], P[i][1], 20.0])
}
const AREA: f64 = 60.0 * 10.0 + 40.0 * 10.0 + 20.0 * 10.0;

#[test]
fn convex_and_concave_are_told_apart() {
    let b = stair();
    for i in 0..8 {
        assert_eq!(edge_faces(&b, upright(&b, i)).unwrap().convex, !INNER.contains(&i), "corner {i}");
    }
}

#[test]
fn all_eight_uprights_in_one_call() {
    let b = stair();
    let e: Vec<EdgeId> = (0..8).map(|i| upright(&b, i)).collect();
    for r in [1.0, 3.0, 4.9] {
        let f = fillet_edges(&b, &e, r).unwrap();
        println!("r {r}: warnings {:?}", f.warnings);
        good(&f.body, (AREA - 6.0 * sq(r) + 2.0 * sq(r)) * 20.0, &format!("stair_all_{r}"));
    }
    // 5 + 5 fills the 10 mm faces exactly; 6 is too much: either is fine or refused, never wrong
    for r in [5.0, 6.0] {
        match fillet_edges(&b, &e, r) {
            Ok(f) => {
                println!("r {r}: taken, warnings {:?}", f.warnings);
                good(&f.body, (AREA - 4.0 * sq(r)) * 20.0, &format!("stair_all_{r}"));
            }
            Err(x) => println!("r {r}: refused {x:?}"),
        }
    }
}

#[test]
fn one_by_one_in_any_order() {
    for order in [[0, 3, 4, 5, 6, 1, 2, 7], [5, 4, 3, 2, 7, 6, 1, 0], [3, 5, 0, 1, 2, 4, 6, 7]] {
        let mut b = stair();
        let mut v = AREA * 20.0;
        for i in order {
            let e = upright(&b, i);
            b = fillet_edges(&b, &[e], 3.0).unwrap_or_else(|x| panic!("corner {i} in {order:?}: {x:?}")).body;
            v += if INNER.contains(&i) { sq(3.0) } else { -sq(3.0) } * 20.0;
            b.check().unwrap();
            assert!(rel(b.volume_checked().unwrap(), v) < 1e-9, "after corner {i} in {order:?}");
        }
        good(&b, (AREA - 4.0 * sq(3.0)) * 20.0, "stair_one_by_one");
    }
}

#[test]
fn inner_upright_with_outer_edges_that_cross_its_direction() {
    let b = stair();
    // an inner upright, the long bottom front edge (outer, along x) and a top edge (outer, along y)
    let e = [upright(&b, 3), line(&b, [0.0, 0.0, 0.0], [60.0, 0.0, 0.0]), line(&b, [0.0, 0.0, 20.0], [0.0, 30.0, 20.0])];
    for (k, x) in e.iter().enumerate() {
        println!("edge {k}: convex {}", edge_faces(&b, *x).unwrap().convex);
    }
    match fillet_edges(&b, &e, 3.0) {
        Ok(f) => {
            println!("taken, warnings {:?}", f.warnings);
            good(&f.body, AREA * 20.0 + sq(3.0) * 20.0 - sq(3.0) * 60.0 - sq(3.0) * 30.0, "stair_cross");
        }
        Err(x) => println!("refused {x:?}"),
    }
    // the top edge of a riser: it runs from an outer corner into an inner one
    let t = line(&b, [40.0, 10.0, 20.0], [40.0, 20.0, 20.0]);
    match fillet_edges(&b, &[t], 3.0) {
        Ok(f) => {
            println!("riser top: taken, warnings {:?}, volume {} (plain strip would be {})", f.warnings, f.body.volume_checked().unwrap(), AREA * 20.0 - sq(3.0) * 10.0);
            f.body.check().unwrap();
            assert_closed(&f.body.mesh_checked(0.01).unwrap());
            std::fs::write("/tmp/flmix/riser_top.step", write_step(std::slice::from_ref(&f.body), "riser_top", 1e-7)).unwrap();
        }
        Err(x) => println!("riser top: refused {x:?}"),
    }
    // the same after the inner upright beside it was filleted first (its end is now round)
    let b2 = fillet_edges(&b, &[upright(&b, 3)], 3.0).unwrap().body;
    match fillet_edges(&b2, &[line(&b2, [40.0, 13.0, 20.0], [40.0, 20.0, 20.0])], 2.0) {
        Ok(f) => println!("riser top after the inner fillet: taken {:?}", f.warnings),
        Err(x) => println!("riser top after the inner fillet: refused {x:?}"),
    }
}
