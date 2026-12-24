// the regular mesh of any body (regular_mesh.rs)
use cadaster_kernel::*;

fn stl(m: &Mesh, path: &str) {
    let mut out = vec![0u8; 80];
    out.extend((m.triangles.len() as u32).to_le_bytes());
    for t in &m.triangles {
        out.extend([0u8; 12]);
        for k in t {
            for x in m.points[*k as usize] {
                out.extend((x as f32).to_le_bytes());
            }
        }
        out.extend([0u8, 0]);
    }
    std::fs::write(path, out).unwrap();
}

/// REGULAR_FILES="a.step b.step" REGULAR_OUT=dir: measures the meshes of the bodies in STEP files (a tool, not a test)
#[test]
#[ignore = "a tool: measures the files named in REGULAR_FILES"]
fn files() {
    let chord = std::env::var("REGULAR_CHORD").ok().and_then(|x| x.parse().ok()).unwrap_or(0.01);
    let Ok(list) = std::env::var("REGULAR_FILES") else { return };
    for f in list.split_whitespace() {
        let read = read_step(&std::fs::read(f).unwrap()).unwrap();
        for (i, s) in read.solids.iter().enumerate() {
            let start = std::time::Instant::now();
            let made = s.body.mesh_regular(&RegularAsk { chord, edge: 0.0, grade: 2.0 });
            let time = start.elapsed().as_secs_f64();
            let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
            match made {
                Err(e) => println!("{name} {i}: refused {e:?}"),
                Ok((m, made)) => {
                    let x = shape_of(&m.points, &m.triangles, &|_| true);
                    let v = s.body.volume_measured().map_or(f64::NAN, |v| v.value);
                    println!("{name} {i}: {} triangles closed {} aspect {:.2} {:.2} {:.1} edges {:.4} {:.2} at a point {} volume off {:.1e} middles off {:.4} chord {:.4} {:.2} s", x.triangles, x.closed, x.aspect_median, x.aspect_p99, x.aspect_max, x.edge_min, x.edge_max, x.most_at_a_point, x.volume / v - 1.0, s.body.middles_off(&m), made.chord, time);
                    if let Ok(o) = std::env::var("REGULAR_OUT") {
                        stl(&m, &format!("{o}/{name}-{i}.stl"));
                    }
                }
            }
        }
    }
}

/// REGULAR_FILES: triangles on every face, before (`mesh_checked_rel`) and now (a tool, not a test)
#[test]
#[ignore = "a tool: compares the files named in REGULAR_FILES face by face"]
fn faces() {
    let Ok(list) = std::env::var("REGULAR_FILES") else { return };
    for f in list.split_whitespace() {
        for s in read_step(&std::fs::read(f).unwrap()).unwrap().solids {
            let old = s.body.mesh_checked_rel(0.01, MESH_REL).unwrap();
            let (new, _) = s.body.mesh_regular(&RegularAsk { chord: 0.01, edge: 0.0, grade: 2.0 }).unwrap();
            let v = s.body.volume_measured().map_or(f64::NAN, |v| v.value);
            for (what, m) in [("before", &old), ("now", &new)] {
                println!("{f} {what}: volume off {:.1e}, middles off {:.4}", shape_of(&m.points, &m.triangles, &|_| true).volume / v - 1.0, s.body.middles_off(m));
            }
            for (i, face) in s.body.faces.iter().enumerate() {
                let n = |m: &Mesh| m.face_of.iter().filter(|f| **f as usize == i).count();
                let kind = match &face.surface {
                    Surface::Torus { major, minor, .. } => format!("round: tube {minor:.2}, ring {major:.2}"),
                    Surface::Cylinder { radius, .. } => format!("cylinder {radius:.2}"),
                    x => format!("{x:?}").chars().take(7).collect(),
                };
                println!("face {i} {kind}: {} -> {}", n(&old), n(&new));
            }
        }
    }
}

/// the standard bolt and nut with their real thread
#[test]
fn fasteners() {
    let thread = ThreadForm::metric(8.0, 1.25);
    let ask = RegularAsk { chord: 0.01, edge: 0.0, grade: 2.0 };
    let screw = |chord| screw_mesh(&ScrewSpec { thread, length: 30.0, threaded: 30.0, tip_chamfer: 0.94, head: Head::Hex { across: 13.0, height: 5.3, chamfer_deg: 30.0 }, clearance: 0.1 }, chord).unwrap();
    let nut = |chord| nut_mesh(&NutSpec { thread, across: 13.0, height: 6.8, chamfer_deg: 30.0, clearance: 0.1 }, chord).unwrap();
    for (name, old, fine) in [("bolt", screw(0.01), screw(0.007)), ("nut", nut(0.01), nut(0.007))] {
        let start = std::time::Instant::now();
        let m = mesh_evened(&fine, &ask).unwrap();
        let (a, f, b) = (shape_of(&old.points, &old.triangles, &|_| true), shape_of(&fine.points, &fine.triangles, &|_| true), shape_of(&m.points, &m.triangles, &|_| true));
        println!("{name} before {a:?}\n{name} fine {f:?}\n{name} now {b:?}\n{:.2} s", start.elapsed().as_secs_f64());
        if let Ok(o) = std::env::var("REGULAR_OUT") {
            stl(&old, &format!("{o}/{name}-old.stl"));
            stl(&fine, &format!("{o}/{name}-fine.stl"));
            stl(&m, &format!("{o}/{name}-new.stl"));
        }
        assert!(b.closed && b.area_min > 0.0 && (b.volume / f.volume - 1.0).abs() < 1e-3, "{name} {b:?}");
        assert!(b.aspect_p99 < 4.0 && b.aspect_max < 10.0 && b.most_at_a_point <= 10, "{name} {b:?}");
    }
}

fn judged(name: &str, b: &Body, chord: f64) {
    let (m, made) = b.mesh_regular(&RegularAsk { chord, edge: 0.0, grade: 2.0 }).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    let s = shape_of(&m.points, &m.triangles, &|_| true);
    let v = b.volume();
    let off = b.middles_off(&m);
    println!("{name}: {s:?} volume {:.1e} middles {off:.4} chord {}", s.volume / v - 1.0, made.chord);
    assert!(s.closed && m.is_closed() && s.area_min > 0.0, "{name}: {s:?}");
    assert!(m.face_of.len() == m.triangles.len() && m.edges.len() == b.edges.len(), "{name}");
    assert!((s.volume / v - 1.0).abs() < 1.05e-3, "{name}: {} of {v}", s.volume);
    assert!(s.aspect_p99 < 4.0 && s.aspect_max < 10.0 && s.most_at_a_point <= 10, "{name}: {s:?}");
    assert!(off < 1.02 * chord, "{name}: {off}");
}

fn square(r: f64) -> Outline {
    Outline::Path(vec![[-r, -r], [r, -r], [r, r], [-r, r]])
}

#[test]
fn plain_bodies() {
    let block = prism(&square(10.0), &[], 8.0).unwrap();
    judged("block", &block, 0.01);
    let mut drilled = prism(&square(10.0), &[], 8.0).unwrap();
    drilled.bore([2.0, 1.0, 8.0], [0.0, 0.0, -1.0], &[[0.0, 1.5], [8.0, 1.5]]).unwrap();
    judged("drilled", &drilled, 0.01);
    let z = |v: &VertexId| block.vertices[v.0 as usize][2];
    let round: Vec<EdgeId> = (0..block.edges.len()).filter(|k| matches!(&block.edges[*k], Edge::Line { from, to } if z(from) != z(to))).map(|k| EdgeId(k as u32)).collect();
    let soft = fillet(&block, &round, 1.5, 0.001).unwrap().body;
    // (then the top all the way round: straight and curved strips)
    let top: Vec<EdgeId> = (0..soft.edges.len()).filter(|k| matches!(&soft.edges[*k], Edge::Line { from, to } if soft.vertices[from.0 as usize][2] == 8.0 && soft.vertices[to.0 as usize][2] == 8.0)).map(|k| EdgeId(k as u32)).collect();
    let soft = fillet(&soft, &top[..1], 0.5, 0.001).unwrap().body;
    judged("round corners and a round rim", &soft, 0.01);
    judged("round corners and a round rim, coarse", &soft, 0.1);
}

#[test]
fn turned_and_twisted_bodies() {
    // a cone with its tip, a cylinder, a hollow one
    judged("cone", &revolve(&[[0.0, 0.0], [6.0, 0.0], [0.0, 9.0]]).unwrap(), 0.01);
    judged("pin", &revolve(&[[0.0, 0.0], [5.0, 0.0], [5.0, 20.0], [0.0, 20.0]]).unwrap(), 0.01);
    judged("tube", &revolve(&[[4.0, 0.0], [5.0, 0.0], [5.0, 20.0], [4.0, 20.0]]).unwrap(), 0.01);
    judged("twisted", &twisted(&square(5.0), &[], 20.0, 60.0).unwrap(), 0.01);
}

#[test]
fn nonsense_is_refused_and_does_not_stop() {
    assert!(Body::empty().mesh_regular(&RegularAsk { chord: 0.01, edge: 0.0, grade: 2.0 }).is_err());
    let b = prism(&square(1.0), &[], 1.0).unwrap();
    for (chord, edge, grade) in [(f64::NAN, 0.0, 2.0), (0.01, f64::NAN, 2.0), (0.01, -1.0, 0.0), (5.0, 0.0, 2.0), (0.01, 0.0, f64::NAN), (0.0, 1e9, 9.0)] {
        let m = b.mesh_regular(&RegularAsk { chord, edge, grade });
        assert!(m.is_ok_and(|m| m.0.is_closed()), "{chord} {edge} {grade}");
    }
    let line = Mesh { points: vec![[0.0; 3]; 3], triangles: vec![[0, 1, 2]], ..Mesh::default() };
    assert!(mesh_evened(&line, &RegularAsk { chord: 0.01, edge: 0.0, grade: 2.0 }).is_err());
}
