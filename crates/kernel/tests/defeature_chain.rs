// deleting ONE face out of a chain of fillets or chamfers (src/defeature.rs): its neighbours run into each other smoothly and close the gap all the same.
// The volumes are by hand, or those of the same body made by cuts.
mod common;
use cadaster_kernel::*;
use common::{assert_closed, rect};
use std::f64::consts::PI;

fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}
fn only(b: &Body, is: impl Fn(&Surface) -> bool) -> FaceId {
    let l: Vec<usize> = (0..b.faces.len()).filter(|f| is(&b.faces[*f].surface)).collect();
    assert_eq!(l.len(), 1, "{l:?}");
    FaceId(l[0] as u32)
}
/// the edge that ends in these two places
fn edge(b: &Body, p: Vec3, q: Vec3) -> EdgeId {
    let near = |v: VertexId, p: Vec3| (0..3).all(|k| (b.vertices[v.0 as usize][k] - p[k]).abs() < 1e-6);
    (0..b.edges.len() as u32).map(EdgeId).find(|e| { let (x, y) = b.edge_ends(*e, false); (near(x, p) && near(y, q)) || (near(x, q) && near(y, p)) }).unwrap()
}
#[track_caller]
fn cut(b: &Body, f: FaceId, want: f64) -> Body {
    let made = delete_faces(b, &[f]).unwrap_or_else(|e| panic!("{e}"));
    let r = made.change.body;
    r.check().unwrap();
    assert_closed(&r.mesh_checked(0.02).unwrap());
    assert_eq!(r.faces.len(), b.faces.len() - 1);
    assert!((volume(&r) - want).abs() < 1e-6 * want, "{} instead of {want}", volume(&r));
    r
}

/// a corner of a plate is rounded and its rim chamfered: the cone at the corner goes, the two flat chamfers stay and end in the round wall
#[test]
fn the_cone_of_a_chamfered_corner() {
    // (r 8, chamfer 2: the flat chamfers would meet outside of the round wall, so the wall comes up to the top between them; r 3: inside of it)
    for (r, c) in [(8.0, 2.0), (3.0, 1.5), (5.0, 1.0)] {
        let plate = |r: f64| Outline::Bent { start: [r, 0.0], sides: vec![Side::Line([40.0, 0.0]), Side::Line([40.0, 30.0]), Side::Line([0.0, 30.0]), Side::Line([0.0, r]), Side::Arc { to: [r, 0.0], center: [r, r], ccw: true }] };
        let b = prism(&plate(r), &[], 10.0).unwrap();
        let blunt = chamfer(&b, &[edge(&b, [r, 0.0, 10.0], [40.0, 0.0, 10.0])], c).unwrap().body;
        let cone = only(&blunt, |s| matches!(s, Surface::Cone { .. }));
        // the same by cuts: a wedge along each of the two sides
        let wedge = |along_x: bool| {
            let w = prism(&Outline::Path(vec![[-1.0, 10.0 - c - 1.0], [c + 1.0, 11.0], [-1.0, 11.0]]), &[], 80.0).unwrap();
            if along_x { w.placed([-20.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]) } else { w.placed([0.0, 60.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]) }.unwrap()
        };
        let one = combine_any(&b, &wedge(true), Combine::Cut).unwrap().body;
        let both = combine_any(&one, &wedge(false), Combine::Cut).unwrap().body;
        cut(&blunt, cone, volume(&both));
    }
}

/// a cube of side `a` whose edges at the corner in the origin are rounded with radius `r` and meet there in a ball
fn cube_with_a_ball(a: f64, r: f64) -> Body {
    let mut b = Body::empty();
    // the corners of each face, for the direction x; the other two directions are the same turned
    let turned = |p: Vec3, k: usize| -> Vec3 { std::array::from_fn(|i| p[(i + 3 - k) % 3]) };
    let mut all: Vec<(Vec<Vec3>, Surface, Vec3)> = Vec::new();
    for k in 0..3 {
        let t = |l: &[Vec3]| -> Vec<Vec3> { l.iter().map(|p| turned(*p, k)).collect() };
        let x = turned([1.0, 0.0, 0.0], k);
        all.push((t(&[[0.0, r, r], [0.0, a, r], [0.0, a, a], [0.0, r, a]]), Surface::Plane { origin: [0.0; 3], normal: x.map(|v| -v) }, x.map(|v| -v)));
        all.push((t(&[[a, r, 0.0], [a, a, 0.0], [a, a, a], [a, 0.0, a], [a, 0.0, r]]), Surface::Plane { origin: x.map(|v| v * a), normal: x }, x));
        // (round about x)
        all.push((t(&[[r, 0.0, r], [r, r, 0.0], [a, r, 0.0], [a, 0.0, r]]), Surface::Cylinder { origin: [r; 3], axis: x, radius: r }, turned([0.0, -1.0, -1.0], k)));
    }
    all.push((vec![[0.0, r, r], [r, 0.0, r], [r, r, 0.0]], Surface::Sphere { origin: [r; 3], axis: [0.0, 0.0, 1.0], radius: r }, [-1.0; 3]));
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for (mut l, surface, out) in all {
        // against the clock, seen from outside
        let n = l.iter().zip(l.iter().cycle().skip(1)).map(|(p, q)| cross3(*p, *q)).fold([0.0; 3], |s, x| std::array::from_fn(|i| s[i] + x[i]));
        if dot3(n, out) < 0.0 {
            l.reverse();
        }
        let ids: Vec<usize> = l.iter().map(|p| b.vertices.iter().position(|q| q == p).unwrap_or_else(|| { b.vertices.push(*p); b.vertices.len() - 1 })).collect();
        let outer = ids.iter().zip(ids.iter().cycle().skip(1)).map(|(&i, &j)| {
            if let Some(e) = edges.iter().position(|e| *e == (j, i)) {
                return (EdgeId(e as u32), true);
            }
            let (p, q, from, to) = (b.vertices[i], b.vertices[j], VertexId(i as u32), VertexId(j as u32));
            // (two places that differ in two directions are the ends of a quarter turn)
            let round = (0..3).filter(|k| p[*k] != q[*k]).count() == 2;
            let center: Vec3 = std::array::from_fn(|k| p[k].max(q[k]));
            let axis = cross3(sub3(p, center), sub3(q, center)).map(|v| v / (r * r));
            b.edges.push(if round { Edge::Arc { from, to, center, axis, radius: r } } else { Edge::Line { from, to } });
            edges.push((i, j));
            (EdgeId(edges.len() as u32 - 1), false)
        }).collect();
        b.faces.push(Face { surface, outward: true, outer, inner: vec![] });
    }
    b.check().unwrap();
    b
}

/// three equal fillets meet in a ball at the corner of a block: without the ball the three round walls meet in one point, and the corner is the common
/// part of three cylinders: (2 - sqrt 2) r^3 where the ball had pi / 6 r^3
#[test]
fn the_ball_at_a_corner() {
    let (a, r) = (20.0f64, 3.0f64);
    let b = cube_with_a_ball(a, r);
    let ball = PI / 6.0 * r.powi(3);
    // (a cube less its three rounded edges and the corner)
    let want = a.powi(3) - 3.0 * (1.0 - PI / 4.0) * r * r * (a - r) - (r.powi(3) - ball);
    assert!((volume(&b) - want).abs() < 1e-6, "{} {want}", volume(&b));
    cut(&b, only(&b, |s| matches!(s, Surface::Sphere { .. })), want + (2.0 - 2f64.sqrt()) * r.powi(3) - ball);
}

/// no answer speaks of the inside of the program
#[test]
fn refusals_in_plain_words() {
    let b = prism(&rect(40.0, 30.0), &[], 10.0).unwrap();
    let mut p = b.clone();
    p.bore([20.0, 15.0, 10.0], [0.0, 0.0, -1.0], &[[0.0, 5.0], [4.0, 5.0], [4.0, 3.0], [10.0, 3.0]]).unwrap();
    let r = revolve(&[[0.0, 0.0], [12.0, 0.0], [12.0, 10.0], [9.0, 14.0], [9.0, 25.0], [5.0, 25.0], [2.0, 40.0], [0.0, 40.0]]).unwrap();
    let mut told = 0;
    for b in [&b, &p, &r] {
        let n = b.faces.len() as u32;
        for f in 0..n {
            for g in f..n {
                if let Err(e) = delete_faces(b, &[FaceId(f), FaceId(g)]) {
                    told += 1;
                    assert!(e.text.contains("What can be deleted") || e.text.contains("can be deleted as a whole either") || e.text.contains("this end has to stay") || e.text.contains("all faces of the body") || e.text.contains("not tried"), "{f} {g}: {e}");
                    for inner in ["kernel index", "same_sense", "triangles", "do not pair", "loop", "seam", "mesh"] {
                        assert!(!e.text.contains(inner), "{f} {g}: {e}");
                    }
                }
            }
        }
    }
    assert!(told > 20, "{told}");
}
