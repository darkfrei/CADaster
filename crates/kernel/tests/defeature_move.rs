// moving faces (src/defeature_move.rs). Every case: the volume by hand, on the body as the program builds it and on the same body written to STEP and
// read back. MF88_DUMP=<folder> writes the results as STEP with their volumes (list.txt) for tools/check_step.py.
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
    let Some(dir) = std::env::var_os("MF88_DUMP").map(std::path::PathBuf::from) else { return };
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
/// moves the faces at the points, here and after the way through STEP; the numbers of all faces stay
fn moved(name: &str, b: &Body, p: &[Vec3], by: Vec3, want: f64) -> (Body, String) {
    let mut out = None;
    for (k, b) in [b.clone(), again(b)].iter().enumerate() {
        let f = faces(b, p);
        let m = move_faces(b, &f, by).unwrap_or_else(|e| panic!("{name} ({k}): {e}"));
        sound(name, &m.body, want, 1e-9);
        assert_eq!((m.body.faces.len(), m.body.edges.len()), (b.faces.len(), b.edges.len()));
        assert!((m.volume - (want - volume(b))).abs() < 1e-8 * want, "{name}: {}", m.volume);
        // and back again
        let home = move_faces(&m.body, &f, by.map(|x| -x)).unwrap_or_else(|e| panic!("{name} ({k}), back: {e}")).body;
        for (x, y) in home.vertices.iter().zip(&b.vertices) {
            assert!((0..3).all(|k| (x[k] - y[k]).abs() < 1e-9), "{name}: {x:?} {y:?}");
        }
        if k == 0 {
            dump(name, &m.body, want);
            out = Some((m.body, m.what));
        }
    }
    let out = out.unwrap();
    eprintln!("{name}: {}", out.1);
    out
}
fn refused(name: &str, b: &Body, p: &[Vec3], by: Vec3, part: &str) -> Stop {
    let mut last = None;
    for b in [b.clone(), again(b)] {
        let e = move_faces(&b, &faces(&b, p), by).err().unwrap_or_else(|| panic!("{name}: was not refused"));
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
fn a_face_of_a_block() {
    let b = plate();
    moved("out", &b, &[[40.0, 15.0, 5.0]], [5.0, 0.0, 0.0], 45.0 * 300.0);
    moved("in", &b, &[[40.0, 15.0, 5.0]], [-7.5, 0.0, 0.0], 32.5 * 300.0);
    moved("up", &b, &[[20.0, 15.0, 10.0]], [0.0, 0.0, 2.5], 12.5 * 1200.0);
    // a way at a slant: a flat face goes as far as its normal tells
    moved("at a slant", &b, &[[40.0, 15.0, 5.0]], [5.0, 3.0, 1.0], 45.0 * 300.0);
    // two faces, one way
    moved("two faces", &b, &[[40.0, 15.0, 5.0], [20.0, 15.0, 10.0]], [2.0, 0.0, 3.0], 42.0 * 30.0 * 13.0);
    let e = refused("in its own plane", &b, &[[20.0, 15.0, 10.0]], [3.0, 1.0, 0.0], "nothing would change: a flat face that goes within its own plane");
    assert_eq!(e.refusal, Refusal::NotPositive);
    refused("through the other side", &b, &[[40.0, 15.0, 5.0]], [-41.0, 0.0, 0.0], "used up");
    refused("onto the other side", &b, &[[40.0, 15.0, 5.0]], [-40.0, 0.0, 0.0], "used up");
    let all: Vec<FaceId> = (0..6).map(FaceId).collect();
    assert!(move_faces(&b, &all, [1.0, 0.0, 0.0]).unwrap_err().text.contains("move the part itself"));
    assert_eq!(move_faces(&b, &[], [1.0, 0.0, 0.0]).unwrap_err().refusal, Refusal::NoSuchFace);
    assert_eq!(move_faces(&b, &[FaceId(77)], [1.0, 0.0, 0.0]).unwrap_err().refusal, Refusal::NoSuchFace);
    assert_eq!(move_faces(&b, &[FaceId(0)], [f64::NAN, 0.0, 0.0]).unwrap_err().refusal, Refusal::NotFinite);
}

#[test]
fn slanted_neighbours() {
    // a blunt pyramid, 45 degrees: its top goes up, the sides follow on their own planes; at 10 they meet
    let q = tapered(&path(&[[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]]), 5.0, 45.0).unwrap();
    let stub = |h: f64| (8000.0 - (20.0f64 - 2.0 * h).powi(3)) / 6.0;
    moved("pyramid up", &q, &[[10.0, 10.0, 5.0]], [0.0, 0.0, 3.0], stub(8.0));
    moved("pyramid down", &q, &[[10.0, 10.0, 5.0]], [0.0, 0.0, -3.0], stub(2.0));
    refused("pyramid past its tip", &q, &[[10.0, 10.0, 5.0]], [0.0, 0.0, 6.0], "used up");
    // one slanted side alone: 45 degrees, 2 mm out along x
    let m = move_faces(&q, &faces(&q, &[[2.5, 10.0, 2.5]]), [-2.0, 0.0, 0.0]).unwrap();
    // the section at z: (20 - 2 z + 2) x (20 - 2 z)
    let want = |z: f64| 440.0 * z - 42.0 * z * z + 4.0 / 3.0 * z.powi(3);
    sound("a slanted side", &m.body, want(5.0), 1e-9);
    dump("a slanted side", &m.body, want(5.0));
    // a blunt cone: its end face, and its wall along the axis (the end faces stay)
    let c = revolve(&[[0.0, 0.0], [12.0, 0.0], [6.0, 40.0], [0.0, 40.0]]).unwrap();
    moved("cone, end face", &c, &[[0.0, 0.0, 40.0]], [0.0, 0.0, 10.0], frustum(12.0, 4.5, 50.0));
    moved("cone, wall", &c, &[[9.0, 0.0, 20.0]], [0.0, 0.0, 10.0], frustum(13.5, 7.5, 40.0));
}

#[test]
fn holes() {
    let mut b = plate();
    b.drill([20.0, 15.0, 0.0], Z, 3.0, -1.0, 11.0).unwrap();
    let v = 12000.0 - cylinder(3.0, 10.0);
    let wall = [23.0, 15.0, 5.0];
    let (m, what) = moved("hole", &b, &[wall], [8.0, -4.0, 0.0], v);
    assert_eq!(what, "the hole of diameter 6");
    assert_eq!(at(&m, [31.0, 11.0, 5.0]), at(&b, wall), "the wall stands round (28, 11) now");
    refused("hole along its axis", &b, &[wall], [0.0, 0.0, 3.0], "nothing would change: a round wall that goes along its own axis");
    refused("hole over the rim", &b, &[wall], [18.0, 0.0, 0.0], "would run");
    refused("hole out of the plate", &b, &[wall], [40.0, 0.0, 0.0], "would leave it");
    // blind: the wall alone sideways (the floor goes along: it lies in its own plane), the floor alone deeper, both
    let mut b = plate();
    b.drill([20.0, 15.0, 10.0], [0.0, 0.0, -1.0], 3.0, -1.0, 6.0).unwrap();
    let (wall, floor) = ([23.0, 15.0, 7.0], [20.0, 15.0, 4.0]);
    moved("blind hole, wall", &b, &[wall], [5.0, 0.0, 0.0], 12000.0 - cylinder(3.0, 6.0));
    moved("blind hole, floor", &b, &[floor], [0.0, 0.0, -2.0], 12000.0 - cylinder(3.0, 8.0));
    moved("blind hole, both", &b, &[wall, floor], [5.0, 5.0, 2.0], 12000.0 - cylinder(3.0, 4.0));
    refused("blind hole, floor out below", &b, &[floor], [0.0, 0.0, -5.0], "");
    // the narrow hole of a counterbore: free inside of the wide one, not past it
    let mut b = plate();
    b.bore([20.0, 15.0, 10.0], [0.0, 0.0, -1.0], &[[0.0, 5.0], [4.0, 5.0], [4.0, 3.0], [10.0, 3.0]]).unwrap();
    let v = 12000.0 - cylinder(5.0, 4.0) - cylinder(3.0, 6.0);
    moved("counterbore, narrow hole", &b, &[[23.0, 15.0, 3.0]], [1.5, 0.0, 0.0], v);
    moved("counterbore, all", &b, &[[23.0, 15.0, 3.0], [24.0, 15.0, 6.0], [25.0, 15.0, 8.0]], [6.0, 3.0, 0.0], v);
    refused("counterbore, narrow hole past the wide one", &b, &[[23.0, 15.0, 3.0]], [2.5, 0.0, 0.0], "would run");
    // a slanted hole goes sideways, and along the plate
    let mut b = plate();
    b.drill([20.0, 15.0, 5.0], [0.3, 0.0, 1.0], 3.0, -20.0, 20.0).unwrap();
    let v = volume(&b);
    moved("slanted hole", &b, &[[20.0, 18.0, 5.0]], [6.0, 4.0, 0.0], v);
    // two holes: one onto the other
    let mut b = plate();
    b.drill([10.0, 15.0, 0.0], Z, 3.0, -1.0, 11.0).unwrap();
    b.drill([30.0, 15.0, 0.0], Z, 2.0, -1.0, 11.0).unwrap();
    refused("hole into a hole", &b, &[[13.0, 15.0, 5.0]], [16.0, 0.0, 0.0], "would run");
    refused("hole inside a hole", &b, &[[32.0, 15.0, 5.0]], [-20.0, 0.0, 0.0], "would run over");
    // a hole across a round rod: the mouths are curves in space, worked out anew
    let rod = prism(&circle(0.0, 0.0, 10.0), &[], 40.0).unwrap();
    let pin = prism(&circle(0.0, 0.0, 3.0), &[], 40.0).unwrap().placed([-20.0, 0.0, 20.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap();
    let c = combine_any(&rod, &pin, Combine::Cut).unwrap().body;
    let v = volume(&c);
    let f = faces(&c, &[[0.0, 3.0, 20.0]]);
    let up = move_faces(&c, &f, [0.0, 0.0, 7.0]).unwrap();
    sound("hole along a rod", &up.body, v, 1e-7);
    dump("hole along a rod", &up.body, v);
    // out of the middle: against the same hole cut there
    let pin = prism(&circle(0.0, 0.0, 3.0), &[], 40.0).unwrap().placed([-20.0, 4.0, 20.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]).unwrap();
    let there = volume(&combine_any(&rod, &pin, Combine::Cut).unwrap().body);
    let side = move_faces(&c, &f, [0.0, 4.0, 0.0]).unwrap();
    sound("hole beside the middle of a rod", &side.body, there, 1e-7);
    dump("hole beside the middle of a rod", &side.body, there);
}

#[test]
fn pockets_ribs_and_pins() {
    let hole = path(&[[10.0, 8.0], [28.0, 8.0], [28.0, 20.0], [10.0, 20.0]]);
    let mut b = plate();
    let top = b.face_at([1.0, 1.0, 10.0]).unwrap();
    b.pocket(top, &hole, 4.0).unwrap();
    let walls = [[10.0, 14.0, 8.0], [28.0, 14.0, 8.0], [19.0, 8.0, 8.0], [19.0, 20.0, 8.0]];
    let floor = [19.0, 14.0, 6.0];
    moved("pocket wall", &b, &walls[1..2], [5.0, 0.0, 0.0], 12000.0 - 23.0 * 12.0 * 4.0);
    moved("pocket floor", &b, &[floor], [0.0, 0.0, -3.0], 12000.0 - 18.0 * 12.0 * 7.0);
    moved("pocket, all of it", &b, &[walls[0], walls[1], walls[2], walls[3], floor], [6.0, 5.0, 0.0], 12000.0 - 18.0 * 12.0 * 4.0);
    refused("pocket wall past the next", &b, &walls[1..2], [-18.5, 0.0, 0.0], "");
    refused("pocket wall out of the side", &b, &walls[1..2], [13.0, 0.0, 0.0], "");
    // the top over a pocket: it gets deeper
    moved("top over a pocket", &b, &[[1.0, 1.0, 10.0]], [0.0, 0.0, 2.0], 14400.0 - 18.0 * 12.0 * 6.0);
    // a pin on the plate, and the plate's top under it
    let mut b = plate();
    b.boss(top, &circle(20.0, 15.0, 6.0), 5.0).unwrap();
    let v = 12000.0 + cylinder(6.0, 5.0);
    moved("pin", &b, &[[26.0, 15.0, 12.0], [20.0, 15.0, 15.0]], [7.0, 0.0, 0.0], v);
    moved("pin, its wall alone", &b, &[[26.0, 15.0, 12.0]], [7.0, 0.0, 0.0], v);
    moved("pin, longer", &b, &[[20.0, 15.0, 15.0]], [0.0, 0.0, 4.0], 12000.0 + cylinder(6.0, 9.0));
    moved("top under a pin", &b, &[[1.0, 1.0, 10.0]], [0.0, 0.0, 2.0], 14400.0 + cylinder(6.0, 3.0));
    refused("top past a pin", &b, &[[1.0, 1.0, 10.0]], [0.0, 0.0, 6.0], "");
    // a slot with round ends: one end alone would tear the smooth wall, the whole slot goes, and so does half of it along the slot
    let slot = Outline::Bent { start: [12.0, 10.0], sides: vec![Side::Line([28.0, 10.0]), Side::Arc { to: [28.0, 20.0], center: [28.0, 15.0], ccw: true }, Side::Line([12.0, 20.0]), Side::Arc { to: [12.0, 10.0], center: [12.0, 15.0], ccw: true }] };
    let s = prism(&rect(40.0, 30.0), &[slot], 10.0).unwrap();
    let area = 160.0 + 25.0 * PI;
    let all = [[20.0, 10.0, 5.0], [20.0, 20.0, 5.0], [33.0, 15.0, 5.0], [7.0, 15.0, 5.0]];
    moved("slot", &s, &all, [1.0, 3.0, 0.0], 12000.0 - 10.0 * area);
    moved("slot, one end along it", &s, &all[2..3], [3.0, 0.0, 0.0], 12000.0 - 10.0 * (area + 30.0));
    refused("slot, one end across", &s, &all[2..3], [0.0, 1.0, 0.0], "Select face");
}

#[test]
fn fillets_beside_a_moved_face() {
    let b = plate();
    let e = (0..b.edges.len()).find(|e| { let (x, y) = b.edge_ends(EdgeId(*e as u32), false); [x, y].iter().all(|v| { let p = b.vertices[v.0 as usize]; p[1] == 0.0 && p[2] == 10.0 }) }).unwrap();
    let f = fillet(&b, &[EdgeId(e as u32)], 2.0, 1e-6).unwrap().body;
    let round = [20.0, 2.0 - 2f64.sqrt(), 8.0 + 2f64.sqrt()];
    let less = 40.0 * (4.0 - PI);
    // the top runs smoothly into the fillet: both together, or not at all
    refused("top without its fillet", &f, &[[20.0, 15.0, 10.0]], [0.0, 0.0, 1.0], "Select face 6");
    moved("top with its fillet", &f, &[[20.0, 15.0, 10.0], round], [0.0, 0.0, 1.0], 13200.0 - less);
    moved("front with the fillet", &f, &[[20.0, 0.0, 4.0], round], [0.0, -3.0, 0.0], 13200.0 - less);
    // the end faces only make it longer
    moved("end of a fillet", &f, &[[40.0, 15.0, 5.0]], [5.0, 0.0, 0.0], 13500.0 - 45.0 * (4.0 - PI));
    // a groove in a shaft, one flank, and the whole of it
    let s = revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 15.0], [7.0, 15.0], [7.0, 20.0], [10.0, 20.0], [10.0, 40.0], [0.0, 40.0]]).unwrap();
    let g = |w: f64| cylinder(10.0, 40.0) - w * PI * 51.0;
    moved("flank of a groove", &s, &[[8.5, 0.0, 20.0]], [0.0, 0.0, 4.0], g(9.0));
    moved("groove", &s, &[[8.5, 0.0, 20.0], [7.0, 0.0, 17.0], [8.5, 0.0, 15.0]], [0.0, 0.0, 12.0], g(5.0));
}

/// every face of every body of a folder of STEP files moved by itself, along its normal or across its axis: DF84_LADDER=<folder>
#[test]
#[ignore = "needs files"]
fn ladder() {
    let Some(dir) = std::env::var_os("DF84_LADDER") else { return };
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "step")).collect();
    files.sort();
    let (mut good, mut no) = (0, std::collections::BTreeMap::<String, usize>::new());
    for p in files {
        let Ok(m) = read_step(&std::fs::read(&p).unwrap()) else { continue };
        for (s, solid) in m.solids.iter().enumerate().take(3) {
            let (b, t) = (&solid.body, std::time::Instant::now());
            let (mut here, mut worst) = (0, 0.0f64);
            for f in (0..b.faces.len()).step_by(b.faces.len().div_ceil(25)) {
                for way in [0.3, -0.7] {
                    let by = match &b.faces[f].surface {
                        Surface::Plane { normal, .. } => normal.map(|x| x * way),
                        Surface::Cylinder { axis, .. } | Surface::Cone { axis, .. } => { let a = if axis[0].abs() < 0.7 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }; [axis[1] * a[2] - axis[2] * a[1], axis[2] * a[0] - axis[0] * a[2], axis[0] * a[1] - axis[1] * a[0]].map(|x| x * way) }
                        _ => [way, 0.0, 0.0],
                    };
                    let one = std::time::Instant::now();
                    match move_faces(b, &[FaceId(f as u32)], by) {
                        Ok(d) => {
                            here += 1;
                            assert_closed(&d.body.mesh_checked(0.02).unwrap());
                            dump(&format!("{}-{s}-{f}-{}", p.file_stem().unwrap().to_string_lossy().replace(' ', "_"), if way > 0.0 { "out" } else { "in" }), &d.body, volume(&d.body));
                        }
                        Err(e) => {
                            *no.entry(format!("{:?} {}", e.refusal, e.text.split(": ").nth(1).unwrap_or("").chars().filter(|c| c.is_alphabetic() || *c == ' ').take(60).collect::<String>())).or_default() += 1;
                        }
                    }
                    worst = worst.max(one.elapsed().as_secs_f64());
                }
            }
            good += here;
            println!("{} {s}: {} faces, {here} moves, {:.1} s, longest {worst:.2} s", p.display(), b.faces.len(), t.elapsed().as_secs_f64());
        }
    }
    println!("moved {good}, refused {no:#?}");
}
