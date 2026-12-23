// the ladder: a fillet of 1 mm on every edge, one edge at a time, of bodies from the simplest
// to the heaviest. FILLET_LADDER=<out file> switches it on; it never fails, it counts.
// FILLET_LADDER_ALL=1: the entry point `fillet_with` (chains, any surface) in place of `fillet_edges`: what a chain
// gives counts for all its edges; every body not made by the exact function alone is written, read back and meshed,
// and counted as WRONG where the volumes do not agree. FILLET_LADDER_SEC: seconds for one body (40),
// FILLET_LADDER_PART=k/n: every n-th body from the k-th on, FILLET_LADDER_ONLY: part of a name,
// FILLET_LADDER_DUMP=<dir>: writes one body of every kind of pair
mod common;
use cadaster_kernel::{fillet_edges, fillet_with, prism, read_step, revolve, tangent_chain, write_step, Body, Edge, EdgeId, FaceId, Outline, Surface, GENERAL_TOLERANCE};
use common::{circle, mesh_volume, rect, rel, square};
use std::collections::BTreeMap;
use std::fmt::Write as _;

fn made() -> Vec<(String, Body)> {
    let mut v = vec![];
    v.push(("01 box".into(), prism(&rect(40.0, 30.0), &[], 20.0).unwrap()));
    v.push(("02 wedge (three sided prism)".into(), prism(&Outline::Path(vec![[0.0, 0.0], [60.0, 0.0], [20.0, 35.0]]), &[], 30.0).unwrap()));
    v.push(("03 L".into(), prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [10.0, 10.0], [10.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap()));
    v.push(("04 stair".into(), prism(&Outline::Path(vec![[0.0, 0.0], [60.0, 0.0], [60.0, 10.0], [40.0, 10.0], [40.0, 20.0], [20.0, 20.0], [20.0, 30.0], [0.0, 30.0]]), &[], 20.0).unwrap()));
    v.push(("05 six sided prism".into(), prism(&Outline::Path((0..6).map(|i| { let a = f64::from(i) * std::f64::consts::PI / 3.0; [20.0 * a.cos(), 20.0 * a.sin()] }).collect()), &[], 15.0).unwrap()));
    v.push(("06 pin (cylinder)".into(), prism(&circle(0.0, 0.0, 10.0), &[], 30.0).unwrap()));
    v.push(("07 plate with a round hole".into(), prism(&rect(60.0, 40.0), &[circle(30.0, 20.0, 8.0)], 10.0).unwrap()));
    v.push(("08 plate with a square hole".into(), prism(&rect(60.0, 40.0), &[square(20.0, 10.0, 20.0)], 10.0).unwrap()));
    let mut p = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    p.boss(FaceId(0), &circle(30.0, 30.0, 12.0), 15.0).unwrap();
    v.push(("09 plate with a round boss".into(), p));
    let mut p = prism(&rect(60.0, 60.0), &[], 10.0).unwrap();
    p.boss(FaceId(0), &square(20.0, 20.0, 20.0), 15.0).unwrap();
    v.push(("10 plate with a square boss".into(), p));
    v.push(("11 stepped shaft (revolved)".into(), revolve(&[[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [15.0, 20.0], [15.0, 50.0], [8.0, 50.0], [8.0, 70.0], [0.0, 70.0]]).unwrap()));
    v.push(("12 cone frustum (revolved)".into(), revolve(&[[0.0, 0.0], [20.0, 0.0], [10.0, 30.0], [0.0, 30.0]]).unwrap()));
    v
}

fn files(dir: &str) -> Vec<(u64, std::path::PathBuf)> {
    let mut f: Vec<_> = std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("step") || e.eq_ignore_ascii_case("stp"))).map(|p| (std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0), p)).collect()).unwrap_or_default();
    f.sort();
    f
}

/// what stands in the way of an EdgeKind: the form of the edge and of its two faces
fn gap(b: &Body, e: usize) -> String {
    let edge = match &b.edges[e] {
        Edge::Line { .. } => "line",
        Edge::Circle { .. } => "circle",
        Edge::Arc { .. } => "arc",
        Edge::Ellipse { .. } => "ellipse",
        Edge::EllipseArc { .. } => "ellipse arc",
        Edge::Hyperbola { .. } => "hyperbola",
        Edge::Parabola { .. } => "parabola",
        Edge::Helix { .. } => "helix",
        Edge::Spline { .. } => "spline",
    };
    let mut s: Vec<&str> = b
        .faces
        .iter()
        .flat_map(|f| std::iter::once(&f.outer).chain(f.inner.iter()).flatten().filter(|u| u.0 .0 as usize == e).map(move |_| &f.surface))
        .map(|s| match s {
            Surface::Plane { .. } => "plane",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Cone { .. } => "cone",
            Surface::Sphere { .. } => "sphere",
            Surface::Torus { .. } => "torus",
            Surface::Spline(_) => "spline",
            Surface::Screw { .. } => "screw",
        })
        .collect();
    let order = ["plane", "cylinder", "cone", "sphere", "torus", "spline", "screw"];
    s.sort_by_key(|x| order.iter().position(|o| o == x));
    format!("{edge} {}", s.join("/"))
}

/// the ends of an edge that no fillet can end in: how many edges meet there, and how many of them are smooth
fn crowd(b: &Body, e: usize) -> String {
    let (x, y) = b.edge_ends(EdgeId(e as u32), false);
    if x == y {
        return "a closed edge with others at its vertex".into();
    }
    let mut out: Vec<String> = [x, y]
        .iter()
        .filter_map(|v| {
            let at: Vec<EdgeId> = (0..b.edges.len() as u32).map(EdgeId).filter(|k| { let (p, q) = b.edge_ends(*k, false); p == *v || q == *v }).collect();
            let smooth = at.iter().filter(|k| fillet_edges(b, &[**k], 0.0011).err() == Some(cadaster_kernel::Refusal::EdgeSmooth)).count();
            (at.len() != 3).then(|| format!("{} edges ({smooth} smooth)", at.len()))
        })
        .collect();
    out.sort();
    out.dedup();
    out.join(" and ")
}

/// the entry point on one edge: a word for every edge of its chain
fn all(b: &Body, e: EdgeId, r: f64, unc: f64, place: &str, wrong: &mut Vec<String>) -> (String, Vec<EdgeId>) {
    let t0 = std::time::Instant::now();
    let m = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fillet_with(b, &[e], r, GENERAL_TOLERANCE, true))) {
        Err(_) => return ("PANIC".into(), vec![e]),
        Ok(Err(x)) => return (format!("{:?}", x.why), tangent_chain(b, e).unwrap_or(vec![e])),
        Ok(Ok(m)) => m,
    };
    if t0.elapsed().as_secs_f64() > 10.0 {
        wrong.push(format!("SLOW {place} edge {}: {:.1} s, {} edges", e.0, t0.elapsed().as_secs_f64(), m.edges.len()));
    }
    let f = &m.filleted;
    if m.fits.iter().all(|x| x.is_none()) {
        return (if f.warnings.is_empty() { "ok" } else { "ok+Warned" }.into(), m.edges);
    }
    let v = f.body.volume_closed().map(|x| x.value).unwrap_or(f64::NAN);
    let form = write_step(std::slice::from_ref(&f.body), "x", unc);
    let back = read_step(form.as_bytes()).ok().and_then(|x| x.solids[0].body.volume_closed().ok()).map(|x| x.value);
    let mesh = f.body.mesh_checked(0.01).map(|m| mesh_volume(&m));
    if !(f.body.check().is_ok() && back.is_some_and(|x| rel(x, v) < 1e-6) && mesh.as_ref().is_ok_and(|x| rel(*x, v) < 2e-2)) {
        wrong.push(format!("WRONG {place} edge {}: read back {back:?} mesh {mesh:?} volume {v}", e.0));
    }
    // round walls at the ends show as edges across that are neither arcs nor arcs of ellipses
    let kind = if m.edges.len() > 1 { "ok chain" } else { "ok general" };
    if let Ok(dir) = std::env::var("FILLET_LADDER_DUMP") {
        let form2 = f.faces.iter().map(|x| match f.body.faces[x.0 as usize].surface { Surface::Cylinder { .. } => 'c', Surface::Torus { .. } => 't', _ => 's' }).collect::<std::collections::BTreeSet<_>>();
        let name = format!("{dir}/{}_{}_{}.step", kind.replace(' ', "_"), form2.iter().collect::<String>(), gap(b, e.0 as usize).replace(['/', ' '], "_"));
        if !std::path::Path::new(&name).exists() && form.len() < 400_000 {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(&name, &form).unwrap();
            wrong.push(format!("DUMP {name} {place} edge {} volume {v:.9}", e.0));
        }
    }
    (kind.into(), m.edges)
}

#[test]
fn ladder() {
    let Ok(out) = std::env::var("FILLET_LADDER") else { return };
    let everything = std::env::var_os("FILLET_LADDER_ALL").is_some();
    let seconds: f64 = std::env::var("FILLET_LADDER_SEC").ok().and_then(|x| x.parse().ok()).unwrap_or(40.0);
    let mut rungs: Vec<(String, Body, f64)> = made().into_iter().map(|(n, b)| (n, b, 2e-6)).collect();
    for dir in std::env::var("FILLET_LADDER_DIRS").unwrap_or_default().split(':').filter(|d| !d.is_empty()) {
        for (size, p) in files(dir) {
            let name = format!("{} ({} kB)", p.file_name().unwrap().to_string_lossy(), size / 1024);
            match read_step(&std::fs::read(&p).unwrap()) {
                Ok(m) => {
                    let n = m.solids.len();
                    for (i, s) in m.solids.iter().cloned().enumerate().take(3) {
                        rungs.push((if n > 1 { format!("{name} solid {} of {n}", i + 1) } else { name.clone() }, s.body, (2.0 * m.max_gap).max(m.uncertainty).max(2e-6)));
                    }
                }
                Err(e) => rungs.push((format!("{name} NOT READ {e:?}"), prism(&rect(1.0, 1.0), &[], 1.0).unwrap(), 0.0)),
            }
        }
    }
    let r: f64 = std::env::var("FILLET_LADDER_R").ok().and_then(|x| x.parse().ok()).unwrap_or(1.0);
    if let Ok(part) = std::env::var("FILLET_LADDER_PART") {
        let (k, n) = part.split_once('/').map(|(a, b)| (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap())).unwrap();
        rungs = rungs.into_iter().skip(k).step_by(n).collect();
    }
    if let Ok(only) = std::env::var("FILLET_LADDER_ONLY") {
        rungs.retain(|x| x.0.contains(&only));
    }
    let mut wrong: Vec<String> = Vec::new();
    let mut text = String::new();
    let mut first: Option<String> = None;
    let mut total: BTreeMap<String, usize> = BTreeMap::new();
    // per gap: edges, bodies that have it, the first of them
    let mut gaps: BTreeMap<String, (usize, usize, String)> = BTreeMap::new();
    for (name, b, unc) in &rungs {
        if name.contains("NOT READ") {
            writeln!(text, "{name}").unwrap();
            continue;
        }
        let n = b.edges.len();
        let step = n.div_ceil(80).max(1);
        let t0 = std::time::Instant::now();
        let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
        let mut here = std::collections::BTreeSet::new();
        let (mut tried, mut cut) = (0, false);
        let mut known: BTreeMap<u32, String> = BTreeMap::new();
        for e in (0..n).step_by(step) {
            if t0.elapsed().as_secs_f64() > seconds {
                cut = true;
                break;
            }
            tried += 1;
            let k = if everything {
                if !known.contains_key(&(e as u32)) {
                    let (k, chain) = all(b, EdgeId(e as u32), r, *unc, name, &mut wrong);
                    known.extend(chain.iter().map(|x| (x.0, k.clone())));
                }
                known.get(&(e as u32)).cloned().unwrap_or_default()
            } else { match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fillet_edges(b, &[EdgeId(e as u32)], r))) {
                Ok(Ok(f)) => {
                    if f.warnings.is_empty() { "ok".to_string() } else { format!("ok+{:?}", f.warnings[0]).split([' ', '{']).next().unwrap().to_string() }
                }
                Ok(Err(x)) => format!("{x:?}").split([' ', '{', '(']).next().unwrap().to_string(),
                Err(_) => "PANIC".to_string(),
            } };
            if !k.starts_with("ok") && first.is_none() {
                first = Some(format!("{name}: edge {e}: {k}"));
            }
            if k == "EdgeKind" || everything && !k.starts_with("ok") && k != "EdgeSmooth" {
                let g = match (everything, k.as_str()) {
                    (false, _) => gap(b, e),
                    (_, "EdgeEndCrowded") => format!("{k}: {}", crowd(b, e)),
                    _ => format!("{k}: {}", gap(b, e)),
                };
                let x = gaps.entry(g.clone()).or_insert((0, 0, name.clone()));
                x.0 += 1;
                x.1 += here.insert(g) as usize;
            }
            *kinds.entry(k.clone()).or_default() += 1;
            *total.entry(k).or_default() += 1;
        }
        let k: Vec<String> = kinds.iter().map(|(k, c)| format!("{k} {c}")).collect();
        writeln!(text, "{name}\tfaces {}\tedges {n}\ttried {tried}{}\t{:.1}s\t{}", b.faces.len(), if cut { " (time)" } else { "" }, t0.elapsed().as_secs_f64(), k.join(", ")).unwrap();
        std::fs::write(&out, &text).unwrap();
    }
    writeln!(text, "FIRST REFUSAL\t{}", first.unwrap_or_default()).unwrap();
    let mut ranked: Vec<_> = gaps.into_iter().collect();
    ranked.sort_by_key(|g| std::cmp::Reverse(g.1 .0));
    for (g, (n, bodies, first)) in ranked {
        writeln!(text, "GAP\t{n}\tin {bodies} bodies\t{g}\tfirst: {first}").unwrap();
    }
    for w in &wrong {
        writeln!(text, "{w}").unwrap();
    }
    writeln!(text, "TOTAL\t{}", total.iter().map(|(k, c)| format!("{k} {c}")).collect::<Vec<_>>().join(", ")).unwrap();
    std::fs::write(&out, &text).unwrap();
}

/// one edge of a file with what lies round it: FILLET_ONE=<name>:<solid from 0>:<edge>[:<radius>]. With
/// FILLET_LADDER_DUMP=<dir> the body before and after is written there
#[test]
fn one_edge() {
    let Ok(one) = std::env::var("FILLET_ONE") else { return };
    let w: Vec<&str> = one.split(':').collect();
    let dirs = std::env::var("FILLET_LADDER_DIRS").unwrap();
    let p = dirs.split(':').flat_map(files).map(|x| x.1).find(|p| p.file_name().unwrap().to_string_lossy().starts_with(w[0])).unwrap();
    let m = read_step(&std::fs::read(&p).unwrap()).unwrap();
    let b = &m.solids[w[1].parse::<usize>().unwrap()].body;
    let (e, r) = (EdgeId(w[2].parse().unwrap()), w.get(3).map_or(1.0, |x| x.parse().unwrap()));
    println!("{p:?} gap {:e} uncertainty {:e}", m.max_gap, m.uncertainty);
    let chain = tangent_chain(b, e);
    println!("chain {chain:?}\nfillet {:?}", fillet_with(b, &[e], r, GENERAL_TOLERANCE, true).map(|m| (m.edges, m.fits, m.filleted.warnings)));
    if let Ok(dir) = std::env::var("FILLET_LADDER_DUMP") {
        std::fs::create_dir_all(&dir).unwrap();
        let unc = (2.0 * m.max_gap).max(m.uncertainty).max(2e-6);
        let after = fillet_with(b, &[e], r, GENERAL_TOLERANCE, true).map(|m| m.filleted.body);
        for (what, b) in [("before", Some(b)), ("after", after.as_ref().ok())] {
            if let Some(b) = b {
                println!("{what}: volume {:?}", b.volume_closed().map(|v| v.value));
                std::fs::write(format!("{dir}/{what}.step"), write_step(std::slice::from_ref(b), what, unc)).unwrap();
            }
        }
    }
    let short = |s: String| s.chars().take(230).collect::<String>();
    let v = |v: cadaster_kernel::VertexId| b.vertices[v.0 as usize].map(|x| (x * 1e4).round() / 1e4);
    let mut at: Vec<_> = chain.unwrap_or(vec![e]).iter().flat_map(|e| { let (x, y) = b.edge_ends(*e, false); [x, y] }).collect();
    at.sort();
    at.dedup();
    for x in at.iter().take(12) {
        println!("vertex {} {:?}", x.0, v(*x));
        for k in (0..b.edges.len() as u32).map(EdgeId) {
            let (p, q) = b.edge_ends(k, false);
            if p == *x || q == *x {
                let on: Vec<String> = b.faces.iter().enumerate().filter(|f| std::iter::once(&f.1.outer).chain(f.1.inner.iter()).flatten().any(|u| u.0 == k)).map(|(i, f)| short(format!("{i} {} {:?}", f.outward, f.surface))).collect();
                println!("  edge {} {} {:?} -> {:?}\n      {}", k.0, short(format!("{:?}", b.edges[k.0 as usize])).chars().take(60).collect::<String>(), v(p), v(q), on.join("\n      "));
            }
        }
    }
}
