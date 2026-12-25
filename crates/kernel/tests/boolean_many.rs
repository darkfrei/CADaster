// many tools out of one body in one pass (`cut_all`), and the proof that looks only at what the cut made. The judge is the older way: the
// tools one after the other through `combine_any`, each cut proved as a whole.
mod common;
use cadaster_kernel::{combine_any, common_all, cut_all, fuse_all, prism, proved_whole, revolve, revolve_outline, twisted, Body, Combine, Outline, Proof, Refusal, Side, Source, Surface, Vec3};
use common::{circle, Rng};
use std::collections::BTreeMap;
use std::f64::consts::PI;

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Outline {
    Outline::Path(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: Vec3) -> Vec3 {
    let l = dot(a, a).sqrt();
    a.map(|x| x / l)
}
/// a body made about the origin, its z axis laid along `z` and its origin put to `o`
fn placed(b: Body, o: Vec3, z: Vec3) -> Body {
    let z = unit(z);
    let x = unit(cross(if z[0].abs() < 0.7 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }, z));
    b.placed(o, x, cross(z, x), z).unwrap()
}
fn rod(o: Vec3, z: Vec3, r: f64, l: f64) -> Body {
    placed(prism(&circle(0.0, 0.0, r), &[], l).unwrap(), o, z)
}
fn bar(o: Vec3, z: Vec3, w: f64, h: f64, l: f64) -> Body {
    placed(prism(&rect(-w / 2.0, -h / 2.0, w / 2.0, h / 2.0), &[], l).unwrap(), o, z)
}
fn cone(o: Vec3, z: Vec3, r: f64, l: f64) -> Body {
    placed(revolve(&[[0.0, 0.0], [0.4 * r, 0.0], [r, l], [0.0, l]]).unwrap(), o, z)
}
fn ball(o: Vec3, r: f64) -> Body {
    let half = Outline::Bent { start: [0.0, -r], sides: vec![Side::Arc { to: [0.0, r], center: [0.0, 0.0], ccw: true }, Side::Line([0.0, -r])] };
    placed(revolve_outline(&half).unwrap(), o, [0.1, 0.2, 1.0])
}
fn vase() -> Body {
    twisted(&Outline::Path((0..6).map(|i| { let a = f64::from(i) * PI / 3.0; [30.0 * a.cos(), 30.0 * a.sin()] }).collect()), &[], 120.0, 90.0).unwrap()
}
fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}
/// one after the other, each proved as a whole; None: one of them is refused
fn chain(a: &Body, tools: &[Body]) -> Option<Body> {
    let mut b = a.clone();
    for t in tools {
        b = combine_any(&b, t, Combine::Cut).ok()?.body;
    }
    Some(b)
}
fn kinds(b: &Body) -> BTreeMap<&'static str, usize> {
    let mut out = BTreeMap::new();
    for f in &b.faces {
        *out.entry(match f.surface { Surface::Plane { .. } => "flat", Surface::Cylinder { .. } => "cylinder", Surface::Cone { .. } => "cone", Surface::Sphere { .. } => "ball", Surface::Torus { .. } => "ring", _ => "free" }).or_default() += 1;
    }
    out
}
/// all of them at once; both ways are the same body
fn same(name: &str, a: &Body, tools: &[Body]) -> Body {
    let t0 = std::time::Instant::now();
    let c = cut_all(a, tools, Proof::Near).unwrap_or_else(|e| panic!("{name}: {:?} {e}", e.refusal));
    let took = t0.elapsed();
    assert!(c.left.is_empty(), "{name}: {:?}", c.left);
    let b = &c.change.body;
    assert_eq!((c.change.faces.len(), c.change.edges.len(), c.change.vertices.len()), (b.faces.len(), b.edges.len(), b.vertices.len()));
    proved_whole(b).unwrap_or_else(|e| panic!("{name}: whole: {e}"));
    let t0 = std::time::Instant::now();
    let d = chain(a, tools).unwrap_or_else(|| panic!("{name}: the older way refuses"));
    let (x, y) = (volume(b), volume(&d));
    println!("{name}: {} tools, {} passes, {took:.1?} (one by one {:.1?}), {} faces ({}), volume {x:.6} {:+.1e}", tools.len(), c.passes, t0.elapsed(), b.faces.len(), d.faces.len(), x - y);
    assert!((x - y).abs() < 1e-8 * y + 2e-5, "{name}: {x} {y}");
    assert_eq!(kinds(b), kinds(&d), "{name}");
    for s in &c.change.faces {
        assert!(matches!(s, Source::Old(k) if (*k as usize) < a.faces.len()) || matches!(s, Source::Tool(k) if (*k as usize) < tools.iter().map(|t| t.faces.len()).sum()));
    }
    b.clone()
}
fn block() -> Body {
    prism(&rect(0.0, 0.0, 60.0, 40.0), &[], 20.0).unwrap()
}

#[test]
fn one_tool() {
    let b = block();
    same("block_rod", &b, &[rod([20.0, 20.0, 25.0], [0.1, 0.2, -1.0], 4.0, 40.0)]);
    same("block_blind", &b, &[rod([20.0, 20.0, 25.0], [0.1, 0.2, -1.0], 4.0, 15.0)]);
    same("block_ball", &b, &[ball([30.0, 20.0, 19.0], 6.0)]);
    same("block_hollow", &b, &[ball([30.0, 20.0, 10.0], 6.0)]);
    same("block_corner", &b, &[ball([1.0, 0.5, 19.0], 6.0)]);
    same("block_edge", &b, &[bar([-3.0, 11.0, 24.0], [1.0, 0.1, -0.3], 7.0, 9.0, 80.0)]);
    let v = vase();
    same("vase_rod", &v, &[rod([35.0, 0.0, 20.0], [-1.0, 0.0, 0.0], 3.0, 12.0)]);
    same("vase_top", &v, &[bar([10.0, 5.0, 110.0], [0.1, 0.0, 1.0], 9.0, 60.0, 20.0)]);
    same("ball_rod", &ball([0.0; 3], 20.0), &[rod([3.0, 4.0, -30.0], [0.1, 0.0, 1.0], 5.0, 60.0)]);
}

#[test]
fn tools_that_go_through_each_other() {
    let b = block();
    let c = [30.0, 20.0, 10.0];
    let star = |n: usize| -> Vec<Body> { (0..n).map(|i| { let a = PI * i as f64 / n as f64 + 0.1; let d = [a.cos(), a.sin(), 0.05 * i as f64]; rod([c[0] - 50.0 * d[0], c[1] - 50.0 * d[1], c[2] - 50.0 * d[2]], d, 3.0 + 0.4 * i as f64, 100.0) }).collect() };
    same("star_2", &b, &star(2));
    same("star_4", &b, &star(4));
    same("two_balls", &b, &[ball([28.0, 20.0, 18.0], 6.0), ball([34.0, 21.0, 19.0], 5.0)]);
    same("bubbles", &b, &[ball([28.0, 20.0, 9.0], 6.0), ball([34.0, 21.0, 10.0], 5.0), ball([31.0, 25.0, 10.5], 4.5)]);
    same("bars", &b, &[bar([20.0, 15.0, 5.0], [0.0, 0.1, 1.0], 9.0, 9.0, 30.0), bar([23.0, 18.0, 8.0], [0.1, 0.0, 1.0], 9.0, 9.0, 30.0), bar([26.0, 12.0, 3.0], [0.0, -0.1, 1.0], 9.0, 11.0, 30.0)]);
    same("vase_crossed", &vase(), &[rod([35.0, 0.0, 20.0], [-1.0, 0.0, 0.0], 3.0, 12.0), rod([34.0, 1.0, 23.0], [-1.0, 0.0, 0.1], 2.0, 9.0), ball([27.0, 2.5, 18.0], 2.5)]);
}

/// blunt tools round a barrel that leave sharp ridges, as the amphora in docs/speed-booleans.md
fn amphora(n: usize) -> (Body, Vec<Body>) {
    let barrel = prism(&circle(0.0, 0.0, 57.0), &[], 180.0).unwrap();
    let tools = (0..n)
        .map(|i| {
            let (z, a) = (15.0 + 150.0 * (i as f64 + 0.5) / n as f64, 2.399_963 * i as f64);
            let d = [a.cos(), a.sin(), 0.15 * (i as f64 * 0.7).sin()];
            let r = 49.0;
            placed(revolve(&[[0.0, 0.0], [3.0, 0.8], [7.0, 4.08], [12.0, 12.0], [20.0, 33.33], [37.0, 114.0], [0.0, 114.0]]).unwrap(), [r * d[0], r * d[1], z], d)
        })
        .collect();
    (barrel, tools)
}

#[test]
fn ridges() {
    let (b, t) = amphora(16);
    same("amphora_16", &b, &t);
    let (b, t) = amphora(40);
    same("amphora_40", &b, &t);
}

#[test]
#[ignore = "long: speed"]
fn ridges_of_many() {
    for n in [50, 100, 200, 400] {
        let (b, t) = amphora(n);
        let t0 = std::time::Instant::now();
        let c = cut_all(&b, &t, Proof::Near).unwrap();
        println!("amphora {n}: {:.2?}, {} passes, {} left, {} faces", t0.elapsed(), c.passes, c.left.len(), c.change.body.faces.len());
        proved_whole(&c.change.body).unwrap();
    }
}

#[test]
fn what_it_leaves_to_others() {
    let b = block();
    // flush with a face: no pass takes it; the other one is cut
    let flush = prism(&rect(10.0, 10.0, 20.0, 20.0), &[], 20.0).unwrap();
    let c = cut_all(&b, &[flush.clone(), rod([45.0, 20.0, 25.0], [0.1, 0.0, -1.0], 4.0, 40.0)], Proof::Near).unwrap();
    assert_eq!(c.left.iter().map(|x| x.0).collect::<Vec<_>>(), [0]);
    assert!((volume(&c.change.body) - volume(&chain(&b, &[rod([45.0, 20.0, 25.0], [0.1, 0.0, -1.0], 4.0, 40.0)]).unwrap())).abs() < 1e-6);
    assert_eq!(cut_all(&b, &[flush], Proof::Near).unwrap_err().refusal, Refusal::Touching);
    // in two
    assert_eq!(cut_all(&b, &[bar([30.0, -5.0, 10.3], [0.0, 1.0, 0.0], 50.0, 7.0, 60.0)], Proof::Near).unwrap_err().refusal, Refusal::Pieces);
    // all of it
    assert_eq!(cut_all(&b, &[ball([30.0, 20.0, 10.0], 90.0)], Proof::Near).unwrap_err().refusal, Refusal::Empty);
    // nothing of it: the body as it was
    let c = cut_all(&b, &[ball([90.0, 20.0, 10.0], 5.0)], Proof::Near).unwrap();
    assert_eq!((c.change.body.faces.len(), c.change.faces.iter().filter(|s| matches!(s, Source::Tool(_))).count()), (6, 0));
}

/// bodies and heaps of tools drawn by lot: never a body that is not the one of the older way, nor one that the whole proof refuses
fn drawn(seeds: std::ops::Range<u64>) -> BTreeMap<&'static str, usize> {
    let mut told: BTreeMap<&'static str, usize> = BTreeMap::new();
    for seed in seeds {
        let mut d = Rng(seed * 7919 + 13);
        let (a, lo, hi) = match seed % 4 {
            0 => (block(), [0.0, 0.0, 0.0], [60.0, 40.0, 20.0]),
            1 => (prism(&circle(0.0, 0.0, 25.0), &[circle(0.0, 0.0, 15.0)], 40.0).unwrap(), [-25.0, -25.0, 0.0], [25.0, 25.0, 40.0]),
            2 => (ball([0.0; 3], 25.0), [-20.0; 3], [20.0; 3]),
            _ => (vase(), [-28.0, -28.0, 5.0], [28.0, 28.0, 60.0]),
        };
        let n = 2 + (seed % 6) as usize;
        let tools: Vec<Body> = (0..n)
            .map(|_| {
                let p: Vec3 = std::array::from_fn(|k| d.range(lo[k], hi[k]));
                let z = [d.range(-1.0, 1.0), d.range(-1.0, 1.0), d.range(-1.0, 1.0) + 0.01];
                let (r, l) = (d.range(1.5, 7.0), d.range(8.0, 60.0));
                match (d.range(0.0, 4.0)) as usize {
                    0 => rod(p, z, r, l),
                    1 => bar(p, z, 2.0 * r, 1.4 * r, l),
                    2 => cone(p, z, r, l),
                    _ => ball(p, r),
                }
            })
            .collect();
        let word = match cut_all(&a, &tools, Proof::Near) {
            Err(e) => match e.refusal {
                Refusal::Pieces => "pieces",
                Refusal::Empty => "empty",
                _ => {
                    println!("{seed}: refused {:?} {e}", e.refusal);
                    "refused"
                }
            },
            Ok(c) => {
                let b = &c.change.body;
                proved_whole(b).unwrap_or_else(|e| panic!("{seed}: the whole proof refuses what the near one took: {e}"));
                let rest: Vec<Body> = tools.iter().enumerate().filter(|(i, _)| !c.left.iter().any(|l| l.0 == *i)).map(|x| x.1.clone()).collect();
                for l in &c.left {
                    println!("{seed}: tool {} left: {}", l.0, l.1);
                }
                match chain(&a, &rest) {
                    None => "taken, not by the older way",
                    Some(o) => {
                        let (x, y) = (volume(b), volume(&o));
                        assert!((x - y).abs() < 1e-7 * y + 2e-4, "{seed}: {x} {y}");
                        if c.left.is_empty() { "taken" } else { "some left" }
                    }
                }
            }
        };
        *told.entry(word).or_default() += 1;
    }
    println!("{told:?}");
    told
}

#[test]
fn heaps_of_tools() {
    let t = drawn(0..60);
    assert!(t.get("refused").copied().unwrap_or(0) * 10 < 60);
}

#[test]
#[ignore = "long: 1500 heaps"]
fn heaps_of_tools_many() {
    drawn(60..1560);
}

/// fuse and common by the cut of many tools: the bodies of `combine_any`, and the sums of the volumes hold
fn both_drawn(seeds: std::ops::Range<u64>) {
    let mut told: BTreeMap<String, usize> = BTreeMap::new();
    let (mut new, mut old) = (0.0, 0.0);
    for seed in seeds {
        let mut d = Rng(seed * 104_729 + 7);
        let (a, lo, hi) = match seed % 4 {
            0 => (block(), [0.0, 0.0, 0.0], [60.0, 40.0, 20.0]),
            1 => (prism(&circle(0.0, 0.0, 25.0), &[circle(0.0, 0.0, 15.0)], 40.0).unwrap(), [-25.0, -25.0, 0.0], [25.0, 25.0, 40.0]),
            2 => (ball([0.0; 3], 25.0), [-20.0; 3], [20.0; 3]),
            _ => (vase(), [-28.0, -28.0, 5.0], [28.0, 28.0, 60.0]),
        };
        let tools: Vec<Body> = (0..1 + seed % 4)
            .map(|_| {
                let p: Vec3 = std::array::from_fn(|k| d.range(lo[k], hi[k]));
                let z = [d.range(-1.0, 1.0), d.range(-1.0, 1.0), d.range(-1.0, 1.0) + 0.01];
                let (r, l) = (d.range(1.5, 7.0), d.range(8.0, 60.0));
                match (d.range(0.0, 4.0)) as usize {
                    0 => rod(p, z, r, l),
                    1 => bar(p, z, 2.0 * r, 1.4 * r, l),
                    2 => cone(p, z, r, l),
                    _ => ball(p, r),
                }
            })
            .collect();
        let t0 = std::time::Instant::now();
        let f = fuse_all(&a, &tools, Proof::Near);
        let c = common_all(&a, &tools[0], Proof::Near);
        let t1 = std::time::Instant::now();
        let mut g = Some(a.clone());
        for t in &tools {
            g = g.and_then(|b| combine_any(&b, t, Combine::Fuse).ok().map(|c| c.body));
        }
        let h = combine_any(&a, &tools[0], Combine::Common);
        new += (t1 - t0).as_secs_f64();
        old += t1.elapsed().as_secs_f64();
        let word = |w: &str, x: bool, y: bool| format!("{w} new {x} old {y}");
        *told.entry(word("fuse", f.as_ref().is_ok_and(|f| f.left.is_empty()), g.is_some())).or_default() += 1;
        *told.entry(word("common", c.is_ok(), h.is_ok())).or_default() += 1;
        if let Ok(f) = &f {
            proved_whole(&f.body).unwrap_or_else(|e| panic!("{seed}: fuse: {e}"));
            if let (Some(g), true) = (&g, f.left.is_empty()) {
                assert!((volume(&f.body) - volume(g)).abs() < 1e-7 * volume(g) + 2e-4, "{seed}: fuse {} {}", volume(&f.body), volume(g));
            }
        }
        if let Ok(c) = &c {
            proved_whole(c).unwrap_or_else(|e| panic!("{seed}: common: {e}"));
            // (cut and common are the two parts of the body)
            if let Ok(rest) = cut_all(&a, &tools[..1], Proof::Near) {
                assert!((volume(c) + volume(&rest.change.body) - volume(&a)).abs() < 1e-7 * volume(&a) + 2e-4, "{seed}: common");
            }
        }
    }
    println!("{told:?}, {new:.1} s against {old:.1} s");
}

#[test]
fn fuse_and_common_turned_inside_out() {
    let b = block();
    let f = fuse_all(&b, &[rod([20.0, 20.0, 15.0], [0.1, 0.2, 1.0], 4.0, 40.0), rod([22.0, 22.0, 15.0], [-0.1, 0.2, 1.0], 4.0, 40.0), ball([40.0, 20.0, 10.0], 3.0)], Proof::Whole).unwrap();
    assert_eq!((f.left.len(), f.idle), (0, vec![2]));
    // one that does not reach it
    assert_eq!(fuse_all(&b, &[ball([90.0, 20.0, 10.0], 3.0)], Proof::Near).unwrap_err().refusal, Refusal::Pieces);
    assert_eq!(common_all(&b, &ball([90.0, 20.0, 10.0], 3.0), Proof::Near).unwrap_err().refusal, Refusal::Empty);
    // the whole of it
    assert!((volume(&common_all(&b, &ball([30.0, 20.0, 10.0], 90.0), Proof::Near).unwrap()) - 48000.0).abs() < 1e-6);
    both_drawn(0..24);
}

#[test]
#[ignore = "long: 400 heaps"]
fn fuse_and_common_many() {
    both_drawn(24..424);
}
