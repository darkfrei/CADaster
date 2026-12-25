// the general boolean: cut, common and fuse of bodies with any faces. Every result goes through `proven`: `check`, closed
// meshes, the volume of the mesh, the identities of the three volumes, and the common volume of the two ORIGINAL bodies
// integrated along lines through their own meshes, which knows nothing of the boolean. BK68_DUMP=1 writes the bodies
// to /tmp/bk68. The ladder and the times are long: cargo test --profile work --test boolean_any -- --ignored --nocapture
mod common;
use cadaster_kernel::{combine, combine_any, cut_many, fillet, prism, read_step, revolve, revolve_outline, twisted, write_step, Body, Change, Combine, Edge, EdgeId, Mesh, Outline, Refusal, Side, Source, Surface, Vec3, GENERAL_TOLERANCE};
use common::{assert_closed, circle, mesh_volume, rect, Rng};
use std::collections::BTreeMap;
use std::f64::consts::PI;

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: Vec3) -> Vec3 {
    let l = dot(a, a).sqrt();
    a.map(|x| x / l)
}

/// a body made about the origin, its z axis laid along `z` and its origin put to `o`
fn placed(mut b: Body, o: Vec3, z: Vec3) -> Body {
    let z = unit(z);
    let x = unit(cross(if z[0].abs() < 0.7 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }, z));
    let y = cross(z, x);
    let turn = |p: Vec3| -> Vec3 { std::array::from_fn(|i| p[0] * x[i] + p[1] * y[i] + p[2] * z[i]) };
    let place = |p: Vec3| -> Vec3 { let q = turn(p); std::array::from_fn(|i| q[i] + o[i]) };
    b.vertices.iter_mut().for_each(|v| *v = place(*v));
    for e in &mut b.edges {
        match e {
            Edge::Circle { center, axis, .. } | Edge::Arc { center, axis, .. } => (*center, *axis) = (place(*center), turn(*axis)),
            Edge::Line { .. } => {}
            _ => panic!("not a tool"),
        }
    }
    for f in &mut b.faces {
        match &mut f.surface {
            Surface::Plane { origin, normal } => (*origin, *normal) = (place(*origin), turn(*normal)),
            Surface::Cylinder { origin, axis, .. } | Surface::Cone { origin, axis, .. } | Surface::Sphere { origin, axis, .. } | Surface::Torus { origin, axis, .. } => (*origin, *axis) = (place(*origin), turn(*axis)),
            _ => panic!("not a tool"),
        }
    }
    b
}

/// a cylinder of radius r from `o` along `z`, l long
fn rod(o: Vec3, z: Vec3, r: f64, l: f64) -> Body {
    placed(prism(&circle(0.0, 0.0, r), &[], l).unwrap(), o, z)
}
/// a box w x h about the line from `o` along `z`, l long
fn bar(o: Vec3, z: Vec3, w: f64, h: f64, l: f64) -> Body {
    placed(prism(&Outline::Path(vec![[-w / 2.0, -h / 2.0], [w / 2.0, -h / 2.0], [w / 2.0, h / 2.0], [-w / 2.0, h / 2.0]]), &[], l).unwrap(), o, z)
}
fn ball(o: Vec3, r: f64) -> Body {
    let half = Outline::Bent { start: [0.0, -r], sides: vec![Side::Arc { to: [0.0, r], center: [0.0, 0.0], ccw: true }, Side::Line([0.0, -r])] };
    placed(revolve_outline(&half).unwrap(), o, [0.1, 0.2, 1.0])
}
fn hexagon(r: f64) -> Outline {
    Outline::Path((0..6).map(|i| { let a = f64::from(i) * PI / 3.0; [r * a.cos(), r * a.sin()] }).collect())
}
fn vase() -> Body {
    twisted(&hexagon(30.0), &[], 120.0, 90.0).unwrap()
}

/// the volume that two meshes share, along n x n lines in each of three directions: the mean, and how far the three are apart
fn shared(a: &Mesh, b: &Mesh, n: usize) -> (f64, f64) {
    let reach = |m: &Mesh| -> (Vec3, Vec3) {
        let mut x = ([f64::MAX; 3], [f64::MIN; 3]);
        for t in m.triangles.iter().flatten() {
            let p = m.points[*t as usize];
            for k in 0..3 {
                x.0[k] = x.0[k].min(p[k]);
                x.1[k] = x.1[k].max(p[k]);
            }
        }
        x
    };
    let (x, y) = (reach(a), reach(b));
    let lo: Vec3 = std::array::from_fn(|k| x.0[k].max(y.0[k]));
    let hi: Vec3 = std::array::from_fn(|k| x.1[k].min(y.1[k]));
    if (0..3).any(|k| lo[k] >= hi[k]) {
        return (0.0, 0.0);
    }
    let mut v = Vec::new();
    for axis in 0..3 {
        let (x, y) = ((axis + 1) % 3, (axis + 2) % 3);
        let cell = [(hi[x] - lo[x]) / n as f64, (hi[y] - lo[y]) / n as f64];
        // a shift, that no line runs through a corner
        let place = |i: usize, k: usize| [lo[x], lo[y]][k] + (i as f64 + 0.5 + 0.000_731) * cell[k];
        let hits = |m: &Mesh| -> Vec<Vec<f64>> {
            let mut out = vec![Vec::new(); n * n];
            for t in &m.triangles {
                let p = t.map(|i| m.points[i as usize]);
                let q = p.map(|p| [p[x], p[y]]);
                let range = |k: usize| {
                    let (l, u) = (q.iter().map(|q| q[k]).fold(f64::MAX, f64::min), q.iter().map(|q| q[k]).fold(f64::MIN, f64::max));
                    let s = [lo[x], lo[y]][k];
                    ((l - s) / cell[k] - 1.0).clamp(0.0, n as f64) as usize..((u - s) / cell[k] + 1.0).ceil().clamp(0.0, n as f64) as usize
                };
                for i in range(0) {
                    for j in range(1) {
                        let c = [place(i, 0), place(j, 1)];
                        let side = |a: [f64; 2], b: [f64; 2]| {
                            let turn = a > b;
                            let (a, b) = if turn { (b, a) } else { (a, b) };
                            let s = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                            if turn { -s } else { s }
                        };
                        let (u, v, w) = (side(q[1], q[2]), side(q[2], q[0]), side(q[0], q[1]));
                        if (u > 0.0 && v > 0.0 && w > 0.0) || (u < 0.0 && v < 0.0 && w < 0.0) {
                            out[i * n + j].push((u * p[0][axis] + v * p[1][axis] + w * p[2][axis]) / (u + v + w));
                        }
                    }
                }
            }
            out.iter_mut().for_each(|l| l.sort_by(f64::total_cmp));
            out
        };
        let (ha, hb) = (hits(a), hits(b));
        let mut sum = 0.0;
        for (p, q) in ha.iter().zip(&hb) {
            for s in p.chunks_exact(2) {
                for t in q.chunks_exact(2) {
                    sum += (s[1].min(t[1]) - s[0].max(t[0])).max(0.0);
                }
            }
        }
        v.push(sum * cell[0] * cell[1]);
    }
    let m = v.iter().sum::<f64>() / 3.0;
    (m, v.iter().map(|x| (x - m).abs()).fold(0.0, f64::max))
}

fn dump(name: &str, b: &Body) {
    if std::env::var_os("BK68_DUMP").is_some() {
        std::fs::create_dir_all("/tmp/bk68").unwrap();
        std::fs::write(format!("/tmp/bk68/{name}.step"), write_step(std::slice::from_ref(b), name, 2e-6)).unwrap();
    }
}

fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}

/// a mesh of any body, twisted ones by the mesher of the twisted ones
fn mesh_of(b: &Body, chord: f64) -> Mesh {
    b.mesh_checked(chord).unwrap_or_else(|_| b.mesh(chord))
}

fn sound(name: &str, c: &Change) -> f64 {
    let b = &c.body;
    b.check().unwrap();
    assert_eq!((c.faces.len(), c.edges.len(), c.vertices.len()), (b.faces.len(), b.edges.len(), b.vertices.len()));
    for chord in [0.05, 0.01] {
        assert_closed(&b.mesh_checked(chord).unwrap());
    }
    let v = volume(b);
    let m = mesh_volume(&b.mesh_checked(0.002).unwrap());
    assert!((m - v).abs() < 1e-5 * v + 0.002 * b.area_measured().unwrap().value, "{name}: mesh {m} volume {v}");
    // (the geometric check: every edge on its faces, as a reader of the file does it)
    let back = read_step(write_step(std::slice::from_ref(b), "x", 5e-6).as_bytes()).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    let w = volume(&back.solids[0].body);
    assert!((w / v - 1.0).abs() < 1e-7, "{name}: read back {w} volume {v}");
    dump(name, b);
    v
}

/// all three operations with their proof
fn proven(name: &str, a: &Body, b: &Body) -> [Change; 3] {
    let run = |how: Combine, what: &str| combine_any(a, b, how).unwrap_or_else(|e| panic!("{name} {what}: {:?} {e}", e.refusal));
    let t = std::time::Instant::now();
    let cut = run(Combine::Cut, "cut");
    let took = t.elapsed();
    let common = run(Combine::Common, "common");
    let fuse = run(Combine::Fuse, "fuse");
    let v = [sound(&format!("{name}_cut"), &cut), sound(&format!("{name}_common"), &common), sound(&format!("{name}_fuse"), &fuse)];
    let (va, vb) = (volume(a), volume(b));
    let (e1, e2) = (v[0] + v[1] - va, v[2] - va - vb + v[1]);
    // (what a mesh lacks of a round body goes with its chord: two chords tell the limit)
    let ((l4, apart), (l1, _)) = (shared(&mesh_of(a, 0.004), &mesh_of(b, 0.004), 400), shared(&mesh_of(a, 0.001), &mesh_of(b, 0.001), 400));
    let lines = l1 + (l1 - l4) / 3.0;
    println!("{name}: A {va:.4} B {vb:.4} common {:.6}; cut+common-A {e1:.1e}, fuse-A-B+common {e2:.1e}; along lines {lines:.6} (+- {apart:.1e}), off by {:.1e}; {} faces, the cut took {took:.2?}", v[1], lines / v[1] - 1.0, cut.body.faces.len());
    assert!(e1.abs() < 1e-8 * va + 2e-5 && e2.abs() < 1e-8 * va + 2e-5, "{name}: {e1} {e2}");
    assert!((lines - v[1]).abs() < 1e-3 * v[1] + 2.0 * apart + 1e-3, "{name}: along lines {lines}, by the faces {}", v[1]);
    [cut, common, fuse]
}

fn kinds(b: &Body) -> BTreeMap<&'static str, usize> {
    let mut m = BTreeMap::new();
    for f in &b.faces {
        *m.entry(match f.surface {
            Surface::Plane { .. } => "plane",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Cone { .. } => "cone",
            Surface::Sphere { .. } => "sphere",
            Surface::Torus { .. } => "torus",
            Surface::Spline(_) => "spline",
            Surface::Screw { .. } => "screw",
        }).or_default() += 1;
    }
    m
}

/// a pin with a round rim: one torus face
fn rounded_pin() -> Body {
    let b = prism(&circle(0.0, 0.0, 15.0), &[], 20.0).unwrap();
    let top = b.edges.iter().position(|e| matches!(e, Edge::Circle { center, .. } if center[2] > 1.0)).unwrap();
    let b = fillet(&b, &[EdgeId(top as u32)], 4.0, GENERAL_TOLERANCE).unwrap().body;
    assert_eq!(kinds(&b)["torus"], 1);
    b
}

/// two crossing pins, the edge between them rounded: a spline face
fn rounded_cross() -> Body {
    let a = prism(&circle(0.0, 0.0, 12.0), &[], 50.0).unwrap();
    let b = combine(&a, &rod([0.0, 0.0, 25.0], [1.0, 0.0, 0.0], 7.0, 30.0), Combine::Fuse).unwrap();
    let e = (0..b.edges.len()).find(|&e| matches!(b.edges[e], Edge::Spline { .. })).expect("the edge of the crossing");
    let b = fillet(&b, &[EdgeId(e as u32)], 2.5, GENERAL_TOLERANCE).unwrap().body;
    assert!(kinds(&b)["spline"] >= 1);
    b
}

#[test]
fn through_a_torus_face() {
    let b = rounded_pin();
    // a hole that comes out in the round rim only, and one across rim and top
    proven("torus_rod", &b, &rod([13.4, 1.0, 10.0], [0.0, 0.0, 1.0], 1.0, 20.0));
    proven("torus_rod_wide", &b, &rod([11.0, 2.0, 12.0], [0.2, 0.1, 1.0], 2.5, 20.0));
    proven("torus_bar", &b, &bar([12.0, 0.0, 17.0], [1.0, 0.1, 0.3], 3.0, 2.0, 10.0));
}

#[test]
fn through_a_spline_fillet() {
    let b = rounded_cross();
    proven("cross_rod", &b, &rod([9.0, 1.0, 40.0], [0.35, 0.0, -1.0], 1.2, 9.0));
    proven("cross_ball", &b, &ball([14.0, 0.5, 33.0], 2.0));
}

#[test]
fn a_ball_cut() {
    let b = ball([1.0, 2.0, 3.0], 10.0);
    proven("ball_bar", &b, &bar([2.0, 2.0, 0.0], [0.3, 0.2, 1.0], 6.0, 4.0, 20.0));
    proven("ball_rod", &b, &rod([1.0, 4.0, -10.0], [0.1, 0.1, 1.0], 3.0, 30.0));
    proven("ball_rod_blind", &b, &rod([1.0, 4.0, 5.0], [0.1, 0.1, 1.0], 3.0, 30.0));
    proven("ball_ball", &b, &ball([8.0, 6.0, 5.0], 6.0));
}

#[test]
fn a_ring_cut() {
    let b = revolve_outline(&Outline::Circle { center: [20.0, 0.0], radius: 6.0 }).unwrap();
    proven("ring_bar", &b, &bar([20.0, 1.0, 2.0], [0.2, 0.1, 1.0], 7.0, 5.0, 10.0));
    proven("ring_bar_across", &b, &bar([19.0, 2.0, -9.0], [0.02, 0.05, 1.0], 20.0, 6.0, 20.0));
    proven("ring_rod", &b, &rod([0.0, 21.0, 1.0], [0.1, 0.0, 1.0], 2.0, 10.0));
}

#[test]
fn a_cone_with_a_slanted_rod() {
    let b = revolve(&[[0.0, 0.0], [20.0, 0.0], [10.0, 30.0], [0.0, 30.0]]).unwrap();
    let t = rod([25.0, 1.0, 12.0], [-1.0, 0.0, 0.35], 3.0, 15.0);
    let made = proven("cone_rod", &b, &t);
    match combine(&b, &t, Combine::Cut) {
        Ok(old) => assert!((volume(&old) - volume(&made[0].body)).abs() < 1e-6 * volume(&old)),
        Err(e) => println!("cone_rod: `combine` refuses it: {e:?}"),
    }
}

#[test]
fn a_twisted_prism() {
    let v = vase();
    // the walls are 26 mm from the axis in their middles. A dimple and a hole through both walls
    let a: f64 = 0.4;
    let out = [a.cos(), a.sin(), 0.0];
    let far = |r: f64, z: f64| [r * out[0], r * out[1], z];
    let made = proven("vase_dimple", &v, &rod(far(35.0, 50.0), out.map(|x| -x), 3.0, 12.0));
    assert_eq!(made[0].faces.iter().filter(|s| matches!(s, Source::Tool(_))).count(), 2);
    assert!((0..8).all(|i| made[0].faces[i] == Source::Old(i as u32)));
    proven("vase_through", &v, &rod(far(40.0, 60.0), out.map(|x| -x), 3.0, 80.0));
    proven("vase_ball", &v, &ball(far(29.0, 70.0), 4.0));
    // a groove across a ridge: the ridge of corner 0 stands at the angle 90 z / 120
    let r = 40f64.to_radians() * 90.0 / 120.0;
    proven("vase_groove", &v, &bar([28.0 * r.cos(), 28.0 * r.sin(), 30.0], [0.3, 0.4, 1.0], 6.0, 30.0, 4.0));
    proven("vase_top", &v, &bar([10.0, 5.0, 110.0], [0.1, 0.0, 1.0], 9.0, 60.0, 20.0));
}

#[test]
fn many_tools_at_once_are_the_same_as_one_after_the_other() {
    let v = vase();
    let tools = ornament(6);
    let many = cut_many(&v, &tools).unwrap();
    let mut one = v.clone();
    for t in &tools {
        one = combine_any(&one, t, Combine::Cut).unwrap().body;
    }
    let (x, y) = (sound("vase_many", &many), sound("vase_chain", &Change { faces: vec![Source::Old(0); one.faces.len()], edges: vec![Source::Old(0); one.edges.len()], vertices: vec![Source::Old(0); one.vertices.len()], body: one.clone() }));
    assert!((x - y).abs() < 1e-6, "{x} {y}");
    assert_eq!(kinds(&many.body), kinds(&one));
    // the walls and ends keep their places; every tool tells which face it made
    for (i, s) in many.faces.iter().enumerate() {
        match s {
            Source::Old(k) => assert_eq!(*k as usize, i),
            Source::Tool(k) => assert!(i >= 8 && (*k as usize) < tools.iter().map(|t| t.faces.len()).sum()),
            s => panic!("{s:?}"),
        }
    }
    // tools that meet each other go one after the other
    let near = [tools[0].clone(), rod([34.0, 1.0, 20.0], [-1.0, 0.0, 0.1], 2.0, 9.0), ball([27.0, 2.5, 21.0], 2.5)];
    let a = cut_many(&v, &near).unwrap();
    let mut b = v.clone();
    for t in &near {
        b = combine_any(&b, t, Combine::Cut).unwrap().body;
    }
    assert!((volume(&a.body) - volume(&b)).abs() < 1e-6);
}

/// small rods and balls in the walls of the vase, spread along its height and round it
fn ornament(n: usize) -> Vec<Body> {
    (0..n)
        .map(|i| {
            let (z, a) = (10.0 + 100.0 * (i as f64 + 0.5) / n as f64, 2.399_963 * i as f64 + 0.3);
            let d = [a.cos(), a.sin(), 0.0];
            rod([32.0 * d[0], 32.0 * d[1], z], d.map(|x| -x), 1.5, 9.0)
        })
        .collect()
}

#[test]
fn ornaments_right_on_a_ridge() {
    // a ridge stands at the angle 0 at the height 80: tools centred on it, with their own seams and starts in its plane
    let v = vase();
    proven("ridge_ball", &v, &ball([30.0, 0.0, 80.0], 3.0));
    proven("ridge_rod", &v, &rod([34.0, 0.0, 80.0], [-1.0, 0.0, 0.0], 2.0, 8.0));
    proven("ridge_bar", &v, &bar([34.0, 0.0, 80.0], [-1.0, 0.0, 0.0], 4.0, 3.0, 8.0));
    // a wall closed in itself, with a seam: across the seam and beside it
    let v = twisted(&circle(8.0, 0.0, 12.0), &[], 50.0, 200.0).unwrap();
    let a = (200.0f64 * 0.5).to_radians();
    let p = |r: f64, a: f64| [r * a.cos(), r * a.sin(), 25.0];
    proven("seam_ball", &v, &ball(p(20.0, a), 3.0));
    proven("seam_rod", &v, &rod(p(23.0, a), p(-1.0, a).map(|x| if x == 25.0 { 3.0 } else { x }), 2.0, 40.0));
}

#[test]
fn cuts_that_cross_earlier_cuts() {
    // every new tool goes through faces and edges that the ones before it made
    let mut b = vase();
    let mut d = Rng(68);
    let mut taken = 0;
    for i in 0..12 {
        let (z, a) = (45.0 + d.range(-5.0, 5.0), 0.4 + d.range(-0.15, 0.15));
        let dir = [a.cos() + d.range(-0.2, 0.2), a.sin() + d.range(-0.2, 0.2), d.range(-0.2, 0.2)];
        let o = [34.0 * a.cos(), 34.0 * a.sin(), z];
        let t = match i % 3 {
            0 => rod(o, dir.map(|x| -x), 2.0, 11.0),
            1 => bar(o, dir.map(|x| -x), 3.0, 4.0, 11.0),
            _ => ball([28.0 * a.cos(), 28.0 * a.sin(), z], 3.0),
        };
        match combine_any(&b, &t, Combine::Cut) {
            Ok(c) => {
                let (va, v) = (volume(&b), sound(&format!("crossing_{i}"), &c));
                let s = shared(&mesh_of(&b, 0.004), &mesh_of(&t, 0.004), 300).0;
                assert!((va - v - s).abs() < 0.01 * s + 0.05, "{i}: gone {} shared {s}", va - v);
                b = c.body;
                taken += 1;
            }
            Err(e) => println!("crossing {i}: refused {:?} {e}", e.refusal),
        }
    }
    println!("crossing cuts: {taken} of 12 taken, {:?}", kinds(&b));
    assert!(taken >= 10);
}

#[test]
fn a_vase_read_from_a_file() {
    // (BK68_ALL=1: the other shapes too, some minutes)
    let all: &[&str] = if std::env::var_os("BK68_ALL").is_some() { &["hexbelly", "hex", "star", "lobes", "starbelly", "tube", "rib"] } else { &["hexbelly"] };
    for name in all {
        let Ok(text) = std::fs::read(format!("/home/claude/work/vase/runs/{name}.step")) else {
            println!("{name}: no such file, skipped");
            continue;
        };
        let m = match read_step(&text) {
            Ok(m) => m,
            Err(e) => { println!("{name}: not read: {e:?}"); continue }
        };
        let b = &m.solids[0].body;
        // where the wall is, from its mesh
        let mesh = b.mesh_checked(0.02).unwrap();
        let mut d = Rng(5);
        for i in 0..3 {
            let (p, n) = place_on(&mesh, &mut d);
            if n[2].abs() > 0.7 {
                continue;
            }
            let o: Vec3 = std::array::from_fn(|k| p[k] + 3.0 * n[k]);
            proven(&format!("{name}_{i}"), b, &rod(o, n.map(|x| -x), 1.5, 5.0));
        }
    }
}

/// a point of a mesh, evenly over its area, with the normal there
fn place_on(m: &Mesh, d: &mut Rng) -> (Vec3, Vec3) {
    let tri = |t: &[u32; 3]| t.map(|i| m.points[i as usize]);
    let nn = |t: &[u32; 3]| { let [a, b, c] = tri(t); cross(sub(b, a), sub(c, a)) };
    let all: f64 = m.triangles.iter().map(|t| dot(nn(t), nn(t)).sqrt()).sum();
    let mut x = d.next() * all;
    for t in &m.triangles {
        let n = nn(t);
        let l = dot(n, n).sqrt();
        x -= l;
        if x <= 0.0 && l > 0.0 {
            let (mut u, mut v) = (d.next(), d.next());
            if u + v > 1.0 {
                (u, v) = (1.0 - u, 1.0 - v);
            }
            let [a, b, c] = tri(t);
            return (std::array::from_fn(|i| a[i] + u * (b[i] - a[i]) + v * (c[i] - a[i])), n.map(|x| x / l));
        }
    }
    panic!("no surface")
}

#[test]
fn what_is_refused() {
    let v = vase();
    // a tool that only touches: a ball against the flat top, a rod beside the pin
    let e = combine_any(&v, &ball([3.0, 4.0, 125.0], 5.0), Combine::Cut).unwrap_err();
    assert_eq!(e.refusal, Refusal::Touching, "{e}");
    // a hole down the middle that parts nothing, and a slab that parts the vase
    let e = combine_any(&v, &bar([0.0, 0.0, 60.0], [1e-9, 0.0, 1.0], 100.0, 100.0, 5.0), Combine::Cut).unwrap_err();
    assert_eq!(e.refusal, Refusal::Pieces, "{e}");
    // nothing in common
    let e = combine_any(&v, &ball([80.0, 0.0, 20.0], 5.0), Combine::Common).unwrap_err();
    assert_eq!(e.refusal, Refusal::Empty, "{e}");
    // a tool wholly inside leaves a hollow
    let c = combine_any(&v, &ball([3.0, 4.0, 60.0], 5.0), Combine::Cut).unwrap();
    assert!((volume(&v) - volume(&c.body) - 4.0 / 3.0 * PI * 125.0).abs() < 1e-3);
    // a tool clear of the body changes nothing
    let c = combine_any(&v, &ball([80.0, 0.0, 20.0], 5.0), Combine::Cut).unwrap();
    assert_eq!(c.body.faces.len(), v.faces.len());
}

// ---------------------------------------------------------------------------------------
// long ones

fn ladder_bodies() -> Vec<(String, Body)> {
    let mut v: Vec<(String, Body)> = vec![
        ("box".into(), prism(&rect(40.0, 30.0), &[], 20.0).unwrap()),
        ("plate with a hole".into(), prism(&rect(60.0, 40.0), &[circle(30.0, 20.0, 8.0)], 10.0).unwrap()),
        ("pin".into(), prism(&circle(0.0, 0.0, 10.0), &[], 30.0).unwrap()),
        ("frustum".into(), revolve(&[[0.0, 0.0], [20.0, 0.0], [10.0, 30.0], [0.0, 30.0]]).unwrap()),
        ("rounded pin".into(), rounded_pin()),
        ("rounded cross".into(), rounded_cross()),
        ("ball".into(), ball([0.0; 3], 15.0)),
        ("ring".into(), revolve_outline(&Outline::Circle { center: [20.0, 0.0], radius: 6.0 }).unwrap()),
        ("twisted hexagon".into(), vase()),
        ("twisted bent outline".into(), twisted(&Outline::Bent { start: [-20.0, -10.0], sides: vec![Side::Line([20.0, -10.0]), Side::Arc { to: [20.0, 10.0], center: [20.0, 0.0], ccw: true }, Side::Line([-20.0, 10.0]), Side::Arc { to: [-20.0, -10.0], center: [-20.0, 0.0], ccw: true }] }, &[], 60.0, 120.0).unwrap()),
        ("twisted circle off the axis".into(), twisted(&circle(8.0, 0.0, 12.0), &[], 50.0, 200.0).unwrap()),
        ("twisted tube".into(), twisted(&hexagon(30.0), &[hexagon(26.0)], 80.0, 60.0).unwrap()),
    ];
    let dir = std::env::var("BK68_STEPS").unwrap_or("/mnt/user-data/uploads/CADaster/import-step".into());
    let mut files: Vec<(u64, std::path::PathBuf)> = std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("step") || e.eq_ignore_ascii_case("stp"))).map(|p| (std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0), p)).collect()).unwrap_or_default();
    files.sort();
    for (_, p) in files.into_iter().take(40) {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        match read_step(&std::fs::read(&p).unwrap()) {
            Ok(m) => v.extend(m.solids.into_iter().take(1).map(|s| (name.clone(), s.body))),
            Err(e) => println!("LADDER {name} is not read: {:.80}", format!("{e:?}")),
        }
    }
    v
}

/// what is wrong with the result b of an operation on a and t, if anything
fn fault_of(how: Combine, a: &Body, t: &Body, b: &Body) -> Option<String> {
    if b.check().is_err() {
        return Some("check".into());
    }
    let Ok(m) = b.mesh_checked(0.02) else { return Some("no mesh".into()) };
    if !m.is_closed() {
        return Some("open mesh".into());
    }
    let (Ok(va), Ok(v), Ok(vt)) = (a.volume_measured(), b.volume_measured(), t.volume_measured()) else { return Some("no measure".into()) };
    let of = |b: &Body, chord: f64| b.mesh_checked(chord).unwrap_or_else(|_| b.mesh(chord));
    let (s, apart) = shared(&of(a, 0.004), &of(t, 0.002), 150);
    let got = match how {
        Combine::Cut => va.value - v.value,
        Combine::Common => v.value,
        Combine::Fuse => va.value + vt.value - v.value,
    };
    // (the meshes lack up to their chords over the area where the two bodies meet)
    let area = t.area_measured().unwrap().value.min(a.area_measured().map_or(f64::MAX, |x| x.value));
    let slack = 0.01 * s + 3.0 * apart + 0.004 * area + va.error + v.error + 1e-8 * (va.value + vt.value);
    ((got - s).abs() > slack || got > va.value.min(vt.value) * (1.0 + 1e-6) + slack).then(|| format!("they share {got:.5} by the result, {s:.5} along lines (allowed {slack:.5})"))
}

/// what is wrong with the result b of cutting t out of a, if anything
fn fault(a: &Body, t: &Body, b: &Body) -> Option<String> {
    fault_of(Combine::Cut, a, t, b)
}

#[test]
fn the_proof_sees_a_wrong_result() {
    let (a, t) = (vase(), rod([35.0, 0.0, 20.0], [-1.0, 0.0, 0.0], 3.0, 12.0));
    let right = combine_any(&a, &t, Combine::Cut).unwrap().body;
    assert_eq!(fault(&a, &t, &right), None);
    assert!(fault(&a, &t, &a).is_some());
    // a hole 2 percent too wide, one that is 0.1 mm too deep
    for w in [rod([35.0, 0.0, 20.0], [-1.0, 0.0, 0.0], 3.06, 12.0), rod([34.9, 0.0, 20.0], [-1.0, 0.0, 0.0], 3.0, 12.0)] {
        let b = combine_any(&a, &w, Combine::Cut).unwrap().body;
        assert!(fault(&a, &t, &b).is_some());
    }
}

/// the cut that looks only round itself (`cut_all`, `Proof::Near`) on the bodies and tools of `mixed`: it gives out nothing that the whole
/// proof or the lines of `fault` refuse
#[test]
#[ignore = "long: tools of all kinds in 52 bodies"]
fn near_on_mixed() {
    use cadaster_kernel::{cut_all, proved_whole, Proof};
    let mut all: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = 0;
    let (mut near, mut whole) = (0.0, 0.0);
    for (i, (name, a)) in ladder_bodies().into_iter().enumerate() {
        let mesh = mesh_of(&a, 0.05);
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        mesh.points.iter().for_each(|p| (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]))));
        let size = sub(hi, lo).map(|x| x * x).iter().sum::<f64>().sqrt();
        let mut d = Rng(9100 + i as u64);
        for k in 0..5 {
            let (p, n) = place_on(&mesh, &mut d);
            let r = size * d.range(0.03, 0.12);
            let z: Vec3 = std::array::from_fn(|i| -n[i] + d.range(-0.6, 0.6));
            let o: Vec3 = std::array::from_fn(|i| p[i] - unit(z)[i] * r * 1.3);
            let t = match k {
                0 => rod(o, z, r, 6.0 * r),
                1 => bar(o, z, 2.0 * r, 1.3 * r, 6.0 * r),
                2 => ball(p, r),
                3 => placed(revolve_outline(&Outline::Circle { center: [2.0 * r, 0.0], radius: 0.7 * r }).unwrap(), p, z),
                _ => placed(revolve(&[[0.0, 0.0], [r, 0.0], [0.3 * r, 4.0 * r], [0.0, 4.0 * r]]).unwrap(), o, z),
            };
            let t0 = std::time::Instant::now();
            let new = cut_all(&a, std::slice::from_ref(&t), Proof::Near).map(|c| c.change.body);
            let t1 = std::time::Instant::now();
            let old = combine_any(&a, &t, Combine::Cut).map(|c| c.body);
            near += (t1 - t0).as_secs_f64();
            whole += t1.elapsed().as_secs_f64();
            if let Ok(b) = &new {
                let f = proved_whole(b).err().map(|e| e.text).or_else(|| fault(&a, &t, b));
                if let Some(f) = f {
                    bad += 1;
                    println!("NEAR WRONG {name} {k}: {f}");
                }
                if let Ok(o) = &old {
                    let (x, y) = (volume(b), volume(o));
                    if (x - y).abs() > 1e-7 * y + 1e-4 {
                        bad += 1;
                        println!("NEAR DIFFERS {name} {k}: {x} {y}");
                    }
                }
            }
            if let (Err(e), Ok(_)) = (&new, &old) {
                println!("NEAR ONLY REFUSED {name} {k}: {:?} {e}", e.refusal);
            }
            *all.entry(format!("new {} old {}", new.is_ok(), old.is_ok())).or_default() += 1;
        }
    }
    println!("NEAR TOTAL {all:?}, {near:.1} s against {whole:.1} s");
    assert_eq!(bad, 0);
}

#[test]
#[ignore = "long: larger tools of all kinds in 52 bodies, all operations"]
fn mixed() {
    let mut all: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = 0;
    // BK68_ONLY=<part of a name>, BK68_TRY=<number of the tool>, BK68_OLD=1: asks `combine` first
    let one: Option<usize> = std::env::var("BK68_TRY").ok().and_then(|x| x.parse().ok());
    let old = std::env::var_os("BK68_OLD").is_some();
    let only = std::env::var("BK68_ONLY").unwrap_or_default();
    for (i, (name, a)) in ladder_bodies().into_iter().enumerate().filter(|x| x.1 .0.contains(&only)) {
        let mesh = mesh_of(&a, 0.05);
        let size = {
            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
            mesh.points.iter().for_each(|p| (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]))));
            sub(hi, lo).map(|x| x * x).iter().sum::<f64>().sqrt()
        };
        let mut d = Rng(9100 + i as u64);
        let mut here: BTreeMap<String, usize> = BTreeMap::new();
        for k in 0..5 {
            let (p, n) = place_on(&mesh, &mut d);
            let r = size * d.range(0.03, 0.12);
            let z: Vec3 = std::array::from_fn(|i| -n[i] + d.range(-0.6, 0.6));
            let o: Vec3 = std::array::from_fn(|i| p[i] - unit(z)[i] * r * 1.3);
            let t = match k {
                0 => rod(o, z, r, 6.0 * r),
                1 => bar(o, z, 2.0 * r, 1.3 * r, 6.0 * r),
                2 => ball(p, r),
                3 => placed(revolve_outline(&Outline::Circle { center: [2.0 * r, 0.0], radius: 0.7 * r }).unwrap(), p, z),
                _ => placed(revolve(&[[0.0, 0.0], [r, 0.0], [0.3 * r, 4.0 * r], [0.0, 4.0 * r]]).unwrap(), o, z),
            };
            if one.is_some_and(|x| x != k) {
                continue;
            }
            dump(&format!("mixed_{i}_{k}_tool"), &t);
            if old {
                let t0 = std::time::Instant::now();
                println!("MIXED old combine {name} {k}: {:?} {:.2?}", combine(&a, &t, Combine::Cut).map(|b| b.faces.len()), t0.elapsed());
            }
            for (word, how) in [("cut", Combine::Cut), ("common", Combine::Common), ("fuse", Combine::Fuse)] {
                let t0 = std::time::Instant::now();
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| combine_any(&a, &t, how)));
                if t0.elapsed().as_secs_f64() > 20.0 {
                    println!("MIXED SLOW {name} {k} {word}: {:.1?}", t0.elapsed());
                }
                let w = match got {
                    Err(_) => {
                        bad += 1;
                        println!("MIXED PANIC {name} {k} {word}");
                        "PANIC".into()
                    }
                    Ok(Ok(c)) => match fault_of(how, &a, &t, &c.body) {
                        None => "taken".to_string(),
                        Some(f) => {
                            bad += 1;
                            println!("MIXED WRONG {name} {k} {word}: {f}");
                            "WRONG".into()
                        }
                    },
                    Ok(Err(e)) => {
                        println!("WHY {name} {k} {word}: {:?} {}", e.refusal, e.text);
                        format!("{:?}", e.refusal)
                    }
                };
                *here.entry(w.clone()).or_default() += 1;
                *all.entry(w).or_default() += 1;
            }
        }
        println!("MIXED {i} {name}: {here:?}");
    }
    println!("MIXED TOTAL {all:?}");
    assert_eq!(bad, 0);
}

#[test]
#[ignore = "long: 20 dimples in each of 52 bodies"]
fn ladder() {
    let part = std::env::var("BK68_PART").ok().and_then(|p| p.split_once('/').map(|(a, b)| (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()))).unwrap_or((0, 1));
    let mut all: [BTreeMap<String, usize>; 2] = Default::default();
    let mut wrong: Vec<String> = Vec::new();
    let mut slowest: Vec<(f64, String)> = Vec::new();
    // BK68_ONLY=<part of a name>, BK68_TRY=<number>: these alone, BK68_NEW=1: without the old one
    let only = std::env::var("BK68_ONLY").unwrap_or_default();
    let one: Option<usize> = std::env::var("BK68_TRY").ok().and_then(|x| x.parse().ok());
    let new_only = std::env::var_os("BK68_NEW").is_some();
    for (i, (name, a)) in ladder_bodies().into_iter().enumerate().filter(|(i, x)| i % part.1 == part.0 && x.0.contains(&only)) {
        let Ok(mesh) = a.mesh_checked(0.05).or_else(|_| Ok::<_, ()>(a.mesh(0.05))) else { continue };
        let size = {
            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
            mesh.points.iter().for_each(|p| (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]))));
            sub(hi, lo).map(|x| x * x).iter().sum::<f64>().sqrt()
        };
        let r = (0.02 * size).clamp(0.3, 1.5);
        let mut d = Rng(6800 + i as u64);
        let mut here: [BTreeMap<String, usize>; 2] = Default::default();
        for k in 0..20 {
            let (p, n) = place_on(&mesh, &mut d);
            let o: Vec3 = std::array::from_fn(|i| p[i] + 1.5 * r * n[i]);
            let into = n.map(|x| -x);
            if one.is_some_and(|x| x != k) {
                continue;
            }
            for (what, t) in [("rod", rod(o, into, r, 3.5 * r)), ("bar", bar(o, into, 2.0 * r, 1.4 * r, 3.5 * r))] {
                for which in usize::from(new_only)..2 {
                    let t0 = std::time::Instant::now();
                    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| if which == 0 { combine(&a, &t, Combine::Cut).map_err(|e| (e, String::new())) } else { combine_any(&a, &t, Combine::Cut).map(|c| c.body).map_err(|e| (e.refusal, e.text)) }));
                    let took = t0.elapsed().as_secs_f64();
                    let word = match got {
                        Err(_) => {
                            wrong.push(format!("PANIC {which} {name} {what} {k}"));
                            "PANIC".to_string()
                        }
                        Ok(Ok(b)) => match fault(&a, &t, &b) {
                            None => "taken".into(),
                            Some(f) => {
                                wrong.push(format!("WRONG {} {name} {what} {k}: {f}", ["old", "new"][which]));
                                "WRONG".into()
                            }
                        },
                        Ok(Err((e, text))) => {
                            if which == 1 && std::env::var_os("BK68_WHY").is_some() {
                                println!("WHY {name} {what} {k}: {e:?} {text}");
                            }
                            format!("{e:?}")
                        }
                    };
                    if which == 1 {
                        slowest.push((took, format!("{name} {what} {k} {word}")));
                    }
                    *here[which].entry(word.clone()).or_default() += 1;
                    *all[which].entry(word).or_default() += 1;
                }
            }
        }
        println!("LADDER {i} {name} ({} faces, {:.0} mm): old {:?} new {:?}", a.faces.len(), size, here[0], here[1]);
    }
    slowest.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("LADDER TOTAL old {:?}\nLADDER TOTAL new {:?}", all[0], all[1]);
    println!("LADDER slowest {:.2?}, mean {:.3} s", &slowest[..slowest.len().min(4)], slowest.iter().map(|x| x.0).sum::<f64>() / slowest.len().max(1) as f64);
    wrong.iter().for_each(|w| println!("LADDER {w}"));
    assert!(wrong.is_empty());
}

#[test]
#[ignore = "times"]
fn speed() {
    let v = vase();
    for n in [1, 10, 50] {
        let tools = ornament(n);
        let t = std::time::Instant::now();
        let c = cut_many(&v, &tools).unwrap();
        println!("SPEED {n} dimples at once: {:.2?}, {} faces", t.elapsed(), c.body.faces.len());
        dump(&format!("vase_{n}_dimples"), &c.body);
        let mut b = v.clone();
        let mut each = Vec::new();
        for t in &tools {
            let t0 = std::time::Instant::now();
            b = combine_any(&b, t, Combine::Cut).unwrap().body;
            each.push(t0.elapsed().as_secs_f64());
        }
        println!("SPEED {n} dimples one by one: {:.2} s, first {:.3}, last {:.3}", each.iter().sum::<f64>(), each[0], each[n - 1]);
        assert!((volume(&b) - volume(&c.body)).abs() < 1e-5);
    }
}
