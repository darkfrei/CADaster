//! which exact surfaces an STL file is made of:   cargo run --profile work --example mesh_surfaces -- file.stl [bend]
use cadaster_kernel::{find_surfaces, read_stl, recognise_stages::shortest_numbers, Surface, SurfaceAsk};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = shortest_numbers(&read_stl(&std::fs::read(&a[1]).unwrap()).unwrap());
    let t0 = std::time::Instant::now();
    let r = find_surfaces(&net, &SurfaceAsk { within: a.get(3).and_then(|w| w.parse().ok()), bend_deg: a.get(2).map_or(40.0, |b| b.parse().unwrap()) });
    println!("{} triangles, {} patches, {:.2} s, {:?}", net.triangles.len(), r.patches.len(), t0.elapsed().as_secs_f64(), r.noise);
    let kind = |s: &Option<Surface>| match s { None => "free", Some(Surface::Plane { .. }) => "plane", Some(Surface::Cylinder { .. }) => "cylinder", Some(Surface::Cone { .. }) => "cone", Some(Surface::Sphere { .. }) => "sphere", _ => "torus" };
    let all: f64 = r.patches.iter().map(|p| p.area).sum();
    for k in ["plane", "cylinder", "cone", "sphere", "torus", "free"] {
        let l: Vec<f64> = r.patches.iter().filter(|p| kind(&p.surface) == k).map(|p| p.area).collect();
        println!("{k:9} {:5} patches {:6.2} %", l.len(), 100.0 * l.iter().sum::<f64>() / all);
    }
    for p in r.patches.iter().take(30) {
        println!("{:9} {:8.1} mm2 {:6} triangles most {:.5} mean {:.5} {:?}", kind(&p.surface), p.area, p.triangles, p.most, p.mean, p.surface);
    }
}
