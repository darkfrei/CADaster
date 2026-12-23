// a body taken apart into its numbers and made again (Body::cap_pairs, Body::from_parts)
use cadaster_kernel::{prism, Body, EdgeId, FaceId, Outline};

#[test]
fn a_body_is_made_again_from_its_parts_and_wrong_numbers_are_refused() {
    let b = prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap();
    let parts = || (b.vertices.clone(), b.edges.clone(), b.faces.clone(), b.cap_pairs().to_vec());
    let (v, e, f, c) = parts();
    let mut again = Body::from_parts(v, e, f, c).unwrap();
    assert!(again == b && !b.cap_pairs().is_empty());
    // the caps came along: a through hole is taken as by the first one
    again.through_hole([20.0, 15.0], 5.0).unwrap();
    let mut first = b.clone();
    first.through_hole([20.0, 15.0], 5.0).unwrap();
    assert!(again == first);
    let (mut v, e, f, c) = parts();
    v.pop();
    assert!(Body::from_parts(v, e, f, c).is_none());
    let (v, e, mut f, c) = parts();
    f[0].outer[0].0 = EdgeId(e.len() as u32);
    assert!(Body::from_parts(v, e, f, c).is_none());
    let (v, e, f, mut c) = parts();
    c[0].1 = FaceId(99);
    assert!(Body::from_parts(v, e, f, c).is_none());
}
