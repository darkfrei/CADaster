mod common;
use cadaster_kernel::*;
use common::*;
fn l_sheet() -> Outline {
    let line = |x: f64, y: f64| Side::Line([x, y]);
    let arc = |to: [f64; 2], center: [f64; 2], ccw: bool| Side::Arc { to, center, ccw };
    Outline::Bent { start: [0.0, 0.0], sides: vec![line(16.0, 0.0), arc([20.0, 4.0], [16.0, 4.0], true), line(20.0, 30.0), line(18.0, 30.0), line(18.0, 4.0), arc([16.0, 2.0], [16.0, 4.0], false), line(0.0, 2.0), line(0.0, 0.0)] }
}
#[test]
fn others() {
    let _ = std::fs::create_dir_all("/tmp/b7/other");
    let sq = Outline::Path(vec![[-20.0, -20.0], [20.0, -20.0], [20.0, 20.0], [-20.0, 20.0]]);
    let cs = [[0.0, 6.0], [2.0, 3.0], [40.0, 3.0]];
    let cases: Vec<(&str, Body, [f64;3], [f64;3], Vec<[f64;2]>)> = vec![
        ("sheet_cs", prism(&l_sheet(), &[], 50.0).unwrap(), [10.0, 20.0, 25.0], [1.0,0.0,0.0], vec![[8.0,6.0],[10.0,3.0],[30.0,3.0]]),
        ("sheet_flat_tilt", prism(&l_sheet(), &[], 50.0).unwrap(), [8.0, 1.0, 25.0], [0.0,1.0,0.0], vec![[-3.0,3.0],[3.0,3.0]]),
        ("tapered_z", tapered(&rect(60.0, 40.0), 30.0, 10.0).unwrap(), [30.0, 20.0, 30.0], [0.0,0.0,-1.0], cs.to_vec()),
        ("twisted_z", twisted(&sq, &[], 30.0, 45.0).unwrap(), [0.0, 0.0, 30.0], [0.0,0.0,-1.0], vec![[0.0, 6.0], [3.0, 3.0], [40.0, 3.0]]),
        ("twisted_tilt", twisted(&sq, &[], 30.0, 45.0).unwrap(), [0.0, 0.0, 30.0], [0.2,0.0,-1.0], vec![[-5.0, 3.0], [40.0, 3.0]]),
        ("revolve_z", revolve(&[[0.0, 0.0], [20.0, 0.0], [20.0, 30.0], [0.0, 30.0]]).unwrap(), [0.0, 0.0, 30.0], [0.0,0.0,-1.0], vec![[0.0, 6.0], [3.0, 3.0], [15.0, 3.0], [15.0,6.0],[40.0,6.0]]),
    ];
    for (name, mut b, o, d, p) in cases {
        let v0 = b.volume();
        let r = b.bore(o, d, &p);
        println!("{} {:?} vol {} -> {}", name, r, v0, b.volume());
        if r.is_ok() { b.check().unwrap(); let m = b.mesh(0.05); assert_closed(&m); std::fs::write(format!("/tmp/b7/other/{}.step", name), b.step(name)).unwrap(); }
    }
}
