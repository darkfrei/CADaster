// the general fillet (src/fillet_general.rs) on whole bodies. FG58_DUMP=1 writes them to /tmp/fg58/*.step
mod common;
use cadaster_kernel::{combine, fillet_edges_general_fit, prism, read_step, write_step, Body, Combine, Edge, EdgeId, Face, FilletFit, Filleted, Outline, Refusal, Side, Surface, Vec3, VertexId, GENERAL_TOLERANCE};
use common::{assert_closed, circle, mesh_volume, rect, rel};
use std::f64::consts::{PI, TAU};

const Z: Vec3 = [0.0, 0.0, 1.0];

fn dump(b: &Body, name: &str) {
    if std::env::var_os("FG58_DUMP").is_some() {
        std::fs::create_dir_all("/tmp/fg58").unwrap();
        std::fs::write(format!("/tmp/fg58/{name}.step"), write_step(std::slice::from_ref(b), name, 2e-6)).unwrap();
    }
}

/// a fillet of one edge, looked at from all sides: `check`, meshes, STEP and back, the volume by the mesh
fn good(b: &Body, e: EdgeId, r: f64, name: &str) -> (Filleted, FilletFit) {
    let t0 = std::time::Instant::now();
    let (f, fits) = fillet_edges_general_fit(b, &[e], r, GENERAL_TOLERANCE).unwrap_or_else(|x| panic!("{name}: {x}"));
    let fit = fits[0];
    let took = t0.elapsed();
    let v = f.body.volume_measured().unwrap();
    println!("{name}: r {r}, {} pieces, error {:.1e} mm, kink {:.1e} deg, grown {:.6}, volume off {:.1e} (closing {:.0e}), {took:?}", fit.pieces, fit.error, fit.kink, fit.grown, fit.volume_gap, v.closing);
    dump(&f.body, name);
    f.body.check().unwrap();
    // a second, independent look at the change: the difference of two meshes against the integral
    let m = f.body.mesh_checked(0.002).unwrap();
    assert_closed(&m);
    assert!(rel(mesh_volume(&m), v.value) < 1e-3, "{name}: mesh {} {}", mesh_volume(&m), v.value);
    let text = write_step(std::slice::from_ref(&f.body), name, 2e-6);
    let back = read_step(text.as_bytes()).unwrap_or_else(|x| panic!("{name}: {x:?}"));
    assert!(rel(back.solids[0].body.volume_measured().unwrap().value, v.value) < 1e-8, "{name}: read again");
    (f, fit)
}

fn edge(b: &Body, what: &str, f: impl Fn(&Edge) -> bool) -> EdgeId {
    EdgeId(b.edges.iter().position(f).unwrap_or_else(|| panic!("no {what}")) as u32)
}

fn unit(v: Vec3) -> Vec3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|x| x / l)
}

/// a plate 60 x 60 x 10 tilted by `a` about the x axis, its top through the origin
fn tilted_plate(a: f64) -> Body {
    let (s, c) = a.sin_cos();
    let b = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    // top face at z = 10 to z = 0, middle to the origin, then turned
    b.placed([-30.0, -30.0 * c + 10.0 * s, -30.0 * s - 10.0 * c], [1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]).unwrap()
}

fn pin(r: f64, z0: f64, z1: f64) -> Body {
    prism(&circle(0.0, 0.0, r), &[], z1 - z0).unwrap().placed([0.0, 0.0, z0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], Z).unwrap()
}

/// a body of closed edges without seams, written down by hand: vertices are the edges' own
struct Hand {
    b: Body,
}

impl Hand {
    fn new() -> Hand {
        Hand { b: Body::empty() }
    }
    fn vertex(&mut self, p: Vec3) -> VertexId {
        self.b.vertices.push(p);
        VertexId(self.b.vertices.len() as u32 - 1)
    }
    fn edge(&mut self, e: Edge) -> EdgeId {
        self.b.edges.push(e);
        EdgeId(self.b.edges.len() as u32 - 1)
    }
    /// a circle about z
    fn ring(&mut self, z: f64, r: f64) -> EdgeId {
        let vertex = self.vertex([r, 0.0, z]);
        self.edge(Edge::Circle { center: [0.0, 0.0, z], axis: Z, radius: r, vertex })
    }
    fn face(&mut self, surface: Surface, outward: bool, outer: (EdgeId, bool), inner: Option<(EdgeId, bool)>) {
        self.b.faces.push(Face { surface, outward, outer: vec![outer], inner: inner.map(|x| vec![x]).into_iter().collect() });
    }
}

/// the ellipse of the cylinder x^2 + y^2 = r^2 with the plane z = k y, counter-clockwise about z
fn slant_ellipse(h: &mut Hand, r: f64, k: f64) -> EdgeId {
    let l = (1.0 + k * k).sqrt();
    let vertex = h.vertex([0.0, r, k * r]);
    // major x minor points up
    h.edge(Edge::Ellipse { center: [0.0; 3], major: [0.0, r, k * r].map(|x| x * l / l), minor: [-r, 0.0, 0.0], vertex })
}

#[test]
fn boss_on_a_slanted_plate() {
    let b = combine(&tilted_plate(PI / 6.0), &pin(10.0, 0.0, 30.0), Combine::Fuse);
    let b = b.unwrap();
    let e = edge(&b, "curve", |e| !matches!(e, Edge::Line { .. } | Edge::Circle { .. }));
    println!("{:?}", b.edges[e.0 as usize]);
    for r in [2.0, 5.0] {
        good(&b, e, r, &format!("boss_on_slant_r{r}"));
    }
}

#[test]
fn slanted_end_of_a_pin() {
    // the outer edge: a cylinder cut off by the plane z = k y, flat at z = -30
    for (k, r) in [(0.3, 1.0), (0.577, 2.0), (1.0, 2.0)] {
        let mut h = Hand::new();
        let low = h.ring(-30.0, 10.0);
        let top = slant_ellipse(&mut h, 10.0, k);
        h.face(Surface::Plane { origin: [0.0; 3], normal: unit([0.0, -k, 1.0]) }, true, (top, false), None);
        h.face(Surface::Cylinder { origin: [0.0; 3], axis: Z, radius: 10.0 }, true, (top, true), Some((low, false)));
        h.face(Surface::Plane { origin: [0.0, 0.0, -30.0], normal: [0.0, 0.0, -1.0] }, true, (low, true), None);
        h.b.check().unwrap();
        assert!(rel(h.b.volume_measured().unwrap().value, PI * 100.0 * 30.0) < 1e-12);
        good(&h.b, top, r, &format!("pin_slant_{k}_r{r}"));
    }
}

#[test]
fn a_pin_through_a_pin_and_on_a_ball() {
    let big = pin(20.0, -40.0, 40.0);
    let side = pin(8.0, 0.0, 45.0).placed([0.0; 3], [0.0, 1.0, 0.0], Z, [1.0, 0.0, 0.0]).unwrap();
    match combine(&big, &side, Combine::Fuse) {
        Err(x) => println!("pin through pin: {x}"),
        Ok(b) => {
            let e = edge(&b, "saddle", |e| matches!(e, Edge::Spline { .. }));
            for r in [1.0, 3.0] {
                good(&b, e, r, &format!("saddle_r{r}"));
            }
        }
    }
    match combine(&big, &side, Combine::Cut) {
        Err(x) => println!("bore into pin: {x}"),
        Ok(b) => {
            for (i, _) in b.edges.iter().enumerate().filter(|(_, e)| matches!(e, Edge::Spline { .. })) {
                good(&b, EdgeId(i as u32), 1.5, &format!("bore_{i}"));
            }
        }
    }
}

/// a disc of radius R in plan cut off at x = c (the larger part, x < c), h high
fn cut_disc(r: f64, c: f64, h: f64) -> Body {
    let y = (r * r - c * c).sqrt();
    prism(&Outline::Bent { start: [c, y], sides: vec![Side::Arc { to: [c, -y], center: [0.0, 0.0], ccw: true }, Side::Line([c, y])] }, &[], h).unwrap()
}

#[test]
fn a_shaft_with_a_flat() {
    let (big, c, h) = (10.0, 6.0, 30.0);
    let b = cut_disc(big, c, h);
    // the upright edges between the flat and the round: the path is a line, the fillet a cylinder
    let y = 8.0;
    let up = edge(&b, "upright edge", |e| matches!(e, Edge::Line { from, to } if (b.vertices[from.0 as usize][2] - b.vertices[to.0 as usize][2]).abs() > 1.0));
    let r = 1.0;
    let (f, fit) = good(&b, up, r, "flat_upright");
    assert!(matches!(f.body.faces[f.faces[0].0 as usize].surface, Surface::Cylinder { radius, .. } if radius == r));
    // plan: centre of the ball at x = c - r on the circle of radius R - r. The corner less the sector of the ball
    let cy = ((big - r) * (big - r) - (c - r) * (c - r)).sqrt();
    // from the centre: triangle to the touch point on the flat, triangle fan to the arc of the disc
    let phi = cy.atan2(c - r);
    let foot = [big * phi.cos(), big * phi.sin()];
    // area between flat, disc and the two touch radii: corner polygon (centre, foot on the flat, corner, foot on
    // the disc) and the segment of the disc between corner and foot
    let poly = [[c - r, cy], [c, cy], [c, y], foot];
    let area = (0..4).map(|i| poly[i][0] * poly[(i + 1) % 4][1] - poly[(i + 1) % 4][0] * poly[i][1]).sum::<f64>() / 2.0;
    let seg = phi - y.atan2(c);
    let area = area + big * big / 2.0 * (seg - seg.sin()) - r * r * phi / 2.0;
    println!("closed form {}", area * h);
    assert!(rel(-fit.grown, area * h) < 1e-9 && fit.volume_gap.abs() < 1e-9);
    // the same shaft standing on a plate: the edge comes down on a floor, which gains what the fillet frees
    let plate = prism(&rect(60.0, 60.0), &[], 5.0).unwrap().placed([-30.0, -30.0, -5.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], Z).unwrap();
    let on = combine(&plate, &b, Combine::Fuse).unwrap();
    let up = edge(&on, "upright edge", |e| matches!(e, Edge::Line { from, to } if (on.vertices[from.0 as usize][2] - on.vertices[to.0 as usize][2]).abs() > 10.0));
    let (_, fit) = good(&on, up, r, "flat_upright_on_a_floor");
    assert!(rel(-fit.grown, area * h) < 1e-9 && fit.volume_gap.abs() < 1e-8);
    // the rim of the top: an arc that ends in the flat at a slant: the general face with slanted ends
    let rim = edge(&b, "top arc", |e| matches!(e, Edge::Arc { center, .. } if center[2] > 1.0));
    for r in [1.0, 2.0] {
        let (_, fit) = good(&b, rim, r, &format!("flat_rim_r{r}"));
        // rings of the room: height over the ball times the arc left of the flat
        let n = 200_000;
        let want: f64 = (0..n).map(|i| {
            let t = PI / 2.0 * (f64::from(i) + 0.5) / f64::from(n);
            let rho = big - r + r * t.sin();
            let arc = if rho > c { TAU - 2.0 * (c / rho).acos() } else { TAU };
            (r - r * t.cos()) * rho * arc * r * t.cos()
        }).sum::<f64>() * PI / 2.0 / f64::from(n);
        println!("closed form {want:.9}, off {:.1e}", -fit.grown / want - 1.0);
        assert!(rel(-fit.grown, want) < 1e-7);
    }
}

#[test]
fn a_box_edge_agrees_with_the_older_fillet() {
    let b = prism(&rect(40.0, 30.0), &[], 20.0).unwrap();
    for k in [0u32, 5, 9] {
        let (f, _) = good(&b, EdgeId(k), 3.0, &format!("box_{k}"));
        let g = cadaster_kernel::fillet_edges(&b, &[EdgeId(k)], 3.0).unwrap();
        assert!(rel(f.body.volume(), g.body.volume()) < 1e-12);
    }
    // slanted ends: a wedge cut
    let b = prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [30.0, 20.0], [5.0, 20.0]]), &[], 15.0).unwrap();
    for k in 0..b.edges.len() as u32 {
        let (f, _) = good(&b, EdgeId(k), 2.0, &format!("wedge_{k}"));
        let g = cadaster_kernel::fillet_edges(&b, &[EdgeId(k)], 2.0).unwrap();
        assert!(rel(f.body.volume(), g.body.volume()) < 1e-12);
    }
}

#[test]
fn several_edges_at_once_and_what_is_refused() {
    let no = |b: &Body, e: &[EdgeId], r: f64| fillet_edges_general_fit(b, e, r, GENERAL_TOLERANCE).err();
    // a pin cut off at a slant: both rims in one call, the old faces and edges keep their numbers
    let mut h = Hand::new();
    let low = h.ring(-30.0, 10.0);
    let top = slant_ellipse(&mut h, 10.0, 0.5);
    h.face(Surface::Plane { origin: [0.0; 3], normal: unit([0.0, -0.5, 1.0]) }, true, (top, false), None);
    h.face(Surface::Cylinder { origin: [0.0; 3], axis: Z, radius: 10.0 }, true, (top, true), Some((low, false)));
    h.face(Surface::Plane { origin: [0.0, 0.0, -30.0], normal: [0.0, 0.0, -1.0] }, true, (low, true), None);
    let old = h.b.clone();
    let (f, fits) = fillet_edges_general_fit(&h.b, &[low, top], 1.5, GENERAL_TOLERANCE).unwrap();
    assert!(h.b == old && f.faces.len() == 2 && f.body.faces.len() == 5);
    for (a, b) in old.faces.iter().zip(&f.body.faces) {
        assert!(a.surface == b.surface && a.outer.len() == b.outer.len());
    }
    let one: f64 = [low, top].iter().map(|e| fillet_edges_general_fit(&h.b, &[*e], 1.5, GENERAL_TOLERANCE).unwrap().1[0].grown).sum();
    let change = f.body.volume_measured().unwrap().value - old.volume_measured().unwrap().value;
    println!("both rims {change:.9}, one by one {one:.9}");
    assert!((fits[0].grown + fits[1].grown - one).abs() < 1e-9 && (change - one).abs() < 2e-5);
    assert_eq!(no(&h.b, &[low, low], 1.0), Some(Refusal::EdgeRepeated));
    // a slot: its round ends run on into the straight sides without a corner
    let slot = Outline::Bent { start: [0.0, -5.0], sides: vec![Side::Line([20.0, -5.0]), Side::Arc { to: [20.0, 5.0], center: [20.0, 0.0], ccw: true }, Side::Line([0.0, 5.0]), Side::Arc { to: [0.0, -5.0], center: [0.0, 0.0], ccw: true }] };
    let b = prism(&slot, &[], 10.0).unwrap();
    for (i, e) in b.edges.iter().enumerate() {
        let i = EdgeId(i as u32);
        let (x, y) = b.edge_ends(i, false);
        let upright = (b.vertices[x.0 as usize][2] - b.vertices[y.0 as usize][2]).abs() > 1.0;
        let want = if upright { Refusal::EdgeSmooth } else { Refusal::EdgeRunsOn };
        assert_eq!(no(&b, &[i], 1.0), Some(want), "{e:?}");
    }
    // the upper edge of the flat of a pin: both its ends lie in the round wall
    let b = cut_disc(10.0, 6.0, 30.0);
    let line = edge(&b, "line of the top", |e| matches!(e, Edge::Line { from, to } if b.vertices[from.0 as usize][2] > 1.0 && b.vertices[to.0 as usize][2] > 1.0));
    let (_, fit) = good(&b, line, 1.0, "flat_top_edge");
    // height of the nook at the depth x under the flat times the chord of the pin there; x = 1 - cos t
    let want: f64 = (0..100_000).map(|i| {
        let t = PI / 2.0 * (f64::from(i) + 0.5) / 1e5;
        (1.0 - t.sin()) * 2.0 * (100.0 - (5.0 + t.cos()).powi(2)).sqrt() * t.sin()
    }).sum::<f64>() * PI / 2.0 / 1e5;
    assert!(rel(-fit.grown, want) < 1e-8, "{} {want}", fit.grown);
    let up = edge(&b, "upright edge", |e| matches!(e, Edge::Line { from, to } if (b.vertices[from.0 as usize][2] - b.vertices[to.0 as usize][2]).abs() > 1.0));
    assert_eq!(no(&b, &[line, up], 1.0), Some(Refusal::EdgesShareVertex));
    assert_eq!(no(&b, &[up], 9.0), Some(Refusal::RadiusTooLarge));
}

/// the forms at an edge in a few words
fn pair_of(b: &Body, e: EdgeId) -> String {
    let word = |s: String| s.split([' ', '(']).next().unwrap_or_default().to_string();
    let faces: Vec<String> = b.faces.iter().filter(|f| std::iter::once(&f.outer).chain(f.inner.iter()).flatten().any(|u| u.0 == e)).map(|f| format!("{}{}", word(format!("{:?}", f.surface)), if f.outward { "" } else { "-" })).collect();
    format!("{} {}", word(format!("{:?}", b.edges[e.0 as usize])), faces.join("/"))
}

/// every edge of the smallest files that `fillet_edges` refuses with EdgeKind, one at a time. FG58_LADDER=<out
/// file> switches it on; FG58_FILES (40), FG58_SKIP (0), FG58_R (1.0), FG58_ONLY (part of a file name),
/// FG58_TELL (refusals to list edge by edge, with commas)
#[test]
fn ladder_of_files() {
    let Ok(out) = std::env::var("FG58_LADDER") else { return };
    let number = |k: &str, d: f64| std::env::var(k).ok().and_then(|x| x.parse::<f64>().ok()).unwrap_or(d);
    let (many, r) = (number("FG58_FILES", 40.0) as usize, number("FG58_R", 1.0));
    let only = std::env::var("FG58_ONLY").ok();
    let mut files: Vec<_> = std::fs::read_dir("/mnt/user-data/uploads/CADaster/import-step").unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("step") || e.eq_ignore_ascii_case("stp"))).map(|p| (std::fs::metadata(&p).unwrap().len(), p)).collect();
    files.sort();
    files.truncate(many);
    files.drain(..(number("FG58_SKIP", 0.0) as usize).min(files.len()));
    let mut text = String::new();
    let mut all: std::collections::BTreeMap<String, usize> = Default::default();
    let (mut taken, mut wrong, mut slow) = (0, 0, 0.0f64);
    for (size, p) in &files {
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let Ok(m) = read_step(&std::fs::read(p).unwrap()) else {
            text += &format!("{name}: not read\n");
            continue;
        };
        for (i, s) in m.solids.iter().enumerate().take(3) {
            let b = &s.body;
            let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
            let t0 = std::time::Instant::now();
            for e in (0..b.edges.len() as u32).map(EdgeId) {
                if cadaster_kernel::fillet_edges(b, &[e], r).err() != Some(Refusal::EdgeKind) {
                    continue;
                }
                let t1 = std::time::Instant::now();
                let k = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fillet_edges_general_fit(b, &[e], r, GENERAL_TOLERANCE))) {
                    Err(_) => "PANIC".to_string(),
                    Ok(Err(x)) => {
                        if std::env::var("FG58_TELL").is_ok_and(|t| t.split(',').any(|t| t == format!("{x:?}"))) {
                            text += &format!("   {x:?} {name}:{i}:{} {}\n", e.0, pair_of(b, e));
                        }
                        format!("{x:?}")
                    }
                    Ok(Ok((f, fit))) => {
                        slow = slow.max(t1.elapsed().as_secs_f64());
                        taken += 1;
                        // (closed volumes: the plain ones of a body with slits hang on how its arcs meet its vertices)
                        let v = f.body.volume_closed().unwrap().value;
                        let unc = (2.0 * m.max_gap).max(m.uncertainty).max(2e-6);
                        let form = write_step(std::slice::from_ref(&f.body), "x", unc);
                        let back = read_step(form.as_bytes()).ok().and_then(|x| x.solids[0].body.volume_closed().ok()).map(|x| x.value);
                        let mesh = f.body.mesh_checked(0.01).map(|m| mesh_volume(&m));
                        let good = f.body.check().is_ok() && back.is_some_and(|x| rel(x, v) < 1e-6) && mesh.is_ok_and(|x| rel(x, v) < 2e-2);
                        if !good {
                            wrong += 1;
                            text += &format!("   WRONG {name} solid {i} edge {}: read back {back:?} mesh {mesh:?} volume {v}\n", e.0);
                        }
                        if std::env::var_os("FG58_DUMP").is_some() {
                            std::fs::create_dir_all("/tmp/fg58/ladder").unwrap();
                            std::fs::write(format!("/tmp/fg58/ladder/{}_{i}_{}.step", name.replace(' ', "_"), e.0), form).unwrap();
                            text += &format!("   {}_{i}_{}\t{v:.9}\n", name.replace(' ', "_"), e.0);
                        }
                        let f0 = &f.body.faces[f.faces[0].0 as usize].surface;
                        let form = match f0 { Surface::Cylinder { .. } => "cylinder", Surface::Torus { .. } => "torus", _ => "spline" };
                        let form = if pair_of(b, e).contains("Spline") && !pair_of(b, e).starts_with("Spline") || pair_of(b, e).matches("Spline").count() > 1 { format!("{form} (on a spline face)") } else { form.to_string() };
                        format!("taken {form}{}{}", if fit[0].grown > 0.0 { " inner" } else { "" }, if f.warnings.is_empty() { "" } else { " FlatEnd" })
                    }
                };
                *kinds.entry(k.clone()).or_default() += 1;
                *all.entry(k).or_default() += 1;
                if t0.elapsed().as_secs_f64() > 90.0 {
                    text += "   (time)\n";
                    break;
                }
            }
            if !kinds.is_empty() {
                text += &format!("{name} ({} kB) solid {i} faces {} edges {}: {:.1}s {}\n", size / 1024, b.faces.len(), b.edges.len(), t0.elapsed().as_secs_f64(), kinds.iter().map(|(k, c)| format!("{k} {c}")).collect::<Vec<_>>().join(", "));
            }
            std::fs::write(&out, &text).unwrap();
        }
    }
    text += &format!("TOTAL taken {taken} wrong {wrong} slowest {slow:.1}s: {}\n", all.iter().map(|(k, c)| format!("{k} {c}")).collect::<Vec<_>>().join(", "));
    std::fs::write(&out, &text).unwrap();
}

/// one edge of a file with everything about it: FG58_ONE=<name>:<solid>:<edge>[:<radius>]
#[test]
fn one_of_a_file() {
    let Ok(one) = std::env::var("FG58_ONE") else { return };
    let w: Vec<&str> = one.split(':').collect();
    let m = read_step(&std::fs::read(format!("/mnt/user-data/uploads/CADaster/import-step/{}.step", w[0])).unwrap()).unwrap();
    let b = &m.solids[w[1].parse::<usize>().unwrap()].body;
    let r = w.get(3).map_or(1.0, |x| x.parse().unwrap());
    let want: Vec<u32> = if w[2] == "*" { (0..b.edges.len() as u32).collect() } else { vec![w[2].parse().unwrap()] };
    println!("gap {:e} uncertainty {:e}", m.max_gap, m.uncertainty);
    for e in want {
        if cadaster_kernel::fillet_edges(b, &[EdgeId(e)], r).err() != Some(Refusal::EdgeKind) {
            continue;
        }
        let k = fillet_edges_general_fit(b, &[EdgeId(e)], r, GENERAL_TOLERANCE).map(|x| x.1);
        if let Ok((f, _)) = fillet_edges_general_fit(b, &[EdgeId(e)], r, GENERAL_TOLERANCE) {
            // both bodies written and read again: a file with slits is not read back to the last digit
            for (what, b) in [("before", b), ("after", &f.body)] {
                let v = b.volume_measured().unwrap();
                let form = write_step(std::slice::from_ref(b), "x", (2.0 * m.max_gap).max(m.uncertainty).max(2e-6));
                let again = read_step(form.as_bytes()).map(|x| x.solids[0].body.volume_measured().unwrap().value);
                println!("{what}: {v:?}, closed {:?}, read again {again:?}", b.volume_closed().map(|x| x.value));
            }
        }
        println!("edge {e}: {k:?}\n    {}", format!("{:?}", b.edges[e as usize]).chars().take(260).collect::<String>());
        for (i, f) in b.faces.iter().enumerate() {
            if std::iter::once(&f.outer).chain(f.inner.iter()).flatten().any(|u| u.0 .0 == e) {
                println!("    face {i} {} {:?} {}", f.outward, f.outer.iter().map(|x| x.0 .0).collect::<Vec<_>>(), format!("{:?}", f.surface).chars().take(200).collect::<String>());
            }
        }
    }
}
