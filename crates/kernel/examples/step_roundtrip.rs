// corpus tool: read a STEP file with the kernel and write it back.
// usage: step_roundtrip parse <in.step>          -> one JSON line: Part 21 text only
//        step_roundtrip read <in.step> [out.step] -> one JSON line; writes the file when read
use std::io::Write;

// processor time of this thread in seconds (Linux; else the clock): a busy machine does not count
fn cpu(start: std::time::Instant) -> f64 {
    let own = std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|t| t.split(' ').next().and_then(|x| x.parse::<f64>().ok()));
    own.map_or(start.elapsed().as_secs_f64(), |ns| ns * 1e-9)
}

fn esc(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '"' => "\\\"".to_string(),
            '\\' => "\\\\".to_string(),
            c if (c as u32) < 32 => " ".to_string(),
            c => c.to_string(),
        })
        .collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 {
        eprintln!("usage: step_roundtrip parse|read in.step [out.step]");
        std::process::exit(2);
    }
    let bytes = match std::fs::read(&a[2]) {
        Ok(b) => b,
        Err(e) => {
            println!("{{\"ok\":false,\"stage\":\"io\",\"why\":\"{}\"}}", esc(&e.to_string()));
            return;
        }
    };
    let t0 = std::time::Instant::now();
    let c0 = cpu(t0);
    if a[1] == "parse" {
        match cadaster_kernel::parse_step(&bytes) {
            Ok(n) => println!("{{\"ok\":true,\"entities\":{},\"sec\":{:.3}}}", n, t0.elapsed().as_secs_f64()),
            Err(r) => println!("{{\"ok\":false,\"stage\":\"parse\",\"why\":\"{}\"}}", esc(&r.to_string())),
        }
        return;
    }
    match cadaster_kernel::read_step(&bytes) {
        Err(r) => println!(
            "{{\"ok\":false,\"stage\":\"read\",\"kind\":\"{}\",\"entity\":{},\"why\":\"{}\"}}",
            esc(&r.kind),
            r.entity.map(|e| e.to_string()).unwrap_or("null".into()),
            esc(&r.to_string())
        ),
        Ok(m) => {
            // the reading alone, in processor time; `sec` below is with every measure this tool takes
            let read_sec = cpu(t0) - c0;
            let faces: usize = m.solids.iter().map(|s| s.body.faces.len()).sum();
            let checks = m.solids.iter().all(|s| s.body.check().is_ok());
            if a.len() > 3 {
                let bodies: Vec<cadaster_kernel::Body> = m.solids.iter().map(|s| s.body.clone()).collect();
                let text = cadaster_kernel::write_step(&bodies, "roundtrip", m.uncertainty);
                let mut f = std::fs::File::create(&a[3]).expect("cannot write the output file");
                f.write_all(text.as_bytes()).expect("cannot write the output file");
            }
            // the structured reading, flattened, must give the same solids at the same places
            let (tree_ok, extra) = match cadaster_kernel::read_step_tree(&bytes) {
                Err(r) => (false, format!(",\"tree_error\":\"{}\"", esc(&r.to_string()))),
                Ok(t) => {
                    let boxes = |list: Vec<(u64, &cadaster_kernel::Body)>| -> Vec<(u64, [f64; 6])> {
                        let mut v: Vec<(u64, [f64; 6])> = list.iter().map(|(b, body)| (*b, bbox(body))).collect();
                        v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                        v
                    };
                    let placed = t.placed_bodies();
                    let flat_t: Vec<(u64, &cadaster_kernel::Body)> = t.flatten().iter().zip(placed.iter()).map(|((p, _), b)| (t.parts[*p].brep, b)).collect();
                    let flat_m: Vec<(u64, &cadaster_kernel::Body)> = m.solids.iter().map(|s| (s.brep, &s.body)).collect();
                    let (a, b) = (boxes(flat_t), boxes(flat_m));
                    let same = a.len() == b.len()
                        && a.iter().zip(b.iter()).all(|(x, y)| x.0 == y.0 && x.1.iter().zip(y.1.iter()).all(|(p, q)| (p - q).abs() <= 1e-9 * (1.0 + q.abs())));
                    let vol: f64 = t.flatten().iter().map(|(p, _)| t.parts[*p].volume).sum();
                    let colours = t.parts.iter().filter(|p| p.colour.is_some()).count();
                    let face_colours: usize = t.parts.iter().map(|p| p.face_colours.len()).sum();
                    let seams: usize = t.parts.iter().map(|p| p.seams.len()).sum();
                    // faces that still use an edge twice (a seam the reader kept)
                    let kept: usize = t
                        .parts
                        .iter()
                        .map(|p| {
                            p.body
                                .faces
                                .iter()
                                .filter(|f| {
                                    let mut es: Vec<u32> = std::iter::once(&f.outer).chain(f.inner.iter()).flatten().map(|x| x.0 .0).collect();
                                    let n = es.len();
                                    es.sort_unstable();
                                    es.dedup();
                                    es.len() != n
                                })
                                .count()
                        })
                        .sum();
                    let kernel_volume: f64 = m.solids.iter().map(|s| s.body.volume()).sum();
                    // the checked volume of every part: refused?, against the reader's, and errors
                    let (mut refused, mut apart, mut quad, mut closing) = (0, 0.0f64, 0.0f64, 0.0f64);
                    // the volume with the slits closed by strips, over all uses
                    let shut: Vec<Option<cadaster_kernel::ClosedVolume>> = t.parts.iter().map(|p| p.body.volume_closed().ok()).collect();
                    let sum = |f: &dyn Fn(&cadaster_kernel::ClosedVolume) -> f64| -> f64 { t.flatten().iter().map(|(p, _)| shut[*p].as_ref().map_or(f64::NAN, f)).sum() };
                    let (cv, cs) = (sum(&|c| c.value), sum(&|c| c.strip_area));
                    // the areas: largest relative error estimate, parts over the limit of 1e-9
                    let areas: Vec<cadaster_kernel::Measured> = t.parts.iter().filter_map(|p| p.body.area_measured().ok()).collect();
                    let worst = areas.iter().map(|m| m.error / m.value).fold(0.0, f64::max);
                    let over = areas.iter().filter(|m| m.error > 1e-9 * m.value).count();
                    let patches = t.parts.iter().flat_map(|p| &p.body.faces).filter(|f| matches!(f.surface, cadaster_kernel::Surface::Spline(_))).count();
                    let area_text = format!(",\"area_err\":{:e},\"area_over\":{},\"areas\":{},\"spline_faces\":{}", worst, over, areas.len(), patches);
                    let extra = if cv.is_finite() { format!(",\"closed_volume\":{:e},\"strip_area\":{:e}{}", cv, cs, area_text) } else { area_text };
                    for p in &t.parts {
                        match p.body.volume_measured() {
                            Ok(m) => {
                                refused += p.body.volume_checked().is_err() as i32;
                                apart = apart.max(((m.value - p.volume) / p.volume).abs());
                                quad = quad.max(m.error / m.value);
                                closing = closing.max(m.closing / m.value);
                            }
                            Err(_) => refused += 1,
                        }
                    }
                    let splines = t.parts.iter().flat_map(|p| p.body.edges.iter()).filter(|e| matches!(e, cadaster_kernel::Edge::Spline { .. })).count();
                    let rules = t.parts.iter().flat_map(|p| p.body.edges.iter()).filter(|e| matches!(e, cadaster_kernel::Edge::Spline { meet: Some(_), .. })).count();
                    // the kernel's mesh of every part: closed? its volume against the exact one
                    let mut mesh_closed = true;
                    let mut mesh_worst: f64 = 0.0;
                    for p in &t.parts {
                        let mesh = p.body.mesh(0.01);
                        let mut und: std::collections::HashMap<(u32, u32), i32> = std::collections::HashMap::new();
                        let mut vol = 0.0;
                        for tri in &mesh.triangles {
                            for k in 0..3 {
                                let (a, b) = (tri[k], tri[(k + 1) % 3]);
                                *und.entry((a.min(b), a.max(b))).or_insert(0) += if a < b { 1 } else { -1 };
                            }
                            let (a, b, c) = (mesh.points[tri[0] as usize], mesh.points[tri[1] as usize], mesh.points[tri[2] as usize]);
                            vol += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
                        }
                        if mesh.triangles.is_empty() || und.values().any(|&v| v != 0) {
                            mesh_closed = false;
                        }
                        mesh_worst = mesh_worst.max(((vol - p.volume) / p.volume).abs());
                    }
                    let conics: Vec<String> = ["ellipse", "hyperbola", "parabola"]
                        .iter()
                        .map(|k| format!("{}:{}", k, t.parts.iter().map(|p| p.spline_conics.iter().filter(|c| c.1 == *k).count()).sum::<usize>()))
                        .collect();
                    let ellipse_edges: usize = t.parts.iter().map(|p| p.body.edges.iter().filter(|e| matches!(e, cadaster_kernel::Edge::Ellipse { .. } | cadaster_kernel::Edge::EllipseArc { .. })).count()).sum();
                    let unused: Vec<String> = t.unused.iter().map(|(k, n)| format!("{} x{}", k, n)).collect();
                    (
                        same,
                        format!(
                            ",\"parts\":{},\"nodes\":{},\"own_volume\":{:e},\"part_colours\":{},\"face_colours\":{},\"seams_joined\":{},\"seams_kept\":{},\"kernel_volume\":{:e},\"mesh_closed\":{},\"mesh_vol_rel\":{:e},\"spline_conics\":\"{}\",\"ellipse_edges\":{},\"spline_edges\":{},\"spline_rules\":{},\"checked_refused\":{},\"checked_apart\":{:e},\"quad_err\":{:e},\"closing\":{:e},\"unused\":\"{}\"{}",
                            t.parts.len(),
                            t.nodes.len(),
                            vol,
                            colours,
                            face_colours,
                            seams,
                            kept,
                            kernel_volume,
                            mesh_closed,
                            mesh_worst,
                            conics.join(" "),
                            ellipse_edges,
                            splines,
                            rules,
                            refused,
                            apart,
                            quad,
                            closing,
                            esc(&unused.join(", ")),
                            extra
                        ),
                    )
                }
            };
            println!(
                "{{\"ok\":true,\"entities\":{},\"solids\":{},\"faces\":{},\"check\":{},\"tree_ok\":{},\"uncertainty\":{:e},\"max_gap\":{:e},\"read_sec\":{:.3},\"sec\":{:.3}{}}}",
                m.entities,
                m.solids.len(),
                faces,
                checks,
                tree_ok,
                m.uncertainty,
                m.max_gap,
                read_sec,
                t0.elapsed().as_secs_f64(),
                extra
            );
        }
    }
}

fn bbox(b: &cadaster_kernel::Body) -> [f64; 6] {
    let mut r = [f64::MAX, f64::MAX, f64::MAX, f64::MIN, f64::MIN, f64::MIN];
    for p in &b.vertices {
        for i in 0..3 {
            r[i] = r[i].min(p[i]);
            r[i + 3] = r[i + 3].max(p[i]);
        }
    }
    r
}
