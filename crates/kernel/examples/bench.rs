// speed targets of block 1; prints `bench <name> <milliseconds>`

use cadaster_kernel::{prism, Body, FaceId, Outline};
use std::hint::black_box;
use std::time::Instant;

fn rect(w: f64, h: f64) -> Outline {
    Outline::Path(vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]])
}

fn grid_holes(nx: usize, ny: usize) -> Vec<Outline> {
    let mut v = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            v.push(Outline::Circle { center: [10.0 + 10.0 * i as f64, 5.0 + 10.0 * j as f64], radius: 3.0 });
        }
    }
    v
}

// average milliseconds of `f` over `reps` runs
fn time<T>(reps: u32, mut f: impl FnMut() -> T) -> f64 {
    let start = Instant::now();
    for _ in 0..reps {
        black_box(f());
    }
    start.elapsed().as_secs_f64() * 1000.0 / reps as f64
}

fn report(name: &str, ms: f64) {
    println!("bench {} {:.4}", name, ms);
}

fn l_shape() -> Body {
    let path = vec![[0.0, 0.0], [60.0, 0.0], [60.0, 20.0], [40.0, 20.0], [40.0, 40.0], [0.0, 40.0]];
    let holes = [
        Outline::Circle { center: [20.0, 30.0], radius: 4.0 },
        Outline::Path(vec![[44.0, 6.0], [50.0, 6.0], [50.0, 12.0], [44.0, 12.0]]),
    ];
    prism(&Outline::Path(path), &holes, 10.0).expect("l shape")
}

fn round() -> Outline {
    Outline::Circle { center: [220.0, 100.0], radius: 5.0 }
}

// average milliseconds of one operation on a fresh copy of `body`
fn time_op(body: &Body, op: impl Fn(&mut Body) -> Result<FaceId, cadaster_kernel::Refusal>) -> f64 {
    let mut total = 0.0;
    for _ in 0..200 {
        let mut b = body.clone();
        let t = Instant::now();
        black_box(op(&mut b).unwrap());
        total += t.elapsed().as_secs_f64() * 1000.0;
    }
    total / 200.0
}

// the bolt (hexagon 30 across flats, shank r = 10) and the plate with two pockets
fn bolt() -> Body {
    let r = 15.0 / (3.0f64.sqrt() / 2.0);
    let hex = (0..6).map(|k| [r * (std::f64::consts::PI / 3.0 * k as f64).cos(), r * (std::f64::consts::PI / 3.0 * k as f64).sin()]);
    let mut b = prism(&Outline::Path(hex.collect()), &[], 12.5).expect("hexagon");
    b.boss(FaceId(0), &Outline::Circle { center: [0.0, 0.0], radius: 10.0 }, 60.0).expect("shank");
    b
}

fn pocket_plate() -> Body {
    let mut b = prism(&rect(60.0, 40.0), &[], 10.0).expect("plate");
    b.pocket(FaceId(0), &Outline::Circle { center: [20.0, 20.0], radius: 8.0 }, 4.0).expect("round");
    let sq = Outline::Path(vec![[40.0, 15.0], [50.0, 15.0], [50.0, 25.0], [40.0, 25.0]]);
    b.pocket(FaceId(0), &sq, 3.0).expect("square");
    b
}

fn main() {
    let outer = rect(240.0, 200.0);
    let holes = grid_holes(20, 20);
    report("prism_400", time(20, || prism(&outer, &holes, 10.0).unwrap()));
    let big = rect(440.0, 400.0);
    let holes_big = grid_holes(40, 40);
    report("prism_1600", time(20, || prism(&big, &holes_big, 10.0).unwrap()));

    let body = prism(&outer, &holes, 10.0).unwrap();
    let mut total = 0.0;
    for _ in 0..200 {
        let mut b = body.clone();
        let t = Instant::now();
        black_box(b.through_hole([220.0, 100.0], 5.0).unwrap());
        total += t.elapsed().as_secs_f64() * 1000.0;
    }
    report("hole_into_400", total / 200.0);

    let mut after = body.clone();
    after.through_hole([220.0, 100.0], 5.0).unwrap();
    after.check().expect("closed");
    report("mesh_400", time(10, || body.mesh(0.05)));
    report("step_400", time(20, || body.step("plate")));
    report("volume_400", time(2000, || body.volume()));

    report("boss_into_400", time_op(&body, |b| b.boss(FaceId(0), &round(), 10.0)));
    report("pocket_into_400", time_op(&body, |b| b.pocket(FaceId(0), &round(), 3.0)));

    std::fs::write("/tmp/kernel_400.step", after.step("plate400")).expect("write 400");
    let l = l_shape();
    l.check().expect("closed");
    std::fs::write("/tmp/kernel_l.step", l.step("lshape")).expect("write l");
    let (bolt, plate) = (bolt(), pocket_plate());
    bolt.check().expect("bolt closed");
    plate.check().expect("plate closed");
    std::fs::write("/tmp/kernel_bolt.step", bolt.step("bolt")).expect("write bolt");
    std::fs::write("/tmp/kernel_pockets.step", plate.step("pockets")).expect("write pockets");
    eprintln!("volume kernel_bolt {:?}", bolt.volume());
    eprintln!("volume kernel_pockets {:?}", plate.volume());
    eprintln!("volume kernel_400 {:?}", after.volume());
    eprintln!("volume kernel_l {:?}", l.volume());
}
