// corpus tool: cut a box out of a read part with the kernel's `combine` and write the part,
// the box and the result as STEP files for a judge.
// usage: step_boolean_try in.step out_prefix
use cadaster_kernel::{combine, prism, read_step, write_step, Combine, Outline};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&a[1]).expect("read");
    let m = read_step(&bytes).expect("refused");
    let body = &m.solids[0].body;
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    // the size from the mesh: a round part may have all its vertices in one plane
    let mesh = body.mesh_checked(0.1).expect("mesh");
    for v in &mesh.points {
        for i in 0..3 {
            lo[i] = lo[i].min(v[i]);
            hi[i] = hi[i].max(v[i]);
        }
    }
    let size: Vec<f64> = (0..3).map(|i| hi[i] - lo[i]).collect();
    // a box over one corner: 40 % of the size, sticking out by 10 %
    let (w, d, h) = (0.4 * size[0], 0.4 * size[1], 0.4 * size[2]);
    let tool = prism(&Outline::Path(vec![[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]]), &[], h).expect("box");
    let o = [lo[0] - 0.1 * size[0], lo[1] - 0.1 * size[1], lo[2] - 0.1 * size[2]];
    let tool = tool.placed(o, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).expect("place");
    std::fs::write(format!("{}_part.step", a[2]), write_step(&[body.clone()], "part", m.uncertainty)).unwrap();
    std::fs::write(format!("{}_box.step", a[2]), write_step(&[tool.clone()], "box", 1e-7)).unwrap();
    match combine(body, &tool, Combine::Cut) {
        Ok(r) => {
            std::fs::write(format!("{}_cut.step", a[2]), write_step(&[r.clone()], "cut", m.uncertainty)).unwrap();
            println!(
                "{{\"result\":\"ok\",\"check\":{},\"volume\":{:e},\"volume_checked\":\"{:?}\",\"faces\":{}}}",
                r.check().is_ok(),
                r.volume(),
                r.volume_checked(),
                r.faces.len()
            );
        }
        Err(e) => println!("{{\"result\":\"refused\",\"why\":\"{:?}\"}}", e),
    }
}
