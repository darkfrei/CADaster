// deleting faces (src/defeature.rs). Every case: the volume by hand, on the body as the program builds it and on the same body written to STEP and
// read back. DF84_DUMP=<folder> writes the results as STEP with their volumes (list.txt) for tools/check_step.py.
mod common;
use cadaster_kernel::*;
use common::{assert_closed, circle, rect};
use std::f64::consts::PI;

const Z: Vec3 = [0.0, 0.0, 1.0];

fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}
fn plate() -> Body {
    prism(&rect(40.0, 30.0), &[], 10.0).unwrap()
}
fn path(p: &[[f64; 2]]) -> Outline {
    Outline::Path(p.to_vec())
}
/// the face nearest to a point
fn at(b: &Body, p: Vec3) -> FaceId {
    let m = b.mesh_checked(0.01).unwrap();
    let far = |t: &[u32; 3]| -> f64 {
        let [a, c, d] = t.map(|i| m.points[i as usize]);
        // (fine enough: the triangle sampled)
        let mut best = f64::MAX;
        for i in 0..=30 {
            for j in 0..=30 - i {
                let (u, v) = (i as f64 / 30.0, j as f64 / 30.0);
                let q: Vec3 = std::array::from_fn(|k| a[k] + u * (c[k] - a[k]) + v * (d[k] - a[k]));
                best = best.min((0..3).map(|k| (q[k] - p[k]).powi(2)).sum());
            }
        }
        best
    };
    let i = (0..m.triangles.len()).min_by(|x, y| far(&m.triangles[*x]).total_cmp(&far(&m.triangles[*y]))).unwrap();
    FaceId(m.face_of[i])
}
fn faces(b: &Body, p: &[Vec3]) -> Vec<FaceId> {
    let mut f: Vec<FaceId> = p.iter().map(|p| at(b, *p)).collect();
    f.sort();
    f.dedup();
    f
}
fn again(b: &Body) -> Body {
    let text = write_step(std::slice::from_ref(b), "x", 1e-7);
    let mut m = read_step(text.as_bytes()).unwrap();
    m.solids.remove(0).body
}
fn dump(name: &str, b: &Body, v: f64) {
    use std::io::Write;
    let Some(dir) = std::env::var_os("DF84_DUMP").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{name}.step")), write_step(std::slice::from_ref(b), name, 1e-6)).unwrap();
    writeln!(std::fs::OpenOptions::new().create(true).append(true).open(dir.join("list.txt")).unwrap(), "{name} {v:.9}").unwrap();
}
fn sound(name: &str, b: &Body, want: f64, tol: f64) {
    b.check().unwrap();
    let v = volume(b);
    assert!((v - want).abs() <= tol * want, "{name}: volume {v}, by hand {want}");
    for chord in [0.05, 0.01] {
        assert_closed(&b.mesh_checked(chord).unwrap());
    }
}
/// deletes the faces at the points, here and after the way through STEP; gives the words
fn gone_to(name: &str, b: &Body, p: &[Vec3], want: f64, faces_left: usize, tol: f64) -> String {
    let mut text = String::new();
    for (k, b) in [b.clone(), again(b)].iter().enumerate() {
        let f = faces(b, p);
        let d = delete_faces(b, &f).unwrap_or_else(|e| panic!("{name} ({k}): {e}"));
        sound(name, &d.change.body, want, tol);
        assert_eq!(d.change.body.faces.len(), faces_left, "{name} ({k}): faces");
        let grew: f64 = d.groups.iter().map(|g| g.volume).sum();
        assert!((grew - (want - volume(b))).abs() < 1e-8 * want + tol * want, "{name}: {grew}");
        // the lists name what is there
        assert_eq!(d.change.faces.len(), d.change.body.faces.len());
        assert_eq!(d.change.edges.len(), d.change.body.edges.len());
        assert_eq!(d.change.vertices.len(), d.change.body.vertices.len());
        if k == 0 {
            dump(name, &d.change.body, want);
            text = d.groups.iter().map(|g| format!("{} | {}", g.what, g.now)).collect::<Vec<_>>().join(" & ");
        }
    }
    eprintln!("{name}: {text}");
    text
}
fn to(name: &str, b: &Body, p: &[Vec3], want: f64, left: usize) -> String {
    gone_to(name, b, p, want, left, 1e-9)
}
fn refused(name: &str, b: &Body, p: &[Vec3], part: &str) -> Stop {
    let mut last = None;
    for b in [b.clone(), again(b)] {
        let e = delete_faces(&b, &faces(&b, p)).err().unwrap_or_else(|| panic!("{name}: was not refused"));
        assert!(e.text.contains(part), "{name}: {e}");
        last = Some(e);
    }
    let e = last.unwrap();
    eprintln!("{name}: REFUSED {:?}: {e}", e.refusal);
    e
}
fn cylinder(r: f64, h: f64) -> f64 {
    PI * r * r * h
}
fn frustum(r: f64, s: f64, h: f64) -> f64 {
    PI * h / 3.0 * (r * r + r * s + s * s)
}

#[test]
fn a_hole_in_a_flat_face() {
    let mut b = plate();
    b.drill([20.0, 15.0, 0.0], Z, 3.0, -1.0, 11.0).unwrap();
    let t = to("hole", &b, &[[23.0, 15.0, 5.0]], 12000.0, 6);
    assert!(t.contains("the hole of diameter 6"), "{t}");
    // at a slant
    let mut b = plate();
    b.drill([20.0, 15.0, 5.0], [0.3, 0.0, 1.0], 3.0, -20.0, 20.0).unwrap();
    to("slanted hole", &b, &[[20.0, 18.0, 5.0]], 12000.0, 6);
    // blind
    let mut b = plate();
    b.drill([20.0, 15.0, 10.0], [0.0, 0.0, -1.0], 3.0, -1.0, 6.0).unwrap();
    let t = to("blind hole", &b, &[[23.0, 15.0, 7.0], [20.0, 15.0, 4.0]], 12000.0, 6);
    assert!(t.contains("the blind hole of diameter 6"), "{t}");
    // its wall alone: the floor would hang in the air
    refused("blind hole, wall alone", &b, &[[23.0, 15.0, 7.0]], "do not meet");
    // its floor alone: a hole through
    let t = to("blind hole, floor alone", &b, &[[20.0, 15.0, 4.0]], 12000.0 - cylinder(3.0, 10.0), 7);
    assert!(t.contains("floor") && t.contains("a hole of diameter 6 now, through"), "{t}");
}

#[test]
fn counterbore_and_countersink() {
    let mut b = plate();
    b.bore([20.0, 15.0, 10.0], [0.0, 0.0, -1.0], &[[0.0, 5.0], [4.0, 5.0], [4.0, 3.0], [10.0, 3.0]]).unwrap();
    let (narrow, ring, wide) = ([23.0, 15.0, 3.0], [24.0, 15.0, 6.0], [25.0, 15.0, 8.0]);
    let t = to("counterbore, hole", &b, &[narrow], 12000.0 - cylinder(5.0, 4.0), 8);
    assert!(t.contains("hole of diameter 6") && t.contains("counterbore stays as a pocket of diameter 10, depth 4"), "{t}");
    to("counterbore, all", &b, &[narrow, ring, wide], 12000.0, 6);
    let t = to("counterbore, floor", &b, &[ring], 12000.0 - cylinder(5.0, 10.0), 7);
    assert!(t.contains("floor") && t.contains("a hole of diameter 10 now, through"), "{t}");
    to("counterbore, mouth", &b, &[ring, wide], 12000.0 - cylinder(3.0, 10.0), 7);
    refused("counterbore, wide wall", &b, &[wide], "do not meet");
    // the narrow hole is blind: the wide one takes over its floor
    let mut b = plate();
    b.bore([20.0, 15.0, 10.0], [0.0, 0.0, -1.0], &[[0.0, 5.0], [4.0, 5.0], [4.0, 3.0], [7.0, 3.0]]).unwrap();
    let t = to("counterbore, blind, floor", &b, &[ring], 12000.0 - cylinder(5.0, 7.0), 8);
    assert!(t.contains("diameter 10 now, 7 deep"), "{t}");
    // three steps: the wide one goes down to the next ring
    let mut b = plate();
    b.bore([20.0, 15.0, 10.0], [0.0, 0.0, -1.0], &[[0.0, 5.0], [3.0, 5.0], [3.0, 4.0], [6.0, 4.0], [6.0, 2.0], [10.0, 2.0]]).unwrap();
    to("three steps, first floor", &b, &[[24.5, 15.0, 7.0]], 12000.0 - cylinder(5.0, 6.0) - cylinder(2.0, 4.0), 9);
    // countersink: 45 degrees from 6 to 3
    let mut b = plate();
    b.bore([20.0, 15.0, 10.0], [0.0, 0.0, -1.0], &[[0.0, 6.0], [3.0, 3.0], [10.0, 3.0]]).unwrap();
    let (cone, hole) = ([24.5, 15.0, 8.5], [23.0, 15.0, 3.0]);
    let t = to("countersink, hole", &b, &[hole], 12000.0 - PI * 36.0 * 6.0 / 3.0, 7);
    assert!(t.contains("countersink stays as a conical dimple of diameter 12"), "{t}");
    to("countersink, all", &b, &[hole, cone], 12000.0, 6);
    to("countersink, cone", &b, &[cone], 12000.0 - cylinder(3.0, 10.0), 7);
    // the tip would come out below: 11 deep in a plate of 10
    let mut b = plate();
    b.bore([20.0, 15.0, 10.0], [0.0, 0.0, -1.0], &[[0.0, 11.0], [6.0, 5.0], [10.0, 5.0]]).unwrap();
    let e = refused("countersink, tip outside", &b, &[[25.0, 15.0, 2.0]], "come out on the other side");
    assert!(e.text.contains("(20, 15, -1)"), "{e}");
}

#[test]
fn holes_in_round_walls() {
    // through a rod, across
    let mut b = prism(&circle(0.0, 0.0, 10.0), &[], 40.0).unwrap();
    b = combine_any(&b, &placed_x(3.0, 40.0, 20.0), Combine::Cut).unwrap().body;
    to("hole across a rod", &b, &[[0.0, 3.0, 20.0]], cylinder(10.0, 40.0), 3);
    // one wall of a tube
    let mut b = prism(&circle(0.0, 0.0, 10.0), &[circle(0.0, 0.0, 7.0)], 40.0).unwrap();
    let mut pin = placed_x(3.0, 40.0, 20.0);
    pin = pin.placed([20.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], Z).unwrap();
    b = combine_any(&b, &pin, Combine::Cut).unwrap().body;
    to("hole in a tube", &b, &[[8.5, 3.0, 20.0]], cylinder(10.0, 40.0) - cylinder(7.0, 40.0), 4);
    // in a cone
    let b = revolve(&[[0.0, 0.0], [12.0, 0.0], [6.0, 40.0], [0.0, 40.0]]).unwrap();
    let c = combine_any(&b, &placed_x(3.0, 60.0, 20.0), Combine::Cut).unwrap().body;
    to("hole in a cone", &c, &[[0.0, 3.0, 20.0]], frustum(12.0, 6.0, 40.0), 3);
    // in a ball
    let half = Outline::Bent { start: [0.0, -10.0], sides: vec![Side::Arc { to: [0.0, 10.0], center: [0.0, 0.0], ccw: true }, Side::Line([0.0, -10.0])] };
    let ball = revolve_outline(&half).unwrap();
    let c = combine_any(&ball, &placed_x(3.0, 60.0, 0.0), Combine::Cut).unwrap().body;
    to("hole in a ball", &c, &[[0.0, 3.0, 0.0]], 4000.0 * PI / 3.0, 1);
}
/// a rod along x, its middle at height z
fn placed_x(r: f64, long: f64, z: f64) -> Body {
    prism(&circle(0.0, 0.0, r), &[], long).unwrap().placed([-long / 2.0, 0.0, z], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap()
}

#[test]
fn crossing_holes() {
    let mut b = plate();
    b.drill([20.0, 15.0, 0.0], Z, 3.0, -1.0, 11.0).unwrap();
    let rod = prism(&circle(0.0, 0.0, 2.0), &[], 60.0).unwrap().placed([-10.0, 15.0, 5.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap();
    let c = combine_any(&b, &rod, Combine::Cut).unwrap().body;
    // (the cross hole comes in two walls; without the upright one they are one)
    gone_to("crossing holes, the wide one", &c, &[[20.0, 18.0, 2.0]], 12000.0 - cylinder(2.0, 40.0), 7, 1e-8);
    gone_to("crossing holes, the cross one", &c, &[[5.0, 17.0, 5.0], [35.0, 17.0, 5.0]], 12000.0 - cylinder(3.0, 10.0), 7, 1e-8);
}

#[test]
fn pockets_and_notches() {
    let hole = path(&[[10.0, 8.0], [28.0, 8.0], [28.0, 20.0], [10.0, 20.0]]);
    let mut b = plate();
    let top = b.face_at([1.0, 1.0, 10.0]).unwrap();
    b.pocket(top, &hole, 4.0).unwrap();
    let walls = [[10.0, 14.0, 8.0], [28.0, 14.0, 8.0], [19.0, 8.0, 8.0], [19.0, 20.0, 8.0]];
    let floor = [19.0, 14.0, 6.0];
    let t = to("pocket", &b, &[walls[0], walls[1], walls[2], walls[3], floor], 12000.0, 6);
    assert!(t.contains("a pocket of 5 faces") && t.contains("whole"), "{t}");
    let t = to("pocket, floor", &b, &[floor], 12000.0 - 18.0 * 12.0 * 10.0, 10);
    assert!(t.contains("floor"), "{t}");
    refused("pocket, one wall", &b, &walls[..1], "do not meet");
    refused("pocket, walls", &b, &walls, "do not meet");
    // with a narrower hole in the floor: it is inside of what the walls take away
    b.drill([19.0, 14.0, 0.0], Z, 3.0, -1.0, 7.0).unwrap();
    to("pocket with hole, floor", &b, &[floor], 12000.0 - 18.0 * 12.0 * 10.0, 10);
    to("pocket with hole, hole", &b, &[[22.0, 14.0, 3.0]], 12000.0 - 18.0 * 12.0 * 4.0, 11);
    // a notch at an edge, one in a corner, a slot across that cuts the top in two
    let l = prism(&path(&[[0.0, 0.0], [10.0, 0.0], [10.0, 6.0], [20.0, 6.0], [20.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]]), &[], 10.0).unwrap();
    to("notch", &l, &[[10.0, 3.0, 5.0], [15.0, 6.0, 5.0], [20.0, 3.0, 5.0]], 12000.0, 6);
    let l = prism(&path(&[[0.0, 0.0], [30.0, 0.0], [30.0, 12.0], [40.0, 12.0], [40.0, 30.0], [0.0, 30.0]]), &[], 10.0).unwrap();
    to("corner cutout", &l, &[[30.0, 6.0, 5.0], [35.0, 12.0, 5.0]], 12000.0, 6);
    // a round notch with a half wall
    let l = prism(&Outline::Bent { start: [0.0, 0.0], sides: vec![Side::Line([15.0, 0.0]), Side::Arc { to: [25.0, 0.0], center: [20.0, 0.0], ccw: false }, Side::Line([40.0, 0.0]), Side::Line([40.0, 30.0]), Side::Line([0.0, 30.0]), Side::Line([0.0, 0.0])] }, &[], 10.0).unwrap();
    to("round notch", &l, &[[20.0, 5.0, 5.0]], 12000.0, 6);
    // a slot with round ends
    let slot = Outline::Bent { start: [12.0, 10.0], sides: vec![Side::Line([28.0, 10.0]), Side::Arc { to: [28.0, 20.0], center: [28.0, 15.0], ccw: true }, Side::Line([12.0, 20.0]), Side::Arc { to: [12.0, 10.0], center: [12.0, 15.0], ccw: true }] };
    let s = prism(&rect(40.0, 30.0), &[slot], 10.0).unwrap();
    to("slot", &s, &[[20.0, 10.0, 5.0], [20.0, 20.0, 5.0], [33.0, 15.0, 5.0], [7.0, 15.0, 5.0]], 12000.0, 6);
    // a notch in a round rim: the edge closes to a circle again
    let r = prism(&circle(0.0, 0.0, 15.0), &[], 8.0).unwrap();
    let k = prism(&path(&[[10.0, -3.0], [20.0, -3.0], [20.0, 3.0], [10.0, 3.0]]), &[], 20.0).unwrap().placed([0.0, 0.0, -5.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], Z).unwrap();
    let c = combine(&r, &k, Combine::Cut).unwrap();
    to("keyway in a disc", &c, &[[12.0, 3.0, 4.0], [12.0, -3.0, 4.0], [10.0, 0.0, 4.0]], cylinder(15.0, 8.0), 3);
}

#[test]
fn what_stands_out() {
    let mut b = plate();
    let top = b.face_at([1.0, 1.0, 10.0]).unwrap();
    b.boss(top, &path(&[[10.0, 8.0], [28.0, 8.0], [28.0, 12.0], [10.0, 12.0]]), 5.0).unwrap();
    let rib = [[10.0, 10.0, 12.0], [28.0, 10.0, 12.0], [19.0, 8.0, 12.0], [19.0, 12.0, 12.0], [19.0, 10.0, 15.0]];
    let t = to("rib", &b, &rib, 12000.0, 6);
    assert!(t.contains("a boss of 5 faces"), "{t}");
    refused("rib, its top", &b, &rib[4..], "");
    // a pin, and one with a hole through it and the plate: the hole stays
    let mut b = plate();
    b.boss(top, &circle(20.0, 15.0, 6.0), 5.0).unwrap();
    let t = to("pin", &b, &[[26.0, 15.0, 12.0], [20.0, 15.0, 15.0]], 12000.0, 6);
    assert!(t.contains("the pin of diameter 12"), "{t}");
    b.drill([20.0, 15.0, 0.0], Z, 3.0, -1.0, 16.0).unwrap();
    to("bush, its outside", &b, &[[26.0, 15.0, 12.0], [24.0, 15.0, 15.0]], 12000.0 - cylinder(3.0, 10.0), 7);
    // flush with two sides of the plate
    let l = prism(&path(&[[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [12.0, 10.0], [12.0, 16.0], [0.0, 16.0]]), &[], 30.0).unwrap();
    to("step at a corner", &l, &[[12.0, 13.0, 15.0], [6.0, 16.0, 15.0]], 12000.0, 6);
    // a rib between two side faces, in the middle of the top
    let l = prism(&path(&[[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [24.0, 10.0], [24.0, 16.0], [12.0, 16.0], [12.0, 10.0], [0.0, 10.0]]), &[], 30.0).unwrap();
    to("rib from side to side", &l, &[[12.0, 13.0, 15.0], [24.0, 13.0, 15.0], [18.0, 16.0, 15.0]], 12000.0, 6);
}

fn edge_at(b: &Body, p: Vec3) -> EdgeId {
    let mid = |e: usize| -> f64 {
        let (x, y) = b.edge_ends(EdgeId(e as u32), false);
        let (a, z) = (b.vertices[x.0 as usize], b.vertices[y.0 as usize]);
        (0..3).map(|k| (0.5 * (a[k] + z[k]) - p[k]).powi(2)).sum()
    };
    EdgeId((0..b.edges.len()).min_by(|x, y| mid(*x).total_cmp(&mid(*y))).unwrap() as u32)
}

#[test]
fn fillets_and_chamfers() {
    let b = plate();
    let e = edge_at(&b, [20.0, 0.0, 10.0]);
    let f = fillet(&b, &[e], 2.0, 1e-6).unwrap().body;
    let on = [20.0, 2.0 - 2f64.sqrt(), 8.0 + 2f64.sqrt()];
    let t = to("fillet", &f, &[on], 12000.0, 6);
    assert!(t.contains("the fillet of radius 2"), "{t}");
    let c = chamfer(&b, &[e], 2.0).unwrap().body;
    let t = to("chamfer", &c, &[[20.0, 1.0, 9.0]], 12000.0, 6);
    assert!(t.contains("the chamfer 2.828 wide"), "{t}");
    // through an edge: the fillet or chamfer that it borders; a sharp edge is no thing
    for (b, p) in [(&f, on), (&c, [20.0, 1.0, 9.0])] {
        let want = at(b, p);
        let mut found = 0;
        for e in 0..b.edges.len() {
            match face_of_edge(b, EdgeId(e as u32)) {
                Ok(x) => { assert_eq!(x, want); found += 1; }
                Err(e) => assert!(e.text.contains("sharp edge"), "{e}"),
            }
        }
        assert!(found >= 2, "{found}");
    }
    // the rim of a disc, and of a hole
    let d = prism(&circle(0.0, 0.0, 15.0), &[], 8.0).unwrap();
    let rim = (0..d.edges.len()).find(|e| matches!(&d.edges[*e], Edge::Circle { center, .. } if center[2] > 4.0)).unwrap();
    let f = fillet(&d, &[EdgeId(rim as u32)], 2.0, 1e-6).unwrap().body;
    to("fillet round a disc", &f, &[[13.0 + 2f64.sqrt(), 0.0, 6.0 + 2f64.sqrt()]], cylinder(15.0, 8.0), 3);
    let f = chamfer(&d, &[EdgeId(rim as u32)], 2.0).unwrap().body;
    to("chamfer round a disc", &f, &[[14.0, 0.0, 7.0]], cylinder(15.0, 8.0), 3);
    // a pin with a fillet at its foot
    let mut b = plate();
    let top = b.face_at([1.0, 1.0, 10.0]).unwrap();
    b.boss(top, &circle(20.0, 15.0, 6.0), 5.0).unwrap();
    let foot = (0..b.edges.len()).find(|e| matches!(&b.edges[*e], Edge::Circle { center, .. } if (center[2] - 10.0).abs() < 1e-9)).unwrap();
    let f = fillet(&b, &[EdgeId(foot as u32)], 2.0, 1e-6).unwrap().body;
    to("fillet at a foot", &f, &[[28.0 - 2f64.sqrt(), 15.0, 12.0 - 2f64.sqrt()]], 12000.0 + cylinder(6.0, 5.0), 8);
    // a chain round a plate with round corners
    let r = 5.0;
    let sides = vec![Side::Line([35.0, 0.0]), Side::Arc { to: [40.0, r], center: [35.0, r], ccw: true }, Side::Line([40.0, 25.0]), Side::Arc { to: [35.0, 30.0], center: [35.0, 25.0], ccw: true }, Side::Line([r, 30.0]), Side::Arc { to: [0.0, 25.0], center: [r, 25.0], ccw: true }, Side::Line([0.0, r]), Side::Arc { to: [r, 0.0], center: [r, r], ccw: true }];
    let p = prism(&Outline::Bent { start: [r, 0.0], sides }, &[], 10.0).unwrap();
    let area = 1200.0 - (4.0 - PI) * r * r;
    let e = edge_at(&p, [20.0, 0.0, 10.0]);
    for (name, f) in [("fillet chain", fillet(&p, &[e], 2.0, 1e-6).unwrap()), ("chamfer chain", chamfer(&p, &[e], 2.0).unwrap())] {
        assert_eq!(f.faces.len(), 8);
        for b in [f.body.clone(), again(&f.body)] {
            let k = if name == "fillet chain" { 2.0 - 2f64.sqrt() } else { 1.0 };
            let c = 5.0 - (5.0 - k) * 0.5f64.sqrt();
            let all = [[20.0, k, 10.0 - k], [20.0, 30.0 - k, 10.0 - k], [k, 15.0, 10.0 - k], [40.0 - k, 15.0, 10.0 - k], [c, c, 10.0 - k], [40.0 - c, c, 10.0 - k], [c, 30.0 - c, 10.0 - k], [40.0 - c, 30.0 - c, 10.0 - k]];
            let d = delete_faces(&b, &faces(&b, &all)).unwrap_or_else(|e| panic!("{name}: {e}"));
            sound(name, &d.change.body, 10.0 * area, 1e-9);
            assert_eq!(d.change.body.faces.len(), 10);
            dump(&name.replace(' ', "_"), &d.change.body, 10.0 * area);
            // one link of the chain alone: its neighbours cannot go on without it
            assert!(delete_faces(&b, &faces(&b, &all[..1])).is_err());
        }
    }
    // an edge between a round wall and a flat one: the new edge is the old one
    let h = prism(&circle(0.0, 0.0, 15.0), &[], 20.0).unwrap();
    let cutter = prism(&path(&[[5.0, -30.0], [40.0, -30.0], [40.0, 30.0], [5.0, 30.0]]), &[], 40.0).unwrap().placed([0.0, 0.0, -5.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], Z).unwrap();
    let h = combine(&h, &cutter, Combine::Cut).unwrap();
    let e = edge_at(&h, [5.0, 200f64.sqrt(), 10.0]);
    let v = volume(&h);
    let f = fillet(&h, &[e], 1.5, 1e-6).unwrap();
    let k = f.faces[0];
    let d = delete_faces(&f.body, &[k]).unwrap();
    sound("fillet, round and flat", &d.change.body, v, 1e-9);
    dump("fillet_round_and_flat", &d.change.body, v);
}

#[test]
fn turned_parts() {
    // a groove: two flanks and its ground
    let b = revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 15.0], [7.0, 15.0], [7.0, 20.0], [10.0, 20.0], [10.0, 40.0], [0.0, 40.0]]).unwrap();
    let g = [[7.0, 0.0, 17.0], [8.5, 0.0, 15.0], [8.5, 0.0, 20.0]];
    let t = to("groove", &b, &g, cylinder(10.0, 40.0), 3);
    assert!(t.contains("groove"), "{t}");
    refused("neck of a groove", &b, &g[..1], "");
    // steps
    let b = revolve(&[[0.0, 0.0], [12.0, 0.0], [12.0, 10.0], [9.0, 10.0], [9.0, 25.0], [5.0, 25.0], [5.0, 40.0], [0.0, 40.0]]).unwrap();
    to("end step", &b, &[[5.0, 0.0, 30.0], [0.0, 0.0, 40.0]], cylinder(12.0, 10.0) + cylinder(9.0, 15.0), 5);
    to("middle step", &b, &[[9.0, 0.0, 20.0], [7.0, 0.0, 25.0]], cylinder(12.0, 10.0) + cylinder(5.0, 30.0), 5);
    to("middle step upwards", &b, &[[9.0, 0.0, 20.0], [10.0, 0.0, 10.0]], cylinder(12.0, 25.0) + cylinder(5.0, 15.0), 5);
}

#[test]
fn several_at_once() {
    let b = plate();
    let mut b = fillet(&b, &[edge_at(&b, [20.0, 0.0, 10.0])], 2.0, 1e-6).unwrap().body;
    b.drill([10.0, 15.0, 0.0], Z, 3.0, -1.0, 11.0).unwrap();
    b.drill([30.0, 15.0, 0.0], Z, 4.0, -1.0, 11.0).unwrap();
    b.drill([20.0, 22.0, 0.0], Z, 2.0, -1.0, 11.0).unwrap();
    let all = [[13.0, 15.0, 5.0], [34.0, 15.0, 5.0], [20.0, 2.0 - 2f64.sqrt(), 8.0 + 2f64.sqrt()]];
    let t = to("two holes and a fillet", &b, &all, 12000.0 - cylinder(2.0, 10.0), 7);
    assert_eq!(t.matches('&').count(), 2, "{t}");
    // one of them cannot go: nothing goes
    let mut bad = all.to_vec();
    bad.push([0.0, 15.0, 5.0]);
    refused("two holes, a fillet and a side", &b, &bad, "do not meet");
    // the order of the faces does not matter
    let f = faces(&b, &all);
    let r: Vec<FaceId> = f.iter().rev().copied().collect();
    assert_eq!(delete_faces(&b, &f).unwrap(), delete_faces(&b, &r).unwrap());
}

#[test]
fn what_is_refused() {
    let b = plate();
    refused("a side of a box", &b, &[[0.0, 15.0, 5.0]], "do not meet");
    let all: Vec<FaceId> = (0..6).map(FaceId).collect();
    assert_eq!(delete_faces(&b, &all).unwrap_err().refusal, Refusal::Empty);
    assert_eq!(delete_faces(&b, &[]).unwrap_err().refusal, Refusal::NoSuchFace);
    assert_eq!(delete_faces(&b, &[FaceId(99)]).unwrap_err().refusal, Refusal::NoSuchFace);
    // a neck between two discs: two pieces
    let r = revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0], [3.0, 5.0], [3.0, 20.0], [10.0, 20.0], [10.0, 25.0], [0.0, 25.0]]).unwrap();
    let e = refused("a neck", &r, &[[3.0, 0.0, 12.0]], "pieces");
    assert_eq!(e.refusal, Refusal::Pieces);
    // the floor of a pocket over a cross hole: the walls would cut into it
    let mut p = plate();
    let top = p.face_at([1.0, 1.0, 10.0]).unwrap();
    p.pocket(top, &path(&[[10.0, 8.0], [28.0, 8.0], [28.0, 20.0], [10.0, 20.0]]), 4.0).unwrap();
    let rod = prism(&circle(0.0, 0.0, 1.5), &[], 60.0).unwrap().placed([-10.0, 14.0, 3.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap();
    let c = combine_any(&p, &rod, Combine::Cut).unwrap().body;
    refused("a floor over a cross hole", &c, &[[19.0, 14.0, 6.0]], "would grow into");
    // the top of a blunt pyramid: the sides close in a tip
    let q = tapered(&path(&[[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]]), 5.0, 45.0).unwrap();
    to("blunt pyramid", &q, &[[10.0, 10.0, 5.0]], 20.0 * 20.0 * 10.0 / 3.0, 5);
    let q = tapered(&rect(30.0, 20.0), 5.0, 45.0).unwrap();
    to("blunt roof", &q, &[[15.0, 10.0, 5.0]], 10.0 * (20.0 * 20.0 / 3.0 + 10.0 * 20.0 / 2.0), 5);
}

#[test]
fn a_corner_patch() {
    // three fillets of one corner with the ball patch between them, as OpenCascade makes them
    let m = read_step(include_bytes!("data/corner-fillets.step")).unwrap();
    let b = &m.solids[0].body;
    let round: Vec<FaceId> = (0..b.faces.len()).filter(|f| !matches!(b.faces[*f].surface, Surface::Plane { .. })).map(|f| FaceId(f as u32)).collect();
    assert_eq!(round.len(), 4);
    let d = delete_faces(b, &round).unwrap();
    eprintln!("corner: {:?}", d.groups);
    sound("corner", &d.change.body, 12000.0, 1e-9);
    assert_eq!(d.change.body.faces.len(), 6);
    dump("corner", &d.change.body, 12000.0);
}

#[test]
fn a_thread() {
    // grooves cut along a helix into a rod: out through both ends, out through one, or both ends in the wall
    let rod = prism(&circle(0.0, 0.0, 10.0), &[], 24.0).unwrap();
    for (name, z, turns) in [("thread right through", -6.0, 9.0), ("thread to the end", 10.0, 6.0), ("thread in the middle", 6.0, 3.0)] {
        let ridge = helix(&[[8.5, -0.3], [11.0, -1.4], [11.0, 1.4], [8.5, 0.3]], 4.0, turns).unwrap().placed([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], Z);
        let made = ridge.map_err(|e| e.to_string()).and_then(|r| combine_any(&rod, &r, Combine::Cut).map_err(|e| e.to_string()));
        let c = match made { Ok(c) => c.body, Err(e) => { eprintln!("{name}: the cut itself is refused: {e}"); continue } };
        for b in [c.clone(), again(&c)] {
            let f: Vec<FaceId> = (0..b.faces.len()).filter(|f| !matches!(b.faces[*f].surface, Surface::Plane { normal, .. } if normal[2].abs() > 0.9) && !matches!(b.faces[*f].surface, Surface::Cylinder { radius, .. } if radius > 9.9)).map(|f| FaceId(f as u32)).collect();
            let d = delete_faces(&b, &f).unwrap_or_else(|e| panic!("{name}: {e}"));
            eprintln!("{name}: {} faces, {:?}", f.len(), d.groups);
            sound(name, &d.change.body, cylinder(10.0, 24.0), 1e-9);
            assert_eq!(d.change.body.faces.len(), 3);
            dump(&name.replace(' ', "_"), &d.change.body, cylinder(10.0, 24.0));
        }
    }
}

/// every face of every body of a folder of STEP files deleted by itself: DF84_LADDER=<folder>. Counts, and with DF84_DUMP the results, so that
/// OpenCascade can judge them
#[test]
#[ignore = "needs files"]
fn ladder() {
    let Some(dir) = std::env::var_os("DF84_LADDER") else { return };
    let most: usize = std::env::var("DF84_MOST").ok().and_then(|x| x.parse().ok()).unwrap_or(60);
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("step") || x.eq_ignore_ascii_case("stp"))).collect();
    files.sort();
    let (mut good, mut no) = (0, std::collections::BTreeMap::<String, usize>::new());
    for p in files {
        let Ok(m) = read_step(&std::fs::read(&p).unwrap()) else { continue };
        for (s, solid) in m.solids.iter().enumerate().take(3) {
            let (b, t) = (&solid.body, std::time::Instant::now());
            let (mut here, mut worst) = (0, 0.0f64);
            for f in (0..b.faces.len()).step_by(b.faces.len().div_ceil(most)) {
                let one = std::time::Instant::now();
                match delete_faces(b, &[FaceId(f as u32)]) {
                    Ok(d) => {
                        here += 1;
                        let v = d.change.body.volume_measured().unwrap().value;
                        assert_closed(&d.change.body.mesh_checked(0.02).unwrap());
                        dump(&format!("{}-{s}-{f}", p.file_stem().unwrap().to_string_lossy().replace(' ', "_")), &d.change.body, v);
                    }
                    Err(e) => *no.entry(format!("{:?}", e.refusal)).or_default() += 1,
                }
                worst = worst.max(one.elapsed().as_secs_f64());
            }
            good += here;
            println!("{} {s}: {} faces, {here} deleted, {:.1} s, longest {worst:.2} s", p.display(), b.faces.len(), t.elapsed().as_secs_f64());
        }
    }
    println!("deleted {good}, refused {no:?}");
}
