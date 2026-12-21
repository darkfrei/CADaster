// corpus tool: read a STEP file with the kernel and write it back.
// usage: step_roundtrip parse <in.step>          -> one JSON line: Part 21 text only
//        step_roundtrip read <in.step> [out.step] -> one JSON line; writes the file when read
use std::io::Write;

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
            let faces: usize = m.solids.iter().map(|s| s.body.faces.len()).sum();
            let checks = m.solids.iter().all(|s| s.body.check().is_ok());
            if a.len() > 3 {
                let bodies: Vec<cadaster_kernel::Body> = m.solids.iter().map(|s| s.body.clone()).collect();
                let text = cadaster_kernel::write_step(&bodies, "roundtrip", m.uncertainty);
                let mut f = std::fs::File::create(&a[3]).expect("cannot write the output file");
                f.write_all(text.as_bytes()).expect("cannot write the output file");
            }
            println!(
                "{{\"ok\":true,\"entities\":{},\"solids\":{},\"faces\":{},\"check\":{},\"uncertainty\":{:e},\"max_gap\":{:e},\"sec\":{:.3}}}",
                m.entities,
                m.solids.len(),
                faces,
                checks,
                m.uncertainty,
                m.max_gap,
                t0.elapsed().as_secs_f64()
            );
        }
    }
}
