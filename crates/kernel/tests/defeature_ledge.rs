// deleting the ledge between two slabs that stand on each other (src/defeature*.rs): the faces above and below it never touched, they grow until
// they meet in a new edge. Every slab is a pull whose sides lean, fused to the one under it; the volumes by hand from the sections.
// DF84_DUMP=<folder> writes the results with their volumes (list.txt) for tools/check_step.py.
mod common;
use cadaster_kernel::*;
use common::assert_closed;

const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

fn volume(b: &Body) -> f64 {
    b.volume_measured().unwrap().value
}

/// a slab: its height and for each side (y low, x high, y high, x low) how far out it is at the bottom and how much farther per mm of height
#[derive(Clone, Copy, Debug)]
struct Slab {
    h: f64,
    at: [f64; 4],
    by: [f64; 4],
}

impl Slab {
    fn even(h: f64, x: f64, y: f64, by: f64) -> Slab {
        Slab { h, at: [y, x, y, x], by: [by; 4] }
    }
    fn top(&self, i: usize) -> f64 {
        self.at[i] + self.h * self.by[i]
    }
    fn body(&self, z: f64) -> Body {
        let a = self.at;
        let o = Outline::Path(vec![[-a[3], -a[0]], [a[1], -a[0]], [a[1], a[2]], [-a[3], a[2]]]);
        let l: Vec<Lean> = self.by.iter().map(|k| Lean::Reach(-k * self.h)).collect();
        placed_any(&leaning(&o, self.h, &l).unwrap().body, [0.0, 0.0, z], X, Y, Z).unwrap()
    }
}

/// the ways of the program, in its order
fn fuse(a: &Body, b: &Body) -> Result<Body, String> {
    let how = Combine::Fuse;
    combine(a, b, how).or_else(|_| combine_any(a, b, how).map(|c| c.body)).or_else(|_| combine_touching(a, b, how).map(|c| c.body)).map_err(|e| e.to_string())
}
fn stack(l: &[Slab]) -> Body {
    try_stack(l).unwrap()
}
fn try_stack(l: &[Slab]) -> Result<Body, String> {
    let mut z = 0.0;
    let mut b: Option<Body> = None;
    for s in l {
        let n = s.body(z);
        b = Some(match b { None => n, Some(b) => fuse(&b, &n).map_err(|e| format!("fuse at {z}: {e}"))? });
        z += s.h;
    }
    Ok(b.unwrap())
}

/// the volume of the stack without its ledges: each side goes over from one slab to the next where their planes meet
fn smooth(l: &[Slab]) -> f64 {
    let mut low = vec![0.0];
    l.iter().for_each(|s| low.push(low[low.len() - 1] + s.h));
    let cross: Vec<[f64; 4]> = (1..l.len()).map(|i| std::array::from_fn(|k| {
        let (a, b) = (&l[i - 1], &l[i]);
        if (a.by[k] - b.by[k]).abs() < 1e-12 { low[i] } else { low[i] + (b.at[k] - a.top(k)) / (a.by[k] - b.by[k]) }
    })).collect();
    let side = |k: usize, z: f64| { let i = cross.iter().take_while(|c| c[k] < z).count(); l[i].at[k] + (z - low[i]) * l[i].by[k] };
    let mut cuts: Vec<f64> = cross.iter().flatten().copied().chain([0.0, low[l.len()]]).collect();
    cuts.sort_by(f64::total_cmp);
    let area = |z: f64| (side(0, z) + side(2, z)) * (side(1, z) + side(3, z));
    cuts.windows(2).map(|w| { let (a, z) = (w[0] + 1e-13, w[1] - 1e-13); if z > a { (z - a) / 6.0 * (area(a) + 4.0 * area(0.5 * (a + z)) + area(z)) } else { 0.0 } }).sum()
}

fn dump(name: &str, b: &Body, v: f64) {
    use std::io::Write;
    let Some(dir) = std::env::var_os("DF84_DUMP").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{name}.step")), write_step(std::slice::from_ref(b), name, 1e-6)).unwrap();
    writeln!(std::fs::OpenOptions::new().create(true).append(true).open(dir.join("list.txt")).unwrap(), "{name} {v:.9}").unwrap();
}

/// the level faces that are neither the floor nor the lid
fn ledges(b: &Body) -> Vec<FaceId> {
    let lo = b.vertices.iter().map(|p| p[2]).fold(f64::MAX, f64::min);
    let hi = b.vertices.iter().map(|p| p[2]).fold(f64::MIN, f64::max);
    (0..b.faces.len()).filter(|f| matches!(&b.faces[*f].surface, Surface::Plane { origin, normal } if normal[2].abs() > 0.999999 && origin[2] > lo + 1e-6 && origin[2] < hi - 1e-6)).map(|f| FaceId(f as u32)).collect()
}

fn deg(d: f64) -> f64 {
    d.to_radians().tan()
}
fn on(low: &Slab, w: [f64; 4], by: [f64; 4]) -> Slab {
    Slab { h: 10.0, at: std::array::from_fn(|i| low.top(i) + w[i]), by }
}
fn again(b: &Body) -> Body {
    let text = write_step(std::slice::from_ref(b), "x", 1e-7);
    read_step(text.as_bytes()).unwrap().solids.remove(0).body
}
/// deletes the faces, here and after the way through STEP, and looks at what comes out
fn gone_to(name: &str, b: &Body, want: f64, tol: f64, left: usize) -> Body {
    let mut out = None;
    for (k, b) in [b.clone(), again(b)].iter().enumerate() {
        let d = delete_faces(b, &ledges(b)).unwrap_or_else(|e| panic!("{name} ({k}): {e}"));
        let r = d.change.body;
        r.check().unwrap();
        let v = volume(&r);
        assert!((v - want).abs() < tol, "{name} ({k}): volume {v}, by hand {want}");
        assert_eq!(r.faces.len(), left, "{name} ({k})");
        let grew: f64 = d.groups.iter().map(|g| g.volume).sum();
        assert!((grew - (v - volume(b))).abs() < 1e-6, "{name} ({k}): {grew}");
        for chord in [0.05, 0.01] {
            assert_closed(&r.mesh_checked(chord).unwrap());
        }
        assert_eq!((d.change.faces.len(), d.change.edges.len(), d.change.vertices.len()), (r.faces.len(), r.edges.len(), r.vertices.len()));
        out.get_or_insert(r);
    }
    let r = out.unwrap();
    dump(name, &r, want);
    r
}

#[test]
fn a_band_of_one_width() {
    for w in [0.5, 0.05, 0.005] {
        for (name, a, b) in [("in", -5.0, -20.0), ("out", 20.0, 5.0), ("kink", 5.0, 20.0), ("back", -20.0, -5.0)] {
            for side in [-1.0, 1.0] {
                let low = Slab::even(10.0, 20.0, 15.0, deg(a));
                let l = [low, on(&low, [side * w; 4], [deg(b); 4])];
                gone_to(&format!("band-{name}-{w}-{side}"), &stack(&l), smooth(&l), 1e-7, 10);
            }
        }
    }
}

#[test]
fn walls_that_never_meet() {
    let low = Slab::even(10.0, 20.0, 15.0, deg(5.0));
    // the same lean: the walls run 0.5 cos 5 apart
    let b = stack(&[low, on(&low, [-0.5; 4], [deg(5.0); 4])]);
    let e = delete_faces(&b, &ledges(&b)).unwrap_err();
    assert_eq!(e.refusal, Refusal::EdgeKind);
    assert!(e.text.contains("do not meet when they grow: their surfaces run beside each other, 0.498 apart"), "{e}");
    // one side only
    let b = stack(&[low, on(&low, [-0.5; 4], [deg(5.0), deg(20.0), deg(20.0), deg(20.0)])]);
    assert!(delete_faces(&b, &ledges(&b)).unwrap_err().text.contains("0.498 apart"));
    // they lean a little: they would meet 0.5 / (tan 7 - tan 5) = 14.2 mm higher, and the slab is 10 high
    let b = stack(&[low, on(&low, [-0.5; 4], [deg(7.0); 4])]);
    let e = delete_faces(&b, &ledges(&b)).unwrap_err();
    assert!(e.text.contains("0.5 apart at") && e.text.contains("they would meet only 14.2") && e.text.contains("ends after 10.0"), "{e}");
}

#[test]
fn pieces_of_a_band() {
    // wider on two sides, narrower on the others: two pieces that touch in two corners
    let low = Slab { h: 10.0, at: [15.0, 20.0, 16.0, 21.0], by: [deg(3.0), deg(8.0), deg(-5.0), 0.0] };
    let l = [low, on(&low, [-0.5, 0.25, 0.4, -0.15], [deg(12.0), deg(15.0), deg(6.0), deg(10.0)])];
    let b = stack(&l);
    let all = ledges(&b);
    assert_eq!(all.len(), 2);
    gone_to("pieces", &b, smooth(&l), 1e-7, 10);
    // one of them alone: the other one stays; the band names both
    for f in &all {
        assert_eq!(ledge_band(&b, &[*f]), all);
        let d = delete_faces(&b, &[*f]).unwrap();
        d.change.body.check().unwrap();
        assert_eq!(d.change.body.faces.len(), 11);
        assert_eq!(ledges(&d.change.body).len(), 1);
    }
    // what is no ledge brings nothing with it
    assert_eq!(ledge_band(&b, &[FaceId(1)]), [FaceId(1)]);
}

/// numbers by chance, the same ones every time
struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as f64 / (1u64 << 31) as f64
    }
    fn pick(&mut self, n: usize) -> usize {
        ((self.roll() * n as f64) as usize).min(n - 1)
    }
}
/// every side by chance: flush, touching with another lean, a ledge that looks up or down; all volumes by hand
#[test]
fn bands_by_chance() {
    let t = deg;
    let mut dice = Dice(7);
    let mut count: std::collections::BTreeMap<String, usize> = Default::default();
    for k in 0..std::env::var("MANY").ok().and_then(|x| x.parse().ok()).unwrap_or(400) {
        let low = Slab { h: 10.0, at: [15.0, 20.0, 16.0, 21.0], by: std::array::from_fn(|_| t(dice.roll() * 30.0 - 15.0)) };
        let w = [0.5, 0.05, 0.005][k % 3];
        let kind: [usize; 4] = std::array::from_fn(|_| dice.pick(4));
        let up = Slab {
            h: 10.0,
            at: std::array::from_fn(|i| low.top(i) + [0.0, 0.0, 1.0, -1.0][kind[i]] * w * (0.2 + dice.roll())),
            by: std::array::from_fn(|i| if kind[i] == 0 { low.by[i] } else { low.by[i] + [-1.0, 1.0][dice.pick(2)] * t(6.0 + 10.0 * dice.roll()) }),
        };
        let b = match try_stack(&[low, up]) { Ok(b) => b, Err(e) => { *count.entry(format!("fuse {}", &e[..30])).or_default() += 1; continue } };
        let f = ledges(&b);
        if f.is_empty() { continue }
        let said = match delete_faces(&b, &f) {
            Ok(d) => { let e = volume(&d.change.body) - smooth(&[low, up]); if e.abs() < 1e-6 { "ok".into() } else { println!("{k} {kind:?} {w} off by {e:.2e}"); "another volume".to_string() } }
            Err(e) => { println!("{k} {kind:?} {w} {:?} {e}", up.by.iter().zip(&low.by).map(|(a, b)| (a - b).signum()).collect::<Vec<_>>()); "refused".into() }
        };
        *count.entry(said).or_default() += 1;
    }
    println!("{count:?}");
    assert_eq!(count.len(), 1, "{count:?}");
}

/// a slab with round corners: half sides, radius of the corners, height, farther out per mm of height
#[derive(Clone, Copy, Debug)]
struct Round {
    x: f64,
    y: f64,
    r: f64,
    h: f64,
    by: f64,
}
impl Round {
    fn body(&self, z: f64) -> Body {
        let (x, y, r) = (self.x, self.y, self.r);
        let (a, b) = (x - r, y - r);
        let mut sides = Vec::new();
        for (p, c, q) in [([a, -y], [a, -b], [x, -b]), ([x, b], [a, b], [a, y]), ([-a, y], [-a, b], [-x, b]), ([-x, -b], [-a, -b], [-a, -y])] {
            sides.push(Side::Line(p));
            sides.push(Side::Arc { to: q, center: c, ccw: true });
        }
        let o = Outline::Bent { start: [-a, -y], sides };
        placed_any(&leaning(&o, self.h, &[Lean::Reach(-self.by * self.h); 8]).unwrap_or_else(|e| panic!("{e:?}")).body, [0.0, 0.0, z], X, Y, Z).unwrap()
    }
    fn at(&self, z: f64) -> [f64; 3] {
        [self.x + z * self.by, self.y + z * self.by, (self.r + z * self.by).max(0.0)]
    }
}
fn round_area([x, y, r]: [f64; 3]) -> f64 {
    4.0 * x * y - (4.0 - std::f64::consts::PI) * r * r
}
/// both slabs grown over the whole height: what they have in common where the walls kink outwards, else both together (by sections)
fn grown(low: &Round, up: &Round) -> f64 {
    let half = |[a, b, r]: [f64; 3], x: f64| if x > a { 0.0 } else if x <= a - r { b } else { b - r + (r * r - (x - a + r).powi(2)).max(0.0).sqrt() };
    let area = |z: f64| {
        let (p, q) = (low.at(z), up.at(z - 10.0));
        let (n, m) = (4000, p[0].min(q[0]));
        // (x = m - m u^2: the arcs end upright)
        let both: f64 = (0..n).map(|i| { let u = (i as f64 + 0.5) / n as f64; let x = m - m * u * u; half(p, x).min(half(q, x)) * 2.0 * m * u / n as f64 }).sum::<f64>() * 4.0;
        if low.by > up.by { both } else { round_area(p) + round_area(q) - both }
    };
    let n = 800;
    (0..n).map(|i| area(20.0 * (i as f64 + 0.5) / n as f64) * 20.0 / n as f64).sum()
}
#[test]
fn round_corners() {
    let t = deg;
    for w in [0.5, 0.05, 0.005] {
        for (a, b) in [(5.0, 20.0), (20.0, 5.0), (-5.0, -20.0), (-20.0, -5.0)] {
            for s in [-1.0, 1.0] {
                for dr in [0.0, 0.7, -0.7] {
                    let low = Round { x: 20.0, y: 15.0, r: 6.0, h: 10.0, by: t(a) };
                    let [x, y, r] = low.at(10.0);
                    let up = Round { x: x + s * w, y: y + s * w, r: r + s * w + dr, h: 10.0, by: t(b) };
                    let n = format!("round {w} {a} {b} {s} {dr}");
                    let body = fuse(&low.body(0.0), &up.body(10.0)).unwrap();
                    let z = 10.0 + s * w / (low.by - up.by);
                    let part = |g: &dyn Fn(f64) -> f64, a: f64, z: f64| (z - a) / 6.0 * (g(a) + 4.0 * g(0.5 * (a + z)) + g(z));
                    let want = if dr == 0.0 { part(&|z| round_area(low.at(z)), 0.0, z) + part(&|z| round_area(up.at(z - 10.0)), z, 20.0) } else { grown(&low, &up) };
                    // (the sums over sections are good to 2e-3 of 2e4)
                    gone_to(&n.replace(' ', "_"), &body, want, if dr == 0.0 { 1e-7 } else { 5e-3 }, 18);
                }
            }
        }
    }
}
/// a polygon with n sides round the z axis: how far out each side is and how much farther per mm of height
fn many_sided(n: usize, z: f64, h: f64, at: &[f64], by: &[f64]) -> Option<Body> {
    let dir = |i: usize| { let a = std::f64::consts::TAU * i as f64 / n as f64; [a.cos(), a.sin()] };
    let p: Vec<[f64; 2]> = (0..n).map(|i| {
        let (u, w, a, b) = (dir((i + n - 1) % n), dir(i), at[(i + n - 1) % n], at[i]);
        let d = u[0] * w[1] - u[1] * w[0];
        [(a * w[1] - b * u[1]) / d, (u[0] * b - w[0] * a) / d]
    }).collect();
    let l: Vec<Lean> = by.iter().map(|k| Lean::Reach(-k * h)).collect();
    placed_any(&leaning(&Outline::Path(p), h, &l).ok()?.body, [0.0, 0.0, z], X, Y, Z).ok()
}
/// stacks of 2 to 8 slabs with 3 to 10 sides, every side with its own ledge and lean: all ledges in one call, in both orders
#[test]
fn hulls_by_chance() {
    let mut dice = Dice(3);
    let mut count: std::collections::BTreeMap<String, usize> = Default::default();
    for k in 0..std::env::var("MANY").ok().and_then(|x| x.parse().ok()).unwrap_or(40) {
        let (n, m) = (3 + dice.pick(8), 2 + dice.pick(7));
        let w = [0.5, 0.05, 0.005][k % 3];
        let mut at: Vec<f64> = (0..n).map(|_| 30.0 + dice.roll()).collect();
        let mut by: Vec<f64> = (0..n).map(|_| 0.1 + 0.02 * dice.roll()).collect();
        let kind = dice.pick(3);
        let mut b: Option<Body> = None;
        let mut bad = false;
        let mut wide = vec![];
        for i in 0..m {
            let Some(s) = many_sided(n, 5.0 * i as f64, 5.0, &at, &by) else { bad = true; break };
            wide.push((at.clone(), by.clone()));
            b = match b.take() { None => Some(s), Some(b) => match fuse(&b, &s) { Ok(x) => Some(x), Err(e) => { println!("{k} fuse {e}"); bad = true; break } } };
            for j in 0..n {
                let more = [0.15, -0.15, if i % 2 == 0 { 0.2 } else { -0.2 }][kind] + 0.05 * dice.roll();
                let new = (by[j] + more) * if kind < 2 { 0.8 } else { 1.0 };
                // (they meet within a quarter of the height of a slab)
                let step = (w * (0.3 + dice.roll())).min(1.25 * (new - by[j]).abs());
                at[j] += 5.0 * by[j] + [step, -step, step][dice.pick(3)];
                by[j] = new;
            }
        }
        let Some(b) = b.filter(|_| !bad) else { *count.entry("no body".into()).or_default() += 1; continue };
        let f = ledges(&b);
        let now = std::time::Instant::now();
        let made = delete_faces(&b, &f);
        let took = now.elapsed();
        let mut back = f.clone();
        back.reverse();
        let other = delete_faces(&b, &back);
        assert_eq!(made.is_ok(), other.is_ok());
        if let (Ok(a), Ok(b)) = (&made, &other) { assert!((volume(&a.change.body) - volume(&b.change.body)).abs() < 1e-7) }
        let e = match made {
            Ok(d) => { d.change.body.check().unwrap(); assert_closed(&d.change.body.mesh_checked(0.02).unwrap()); println!("{k} n {n} m {m} {w} kind {kind}: {} faces, volume {:+.3e} left {} {took:?}", f.len(), volume(&d.change.body) - volume(&b), d.change.body.faces.len() as i64 - (n * m + 2) as i64); dump(&format!("stack{k}"), &d.change.body, volume(&d.change.body)); "ok".into() }
            Err(e) => { println!("{k} n {n} m {m} {w} kind {kind}: {} faces {e} {took:?}", f.len()); "refused".to_string() }
        };
        *count.entry(e).or_default() += 1;
    }
    println!("{count:?}");
    assert_eq!(count.len(), 1, "{count:?}");
}

/// rings of a dimple (one of a turned tool): the faces beside a ring grow until they meet; and what cannot go names what can
#[test]
fn a_ring_out_of_a_dimple() {
    let plate = placed_any(&prism(&common::rect(40.0, 40.0), &[], 15.0).unwrap(), [-20.0, -20.0, 0.0], X, Y, Z).unwrap();
    let put = |t: &Body| placed_any(t, [0.0, 0.0, 5.0], X, Y, Z).unwrap();
    let frustum = |a: f64, z: f64, h: f64| std::f64::consts::PI / 3.0 * h * (a * a + a * z + z * z);
    // cones: radius 0 3 5 7 9 at the heights 0 1 3 6 10 over the tip
    let p = [[0.0, 0.0], [3.0, 1.0], [5.0, 3.0], [7.0, 6.0], [9.0, 10.0]];
    let tool = revolve(&[p[0], p[1], p[2], p[3], p[4], [9.0, 12.0], [0.0, 12.0]]).unwrap();
    let b = combine_any(&plate, &put(&tool), Combine::Cut).unwrap().body;
    let dug = |p: &[[f64; 2]]| p.windows(2).map(|w| frustum(w[0][0], w[1][0], w[1][1] - w[0][1])).sum::<f64>();
    assert!((volume(&b) - (24000.0 - dug(&p))).abs() < 1e-7);
    // the ring from 5 to 7: z = 1 + (r - 3) and z = 6 + 2 (r - 7) meet at r = 6, z = 4
    let ring = (0..b.faces.len()).find(|f| matches!(&b.faces[*f].surface, Surface::Cone { half_angle, .. } if (half_angle.tan() - 2.0 / 3.0).abs() < 1e-9)).unwrap();
    let d = delete_faces(&b, &[FaceId(ring as u32)]).unwrap();
    let want = 24000.0 - dug(&[p[0], p[1], [6.0, 4.0], p[4]]);
    assert!((volume(&d.change.body) - want).abs() < 1e-7);
    dump("ring", &d.change.body, want);
    // a ball at the bottom, and the cone over the ring goes past it: no whole ball may be left as a hollow in the open air
    let ball = Outline::Bent { start: [0.0, 0.0], sides: vec![
        Side::Arc { to: [3.0, 6.0 - 27.0f64.sqrt()], center: [0.0, 6.0], ccw: true }, Side::Line([5.0, 2.0833]), Side::Line([7.0, 4.0833]), Side::Line([12.0, 12.0]), Side::Line([0.0, 12.0]), Side::Line([0.0, 0.0])] };
    let b = combine_any(&plate, &put(&revolve_outline(&ball).unwrap()), Combine::Cut).unwrap().body;
    let ring = (0..b.faces.len()).find(|f| matches!(&b.faces[*f].surface, Surface::Cone { half_angle, .. } if half_angle.tan() > 1.1)).unwrap();
    let e = delete_faces(&b, &[FaceId(ring as u32)]).unwrap_err();
    assert!(e.text.contains("as a hollow outside of the material") && e.text.contains("What can be deleted: faces"), "{e}");
}
