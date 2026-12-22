// corpus tool: for one STEP file, the faces whose own measures are refused or odd: number in the file,
// kind, edges, volume flux error.
// usage: step_face_probe in.step
use cadaster_kernel::{read_step_tree, Body, Surface};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t = read_step_tree(&std::fs::read(&a[1]).expect("read")).unwrap_or_else(|e| panic!("{}", e));
    for (k, p) in t.parts.iter().enumerate() {
        println!("part {} faces {} volume {:?} area {:?} closed {:?}", k, p.body.faces.len(), p.body.volume_measured(), p.body.area_measured(), p.body.volume_closed());
        let mut slow = Vec::new();
        for (i, f) in p.body.faces.iter().enumerate() {
            let mut one: Body = p.body.clone();
            one.faces = vec![f.clone()];
            let t0 = std::time::Instant::now();
            let v = one.volume_measured();
            let t1 = t0.elapsed().as_secs_f64();
            let s = one.area_measured();
            slow.push((t1, t0.elapsed().as_secs_f64() - t1, p.faces[i], std::iter::once(&f.outer).chain(&f.inner).map(|l| l.len()).sum::<usize>()));
            let bad = match (&v, &s) {
                (Ok(v), Ok(s)) => v.error > 1e-10 * p.volume || s.error > 1e-7 || v.closing > 1e-3 * p.volume,
                _ => true,
            };
            if bad || a.get(2).is_some_and(|x| x == &p.faces[i].to_string()) {
                let kinds: Vec<String> = std::iter::once(&f.outer).chain(&f.inner).flatten().map(|(e, _)| format!("#{} {}", p.edges[e.0 as usize], format!("{:?}", p.body.edges[e.0 as usize]).split(' ').next().unwrap_or(""))).collect();
                let kind = match &f.surface {
                    Surface::Spline(s) => format!("Spline {:?} {}x{} weights {}", s.degree, s.points.len() / s.nv, s.nv, s.weights.is_some()),
                    s => format!("{:?}", s),
                };
                if a.len() > 2 {
                    for (e, _) in std::iter::once(&f.outer).chain(&f.inner).flatten() {
                        println!("    {} {:?} {:?}", p.edges[e.0 as usize], p.body.edge_ends(*e, false), p.body.edges[e.0 as usize]);
                    }
                }
                println!("  face {} #{} {} volume {:?} area {:?} edges {:?}", i, p.faces[i], kind, v, s, kinds);
            }
        }
        slow.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("  slowest (volume s, area s, face, edges): {:?} all {:.2}", &slow[..slow.len().min(5)], slow.iter().map(|x| x.0).sum::<f64>());
    }
}
