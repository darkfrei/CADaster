// corpus tool: the volume of the kernel's mesh of every part of a STEP file at a chord,
// beside the reader's exact volume (a third opinion when two volumes disagree)
// usage: step_mesh_volume in.step chord
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&a[1]).expect("read");
    let chord: f64 = a[2].parse().expect("chord");
    let t = cadaster_kernel::read_step_tree(&bytes).expect("refused");
    for (k, p) in t.parts.iter().enumerate() {
        let m = p.body.mesh_checked(chord).unwrap();
        let mut vol = 0.0;
        for tri in &m.triangles {
            let (a, b, c) = (m.points[tri[0] as usize], m.points[tri[1] as usize], m.points[tri[2] as usize]);
            vol += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
        }
        println!("part {} exact {:.9} mesh {:.9} kernel {:.9}", k, p.volume, vol, p.body.volume());
        // with a third word "faces": every face where the kernel's measure and the mesh differ
        if a.len() > 3 {
            let mut per = vec![0.0; p.body.faces.len()];
            for (ti, tri) in m.triangles.iter().enumerate() {
                let (a, b, c) = (m.points[tri[0] as usize], m.points[tri[1] as usize], m.points[tri[2] as usize]);
                per[m.face_of[ti] as usize] += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
            }
            for (fi, f) in p.body.faces.iter().enumerate() {
                let mut one = p.body.clone();
                one.faces = vec![f.clone()];
                let kv = one.volume();
                if (kv - per[fi]).abs() > 1e-3 * (1.0 + kv.abs()) {
                    let kinds: Vec<String> = std::iter::once(&f.outer).chain(f.inner.iter()).flatten().map(|(e, _)| format!("{:?}", p.body.edges[e.0 as usize]).split(' ').next().unwrap_or("").to_string()).collect();
                    println!("  face {} (#{}) kernel {:.6} mesh {:.6} surface {:?} edges {:?}", fi, p.faces[fi], kv, per[fi], format!("{:?}", f.surface).split(' ').next().unwrap_or(""), kinds);
                }
            }
        }
    }
}
