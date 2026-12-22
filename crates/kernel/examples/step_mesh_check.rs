// corpus tool: the general mesher (`Body::mesh_checked`) and the old one (`Body::mesh`) on
// every part of a STEP file: closed?, volume against the exact one at three chords,
// triangles, worst shape, time. One JSON line.
// usage: step_mesh_check in.step
use cadaster_kernel::{read_step_tree, Mesh};

// (closed, signed volume, worst aspect, 99th percentile aspect); aspect = longest side over
// the smallest height (1.15 for an equilateral triangle)
fn stats(m: &Mesh) -> (bool, f64, f64, f64) {
    let mut und: std::collections::HashMap<(u32, u32), (i32, i32)> = std::collections::HashMap::new();
    let mut vol = 0.0;
    let mut asp: Vec<f64> = Vec::with_capacity(m.triangles.len());
    for t in &m.triangles {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let e = und.entry((a.min(b), a.max(b))).or_insert((0, 0));
            if a < b {
                e.0 += 1;
            } else {
                e.1 += 1;
            }
        }
        let (a, b, c) = (m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        vol += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
        let d = |p: [f64; 3], q: [f64; 3]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
        let (x, y, z) = (d(a, b), d(b, c), d(c, a));
        let s = (x + y + z) / 2.0;
        let area = (s * (s - x) * (s - y) * (s - z)).max(0.0).sqrt();
        let l = x.max(y).max(z);
        asp.push(if area > 0.0 { l * l / (2.0 * area) } else { f64::INFINITY });
    }
    let closed = !m.triangles.is_empty() && und.values().all(|&(f, r)| f == 1 && r == 1);
    asp.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let worst = asp.last().copied().unwrap_or(0.0);
    let p99 = asp.get(asp.len() * 99 / 100).copied().unwrap_or(0.0);
    (closed, vol, worst, p99)
}

// processor time of this thread in ms (Linux; else 0)
fn cpu() -> f64 {
    let own = std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|t| t.split(' ').next().and_then(|x| x.parse::<f64>().ok()));
    own.unwrap_or(0.0) * 1e-6
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&a[1]).expect("read");
    let t = read_step_tree(&bytes).expect("refused");
    // a second word: the part of its own radius a round face's chord may be (default: MESH_REL)
    let relf: f64 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(cadaster_kernel::MESH_REL);
    // the app's default chord: 0.0004 of the size, at least 0.005 mm
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in &t.parts {
        for v in &p.body.vertices {
            for i in 0..3 {
                lo[i] = lo[i].min(v[i]);
                hi[i] = hi[i].max(v[i]);
            }
        }
    }
    let size = ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt();
    let chord = (0.0004 * size).max(0.005);
    let exact: f64 = t.parts.iter().map(|p| p.volume).sum();
    if std::env::var_os("WORST").is_some() {
        worst_triangle(&t, chord);
    }
    // spline faces are dear: a smaller step from chord to chord
    let step = if t.parts.iter().flat_map(|p| &p.body.faces).any(|f| matches!(f.surface, cadaster_kernel::Surface::Spline(_))) { 3.0 } else { 10.0f64 };
    let mut out = format!("{{\"chord\":{:e},\"exact\":{:e}", chord, exact);
    for (name, new) in [("new", true), ("old", false)] {
        let mut closed = true;
        let mut refused = 0;
        let mut rel = Vec::new();
        let (mut tris, mut worst, mut p99) = (0usize, 0.0f64, 0.0f64);
        let t0 = cpu();
        let mut ms = 0.0;
        for (k, c) in [chord, chord / step, chord / step / step].iter().enumerate() {
            if k > 0 && !new {
                break;
            }
            let mut v = 0.0;
            for p in &t.parts {
                let m = if new {
                    match p.body.mesh_checked_rel(*c, relf / step.powi(k as i32)) {
                        Ok(m) => m,
                        Err(_) => {
                            refused += 1;
                            continue;
                        }
                    }
                } else {
                    p.body.mesh(*c)
                };
                let (cl, vol, w, q) = stats(&m);
                if k == 0 {
                    closed &= cl;
                    tris += m.triangles.len();
                    worst = worst.max(w);
                    p99 = p99.max(q);
                }
                v += vol;
            }
            if k == 0 {
                ms = cpu() - t0;
            }
            rel.push((v - exact) / exact);
        }
        out.push_str(&format!(
            ",\"{n}_closed\":{},\"{n}_refused\":{},\"{n}_rel\":[{}],\"{n}_tris\":{},\"{n}_worst\":{:e},\"{n}_p99\":{:e},\"{n}_ms\":{:.1}",
            closed && refused == 0,
            refused,
            rel.iter().map(|x| format!("{:e}", x)).collect::<Vec<_>>().join(","),
            tris,
            if worst.is_finite() { worst } else { 1e300 },
            if p99.is_finite() { p99 } else { 1e300 },
            ms,
            n = name
        ));
    }
    // the lighter mesh for a moving picture
    let t0 = cpu();
    let (mut tris, mut closed, mut v) = (0, true, 0.0);
    for p in &t.parts {
        match p.body.mesh_checked_coarse(chord, relf, cadaster_kernel::MESH_BULGE_COARSE) {
            Ok(m) => {
                let s = stats(&m);
                tris += m.triangles.len();
                closed &= s.0;
                v += s.1;
            }
            Err(_) => closed = false,
        }
    }
    out.push_str(&format!(",\"coarse_closed\":{},\"coarse_tris\":{},\"coarse_rel\":{:e},\"coarse_ms\":{:.1}", closed, tris, (v - exact) / exact, cpu() - t0));
    out.push('}');
    println!("{}", out);
}

// with the environment variable WORST set: the face kind and points of the worst triangle
#[allow(dead_code)]
pub fn worst_triangle(t: &cadaster_kernel::StepTree, chord: f64) {
    for p in &t.parts {
        let Ok(m) = p.body.mesh_checked(chord) else { continue };
        let mut best = (0.0, 0usize);
        for (k, tr) in m.triangles.iter().enumerate() {
            let (a, b, c) = (m.points[tr[0] as usize], m.points[tr[1] as usize], m.points[tr[2] as usize]);
            let d = |p: [f64; 3], q: [f64; 3]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
            let (x, y, z) = (d(a, b), d(b, c), d(c, a));
            let s = (x + y + z) / 2.0;
            let area = (s * (s - x) * (s - y) * (s - z)).max(0.0).sqrt();
            let l = x.max(y).max(z);
            let asp = l * l / (2.0 * area);
            if asp > best.0 {
                best = (asp, k);
            }
        }
        // edges not used exactly twice, once each way
        let mut und: std::collections::HashMap<(u32, u32), Vec<(u32, bool)>> = std::collections::HashMap::new();
        for (k, t) in m.triangles.iter().enumerate() {
            for i in 0..3 {
                let (a, b) = (t[i], t[(i + 1) % 3]);
                und.entry((a.min(b), a.max(b))).or_default().push((m.face_of[k], a < b));
            }
        }
        for (e, u) in und.iter().filter(|(_, u)| u.len() != 2 || u[0].1 == u[1].1) {
            let kinds: Vec<String> = u.iter().map(|x| format!("{}:{}", x.0, format!("{:?}", p.body.faces[x.0 as usize].surface).split(' ').next().unwrap_or("").to_string())).collect();
            eprintln!("bad edge {:?} {:?} {:?} faces {:?}", e, m.points[e.0 as usize], m.points[e.1 as usize], kinds);
        }
        let tr = m.triangles[best.1];
        let f = m.face_of[best.1] as usize;
        eprintln!("aspect {:.1} face {} {:?} points {:?} {:?} {:?} ids {:?} (vertices {})", best.0, f, format!("{:?}", p.body.faces[f].surface).split(' ').next(), m.points[tr[0] as usize], m.points[tr[1] as usize], m.points[tr[2] as usize], tr, p.body.vertices.len());
    }
}
