// speed targets of block 1; prints `bench <name> <milliseconds>`

use cadaster_kernel::{prism, revolve, tapered, Body, FaceId, Outline, Side};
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

fn hexagon_prism(h: f64) -> Body {
    let r = 15.0 / (3.0f64.sqrt() / 2.0);
    let hex: Vec<[f64; 2]> = (0..6).map(|k| [r * (std::f64::consts::PI / 3.0 * k as f64).cos(), r * (std::f64::consts::PI / 3.0 * k as f64).sin()]).collect();
    prism(&Outline::Path(hex), &[], h).expect("hexagon")
}

// the STEP files of block 3 for the judge
fn write_block3() {
    let _ = std::fs::create_dir_all("/tmp/b3");
    let mut head = hexagon_prism(12.5);
    head.round_chamfer(FaceId(0), [0.0, 0.0], 28.0, 30.0).expect("head");
    let mut nut = {
        let r = 15.0 / (3.0f64.sqrt() / 2.0);
        let hex: Vec<[f64; 2]> = (0..6).map(|k| [r * (std::f64::consts::PI / 3.0 * k as f64).cos(), r * (std::f64::consts::PI / 3.0 * k as f64).sin()]).collect();
        prism(&Outline::Path(hex), &[Outline::Circle { center: [0.0, 0.0], radius: 10.0 }], 18.0).expect("nut")
    };
    nut.round_chamfer(FaceId(0), [0.0, 0.0], 28.0, 30.0).expect("nut top");
    nut.round_chamfer(FaceId(1), [0.0, 0.0], 28.0, 30.0).expect("nut bottom");
    let mut bolt = head.clone();
    let cap = bolt.boss(FaceId(1), &Outline::Circle { center: [0.0, 0.0], radius: 10.0 }, 60.0).expect("shank");
    bolt.round_chamfer(cap, [0.0, 0.0], 17.0, 45.0).expect("shank end");
    let washer = revolve(&[[10.5, 0.0], [17.5, 0.0], [18.5, 1.0], [18.5, 3.0], [10.5, 3.0]]).expect("washer");
    let sq = Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]]);
    let tsq = tapered(&sq, 10.0, 15.0).expect("tapered square");
    for (name, b) in [("head", &head), ("nut", &nut), ("bolt", &bolt), ("washer", &washer), ("tapered_square", &tsq)] {
        b.check().expect("closed");
        std::fs::write(format!("/tmp/b3/{}.step", name), b.step(name)).expect("write");
        eprintln!("volume b3_{} {:?} area {:?}", name, b.volume(), b.area());
    }
    eprintln!("bolt head volume {:.12}", head.volume());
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

    // block 3
    let hex = hexagon_prism(12.5);
    report("round_chamfer_hex", time_op(&hex, |b| b.round_chamfer(FaceId(0), [0.0, 0.0], 28.0, 30.0)));
    let profile: Vec<[f64; 2]> = (0..40).map(|k| {
        let a = std::f64::consts::TAU * k as f64 / 40.0;
        [30.0 + 20.0 * a.cos(), 20.0 * a.sin()]
    }).collect();
    report("revolve_40", time(2000, || revolve(&profile).unwrap()));
    report("boss_tapered_into_400", time_op(&body, |b| b.boss_tapered(FaceId(0), &round(), 10.0, 5.0)));
    write_block3();

    // block 4: the L sheet pulled 50, and a slot pocket into the 400 hole plate
    let l_sheet = Outline::Bent {
        start: [0.0, 0.0],
        sides: vec![
            Side::Line([16.0, 0.0]),
            Side::Arc { to: [20.0, 4.0], center: [16.0, 4.0], ccw: true },
            Side::Line([20.0, 30.0]),
            Side::Line([18.0, 30.0]),
            Side::Line([18.0, 4.0]),
            Side::Arc { to: [16.0, 2.0], center: [16.0, 4.0], ccw: false },
            Side::Line([0.0, 2.0]),
            Side::Line([0.0, 0.0]),
        ],
    };
    report("prism_l_sheet", time(2000, || prism(&l_sheet, &[], 50.0).unwrap()));
    let slot = Outline::Bent {
        start: [215.0, 105.0],
        sides: vec![
            Side::Line([225.0, 105.0]),
            Side::Arc { to: [225.0, 95.0], center: [225.0, 100.0], ccw: false },
            Side::Line([215.0, 95.0]),
            Side::Arc { to: [215.0, 105.0], center: [215.0, 100.0], ccw: false },
        ],
    };
    report("pocket_slot_into_400", time_op(&body, |b| b.pocket(FaceId(0), &slot, 3.0)));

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
