// the lead's own check of circles between a flat face and a cone, a cone and a cylinder:
// the bodies are written out and measured by another program
use cadaster_kernel::{fillet_edges, revolve, write_step, Body, Edge, EdgeId};

fn ring(b: &Body, z: f64, r: f64) -> EdgeId {
    let i = b.edges.iter().position(|e| matches!(e, Edge::Circle { center, radius, .. } if (center[2] - z).abs() < 1e-6 && (radius - r).abs() < 1e-6));
    EdgeId(i.unwrap_or_else(|| panic!("no circle z {z} r {r}")) as u32)
}
fn out(b: &Body, name: &str) {
    b.check().unwrap();
    std::fs::create_dir_all("/tmp/flcone").unwrap();
    std::fs::write(format!("/tmp/flcone/{name}.step"), write_step(std::slice::from_ref(b), name, 1e-7)).unwrap();
    println!("{name} {:.9}", b.volume_checked().unwrap());
}

#[test]
fn frustum_and_shaft() {
    // the 12th rung of the ladder: a frustum, both end circles, one at a time and both
    let f = revolve(&[[0.0, 0.0], [20.0, 0.0], [10.0, 30.0], [0.0, 30.0]]).unwrap();
    out(&f, "frustum");
    out(&fillet_edges(&f, &[ring(&f, 0.0, 20.0)], 2.0).unwrap().body, "frustum_bottom_2");
    out(&fillet_edges(&f, &[ring(&f, 30.0, 10.0)], 2.0).unwrap().body, "frustum_top_2");
    out(&fillet_edges(&f, &[ring(&f, 0.0, 20.0), ring(&f, 30.0, 10.0)], 3.0).unwrap().body, "frustum_both_3");
    // a shaft with a cone between two cylinders: cylinder/cone outer and inner
    let s = revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [18.0, 30.0], [18.0, 50.0], [0.0, 50.0]]).unwrap();
    out(&s, "shaft");
    out(&fillet_edges(&s, &[ring(&s, 20.0, 10.0)], 2.0).unwrap().body, "shaft_inner_2");
    out(&fillet_edges(&s, &[ring(&s, 30.0, 18.0)], 2.0).unwrap().body, "shaft_outer_2");
    out(&fillet_edges(&s, &[ring(&s, 20.0, 10.0), ring(&s, 30.0, 18.0), ring(&s, 50.0, 18.0), ring(&s, 0.0, 10.0)], 1.5).unwrap().body, "shaft_all_1.5");
}
