// the ladder: a fillet of 1 mm on every edge, one edge at a time, of bodies from the simplest
// to the heaviest. FILLET_LADDER=<out file> switches it on; it never fails, it counts.
mod common;
use cadaster_kernel::{fillet_edges, prism, read_step, revolve, Body, Edge, EdgeId, FaceId, Outline, Surface};
use common::{circle, rect, square};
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

#[test]
fn ladder() {
    let Ok(out) = std::env::var("FILLET_LADDER") else { return };
    let mut rungs = made();
    for dir in std::env::var("FILLET_LADDER_DIRS").unwrap_or_default().split(':').filter(|d| !d.is_empty()) {
        for (size, p) in files(dir) {
            let name = format!("{} ({} kB)", p.file_name().unwrap().to_string_lossy(), size / 1024);
            match read_step(&std::fs::read(&p).unwrap()) {
                Ok(m) => {
                    let n = m.solids.len();
                    for (i, s) in m.solids.into_iter().enumerate().take(3) {
                        rungs.push((if n > 1 { format!("{name} solid {} of {n}", i + 1) } else { name.clone() }, s.body));
                    }
                }
                Err(e) => rungs.push((format!("{name} NOT READ {e:?}"), prism(&rect(1.0, 1.0), &[], 1.0).unwrap())),
            }
        }
    }
    let r: f64 = std::env::var("FILLET_LADDER_R").ok().and_then(|x| x.parse().ok()).unwrap_or(1.0);
    let mut text = String::new();
    let mut first: Option<String> = None;
    let mut total: BTreeMap<String, usize> = BTreeMap::new();
    // per gap: edges, bodies that have it, the first of them
    let mut gaps: BTreeMap<String, (usize, usize, String)> = BTreeMap::new();
    for (name, b) in &rungs {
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
        for e in (0..n).step_by(step) {
            if t0.elapsed().as_secs_f64() > 40.0 {
                cut = true;
                break;
            }
            tried += 1;
            let k = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fillet_edges(b, &[EdgeId(e as u32)], r))) {
                Ok(Ok(f)) => {
                    if f.warnings.is_empty() { "ok".to_string() } else { format!("ok+{:?}", f.warnings[0]).split([' ', '{']).next().unwrap().to_string() }
                }
                Ok(Err(x)) => format!("{x:?}").split([' ', '{', '(']).next().unwrap().to_string(),
                Err(_) => "PANIC".to_string(),
            };
            if !k.starts_with("ok") && first.is_none() {
                first = Some(format!("{name}: edge {e}: {k}"));
            }
            if k == "EdgeKind" {
                let g = gap(b, e);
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
    writeln!(text, "TOTAL\t{}", total.iter().map(|(k, c)| format!("{k} {c}")).collect::<Vec<_>>().join(", ")).unwrap();
    std::fs::write(&out, &text).unwrap();
}
