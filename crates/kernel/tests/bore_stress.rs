mod common;
use cadaster_kernel::*;
use common::*;
use std::f64::consts::PI;
fn frustum(h: f64, r0: f64, r1: f64) -> f64 { PI * h * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0 }
fn interval(o: [f64;3], d: [f64;3], lo: [f64;3], hi: [f64;3]) -> Option<(f64, f64)> {
    let (mut a, mut b) = (f64::MIN, f64::MAX);
    for i in 0..3 {
        if d[i].abs() < 1e-14 { if o[i] <= lo[i] || o[i] >= hi[i] { return None; } }
        else { let (t0, t1) = ((lo[i]-o[i])/d[i], (hi[i]-o[i])/d[i]); a = a.max(t0.min(t1)); b = b.min(t0.max(t1)); }
    }
    (b > a).then_some((a, b))
}
fn pv(p: &[[f64; 2]], m0: f64, m1: f64) -> f64 {
    let mut v = 0.0;
    for w in p.windows(2) {
        let (t0, t1) = (w[0][0], w[1][0]);
        if t1 <= t0 { continue; }
        let (a, b) = (t0.max(m0), t1.min(m1));
        if b <= a { continue; }
        let r = |t: f64| w[0][1] + (w[1][1] - w[0][1]) * (t - t0) / (t1 - t0);
        v += frustum(b - a, r(a), r(b));
    }
    v
}
#[test]
fn stress() {
    let n: usize = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
    let mut rng = Rng(0xDEADBEEF12345 ^ std::env::var("SEED").ok().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0).wrapping_mul(0x9E3779B97F4A7C15));
    let base = prism(&rect(60.0, 40.0), &[], 10.0).unwrap();
    let u = prism(&Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [37.0, 30.0], [37.0, 3.0], [3.0, 3.0], [3.0, 30.0], [0.0, 30.0]]), &[], 50.0).unwrap();
    let (mut ok, mut refused, mut zero) = (0, 0, 0);
    for k in 0..n {
        let on_u = k % 2 == 1;
        let (b0, boxes): (&Body, Vec<([f64;3],[f64;3])>) = if on_u { (&u, vec![([0.,0.,0.],[40.,3.,50.]),([0.,3.,0.],[3.,30.,50.]),([37.,3.,0.],[40.,30.,50.])]) } else { (&base, vec![([0.,0.,0.],[60.,40.,10.])]) };
        let tilt = rng.next() < 0.5;
        let dir = if tilt { [rng.range(-1.0,1.0), rng.range(-1.0,1.0), rng.range(-1.0,1.0)] } else { match (rng.next()*3.0) as usize { 0 => [1.,0.,0.], 1 => [0.,1.,0.], _ => [0.,0.,if rng.next()<0.5 {1.} else {-1.}] } };
        let o = if on_u { [rng.range(-3.,43.), rng.range(-3.,33.), rng.range(-3.,53.)] } else { [rng.range(-3.,63.), rng.range(-3.,43.), rng.range(-3.,13.)] };
        let nn = 2 + (rng.next()*4.0) as usize % 4;
        let mut ts: Vec<f64> = (0..nn).map(|_| rng.range(-60.0, 60.0)).collect();
        ts.sort_by(|a,b| a.partial_cmp(b).unwrap());
        if k % 6 == 0 && nn >= 3 { ts[1] = ts[2]; if nn > 3 && ts[2]==ts[3] { ts[3]+=1.0; } }
        let profile: Vec<[f64;2]> = ts.iter().map(|&t| { let hi = if rng.next()<0.3 {9.0} else {3.0}; [t, rng.range(0.3, hi)] }).collect();
        let mut b = b0.clone();
        let big = dir.iter().fold(0f64, |m, v| m.max(v.abs()));
        if big < 1e-3 { continue; }
        let len = (dir[0]*dir[0]+dir[1]*dir[1]+dir[2]*dir[2]).sqrt();
        let du = [dir[0]/len, dir[1]/len, dir[2]/len];
        match b.bore(o, dir, &profile) {
            Ok(0) => { zero += 1; assert_eq!(&b, b0); }
            Ok(_) => {
                ok += 1;
                b.check().unwrap();
                let mut lost = 0.0;
                for (lo, hi) in &boxes { if let Some((m0, m1)) = interval(o, du, *lo, *hi) { lost += pv(&profile, m0, m1); } }
                let e = b0.volume() - lost;
                let sums = || hole_fits(b0.volume() - b.volume(), &boxes, o, du, &profile);
                assert!((b.volume() - e).abs() < 1e-8 * b0.volume() || sums(), "case {} {} vs {} profile {:?} o {:?} dir {:?}", k, b.volume(), e, profile, o, dir);
                let m = b.mesh(std::env::var("CH").ok().and_then(|s| s.parse().ok()).unwrap_or(0.05));
                assert_closed(&m);
                let (mv, v) = (mesh_volume(&m), b.volume());
                assert!((mv - v).abs() < 0.02 * v.abs() + 1.0, "case {} mesh {} exact {}", k, mv, v);
                let st = b.step("x");
                assert!(st.len() > 100);
            }
            Err(_) => { refused += 1; assert_eq!(&b, b0); }
        }
    }
    println!("stress: ok {} zero {} refused {}", ok, zero, refused);
}

#[test]
fn stress_sequences() {
    let n: usize = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(2000);
    let mut rng = Rng(0xABCDEF987 ^ std::env::var("SEED").ok().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0).wrapping_mul(0x9E3779B97F4A7C15));
    let base = prism(&rect(60.0, 40.0), &[], 10.0).unwrap();
    let boxes = vec![([0.,0.,0.],[60.,40.,10.])];
    let (mut multi, mut files) = (0, 0);
    let _ = std::fs::create_dir_all("/tmp/b7/rand");
    for k in 0..n {
        let mut b = base.clone();
        let mut expect = base.volume();
        let mut accepted = 0;
        let mut log: Vec<([f64;3],[f64;3],Vec<[f64;2]>)> = Vec::new();
        let mut prev: Vec<([f64;3],[f64;3],f64)> = Vec::new();
        let mut overlap = false;
        for _ in 0..4 {
            let dir = match (rng.next()*4.0) as usize { 0 => [1.,0.,0.], 1 => [0.,1.,0.], 2 => [0.,0.,-1.], _ => [rng.range(-1.,1.), rng.range(-1.,1.), rng.range(0.3,1.)] };
            let o = [rng.range(5.,55.), rng.range(5.,35.), rng.range(3.,12.)];
            let o = if dir[0]==1.0 { [-6.0, o[1], o[2].min(8.0).max(2.0)] } else if dir[1]==1.0 { [o[0], -6.0, o[2].min(8.0).max(2.0)] } else { o };
            let nn = 2 + (rng.next()*3.0) as usize;
            let mut ts: Vec<f64> = (0..nn).map(|_| rng.range(-8.0, 25.0)).collect();
            ts.sort_by(|a,b| a.partial_cmp(b).unwrap());
            if rng.next() < 0.3 && nn >= 3 { ts[1] = ts[2]; if nn > 3 && ts[2]==ts[3] { ts[3]+=1.0; } }
            let profile: Vec<[f64;2]> = ts.iter().map(|&t| { let hi = if rng.next()<0.3 {6.0} else {2.5}; [t, rng.range(0.4, hi)] }).collect();
            let len = (dir[0]*dir[0]+dir[1]*dir[1]+dir[2]*dir[2]).sqrt();
            let du = [dir[0]/len, dir[1]/len, dir[2]/len];
            let before = b.clone();
            match b.bore(o, dir, &profile) {
                Ok(0) => assert_eq!(b, before),
                Ok(_) => {
                    accepted += 1;
                    log.push((o, dir, profile.clone()));
                    if std::env::var("DBG").is_ok() && k == 1512 { println!("bore o {:?} dir {:?} prof {:?} vol {}", o, dir, profile, b.volume()); }
                    for (lo, hi) in &boxes { if let Some((m0, m1)) = interval(o, du, *lo, *hi) { expect -= pv(&profile, m0, m1); } }
                    b.check().unwrap();
                    let rm = profile.iter().fold(0f64, |m, p| m.max(p[1]));
                    for (po, pd, pr) in &prev {
                        // distance between the two axis lines
                        let w = [o[0]-po[0], o[1]-po[1], o[2]-po[2]];
                        let c = [du[1]*pd[2]-du[2]*pd[1], du[2]*pd[0]-du[0]*pd[2], du[0]*pd[1]-du[1]*pd[0]];
                        let cl = (c[0]*c[0]+c[1]*c[1]+c[2]*c[2]).sqrt();
                        let dist = if cl < 1e-9 { 0.0 } else { (w[0]*c[0]+w[1]*c[1]+w[2]*c[2]).abs() / cl };
                        if dist < rm + pr + 0.01 { overlap = true; }
                    }
                    prev.push((o, du, rm));
                    if overlap { assert!(b.volume() <= before.volume()); if b.volume() < expect - 1e-8 * 24000.0 { let most = turned_in_boxes(&boxes, o, du, &profile); assert!(before.volume() - b.volume() <= 1.02 * most + 1e-2); expect = b.volume(); } if std::panic::catch_unwind(|| ()).is_ok() { let m = b.mesh(std::env::var("CH").ok().and_then(|s| s.parse().ok()).unwrap_or(0.05)); let r = std::panic::catch_unwind(|| assert_closed(&m)); if r.is_err() { println!("OPEN MESH seq {} o {:?} dir {:?} prof {:?}", k, o, dir, profile); println!("LOG {:?}", log); panic!("x"); } } continue; }
                    if (b.volume() - expect).abs() >= 1e-8 * 24000.0 && hole_fits(before.volume() - b.volume(), &boxes, o, du, &profile) {
                        // crosses an edge: made by the local boolean, checked by the sum over points
                        expect = b.volume();
                    }
                    assert!((b.volume() - expect).abs() < 1e-8 * 24000.0, "seq {} {} vs {} {:?}", k, b.volume(), expect, profile);
                    let m = b.mesh(std::env::var("CH").ok().and_then(|s| s.parse().ok()).unwrap_or(0.05));
                    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| assert_closed(&m))).is_err() { println!("OPEN MESH seq {} o {:?} dir {:?} prof {:?}\nbefore faces {}", k, o, dir, profile, before.faces.len()); println!("LOG {:?}", log); panic!("x"); }
                }
                Err(_) => assert_eq!(b, before),
            }
        }
        if accepted >= 2 { multi += 1; if files < 25 && k % 3 == 0 { files += 1; std::fs::write(format!("/tmp/b7/rand/s{}.step", k), b.step("x")).unwrap(); } }
    }
    println!("sequences with >= 2 accepted: {}", multi);
}
