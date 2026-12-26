//! A closed mesh becomes a body (recognise.rs). All meshes are made here.
mod common;
use cadaster_kernel::recognise_stages::*;
use cadaster_kernel::{flat_bytes, flat_from_bytes, net_trouble, prism, read_step, recognise_net, write_step, Body, Net, NetAsk, NetKind, NetShell, NetStop, Outline, Recognised};
use common::*;
use std::f64::consts::TAU;

type V3 = [f64; 3];

fn ask() -> NetAsk {
    NetAsk { kinds: vec![NetKind::Flat], angle_deg: 0.1, within: 0.001, shell: NetShell::Only }
}

fn dist(a: V3, b: V3) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// the points as an STL file keeps them: 32 bits, no point in common
fn stl(tris: &[[V3; 3]]) -> Net {
    Net::welded(tris.iter().map(|t| t.map(|p| p.map(|v| f64::from(v as f32)))))
}

fn soup(n: &Net) -> Vec<[V3; 3]> {
    (0..n.triangles.len()).map(|t| n.corners(t)).collect()
}

fn of_body(b: &Body) -> Net {
    let m = b.mesh_checked_rel(0.05, 0.01).unwrap();
    stl(&m.triangles.iter().map(|t| t.map(|k| m.points[k as usize])).collect::<Vec<_>>())
}

fn boxed(lo: V3, hi: V3) -> Vec<[V3; 3]> {
    let p = |k: usize| [0, 1, 2].map(|i| if k >> i & 1 == 1 { hi[i] } else { lo[i] });
    [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]].iter().flat_map(|q| [[p(q[0]), p(q[1]), p(q[2])], [p(q[0]), p(q[2]), p(q[3])]]).collect()
}

fn turned(t: Vec<[V3; 3]>) -> Vec<[V3; 3]> {
    t.into_iter().map(|[a, b, c]| [a, c, b]).collect()
}

fn round(x: f64, y: f64, r: f64, n: usize, right: bool) -> Vec<[f64; 2]> {
    (0..n).map(|k| if right { n - k } else { k } as f64 * TAU / n as f64).map(|a| [x + r * a.cos(), y + r * a.sin()]).collect()
}

/// recognised, and everything that must hold of any result
fn made(n: &Net) -> Recognised {
    let r = recognise_net(n, &NetAsk { shell: NetShell::All, ..ask() }).unwrap_or_else(|e| panic!("{e}"));
    for b in &r.bodies {
        b.body.check().unwrap();
        let v = b.body.volume_checked().unwrap();
        assert!(rel(v, b.volume) < 1e-9, "{v} {}", b.volume);
        assert!(b.gap < 1e-7, "a corner is {} off its face", b.gap);
        // kept as numbers it is the same body
        let (again, w) = flat_from_bytes(&flat_bytes(&b.body).unwrap()).unwrap();
        assert_eq!(again.vertices, b.body.vertices);
        assert_eq!(again.edges, b.body.edges);
        assert!(rel(w, v) < 1e-9 && again.faces.len() == b.body.faces.len());
        // the kernel reads what it writes of it
        let s = read_step(write_step(std::slice::from_ref(&b.body), "mesh", 1e-7).as_bytes()).unwrap();
        assert_eq!(s.solids.len(), 1);
        assert_eq!(s.solids[0].body.faces.len(), b.body.faces.len());
    }
    r
}

#[test]
fn a_box_comes_back_exactly() {
    let r = made(&stl(&boxed([0.1, 0.2, 0.3], [60.1, 40.7, 10.3])));
    let b = &r.bodies[0];
    assert_eq!((b.body.vertices.len(), b.body.edges.len(), b.body.faces.len()), (8, 12, 6));
    // rows of round holes: many points at one height but for the last digits
    let holes: Vec<Outline> = (0..36).map(|k| Outline::Path(round(5.0 + 10.0 * (k % 6) as f64, 5.0 + 10.0 * (k / 6) as f64, 3.0, 62, false))).collect();
    let p = made(&of_body(&prism(&rect(60.0, 60.0), &holes, 5.0).unwrap()));
    assert_eq!(p.bodies[0].body.faces.len(), 6 + 36 * 62);
    // 0.1 in 32 bits is 0.1 again
    assert!(rel(b.volume, 60.0 * 40.5 * 10.0) < 1e-14, "{}", b.volume);
}

#[test]
fn an_angle_with_holes_has_its_sides() {
    let l = Outline::Path(vec![[0.0, 0.0], [50.0, 0.0], [50.0, 8.5], [8.5, 8.5], [8.5, 40.0], [0.0, 40.0]]);
    let holes = [Outline::Path(round(30.0, 4.0, 2.0, 24, false)), Outline::Path(round(4.0, 25.0, 2.5, 6, false))];
    let b = prism(&l, &holes, 12.0).unwrap();
    let n = of_body(&b);
    let r = made(&n);
    let b2 = &r.bodies[0];
    assert_eq!(b2.body.faces.len(), 2 + 6 + 24 + 6);
    assert_eq!(b2.body.faces.iter().filter(|f| f.inner.len() == 2).count(), 2);
    // (the corners of the round holes have 7 digits in the file: 1e-9 is asked against the triangles)
    assert!(rel(b2.volume, b2.net_volume) < 1e-9, "{} {}", b2.volume, b2.net_volume);
    assert!(rel(b2.volume, b.volume_checked().unwrap()) < 1e-7);
}

#[test]
fn a_cylinder_is_a_prism_and_a_slanted_one_too() {
    let b = prism(&Outline::Path(round(0.0, 0.0, 20.0, 64, false)), &[], 30.0).unwrap();
    assert_eq!(made(&of_body(&b)).bodies[0].body.faces.len(), 66);
    // turned about a slanted axis no face lies along x, y, z
    let (s, c) = 0.7f64.sin_cos();
    let t = b.placed([5.0, 6.0, 7.0], [c, s, 0.0], [-s * 0.6, c * 0.6, 0.8], [s * 0.8, -c * 0.8, 0.6]).unwrap();
    let n = of_body(&t);
    let r = made(&n);
    assert_eq!(r.bodies[0].body.faces.len(), 66);
    assert!(rel(r.bodies[0].volume, r.bodies[0].net_volume) < 1e-7, "{}", rel(r.bodies[0].volume, r.bodies[0].net_volume));
}

/// a ball of flat four-sided faces, four of them at every corner: more planes than a point can lie on by chance
fn ball(r: f64, m: usize, n: usize) -> Vec<[V3; 3]> {
    let p = |i: usize, j: usize| {
        let (a, b) = (i as f64 * TAU / 2.0 / m as f64, (j % n) as f64 * TAU / n as f64);
        if i == 0 { [0.0, 0.0, r] } else if i == m { [0.0, 0.0, -r] } else { [r * a.sin() * b.cos(), r * a.sin() * b.sin(), r * a.cos()] }
    };
    let mut out = vec![];
    for i in 0..m {
        for j in 0..n {
            let (a, b, c, d) = (p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1));
            if i + 1 < m { out.push([a, b, c]) }
            if i > 0 { out.push([a, c, d]) }
        }
    }
    out
}

#[test]
fn a_ball_of_quads_has_quads() {
    for (m, n) in [(6, 8), (12, 24), (30, 60), (90, 90)] {
        // (the walls of a ball of 40 x 80 are flat to the last digit, finer ones to that of the file: how_long_it_takes)
        let r = made(&stl(&ball(25.0, m, n)));
        let b = &r.bodies[0];
        if m < 90 {
            assert_eq!(b.body.faces.len(), m * n, "{m} {n}");
        }
        assert!(rel(b.volume, b.net_volume) < 1e-6);
    }
}

#[test]
fn round_holes_in_line_and_a_tangent_wall() {
    // corners of the outline in one line with others: a triangle of the plate may have one in the middle of a side
    let holes = [[-14.0, 0.0, 1.5], [14.0, 0.0, 1.5], [0.0, 0.0, 6.0], [14.0, 6.0, 1.5], [-14.0, 6.0, 1.5]].map(|h| Outline::Path(round(h[0], h[1], h[2], 48, false)));
    let b = prism(&Outline::Path(round(0.0, 0.0, 30.0, 96, false)), &holes, 8.0).unwrap();
    assert_eq!(made(&of_body(&b)).bodies[0].body.faces.len(), 2 + 96 + 5 * 48);
}

#[test]
fn a_hollow_and_a_net_inside_out() {
    let mut t = boxed([0.0; 3], [30.0, 20.0, 10.0]);
    t.extend(turned(boxed([5.0; 3], [25.0, 15.0, 8.0])));
    let r = made(&stl(&t));
    assert!(!r.turned && r.bodies.len() == 1 && r.bodies[0].body.faces.len() == 12);
    assert!(rel(r.bodies[0].volume, 6000.0 - 600.0) < 1e-12);
    let r = made(&stl(&turned(t)));
    assert!(r.turned && rel(r.bodies[0].volume, 5400.0) < 1e-12);
}

#[test]
fn several_bodies_are_asked_about() {
    let mut t = boxed([0.0; 3], [10.0; 3]);
    t.extend(boxed([20.0, 0.0, 0.0], [40.0, 10.0, 10.0]));
    // a hollow in the second
    t.extend(turned(boxed([22.0, 2.0, 2.0], [24.0, 4.0, 4.0])));
    let n = stl(&t);
    let Err(NetStop::Shells(v)) = recognise_net(&n, &ask()) else { panic!() };
    assert!(v.len() == 2 && rel(v[0], 1992.0) < 1e-9 && rel(v[1], 1000.0) < 1e-9, "{v:?}");
    let two = recognise_net(&n, &NetAsk { shell: NetShell::One(2), ..ask() }).unwrap();
    assert!(two.bodies.len() == 1 && rel(two.bodies[0].volume, 1000.0) < 1e-12);
    assert_eq!(made(&n).bodies.len(), 2);
    assert_eq!(recognise_net(&n, &NetAsk { shell: NetShell::One(3), ..ask() }).unwrap_err(), NetStop::NoShell { asked: 3, there: 2 });
    // a hollow beside the body
    let mut t = boxed([0.0; 3], [10.0; 3]);
    t.extend(turned(boxed([20.0, 0.0, 0.0], [21.0, 1.0, 1.0])));
    assert!(matches!(recognise_net(&stl(&t), &ask()), Err(NetStop::LooseHollow(_))));
}

#[test]
fn an_open_net_tells_its_holes() {
    let mut t = boxed([0.0; 3], [10.0, 20.0, 30.0]);
    t.remove(11);
    t.remove(0);
    let n = stl(&t);
    let Err(NetStop::Faults(f)) = recognise_net(&n, &ask()) else { panic!() };
    assert_eq!(f.holes.len(), 2);
    assert!(f.holes.iter().all(|h| h.closed && h.sides == 3), "{f:?}");
    assert_eq!(f.holes[0].size, [0.0, 20.0, 30.0]);
    assert_eq!(f.holes[1].size, [10.0, 20.0, 0.0]);
    assert_eq!(net_trouble(&n).0, f);
    let said = NetStop::Faults(f).to_string();
    assert!(said.contains("2 holes (3 sides, 0 x 20 x 30 mm, at "), "{said}");
}

#[test]
fn crowded_turned_and_empty() {
    // two boxes with one edge in common
    let mut t = boxed([0.0; 3], [10.0; 3]);
    t.extend(boxed([10.0, 10.0, 0.0], [20.0, 20.0, 10.0]));
    let Err(NetStop::Faults(f)) = recognise_net(&stl(&t), &ask()) else { panic!() };
    assert_eq!(f.crowded, [([10.0, 10.0, 5.0], 4)]);
    // one triangle turned over
    let mut t = boxed([0.0; 3], [10.0; 3]);
    t[3].swap(0, 1);
    let Err(NetStop::Faults(f)) = recognise_net(&stl(&t), &ask()) else { panic!() };
    assert_eq!((f.turned.len(), f.holes.len()), (3, 0));
    // two triangles without a height back to back, in place of an edge: nothing takes them up
    let mut t = boxed([0.0; 3], [10.0; 3]);
    let (a, b, m, o) = ([0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [5.0, 0.0, 0.0], [7.0, 0.0, 0.0]);
    let k = t.iter().position(|t| (0..3).any(|k| t[k] == a && t[(k + 1) % 3] == b)).unwrap();
    let z = *t[k].iter().find(|p| **p != a && **p != b).unwrap();
    t.remove(k);
    t.extend([[a, m, z], [m, o, z], [o, b, z]]);
    let r = recognise_net(&stl(&[t.clone(), vec![[a, o, m], [a, b, o]]].concat()), &ask()).unwrap();
    assert_eq!((r.caps, r.bodies[0].body.faces.len(), r.bodies[0].body.vertices.len()), (2, 6, 8));
}

#[test]
fn a_net_through_itself_is_refused_with_the_place() {
    // a box whose top is drawn down through its floor in one point
    let mut t = boxed([0.0; 3], [10.0, 10.0, 4.0]);
    let top: Vec<usize> = (0..t.len()).filter(|k| t[*k].iter().all(|p| p[2] == 4.0)).collect();
    let tip = [5.0, 5.0, -3.0];
    let c = [[0.0, 0.0, 4.0], [10.0, 0.0, 4.0], [10.0, 10.0, 4.0], [0.0, 10.0, 4.0]];
    top.iter().rev().for_each(|k| { t.remove(*k); });
    (0..4).for_each(|k| t.push([c[k], c[(k + 1) % 4], tip]));
    let n = stl(&t);
    let Err(NetStop::Crossings(p)) = recognise_net(&n, &ask()) else { panic!() };
    assert!(!p.is_empty() && p.iter().all(|p| p[2].abs() < 1e-6), "{p:?}");
    let (f, x) = net_trouble(&n);
    assert!(f.none() && !x.is_empty());
    // the same with the tip above the floor is a body, with the tip on it none
    let to = |z: f64| stl(&t.iter().map(|t| t.map(|p| if p == tip { [5.0, 5.0, z] } else { p })).collect::<Vec<_>>());
    assert_eq!(made(&to(0.5)).bodies[0].body.faces.len(), 9);
    assert!(matches!(recognise_net(&to(0.0), &ask()), Err(NetStop::Crossings(_))));
}

#[test]
fn a_surface_that_touches_itself_in_a_point() {
    // a ball, two points of it made one: it hangs together and touches itself there
    let (mut net, tw, ..) = net_ready(&stl(&ball(10.0, 8, 12))).unwrap();
    assert_eq!(touching_point(&net, &tw), None);
    let far = |q: V3| (0..net.points.len() as u32).min_by(|a, b| dist(net.points[*a as usize], q).total_cmp(&dist(net.points[*b as usize], q))).unwrap();
    let (a, b) = (far([10.0, 0.0, 0.0]), far([-10.0, 0.0, 0.0]));
    net.triangles.iter_mut().flatten().for_each(|k| if *k == b { *k = a });
    let tw = find_twins(&net).unwrap();
    assert!(touching_point(&net, &tw).is_some());
    assert!(matches!(recognise_net(&net, &ask()), Err(NetStop::Touches(_))));
}

#[test]
fn a_hole_that_touches_the_border_in_a_corner() {
    // a plate with a three-sided pit whose corner lies on the border of the top
    let (w, h, d) = (20.0, 10.0, 4.0);
    let mut t: Vec<[V3; 3]> = boxed([0.0; 3], [w, h, d]).into_iter().filter(|t| !t.iter().all(|p| p[2] == d) && !t.iter().all(|p| p[1] == 0.0)).collect();
    let p = |x: f64, y: f64| [x, y, d];
    let (a, b, c, e) = (p(0.0, 0.0), p(w, 0.0), p(w, h), p(0.0, h));
    let (m, q, r) = (p(10.0, 0.0), p(13.0, 6.0), p(7.0, 6.0));
    // the top round the pit m q r, and the pit as a point below
    t.extend([[a, m, r], [a, r, e], [m, b, q], [b, c, q], [q, c, e], [q, e, r]]);
    let z = [10.0, 4.0, 2.0];
    t.extend([[m, q, z], [q, r, z], [r, m, z]]);
    // the front with m on its upper side
    let (f, g) = ([0.0, 0.0, 0.0], [w, 0.0, 0.0]);
    t.extend([[f, g, m], [g, b, m], [m, a, f]]);
    let r = made(&stl(&t));
    assert_eq!(r.bodies[0].body.faces.len(), 9);
    std::fs::write("/tmp/rc98-touch.step", write_step(std::slice::from_ref(&r.bodies[0].body), "touch", 1e-7)).ok();
}

#[test]
fn a_rough_file_and_a_fine_wall() {
    // a text file with three places behind the point: the corners of a slanted prism lie up to half a thousandth off
    let b = prism(&Outline::Path(round(0.0, 0.0, 20.0, 12, false)), &[], 30.0).unwrap();
    let (s, c) = 0.3f64.sin_cos();
    let t = b.placed([5.0, 6.0, 7.0], [c, s, 0.0], [-s * 0.6, c * 0.6, 0.8], [s * 0.8, -c * 0.8, 0.6]).unwrap();
    let rough: Vec<[V3; 3]> = soup(&of_body(&t)).into_iter().map(|t| t.map(|p| p.map(|v| (v * 1000.0).round() / 1000.0))).collect();
    let r = made(&Net::welded(rough.into_iter()));
    assert_eq!(r.bodies[0].body.faces.len(), 14);
    assert!(r.bodies[0].off < 0.002, "{}", r.bodies[0].off);
}

#[test]
fn bytes_that_are_damaged_do_no_harm() {
    let r = recognise_net(&stl(&ball(10.0, 5, 7)), &ask()).unwrap();
    let b = flat_bytes(&r.bodies[0].body).unwrap();
    for k in 0..b.len() {
        assert!(flat_from_bytes(&b[..k]).is_err());
        let mut c = b.clone();
        c[k] ^= 0x55;
        // (another number of a corner may be another sound body: only no fault of the program)
        let _ = flat_from_bytes(&c);
    }
}

/// `cargo test --profile work --test recognise -- --ignored --nocapture`
#[test]
#[ignore]
fn how_long_it_takes() {
    let l = |name: &str, n: Net| {
        let t = std::time::Instant::now();
        let (net, tw, ..) = net_ready(&n).unwrap();
        let a = t.elapsed();
        let mut r = NetRegions::default();
        claim_flat(&net, &tw, 0.1, 0.001, 1e-5, &mut r);
        let b = t.elapsed();
        let t = std::time::Instant::now();
        match recognise_net(&n, &ask()) {
            Ok(r) => println!("{name}: {} triangles, {} faces, ready {a:?}, regions {b:?}, all {:?}, gap {:.1e}, off {:.1e}, volume {:.1e}, {} bytes", n.triangles.len(), r.bodies[0].body.faces.len(), t.elapsed(), r.bodies[0].gap, r.bodies[0].off, rel(r.bodies[0].volume, r.bodies[0].net_volume), flat_bytes(&r.bodies[0].body).unwrap().len()),
            Err(e) => println!("{name}: {} triangles: {e} {:?}", n.triangles.len(), t.elapsed()),
        }
    };
    l("ball of quads", stl(&ball(25.0, 40, 80)));
    l("ball of quads", stl(&ball(25.0, 336, 336)));
    let bumpy = |t: Vec<[V3; 3]>| t.into_iter().map(|t| t.map(|p| { let k = 1.0 + 0.1 * (p[0] * 0.5).sin() * (p[1] * 0.4).cos() * (p[2] * 0.3).sin(); p.map(|v| v * k) })).collect::<Vec<_>>();
    l("bumpy ball", stl(&bumpy(ball(25.0, 336, 336))));
    let holes: Vec<Outline> = (0..900).map(|k| Outline::Path(round(5.0 + 10.0 * (k % 30) as f64, 5.0 + 10.0 * (k / 30) as f64, 3.0, 62, false))).collect();
    l("plate with 900 holes", of_body(&prism(&rect(300.0, 300.0), &holes, 5.0).unwrap()));
}

/// `RC_FILES="a.stl b.stl" ... --ignored files`: any STL files
#[test]
#[ignore]
fn files() {
    for f in std::env::var("RC_FILES").unwrap_or_default().split_whitespace() {
        let n = cadaster_kernel::read_stl(&std::fs::read(f).unwrap()).unwrap();
        let t = std::time::Instant::now();
        match recognise_net(&n, &NetAsk { shell: NetShell::All, ..ask() }) {
            Ok(r) => r.bodies.iter().for_each(|b| println!("{f}: {} triangles, {} faces, gap {:.1e}, off {:.1e}, volume {:.1e} off, {:?}", b.triangles, b.body.faces.len(), b.gap, b.off, rel(b.volume, b.net_volume), t.elapsed())),
            Err(e) => println!("{f}: {} triangles: {e}, {:?}", n.triangles.len(), t.elapsed()),
        }
    }
}
