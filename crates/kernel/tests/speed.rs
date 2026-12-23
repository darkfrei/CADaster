// the speed harness (docs/research-speed.md): how long the operations of the kernel take on bodies from the smallest to the
// largest, and how that grows with the number of faces. It never fails, it measures:
//   KERNEL_SPEED=<out file> cargo test --profile work --test speed speed -- --ignored --exact --nocapture
// KERNEL_SPEED_DIRS=<folder:folder>: STEP files (the 12 bodies with most faces, 12 of middle size); KERNEL_SPEED_VASES=<folder>:
// bodies with spline walls; KERNEL_SPEED_ONLY=<words>: bodies whose name holds one of the words (`|` between them);
// KERNEL_SPEED_DO=<words>: only these operations; KERNEL_SPEED_MOST=<s>: no new sample of an operation on one body after so many
// seconds (60).
// A number is processor time of this thread (other programs on the machine disturb it little), of three runs the smallest;
// what takes over 2 s runs once. Every sample is a line of the out file: body, faces, edges, operation, sample, seconds, result.
mod common;
use cadaster_kernel::{change, chamfer_sized, chamfer_with, combine, edge_faces_all, edge_faces_any, fillet_with, prism, read_step, revolve, tangent_chain, tangent_chains, twisted, whole, Body, ChamferSize, Combine, Edge, EdgeId, Face, FaceId, Outline, Surface, GENERAL_TOLERANCE, MESH_REL};
use common::{circle, rect, square, Rng};
use std::fmt::Write as _;

#[cfg(target_os = "linux")]
fn now() -> f64 {
    extern "C" {
        fn clock_gettime(which: i32, to: *mut [i64; 2]) -> i32;
    }
    let mut t = [0i64; 2];
    // 3: the processor time of this thread
    unsafe { clock_gettime(3, &mut t) };
    t[0] as f64 + t[1] as f64 * 1e-9
}
#[cfg(not(target_os = "linux"))]
fn now() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}

struct Case {
    name: String,
    body: Body,
    /// read from a file: meshed and cut as the app does with such bodies
    read: bool,
    /// edges that must be among those tried first
    first: Vec<EdgeId>,
}

fn case(name: impl Into<String>, body: Body) -> Case {
    Case { name: name.into(), body, read: false, first: vec![] }
}

/// a plate with n round bosses (radius 3.5, 8 high, 12 apart) and the edges of their upper rims
fn bosses(n: usize) -> (Body, Vec<EdgeId>) {
    let wide = (n as f64).sqrt().ceil() as usize;
    let deep = n.div_ceil(wide);
    let mut b = prism(&rect(12.0 * wide as f64, 12.0 * deep as f64), &[], 10.0).unwrap();
    let rims = (0..n).map(|k| {
        let cap = b.boss(FaceId(0), &circle(12.0 * (k % wide) as f64 + 6.0, 12.0 * (k / wide) as f64 + 6.0, 3.5), 8.0).unwrap();
        b.faces[cap.0 as usize].outer[0].0
    });
    let rims = rims.collect();
    (b, rims)
}

/// the same rims rounded without the kernel's fillets (which are too slow for hundreds of them to begin with): the changes a
/// fillet makes to a circle between a flat cap and its wall, written down
fn rounded(b: &Body, rims: &[EdgeId], r: f64) -> Body {
    let mut b = b.clone();
    for &e in rims {
        let Edge::Circle { center, axis, radius, vertex } = b.edges[e.0 as usize].clone() else { panic!() };
        let user = |b: &Body, back: bool| b.faces.iter().position(|f| std::iter::once(&f.outer).chain(&f.inner).flatten().any(|u| *u == (e, back))).unwrap();
        let wall = [user(&b, false), user(&b, true)].into_iter().find(|f| !matches!(b.faces[*f].surface, Surface::Plane { .. })).unwrap();
        let v = b.vertices[vertex.0 as usize];
        b.vertices[vertex.0 as usize] = [center[0] + (v[0] - center[0]) * (radius - r) / radius, center[1] + (v[1] - center[1]) * (radius - r) / radius, v[2]];
        b.vertices.push([v[0], v[1], v[2] - r]);
        let low = [center[0], center[1], center[2] - r];
        b.edges[e.0 as usize] = Edge::Circle { center, axis, radius: radius - r, vertex };
        b.edges.push(Edge::Circle { center: low, axis, radius, vertex: cadaster_kernel::VertexId(b.vertices.len() as u32 - 1) });
        let ring = EdgeId(b.edges.len() as u32 - 1);
        let f = &mut b.faces[wall];
        let used = std::iter::once(&mut f.outer).chain(f.inner.iter_mut()).flatten().find(|u| u.0 == e).unwrap();
        let back = used.1;
        used.0 = ring;
        b.faces.push(Face { surface: Surface::Torus { origin: low, axis, major: radius - r, minor: r }, outward: true, outer: vec![(ring, !back)], inner: vec![vec![(e, back)]] });
    }
    b
}

fn made() -> Vec<Case> {
    let mut v = vec![
        case("made box", prism(&rect(40.0, 30.0), &[], 20.0).unwrap()),
        case("made L", prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [10.0, 10.0], [10.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap()),
        case("made plate with a square hole", prism(&rect(60.0, 40.0), &[square(20.0, 10.0, 20.0)], 10.0).unwrap()),
        case("made stepped shaft", revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [15.0, 20.0], [15.0, 50.0], [8.0, 50.0], [8.0, 70.0], [0.0, 70.0]]).unwrap()),
        case("made twisted prism", twisted(&rect(20.0, 20.0), &[], 40.0, 90.0).unwrap()),
    ];
    for n in [5, 20, 100, 500] {
        let (b, rims) = bosses(n);
        let mut rng = Rng(7 + n as u64);
        let mut some = rims.clone();
        shuffle(&mut some, &mut rng);
        v.push(Case { name: format!("plate {n} bosses"), body: b.clone(), read: false, first: some });
        v.push(case(format!("plate {n} filleted rims"), rounded(&b, &rims, 1.0)));
    }
    v
}

fn shuffle<T>(v: &mut [T], rng: &mut Rng) {
    for i in (1..v.len()).rev() {
        v.swap(i, (rng.next() * (i + 1) as f64) as usize);
    }
}

fn files(dir: &str) -> Vec<std::path::PathBuf> {
    let mut f: Vec<_> = std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("step") || e.eq_ignore_ascii_case("stp"))).collect()).unwrap_or_default();
    f.sort();
    f
}

struct Out {
    path: String,
    text: String,
    most: f64,
    only: Option<Vec<String>>,
}

impl Out {
    fn wants(&self, op: &str) -> bool {
        self.only.as_ref().map_or(true, |o| o.iter().any(|w| op.starts_with(w.as_str())))
    }
    fn say(&mut self, c: &Case, op: &str, sample: &str, seconds: f64, what: &str) {
        writeln!(self.text, "{}\t{}\t{}\t{op}\t{sample}\t{seconds:.6}\t{what}", c.name, c.body.faces.len(), c.body.edges.len()).unwrap();
        std::fs::write(&self.path, &self.text).unwrap();
    }
    /// the smallest time of three runs, and the last result
    fn time<T>(&self, mut f: impl FnMut() -> T) -> (f64, T) {
        let mut least = f64::INFINITY;
        for k in 0.. {
            let t = now();
            let r = std::hint::black_box(f());
            least = least.min(now() - t);
            if k == 2 || least > 2.0 {
                return (least, r);
            }
        }
        unreachable!()
    }
}

fn word(e: &impl std::fmt::Debug) -> String {
    format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_string()
}

/// the length of the box of the vertices from corner to corner
fn size(b: &Body) -> f64 {
    (0..3).map(|k| (b.vertices.iter().map(|p| p[k]).fold(f64::MIN, f64::max) - b.vertices.iter().map(|p| p[k]).fold(f64::MAX, f64::min)).powi(2)).sum::<f64>().sqrt()
}

/// places on flat faces with room for a small hole: the point and the direction into the material
fn places(b: &Body, chord: f64, n: usize, rng: &mut Rng) -> Vec<([f64; 3], [f64; 3])> {
    let Ok(m) = b.mesh_checked(chord) else { return vec![] };
    let mut good = vec![];
    for (t, f) in m.triangles.iter().zip(&m.face_of) {
        let Surface::Plane { normal, .. } = b.faces[*f as usize].surface else { continue };
        let p = t.map(|i| m.points[i as usize]);
        let side = |i: usize, j: usize| (0..3).map(|k| (p[i][k] - p[j][k]).powi(2)).sum::<f64>().sqrt();
        let l = [side(1, 2), side(2, 0), side(0, 1)];
        let s = (l[0] + l[1] + l[2]) / 2.0;
        let r = ((s - l[0]) * (s - l[1]) * (s - l[2]) / s).max(0.0).sqrt();
        if r > 0.8 {
            good.push((std::array::from_fn(|k| (0..3).map(|i| l[i] * p[i][k]).sum::<f64>() / (2.0 * s)), normal.map(|x| -x)));
        }
    }
    shuffle(&mut good, rng);
    good.truncate(n);
    good
}

fn run(c: &Case, out: &mut Out) {
    let b = &c.body;
    let chord = (size(b) * 0.0004).max(0.005);
    let mut rng = Rng(0x5eed ^ (b.faces.len() as u64) << 16);
    if out.wants("check") {
        let (t, r) = out.time(|| b.check().is_ok());
        out.say(c, "check", "", t, if r { "ok" } else { "broken" });
    }
    if out.wants("clone") {
        let (t, _) = out.time(|| b.clone());
        out.say(c, "clone", "", t, "ok");
    }
    if out.wants("mesh") {
        let (t, n) = if c.read { out.time(|| b.mesh_checked_rel(chord, MESH_REL).map_or(0, |m| m.triangles.len())) } else { out.time(|| b.mesh(chord).triangles.len()) };
        out.say(c, "mesh", "", t, &format!("{n} triangles"));
    }
    if out.wants("volume") {
        let (t, r) = out.time(|| b.volume_measured());
        out.say(c, "volume", "", t, &r.map_or_else(|e| word(&e), |v| format!("{:.3}", v.value)));
    }
    // for every edge of the body, worked out from some of them
    let step = (b.edges.len() / 100).max(1);
    let some: Vec<EdgeId> = (0..b.edges.len() as u32).step_by(step).map(EdgeId).collect();
    let all = b.edges.len() as f64 / some.len() as f64;
    if out.wants("faces of all edges") {
        let (t, n) = out.time(|| some.iter().filter(|e| edge_faces_any(b, **e).is_ok()).count());
        out.say(c, "faces of all edges", "", t * all, &format!("{n} of {} asked, times {all:.1}", some.len()));
    }
    if out.wants("chains of all edges") {
        let (t, n) = out.time(|| some.iter().filter(|e| tangent_chain(b, **e).is_ok()).count());
        out.say(c, "chains of all edges", "", t * all, &format!("{n} of {} asked, times {all:.1}", some.len()));
    }
    if out.wants("at once") {
        let (t, n) = out.time(|| edge_faces_all(b).iter().filter(|x| x.is_ok()).count());
        out.say(c, "at once: faces of all edges", "", t, &format!("{n}"));
        let (t, n) = out.time(|| tangent_chains(b).map_or(0, |c| c.list.len()));
        out.say(c, "at once: chains of all edges", "", t, &format!("{n} chains"));
    }
    if out.wants("at once") && c.read {
        let (t, _) = out.time(|| (b.mesh_checked_rel(chord, MESH_REL).is_ok(), b.volume_measured().is_ok(), b.area_measured().is_ok()));
        out.say(c, "one by one: mesh, volume, area", "", t, "");
        let (t, _) = out.time(|| b.mesh_and_measures(chord, MESH_REL).is_ok());
        out.say(c, "at once: mesh, volume, area", "", t, "");
        let made = (0..b.edges.len() as u32).step_by(b.edges.len().div_ceil(60)).find_map(|e| fillet_with(b, &[EdgeId(e)], 1.0, GENERAL_TOLERANCE, true).ok());
        if let (Some(m), Ok(mesh)) = (made, b.mesh_checked_rel(chord, MESH_REL)) {
            let (t, _) = out.time(|| m.filleted.body.mesh_again(b, &mesh, chord, MESH_REL).is_ok());
            out.say(c, "at once: mesh again after a fillet", "", t, "");
        }
    }
    // fillets and chamfers of 1 mm on edges in a seeded order: ten that are taken, up to 40 tried
    let mut edges: Vec<EdgeId> = (0..b.edges.len() as u32).map(EdgeId).collect();
    shuffle(&mut edges, &mut rng);
    let mut order = c.first.clone();
    order.extend(edges.iter().filter(|e| !c.first.contains(e)));
    let mut taken: Vec<EdgeId> = vec![];
    let mut first: Option<Body> = None;
    for what in ["fillet", "chamfer"] {
        if !out.wants(what) && !(what == "fillet" && (out.wants("many") || out.wants("second"))) {
            continue;
        }
        let (start, mut good) = (now(), 0);
        for &e in order.iter().take(40) {
            if good == 10 || now() - start > out.most {
                break;
            }
            let (t, r) = out.time(|| if what == "fillet" { fillet_with(b, &[e], 1.0, GENERAL_TOLERANCE, true).map(|m| (m.filleted.body, m.edges)) } else { chamfer_with(b, &[e], 1.0, true, GENERAL_TOLERANCE).map(|m| (m.chamfered.body, m.edges)) });
            match r {
                Ok((body, on)) => {
                    out.say(c, what, &format!("e{}", e.0), t, &format!("ok {}", on.len()));
                    good += 1;
                    if what == "fillet" {
                        taken.push(e);
                        first.get_or_insert(body);
                    }
                }
                Err(x) => out.say(c, &format!("{what} refused"), &format!("e{}", e.0), t, &word(&x.why)),
            }
        }
    }
    if out.wants("second") {
        if let Some(b) = &first {
            let start = now();
            for &e in taken.iter().skip(1).take(5) {
                if now() - start > out.most {
                    break;
                }
                let (t, r) = out.time(|| fillet_with(b, &[e], 1.0, GENERAL_TOLERANCE, true).map(|_| ()));
                out.say(c, "second fillet", &format!("e{}", e.0), t, &r.map_or_else(|x| word(&x.why), |_| "ok".into()));
            }
        }
    }
    if out.wants("many") {
        // (the rims of the bosses, else what was taken above; edges with a common vertex are left out)
        let mut held = std::collections::HashSet::new();
        let list = if c.first.is_empty() { &taken } else { &c.first };
        let free: Vec<EdgeId> = list.iter().copied().filter(|e| { let (x, y) = b.edge_ends(*e, false); !held.contains(&x) && !held.contains(&y) && { held.extend([x, y]); true } }).collect();
        let mut last = 0.0;
        for n in [5, 20, 100, 500] {
            let list: Vec<EdgeId> = free.iter().copied().take(n).collect();
            if list.len() < 2 || (n > 5 && list.len() <= n / 4) {
                break;
            }
            // (four to five times as many edges took up to 25 times as long)
            if last * 25.0 > 20.0 * out.most {
                out.say(c, "many at once", &format!("{} edges", list.len()), f64::NAN, "not run: too long");
                break;
            }
            let (t, r) = out.time(|| fillet_with(b, &list, 1.0, GENERAL_TOLERANCE, true).map(|_| ()));
            out.say(c, "many at once", &format!("{} edges", list.len()), t, &r.map_or_else(|x| word(&x.why), |_| "ok".into()));
            last = t;
        }
    }
    if out.wants("cut") || out.wants("drill") {
        let places = places(b, chord, 10, &mut rng);
        let start = now();
        for (k, (p, d)) in places.iter().enumerate() {
            if now() - start > 2.0 * out.most {
                break;
            }
            // a pin of 1 mm through the face, 1 mm deep
            let x = if d[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
            let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            let y = cross(*d, x);
            let l = y.iter().map(|v| v * v).sum::<f64>().sqrt();
            let y = y.map(|v| v / l);
            let x = cross(y, *d);
            let from = std::array::from_fn(|i| p[i] - d[i]);
            if out.wants("cut") {
                let Ok(tool) = prism(&circle(0.0, 0.0, 0.5), &[], 2.0).unwrap().placed(from, x, y, *d) else { continue };
                let (t, r) = out.time(|| combine(b, &tool, Combine::Cut).map(|_| ()));
                out.say(c, "cut", &format!("place {k}"), t, &r.map_or_else(|x| word(&x), |_| "ok".into()));
            }
            if out.wants("drill") {
                let (t, r) = out.time(|| b.clone().drill(from, *d, 0.5, 0.0, 2.0));
                out.say(c, "drill", &format!("place {k}"), t, &r.map_or_else(|x| word(&x), |n| format!("ok {n}")));
            }
        }
    }
}

#[test]
#[ignore = "speed: measures, run it with KERNEL_SPEED=<out file>"]
fn speed() {
    let env = |k: &str| std::env::var(k).ok();
    let Some(path) = env("KERNEL_SPEED") else { return };
    let words = |k: &str| env(k).map(|x| x.split('|').map(|w| w.to_string()).collect::<Vec<_>>());
    let mut out = Out { path, text: String::new(), most: env("KERNEL_SPEED_MOST").and_then(|x| x.parse().ok()).unwrap_or(60.0), only: words("KERNEL_SPEED_DO") };
    let only = words("KERNEL_SPEED_ONLY");
    let wanted = |name: &str| only.as_ref().map_or(true, |o| o.iter().any(|w| name.contains(w.as_str())));
    let mut cases: Vec<Case> = made().into_iter().filter(|c| wanted(&c.name)).collect();
    // all bodies of the files by their number of faces; of versions of one part (the same counts) the first
    let mut all: Vec<(String, Body, f64)> = vec![];
    for p in env("KERNEL_SPEED_DIRS").unwrap_or_default().split(':').filter(|d| !d.is_empty()).flat_map(files) {
        let bytes = std::fs::read(&p).unwrap();
        let t = now();
        let Ok(m) = read_step(&bytes) else { continue };
        let t = now() - t;
        let n = m.solids.len();
        for (i, s) in m.solids.into_iter().enumerate() {
            all.push((format!("{} {}/{n}", p.file_name().unwrap().to_string_lossy(), i + 1), s.body, if i == 0 { t } else { 0.0 }));
        }
    }
    all.sort_by_key(|x| std::cmp::Reverse((x.1.faces.len(), x.1.edges.len())));
    all.dedup_by_key(|x| (x.1.faces.len(), x.1.edges.len()));
    let mid = all.len() / 2;
    let picked = all.into_iter().enumerate().filter(|(i, _)| *i < 12 || (mid.saturating_sub(6)..mid + 6).contains(i)).map(|x| x.1);
    let picked: Vec<_> = picked.collect();
    for (name, body, read) in picked {
        let c = Case { name, body, read: true, first: vec![] };
        if read > 0.0 && wanted(&c.name) && out.wants("read") {
            out.say(&c, "read", "", read, "the whole file");
        }
        cases.push(c);
    }
    if let Some(dir) = env("KERNEL_SPEED_VASES") {
        for p in files(&dir) {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            if !["lobes.step", "star.step", "belly", "wall"].iter().any(|w| name.contains(w)) {
                continue;
            }
            if let Ok(m) = read_step(&std::fs::read(&p).unwrap()) {
                cases.push(Case { name: format!("vase {name}"), body: m.solids.into_iter().next().unwrap().body, read: true, first: vec![] });
            }
        }
    }
    for c in cases.iter().filter(|c| wanted(&c.name)) {
        run(c, &mut out);
        println!("{} done", c.name);
    }
}

/// the rims rounded by hand are what the kernel makes of them
#[test]
fn the_plates_of_the_harness_are_what_the_kernel_makes() {
    let (b, rims) = bosses(3);
    let mut own = b.clone();
    for e in &rims {
        own = cadaster_kernel::fillet_edges(&own, &[*e], 1.0).unwrap().body;
    }
    let hand = rounded(&b, &rims, 1.0);
    hand.check().unwrap();
    assert_eq!((own.vertices.len(), own.edges.len(), &own.faces.len()), (hand.vertices.len(), hand.edges.len(), &hand.faces.len()));
    assert!(common::rel(own.volume_checked().unwrap(), hand.volume_checked().unwrap()) < 1e-12);
    assert!(own.faces.iter().zip(&hand.faces).all(|(x, y)| x.outer == y.outer && x.inner == y.inner));
}

// ---------------------------------------------------------------- the fast versions against the first ones

/// a fillet and a chamfer on one set of edges, by the fast functions and by those that look at the whole body: the same refusal at the
/// same edge, or the same body to the last digit (vertices, edges, faces, their numbers), the same faces, warnings and measures.
/// What differs, in words; and the times of both
fn compared(b: &Body, edges: &[EdgeId], size: f64, what: char) -> (Option<String>, String, [f64; 2]) {
    let t0 = now();
    let (new, old, t1);
    if what == 'f' {
        new = fillet_with(b, edges, size, GENERAL_TOLERANCE, true).map(|m| (m.filleted, m.edges, m.fits));
        t1 = now();
        old = whole::fillet_with(b, edges, size, GENERAL_TOLERANCE, true).map(|m| (m.filleted, m.edges, m.fits));
    } else {
        let how = ChamferSize::Equal(size);
        let some = |m: cadaster_kernel::ChamferMade| (m.chamfered, m.edges, m.fits.into_iter().map(Some).collect());
        new = chamfer_sized(b, edges, how, true, GENERAL_TOLERANCE).map(some);
        t1 = now();
        old = whole::chamfer_sized(b, edges, how, true, GENERAL_TOLERANCE).map(some);
    }
    let times = [now() - t1, t1 - t0];
    let word = |r: &Result<_, cadaster_kernel::FilletRefusal>| r.as_ref().map_or_else(|x| format!("{:?}", x.why), |_| "ok".to_string());
    let differs = match (&new, &old) {
        (Ok(x), Ok(y)) if x == y => None,
        (Ok(x), Ok(y)) => Some(if x.0.body != y.0.body { "another body" } else if x.1 != y.1 || x.0 != y.0 { "other faces, edges or warnings" } else { "other measures" }.to_string()),
        (Err(x), Err(y)) if x == y => None,
        _ => Some(format!("fast {:?}, whole {:?}", new.as_ref().map(|_| "ok").map_err(|x| *x), old.as_ref().map(|_| "ok").map_err(|x| *x))),
    };
    (differs, word(&old), times)
}

/// the same for a hole
fn compared_hole(b: &Body, from: [f64; 3], dir: [f64; 3], profile: &[[f64; 2]]) -> (Option<String>, String, [f64; 2]) {
    let (mut new, mut old) = (b.clone(), b.clone());
    let t0 = now();
    let x = new.bore(from, dir, profile);
    let t1 = now();
    let y = whole::bore(&mut old, from, dir, profile);
    let times = [now() - t1, t1 - t0];
    let differs = if x != y { Some(format!("fast {x:?}, whole {y:?}")) } else { (new != old).then(|| {
        let first = |n: usize, same: &dyn Fn(usize) -> bool| (0..n).find(|i| !same(*i));
        let (f, e, v) = (first(new.faces.len().min(old.faces.len()), &|i| new.faces[i] == old.faces[i]), first(new.edges.len().min(old.edges.len()), &|i| new.edges[i] == old.edges[i]), first(new.vertices.len().min(old.vertices.len()), &|i| new.vertices[i] == old.vertices[i]));
        let count = |b: &Body| (b.faces.len(), b.edges.len(), b.vertices.len());
        format!("another body: {:?} and {:?}, first other face {f:?}, edge {e:?}, vertex {v:?}; from {from:?} along {dir:?}, {profile:?}", count(&new), count(&old))
    }) };
    (differs, y.map_or_else(|e| word(&e), |n| format!("ok {n}")), times)
}

/// a hole of some form in a body: from a place on a face, or anywhere through its box
fn hole(b: &Body, places: &[([f64; 3], [f64; 3])], rng: &mut Rng) -> ([f64; 3], [f64; 3], Vec<[f64; 2]>) {
    let d = size(b);
    let (from, dir) = if !places.is_empty() && rng.next() < 0.7 {
        let (p, n) = places[(rng.next() * places.len() as f64) as usize];
        (std::array::from_fn(|i| p[i] - n[i]), n)
    } else {
        let v = |rng: &mut Rng| b.vertices[(rng.next() * b.vertices.len() as f64) as usize];
        let (p, q) = (v(rng), v(rng));
        let x = rng.next();
        let axis = (rng.next() * 3.0) as usize;
        let dir = if rng.next() < 0.7 { std::array::from_fn(|i| if i == axis { 1.0 } else { 0.0 }) } else { [rng.next() - 0.5, rng.next() - 0.5, rng.next() - 0.5] };
        (std::array::from_fn(|i| p[i] + x * (q[i] - p[i])), dir)
    };
    let r = [0.25, 0.5, 1.0, 2.5][(rng.next() * 4.0) as usize];
    let long = [2.0, 0.3 * d, 2.0 * d][(rng.next() * 3.0) as usize];
    let from_t = if rng.next() < 0.3 { -long } else { 0.0 };
    let mut profile = vec![[from_t, r], [long, r]];
    match (rng.next() * 4.0) as usize {
        // a counterbore, a countersink
        0 => profile = vec![[from_t, 1.6 * r], [from_t + 1.5, 1.6 * r], [from_t + 1.5, r], [long, r]],
        1 => profile = vec![[from_t, 2.0 * r], [from_t + 1.5, r], [long, r]],
        _ => {}
    }
    (from, dir, profile)
}

/// the same for cut, common and fuse; and for the local boolean alone, which also tells where everything comes from
fn compared_boolean(b: &Body, tool: &Body, how: Combine) -> (Option<String>, String, [f64; 2]) {
    let t0 = now();
    let x = combine(b, tool, how);
    let t1 = now();
    let y = whole::combine(b, tool, how);
    let times = [now() - t1, t1 - t0];
    let word = y.as_ref().map_or_else(word, |_| "ok".to_string());
    let mut differs = match (&x, &y) {
        (Ok(p), Ok(q)) if p == q => None,
        (Err(p), Err(q)) if p == q => None,
        _ => Some(format!("combine: fast {:?}, whole {:?}", x.as_ref().map(|_| "a body"), y.as_ref().map(|_| "a body"))),
    };
    let (p, q) = (change(b, tool, how), whole::change(b, tool, how));
    let same = match (&p, &q) {
        (Ok(p), Ok(q)) => p == q,
        (Err(p), Err(q)) => p.refusal == q.refusal,
        _ => false,
    };
    if !same {
        differs = Some(format!("change: fast {:?}, whole {:?}", p.map(|_| "a body"), q.map(|_| "a body")));
    }
    (differs, word, times)
}

/// a pin, a block, a six sided prism, a cone or a shaft with a step: out of a place on a face, or anywhere, in some direction
fn tool(b: &Body, places: &[([f64; 3], [f64; 3])], rng: &mut Rng) -> (Body, Combine) {
    let d = size(b);
    let r = [0.7, 2.0, 0.05 * d, 0.2 * d][(rng.next() * 4.0) as usize];
    let long = [1.5, 3.0 * r, 1.3 * d][(rng.next() * 3.0) as usize];
    let body = match (rng.next() * 5.0) as usize {
        0 => prism(&rect(2.0 * r, 1.3 * r), &[], long),
        1 => prism(&Outline::Path((0..6).map(|i| { let a = f64::from(i) * std::f64::consts::PI / 3.0; [r * a.cos(), r * a.sin()] }).collect()), &[], long),
        2 => revolve(&[[0.0, 0.0], [r, 0.0], [0.4 * r, long], [0.0, long]]),
        3 => revolve(&[[0.0, 0.0], [r, 0.0], [r, 0.5 * long], [0.6 * r, 0.5 * long], [0.6 * r, long], [0.0, long]]),
        _ => prism(&circle(0.0, 0.0, r), &[], long),
    };
    let unit = |v: [f64; 3]| { let l = v.iter().map(|x| x * x).sum::<f64>().sqrt(); v.map(|x| x / l) };
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let (at, z) = if !places.is_empty() && rng.next() < 0.75 {
        places[(rng.next() * places.len() as f64) as usize]
    } else {
        (b.vertices[(rng.next() * b.vertices.len() as f64) as usize], [rng.next() - 0.5, rng.next() - 0.5, rng.next() - 0.5])
    };
    let z = unit(if rng.next() < 0.15 { [z[0] + 0.2, z[1] - 0.1, z[2] + 0.13] } else { z });
    let x = unit(cross(if z[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }, z));
    // (a little out of the face: its end does not lie in the plane of the face)
    let out = [0.3, 0.45 * long][(rng.next() * 2.0) as usize];
    let from = std::array::from_fn(|i| at[i] - out * z[i] + 0.013 * x[i]);
    let how = match rng.next() { x if x < 0.6 => Combine::Cut, x if x < 0.85 => Combine::Fuse, _ => Combine::Common };
    (body.unwrap().placed(from, x, cross(z, x), z).unwrap(), how)
}

/// every edge the ladders try (at most 80 of a body, 3 bodies of a file), by both: KERNEL_SAME=<out file> KERNEL_SPEED_DIRS=<folder:folder>
/// KERNEL_SAME_DO=<f, c, b, x or fcbx: fillets, chamfers, 20 seeded holes, 12 seeded booleans>, KERNEL_SPEED_ONLY, KERNEL_SAME_PART=k/n, KERNEL_SAME_EDGES=<3,7>
#[test]
#[ignore = "long: run it with KERNEL_SAME=<out file>"]
fn same_on_the_ladder() {
    let env = |k: &str| std::env::var(k).ok();
    let Some(path) = env("KERNEL_SAME") else { return };
    let what = env("KERNEL_SAME_DO").unwrap_or("fc".into());
    let only: Option<Vec<String>> = env("KERNEL_SPEED_ONLY").map(|x| x.split('|').map(|w| w.to_string()).collect());
    let mut bodies: Vec<(String, Body)> = made().into_iter().map(|c| (c.name, c.body)).filter(|x| x.1.faces.len() < 400).collect();
    for p in env("KERNEL_SPEED_DIRS").unwrap_or_default().split(':').filter(|d| !d.is_empty()).flat_map(files) {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if only.as_ref().is_some_and(|o| !o.iter().any(|w| name.contains(w.as_str()))) {
            continue;
        }
        if let Ok(m) = read_step(&std::fs::read(&p).unwrap()) {
            bodies.extend(m.solids.into_iter().take(3).enumerate().map(|(i, s)| (format!("{name} {}", i + 1), s.body)));
        }
    }
    if let Some((k, n)) = env("KERNEL_SAME_PART").and_then(|p| p.split_once('/').map(|(a, b)| (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap()))) {
        bodies = bodies.into_iter().skip(k).step_by(n).collect();
    }
    let (mut text, mut bad, mut total) = (String::new(), 0, std::collections::BTreeMap::<(char, String), usize>::new());
    let mut all = [[0.0; 2]; 4];
    let some: Option<Vec<u32>> = env("KERNEL_SAME_EDGES").map(|x| x.split(',').map(|w| w.parse().unwrap()).collect());
    for (name, b) in bodies.iter().filter(|x| only.as_ref().map_or(true, |o| o.iter().any(|w| x.0.contains(w.as_str())))) {
        let n = b.edges.len();
        for (k, c) in what.chars().enumerate() {
            let (mut own, mut worst, mut count) = ([0.0; 2], (0.0, 0), 0);
            let mut rng = Rng(0x401e ^ (n as u64) << 12);
            let spots = if c == 'b' || c == 'x' { places(b, (size(b) * 0.0004).max(0.005), 40, &mut rng) } else { vec![] };
            let list: Vec<u32> = if c == 'b' { (0..20).collect() } else if c == 'x' { (0..12).collect() } else { some.clone().unwrap_or_else(|| (0..n as u32).step_by(n.div_ceil(80).max(1)).collect()) };
            for e in list {
                let (differs, word, t) = if c == 'b' {
                    let (from, dir, profile) = hole(b, &spots, &mut rng);
                    compared_hole(b, from, dir, &profile)
                } else if c == 'x' {
                    let (tool, how) = tool(b, &spots, &mut rng);
                    compared_boolean(b, &tool, how)
                } else {
                    compared(b, &[EdgeId(e)], 1.0, c)
                };
                *total.entry((c, word)).or_default() += 1;
                (own[0], own[1], count) = (own[0] + t[0], own[1] + t[1], count + 1);
                if t[1] > worst.0 {
                    worst = (t[1], e);
                }
                if let Some(d) = differs {
                    bad += 1;
                    writeln!(text, "DIFFERS {c} {name} edge {e}: {d}").unwrap();
                }
            }
            (all[k][0], all[k][1]) = (all[k][0] + own[0], all[k][1] + own[1]);
            writeln!(text, "{c}\t{name}\t{} faces\t{count} edges\twhole {:.2} s\tnear {:.2} s\tlongest {:.3} s at edge {}", b.faces.len(), own[0], own[1], worst.0, worst.1).unwrap();
            std::fs::write(&path, &text).unwrap();
        }
    }
    writeln!(text, "TOTAL {total:?}\nseconds, whole and near: {all:?}\ndiffers: {bad}").unwrap();
    std::fs::write(&path, &text).unwrap();
    assert_eq!(bad, 0);
}

/// holes of every kind in bodies made here, with torus faces and holes that go through one another
#[test]
fn holes_are_bored_as_before() {
    let mut rng = Rng(4_711);
    let mut words = std::collections::BTreeMap::<String, usize>::new();
    for c in made().into_iter().filter(|c| c.body.faces.len() < 60) {
        let mut b = c.body.clone();
        let spots = places(&b, 0.05, 40, &mut rng);
        for k in 0..25 {
            let (from, dir, profile) = hole(&b, &spots, &mut rng);
            let (differs, word, _) = compared_hole(&b, from, dir, &profile);
            assert_eq!(differs, None, "{} hole {k} from {from:?} along {dir:?}: {profile:?}", c.name);
            // (now and then the hole stays, and the next ones meet it)
            if word.starts_with("ok") && word != "ok 0" && rng.next() < 0.3 {
                b.bore(from, dir, &profile).unwrap();
            }
            *words.entry(word).or_default() += 1;
        }
    }
    println!("{words:?}");
    assert!(words["ok 1"] > 20 && words.len() > 4, "{words:?}");
}

/// bosses and pockets, straight and with a draft, on bodies that have round and leaning faces: there the column is tested
#[test]
fn bosses_and_pockets_stand_as_before() {
    let mut rng = Rng(99);
    let mut words = std::collections::BTreeMap::<String, usize>::new();
    for c in made().into_iter().filter(|c| c.body.faces.len() < 60) {
        let n = c.body.edges.len() as f64;
        let more = (0..4).filter_map(|_| fillet_with(&c.body, &[EdgeId((rng.next() * n) as u32)], 1.0, GENERAL_TOLERANCE, true).ok()).map(|m| m.filleted.body).collect::<Vec<_>>();
        for b in std::iter::once(&c.body).chain(&more) {
            let spots = places(b, 0.05, 60, &mut rng);
            for _ in 0..12 {
                let flat: Vec<_> = spots.iter().filter(|s| s.1[2].abs() == 1.0).collect();
                if flat.is_empty() {
                    break;
                }
                let (p, d) = flat[(rng.next() * flat.len() as f64) as usize];
                let Some(face) = b.faces.iter().position(|f| matches!(f.surface, Surface::Plane { origin, normal } if normal[2] == -d[2] && (origin[2] - p[2]).abs() < 1e-9)) else { continue };
                let r = [0.4, 1.5, 4.0][(rng.next() * 3.0) as usize];
                let o = if rng.next() < 0.5 { circle(p[0], p[1], r) } else { square(p[0] - r, p[1] - r, 2.0 * r) };
                let (len, draft, add) = ([1.0, 6.0, 25.0][(rng.next() * 3.0) as usize], [0.0, 0.0, 5.0][(rng.next() * 3.0) as usize], rng.next() < 0.5);
                let (mut new, mut old) = (b.clone(), b.clone());
                let face = FaceId(face as u32);
                let x = match (add, draft > 0.0) {
                    (true, true) => new.boss_tapered(face, &o, len, draft),
                    (true, false) => new.boss(face, &o, len),
                    (false, true) => new.pocket_tapered(face, &o, len, draft),
                    (false, false) => new.pocket(face, &o, len),
                };
                let y = whole::feature(&mut old, face, &o, len, draft, add);
                assert_eq!(x, y, "{}: {o:?} at {p:?}, {len} long, draft {draft}, {add}", c.name);
                assert!(new == old, "{}", c.name);
                *words.entry(y.map_or_else(|e| word(&e), |_| "ok".into())).or_default() += 1;
            }
        }
    }
    println!("{words:?}");
    assert!(words["ok"] > 40 && words.len() > 2, "{words:?}");
}

/// cut, common and fuse with tools of every kind, one after the other on the same body
#[test]
fn bodies_are_combined_as_before() {
    let mut rng = Rng(815);
    let mut words = std::collections::BTreeMap::<String, usize>::new();
    for c in made().into_iter().filter(|c| c.body.faces.len() < 60) {
        let mut b = c.body.clone();
        for k in 0..14 {
            let spots = places(&b, 0.05, 40, &mut rng);
            let (tool, how) = tool(&b, &spots, &mut rng);
            let (differs, word, _) = compared_boolean(&b, &tool, how);
            assert_eq!(differs, None, "{} number {k}, {how:?}", c.name);
            if word == "ok" && how != Combine::Common && rng.next() < 0.4 {
                b = combine(&b, &tool, how).unwrap();
            }
            *words.entry(format!("{how:?} {word}")).or_default() += 1;
        }
    }
    println!("{words:?}");
    assert!(words["Cut ok"] > 20 && words["Fuse ok"] > 8 && words["Common ok"] > 4, "{words:?}");
}

/// the same on bodies made here: every edge, and several at once
#[test]
fn the_fast_versions_give_what_the_first_ones_give() {
    let mut rng = Rng(20261223);
    for c in made().into_iter().filter(|c| c.body.faces.len() < 60) {
        let n = c.body.edges.len();
        for e in (0..n as u32).step_by(n.div_ceil(12)) {
            for what in ['f', 'c'] {
                let size = [1.0, 0.4, 2.5][(rng.next() * 3.0) as usize];
                let (differs, _, _) = compared(&c.body, &[EdgeId(e)], size, what);
                assert_eq!(differs, None, "{} edge {e} {what} {size}", c.name);
            }
        }
        for _ in 0..4 {
            let some: Vec<EdgeId> = (0..2 + (rng.next() * 3.0) as usize).map(|_| EdgeId((rng.next() * n as f64) as u32)).collect();
            for what in ['f', 'c'] {
                let (differs, _, _) = compared(&c.body, &some, 0.8, what);
                assert_eq!(differs, None, "{} edges {some:?} {what}", c.name);
            }
        }
    }
}
