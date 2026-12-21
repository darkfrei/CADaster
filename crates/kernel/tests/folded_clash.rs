// block 13: where a folded sheet runs into itself (`folded_clashes`)
mod common;
use cadaster_kernel::{folded, folded_clashes, Clash, Flange, Refusal, SheetPart};
use common::*;
use std::f64::consts::PI;

fn rect_pts(w: f64, h: f64) -> Vec<[f64; 2]> {
    vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]]
}

fn rect_out(from: f64, to: f64, h: f64) -> Vec<[f64; 2]> {
    vec![[from, 0.0], [to, 0.0], [to, h], [from, h]]
}

fn flange(side: usize, from: f64, to: f64, angle: f64, radius: f64, outline: Vec<[f64; 2]>, flanges: Vec<Flange>) -> Flange {
    Flange { side, from, to, angle, radius, outline, flanges }
}

fn wall(side: usize, from: f64, to: f64, angle: f64, radius: f64, h: f64) -> Flange {
    flange(side, from, to, angle, radius, rect_out(from, to, h), vec![])
}

fn corner_walls(from0: f64, to0: f64, from1: f64, to1: f64, out0: Vec<[f64; 2]>, out1: Vec<[f64; 2]>) -> Vec<Flange> {
    vec![flange(0, from0, to0, 90.0, 2.0, out0, vec![]), flange(1, from1, to1, 90.0, 2.0, out1, vec![])]
}

fn part(path: &[usize], bend: bool) -> SheetPart {
    SheetPart { path: path.to_vec(), bend }
}

fn find<'a>(list: &'a [Clash], a: &SheetPart, b: &SheetPart) -> Option<&'a Clash> {
    list.iter().find(|c| (&c.first == a && &c.second == b) || (&c.first == b && &c.second == a))
}

// the distance of the point p from the segment a-b
fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

// ---------------------------------------------------------------------------------------
// 1. the cases of block 12, test 5

#[test]
fn neighbouring_walls_full_length_touch_at_the_corner() {
    let base = rect_pts(100.0, 100.0);
    let fl = corner_walls(0.0, 100.0, 0.0, 100.0, rect_out(0.0, 100.0, 30.0), rect_out(0.0, 100.0, 30.0));
    assert_eq!(folded(&base, 2.0, &fl).unwrap_err(), Refusal::SelfOverlap);
    let list = folded_clashes(&base, 2.0, &fl, 0.0).unwrap();
    println!("CORNER {:?}", list);
    // exactly one entry: the two bends. They meet along the one line x = 100, y = 0 (bend 0 lies
    // at y <= 0 and x <= 100, bend 1 at x >= 100 and y >= 0): they touch, they share no volume
    assert_eq!(list.len(), 1);
    let c = &list[0];
    assert!(c.first.bend && c.second.bend);
    assert_eq!((c.first.path.clone(), c.second.path.clone()), (vec![0], vec![1]));
    assert_eq!(c.distance, 0.0);
    assert!(!c.overlap);
    for p in c.at {
        assert!(dist3(p, [100.0, 0.0, 2.0]) < 2.1, "at {:?}", c.at);
    }
    // the point in the coordinates of the bends: s along the side, the angle in 0..=90
    assert!((c.on[0][0] - 100.0).abs() < 1e-6 && (c.on[1][0] - 0.0).abs() < 1e-6, "on {:?}", c.on);
    assert!(c.on[0][1] >= 0.0 && c.on[0][1] <= 90.0 && c.on[1][1] >= 0.0 && c.on[1][1] <= 90.0);
    // with the relief of 6 mm the sheet is clear, with a clearance of 5 the walls are listed
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, rect_out(6.0, 94.0, 30.0), rect_out(6.0, 94.0, 30.0));
    assert!(folded_clashes(&base, 2.0, &fl, 0.0).unwrap().is_empty());
    let near = folded_clashes(&base, 2.0, &fl, 5.0).unwrap();
    assert!(!near.is_empty());
    assert!(near.windows(2).all(|w| w[0].distance <= w[1].distance));
}

fn out0(d: f64) -> Vec<[f64; 2]> {
    vec![[6.0, 0.0], [94.0, 0.0], [94.0 + d, 60.0], [6.0, 60.0]]
}
fn out1(d: f64) -> Vec<[f64; 2]> {
    vec![[6.0, 0.0], [94.0, 0.0], [94.0, 60.0], [6.0 - d, 60.0]]
}

#[test]
fn widened_walls_collide() {
    let base = rect_pts(100.0, 100.0);
    for d in [20.0, 8.2] {
        let fl = corner_walls(6.0, 94.0, 6.0, 94.0, out0(d), out1(d));
        assert_eq!(folded(&base, 2.0, &fl).unwrap_err(), Refusal::SelfOverlap);
        let list = folded_clashes(&base, 2.0, &fl, 0.0).unwrap();
        println!("WIDENED {} {:?}", d, list);
        let c = find(&list, &part(&[0], false), &part(&[1], false)).expect("a clash between the two walls");
        assert!(c.overlap);
        assert_eq!(c.distance, 0.0);
        assert!(c.at[0] == c.at[1]);
    }
}

#[test]
fn walls_short_of_each_other() {
    let base = rect_pts(100.0, 100.0);
    // the cut sides face each other 0.2 mm apart in x (wall 0 reaches x = 101.8, wall 1 stands from
    // x = 102) and 0.2 mm in y (wall 0 lies at y <= -2, the cut side of wall 1 reaches y = -1.8):
    // the corners are 0.2 sqrt 2 apart
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, out0(7.8), out1(7.8));
    assert!(folded(&base, 2.0, &fl).is_ok());
    assert!(folded_clashes(&base, 2.0, &fl, 0.0).unwrap().is_empty());
    assert!(folded_clashes(&base, 2.0, &fl, 0.1).unwrap().is_empty());
    assert!(folded_clashes(&base, 2.0, &fl, 0.28).unwrap().is_empty());
    let list = folded_clashes(&base, 2.0, &fl, 0.5).unwrap();
    println!("SHORT {:?}", list);
    assert_eq!(list.len(), 1);
    let c = &list[0];
    assert_eq!((c.first.clone(), c.second.clone()), (part(&[0], false), part(&[1], false)));
    assert!((c.distance - 0.2 * 2f64.sqrt()).abs() < 1e-9, "distance {}", c.distance);
    assert!(!c.overlap);
    assert!((dist3(c.at[0], c.at[1]) - c.distance).abs() < 1e-9);
    let (o0, o1) = (out0(7.8), out1(7.8));
    assert!(seg_dist(c.on[0], o0[1], o0[2]) < 1e-9, "on {:?}", c.on);
    assert!(seg_dist(c.on[1], o1[3], o1[0]) < 1e-9, "on {:?}", c.on);
    // wall 1 cut so that it reaches y = -2 (d = 8): only the 0.2 in x is left, the distance is 0.2
    let fl = corner_walls(6.0, 94.0, 6.0, 94.0, out0(7.8), out1(8.0));
    assert!(folded(&base, 2.0, &fl).is_ok());
    assert!(folded_clashes(&base, 2.0, &fl, 0.1).unwrap().is_empty());
    let list = folded_clashes(&base, 2.0, &fl, 0.5).unwrap();
    assert_eq!(list.len(), 1);
    let c = &list[0];
    assert_eq!((c.first.clone(), c.second.clone()), (part(&[0], false), part(&[1], false)));
    assert!((c.distance - 0.2).abs() < 1e-9, "distance {}", c.distance);
    let o1 = out1(8.0);
    assert!(seg_dist(c.on[0], o0[1], o0[2]) < 1e-9, "on {:?}", c.on);
    assert!(seg_dist(c.on[1], o1[3], o1[0]) < 1e-9, "on {:?}", c.on);
}

// ---------------------------------------------------------------------------------------
// 2. distances by hand

#[test]
fn walls_leaning_towards_each_other() {
    // plate 100 x 60, t 2, r 2: walls on sides 0 (y = 0) and 2 (y = 60), angle 120, height h.
    // The top edge of a wall: the outer corner of the tip lies at y = -sin(120) r + h cos(60)
    // from the side, so the two tips are 60 + 2 (sqrt 3 / 2) r - h apart (r = 2: 60 + sqrt 3 * 2 - h)
    let base = rect_pts(100.0, 60.0);
    let (t, r) = (2.0, 2.0);
    for h in [40.0, 45.0, 50.0] {
        let fl = vec![wall(0, 0.0, 100.0, 120.0, r, h), wall(2, 0.0, 100.0, 120.0, r, h)];
        let list = folded_clashes(&base, t, &fl, 1000.0).unwrap();
        let c = find(&list, &part(&[0], false), &part(&[1], false)).expect("the two walls");
        let expect = 60.0 + 3f64.sqrt() * r - h;
        assert!((c.distance - expect).abs() < 1e-9, "h {}: {} vs {}", h, c.distance, expect);
        assert!(!c.overlap);
        // the two nearest points are the top corners of the two tips: the same height, the same x range
        assert!((c.at[0][2] - c.at[1][2]).abs() < 1e-9);
        assert!((dist3(c.at[0], c.at[1]) - expect).abs() < 1e-9);
        // the wall against the plate: from the lower tip corner of the root of the wall
        let cp = find(&list, &part(&[0], false), &part(&[], false)).expect("wall and plate");
        let e = (3f64.sqrt() / 2.0 * r).hypot(1.5 * (t + r) - 0.5 * t - t);
        assert!((cp.distance - e).abs() < 1e-9, "wall to plate {} vs {}", cp.distance, e);
    }
    // 100 mm walls lean through each other
    let fl = vec![wall(0, 0.0, 100.0, 120.0, r, 70.0), wall(2, 0.0, 100.0, 120.0, r, 70.0)];
    let list = folded_clashes(&base, t, &fl, 0.0).unwrap();
    assert!(find(&list, &part(&[0], false), &part(&[1], false)).map_or(false, |c| c.overlap));
    assert_eq!(folded(&base, t, &fl).unwrap_err(), Refusal::SelfOverlap);
}

#[test]
fn hem_down_to_the_plate() {
    // a wall 90 degrees up, height 30; on its far side a rim of angle 170 and length l turned
    // back over the plate and down. By hand: with s = sin(10), c = cos(10) the end of the rim
    // (the corner on the side of its upper face) lies at the height
    //   (t + r) + 30 + (t + r) s - l c - t s
    // above the lower face of the plate, so it is that height - t above the plate.
    let base = rect_pts(100.0, 60.0);
    let (t, r) = (2.0, 2.0);
    let (s, c) = (10f64.to_radians().sin(), 10f64.to_radians().cos());
    for l in [10.0, 20.0, 30.0] {
        let mut w = wall(0, 0.0, 100.0, 90.0, r, 30.0);
        w.flanges.push(flange(2, 0.0, 100.0, 170.0, r, rect_out(0.0, 100.0, l), vec![]));
        let fl = vec![w];
        let list = folded_clashes(&base, t, &fl, 1000.0).unwrap();
        let cp = find(&list, &part(&[0, 0], false), &part(&[], false)).expect("rim and plate");
        let height = (t + r) + 30.0 + (t + r) * s - l * c - t * s;
        let expect = height - t;
        assert!((cp.distance - expect).abs() < 1e-9, "l {}: {} vs {}", l, cp.distance, expect);
        assert!(!cp.overlap);
        // the point on the plate (x, y) and on the rim (s, w): the rim end is at w = l
        let (ip, ir) = if cp.first.path.is_empty() { (0, 1) } else { (1, 0) };
        assert!((cp.on[ip][0] - cp.at[ip][0]).abs() < 1e-9 && (cp.on[ip][1] - cp.at[ip][1]).abs() < 1e-9);
        assert!((cp.on[ir][1] - l).abs() < 1e-9, "on {:?}", cp.on);
        assert!((cp.at[ip][2] - t).abs() < 1e-9);
    }
    // 40 mm: the rim pierces the plate
    let mut w = wall(0, 0.0, 100.0, 90.0, r, 30.0);
    w.flanges.push(flange(2, 0.0, 100.0, 170.0, r, rect_out(0.0, 100.0, 40.0), vec![]));
    let list = folded_clashes(&base, t, &[w], 0.0).unwrap();
    let cp = find(&list, &part(&[0, 0], false), &part(&[], false)).expect("rim and plate");
    assert!(cp.overlap && cp.distance == 0.0);
}

#[test]
fn owners_shape_is_clear() {
    let (base, fl) = owner();
    assert!(folded_clashes(&base, 4.0, &fl, 0.0).unwrap().is_empty());
    assert!(folded_clashes(&base, 4.0, &fl, 1e-6).unwrap().is_empty());
}

fn owner() -> (Vec<[f64; 2]>, Vec<Flange>) {
    let base = rect_pts(2000.0, 400.0);
    let rim = |len: f64, ang: f64| flange(2, 0.0, len, ang, 10.0, rect_out(0.0, len, 50.0), vec![]);
    let left = flange(3, 20.0, 380.0, 60.0, 10.0, rect_out(20.0, 380.0, 250.0), vec![rim(360.0, -60.0)]);
    let front = flange(0, 30.0, 1980.0, 70.0, 10.0, rect_out(30.0, 1980.0, 240.0), vec![rim(1950.0, -70.0)]);
    let back = wall(2, 20.0, 1970.0, 90.0, 10.0, 240.0);
    (base, vec![left, front, back])
}

// ---------------------------------------------------------------------------------------
// 3. against OpenCascade

type V3 = [f64; 3];

#[derive(Clone, Copy)]
struct Fr {
    o: V3,
    x: V3,
    y: V3,
    n: V3,
}

fn comb(a: V3, s: f64, b: V3, u: f64) -> V3 {
    [a[0] * s + b[0] * u, a[1] * s + b[1] * u, a[2] * s + b[2] * u]
}

fn area2(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1]).sum::<f64>() / 2.0
}

// the frame of the piece reached by `path` (the formulas of the passport of block 12)
fn frame_of(base: &[[f64; 2]], t: f64, flanges: &[Flange], path: &[usize]) -> Fr {
    let mut fr = Fr { o: [0.0; 3], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], n: [0.0, 0.0, 1.0] };
    let mut poly: Vec<[f64; 2]> = base.to_vec();
    let mut fl = flanges;
    for &i in path {
        let f = &fl[i];
        let m = poly.len();
        let (a, b) = (poly[f.side], poly[(f.side + 1) % m]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        let o2 = if area2(&poly) > 0.0 { [d[1], -d[0]] } else { [-d[1], d[0]] };
        let e3 = comb(fr.x, d[0], fr.y, d[1]);
        let o3 = comb(fr.x, o2[0], fr.y, o2[1]);
        let a3 = [fr.o[0] + a[0] * fr.x[0] + a[1] * fr.y[0], fr.o[1] + a[0] * fr.x[1] + a[1] * fr.y[1], fr.o[2] + a[0] * fr.x[2] + a[1] * fr.y[2]];
        let (s, c) = f.angle.to_radians().sin_cos();
        let wdir = comb(o3, c, fr.n, s);
        let nc = comb(fr.n, c, o3, -s);
        let origin = if f.angle > 0.0 {
            let k = t + f.radius;
            [a3[0] + k * (fr.n[0] - nc[0]), a3[1] + k * (fr.n[1] - nc[1]), a3[2] + k * (fr.n[2] - nc[2])]
        } else {
            [a3[0] + f.radius * (nc[0] - fr.n[0]), a3[1] + f.radius * (nc[1] - fr.n[1]), a3[2] + f.radius * (nc[2] - fr.n[2])]
        };
        fr = Fr { o: origin, x: e3, y: wdir, n: nc };
        poly = f.outline.clone();
        fl = &f.flanges;
    }
    fr
}

// the flanges that lead to the piece at `path`, and nothing else
fn chain(flanges: &[Flange], path: &[usize]) -> Vec<Flange> {
    if path.is_empty() {
        return vec![];
    }
    let mut f = flanges[path[0]].clone();
    f.flanges = chain(&flanges[path[0]].flanges, &path[1..]);
    vec![f]
}

fn outline_at<'a>(base: &'a [[f64; 2]], flanges: &'a [Flange], path: &[usize]) -> &'a [[f64; 2]] {
    let mut fl = flanges;
    let mut out = base;
    for &i in path {
        out = &fl[i].outline;
        fl = &fl[i].flanges;
    }
    out
}

fn side_len(p: &[[f64; 2]], i: usize) -> f64 {
    let (a, b) = (p[i], p[(i + 1) % p.len()]);
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn random_flange(rng: &mut Rng, p: &[[f64; 2]], depth: usize, tall: bool) -> Flange {
    let n = p.len();
    let mut side = (rng.next() * n as f64) as usize % n;
    if rng.next() < 0.03 {
        side = n + 2;
    }
    let l = if side < n { side_len(p, side) } else { 50.0 };
    let from = l * rng.range(0.0, 0.8);
    let mut to = from + l * rng.range(0.05, 0.7);
    if rng.next() < 0.85 {
        to = to.min(l);
    }
    if to <= from {
        to = from + 1.0;
    }
    let angle = if rng.next() < 0.5 { rng.range(-170.0, 170.0) } else { [30.0, 45.0, 60.0, 90.0, -90.0, 120.0, -60.0][(rng.next() * 7.0) as usize % 7] };
    let radius = rng.range(0.5, 12.0);
    let h = if tall { rng.range(30.0, 200.0) } else { rng.range(5.0, 80.0) };
    let grow = if rng.next() < 0.3 || tall { rng.range(-0.4, if tall { 1.5 } else { 0.8 }) * (to - from) } else { 0.0 };
    let mut outline = vec![[from, 0.0], [to, 0.0], [to + grow, h], [from - grow, h]];
    if rng.next() < 0.3 {
        outline.reverse();
    }
    let mut flanges = Vec::new();
    if depth == 0 && rng.next() < 0.35 {
        let m = outline.len();
        let far = (0..m).find(|&i| outline[i][1] == h && outline[(i + 1) % m][1] == h).unwrap_or(0);
        flanges.push(random_flange(rng, &outline, depth + 1, tall));
        flanges[0].side = far;
        let fl = side_len(&outline, far);
        flanges[0].from = fl * rng.range(0.0, 0.3);
        flanges[0].to = fl * rng.range(0.5, 1.0);
        let (f, t2) = (flanges[0].from, flanges[0].to);
        let h2 = rng.range(5.0, 40.0);
        flanges[0].outline = vec![[f, 0.0], [t2, 0.0], [t2, h2], [f, h2]];
        flanges[0].flanges.clear();
    }
    Flange { side, from, to, angle, radius, outline, flanges }
}

fn random_plate(rng: &mut Rng) -> Vec<[f64; 2]> {
    let mut p = if rng.next() < 0.6 {
        rect_pts(rng.range(30.0, 300.0), rng.range(30.0, 300.0))
    } else {
        let n = 3 + (rng.next() * 4.0) as usize;
        let mut angs: Vec<f64> = (0..n).map(|k| (k as f64 + rng.range(0.0, 0.8)) * 2.0 * PI / n as f64).collect();
        angs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        angs.iter()
            .map(|a| {
                let r = rng.range(40.0, 150.0);
                [r * a.cos(), r * a.sin()]
            })
            .collect()
    };
    if rng.next() < 0.5 {
        p.reverse();
    }
    p
}

fn random_input(rng: &mut Rng, tall: bool) -> (Vec<[f64; 2]>, f64, Vec<Flange>) {
    let base = random_plate(rng);
    let t = rng.range(0.5, 6.0);
    let nf = (rng.next() * 5.0) as usize;
    let fl: Vec<Flange> = (0..nf).map(|_| random_flange(rng, &base, 0, tall)).collect();
    (base, t, fl)
}

#[test]
fn against_opencascade() {
    std::fs::create_dir_all("/tmp/b13").unwrap();
    let mut rng = Rng(0x00c0_ffee_1357_9bdf);
    struct Case {
        a: Vec<usize>,
        b: Vec<usize>,
        dist: f64,
        va: f64,
        vb: f64,
    }
    let mut cases: Vec<Case> = Vec::new();
    let mut json = String::from("[");
    let mut tried = 0;
    while cases.len() < 90 && tried < 4000 {
        tried += 1;
        let (base, t, fl) = random_input(&mut rng, false);
        if fl.is_empty() || folded(&base, t, &fl).is_err() {
            continue;
        }
        let list = folded_clashes(&base, t, &fl, 1e6).unwrap();
        let flats: Vec<&Clash> = list.iter().filter(|c| !c.first.bend && !c.second.bend).collect();
        if flats.is_empty() {
            continue;
        }
        let c = flats[(rng.next() * flats.len() as f64) as usize % flats.len()];
        assert!(!c.overlap && c.distance > 0.0);
        let k = cases.len();
        let mut pl = Vec::new();
        for (side, path) in [("a", &c.first.path), ("b", &c.second.path)] {
            let body = folded(&base, t, &chain(&fl, path)).unwrap();
            let file = format!("/tmp/b13/occ_{}_{}.step", k, side);
            std::fs::write(&file, body.step("piece")).unwrap();
            let plane = if path.is_empty() {
                "null".to_string()
            } else {
                let fr = frame_of(&base, t, &fl, path);
                format!("[[{:.15},{:.15},{:.15}],[{:.15},{:.15},{:.15}]]", fr.o[0], fr.o[1], fr.o[2], fr.y[0], fr.y[1], fr.y[2])
            };
            pl.push((file, plane));
        }
        if k > 0 {
            json.push(',');
        }
        json.push_str(&format!("{{\"a\":\"{}\",\"pa\":{},\"b\":\"{}\",\"pb\":{}}}", pl[0].0, pl[0].1, pl[1].0, pl[1].1));
        let vol = |path: &Vec<usize>| t * area2(outline_at(&base, &fl, path)).abs();
        cases.push(Case { a: c.first.path.clone(), b: c.second.path.clone(), dist: c.distance, va: vol(&c.first.path), vb: vol(&c.second.path) });
    }
    json.push(']');
    std::fs::write("/tmp/b13/occ_cases.json", &json).unwrap();
    let out = std::process::Command::new("python3").args([concat!(env!("CARGO_MANIFEST_DIR"), "/tests/occ_dist.py"), "/tmp/b13/occ_cases.json"]).output().expect("python3");
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(out.status.success(), "python: {}", String::from_utf8_lossy(&out.stderr));
    let (mut used, mut worst) = (0, 0.0f64);
    for line in text.lines() {
        let v: Vec<f64> = line.split_whitespace().map(|x| x.parse().unwrap()).collect();
        let c = &cases[v[0] as usize];
        // only the cases where the cut left exactly the two pieces
        if rel(v[1], c.va) > 1e-6 || rel(v[2], c.vb) > 1e-6 {
            continue;
        }
        used += 1;
        let err = (v[3] - c.dist).abs();
        worst = worst.max(err);
        assert!(err <= 1e-6, "case {} paths {:?} {:?}: occ {} kernel {}", v[0], c.a, c.b, v[3], c.dist);
    }
    println!("OCC tried {} cases {} used {} worst difference {:e}", tried, cases.len(), used, worst);
    assert!(used >= 30, "only {} usable cases", used);
}

// ---------------------------------------------------------------------------------------
// 4. consistency with `folded`

// a sheet made to collide: walls on several sides of a small plate, tall, leaning, widened
fn collide_input(rng: &mut Rng) -> (Vec<[f64; 2]>, f64, Vec<Flange>) {
    let w = rng.range(40.0, 200.0);
    let h = rng.range(40.0, 200.0);
    let base = rect_pts(w, h);
    let t = rng.range(0.5, 5.0);
    let mut fl = Vec::new();
    for side in 0..4 {
        if rng.next() < 0.75 {
            let l = side_len(&base, side);
            let (from, to) = if rng.next() < 0.5 { (0.0, l) } else { (l * rng.range(0.0, 0.2), l * rng.range(0.8, 1.0)) };
            let angle = [90.0, 75.0, 105.0, 60.0, 120.0, 90.0, 135.0][(rng.next() * 7.0) as usize % 7];
            let hh = rng.range(15.0, 150.0);
            let g = rng.range(-0.1, 0.5) * (to - from);
            let mut f = flange(side, from, to, angle, rng.range(0.5, 8.0), vec![[from, 0.0], [to, 0.0], [to + g, hh], [from - g, hh]], vec![]);
            if rng.next() < 0.3 {
                let (a, b) = (f.outline[3], f.outline[2]);
                f.flanges.push(flange(2, 0.0, side_len(&f.outline, 2).min(b[0] - a[0]), -rng.range(30.0, 150.0), rng.range(0.5, 5.0), rect_out(0.0, (b[0] - a[0]).min(side_len(&f.outline, 2)), rng.range(5.0, 60.0)), vec![]));
            }
            fl.push(f);
        }
    }
    (base, t, fl)
}

fn consistency(seed: u64, tall: bool, n: usize, far_entries: &mut usize, all_entries: &mut usize) -> (usize, usize, usize) {
    let mut rng = Rng(seed);
    let (mut ok, mut over, mut other) = (0, 0, 0);
    for _ in 0..n {
        let (base, t, fl) = if tall { collide_input(&mut rng) } else { random_input(&mut rng, false) };
        let f = folded(&base, t, &fl);
        let c0 = folded_clashes(&base, t, &fl, 0.0);
        let c6 = folded_clashes(&base, t, &fl, 1e-6);
        match (&f, &c0, &c6) {
            (Ok(_), Ok(_), Ok(_)) => {
                ok += 1;
            }
            (Err(Refusal::SelfOverlap), Ok(l0), Ok(_)) => {
                over += 1;
                assert!(!l0.is_empty(), "folded refuses, no clash: {:?} {} {:?}", base, t, fl);
            }
            (Err(e), Err(e0), Err(e6)) => {
                other += 1;
                assert_eq!(e, e0);
                assert_eq!(e0, e6);
            }
            // the refusals that only the building has (the safety net): clashes may be Ok
            (Err(Refusal::Unsupported), Ok(_), Ok(_)) => other += 1,
            _ => panic!("inconsistent: {:?} / {:?} for {:?} {} {:?}", f.as_ref().err(), c0.as_ref().err(), base, t, fl),
        }
        // folded_clashes(1e-6) empty -> folded does not refuse with SelfOverlap
        if let Ok(l6) = &c6 {
            if l6.is_empty() {
                assert_ne!(f.as_ref().err(), Some(&Refusal::SelfOverlap), "{:?} {} {:?}", base, t, fl);
            }
        }
        if let Ok(l0) = &c0 {
            *far_entries += l0.iter().filter(|c| c.distance > 0.0).count();
            *all_entries += l0.len();
        }
        // folded builds -> with clearance 0 no entry (folded would not refuse a pair the list has)
        if f.is_ok() {
            if let Ok(l0) = &c0 {
                assert!(l0.is_empty(), "folded builds but clashes lists {:?} for {:?} {} {:?}", l0, base, t, fl);
            }
        }
    }
    (ok, over, other)
}

#[test]
fn consistent_with_folded_on_random_inputs() {
    let (mut far, mut all) = (0, 0);
    let (ok, over, other) = consistency(0x1234_5678_9abc_def1, false, 2000, &mut far, &mut all);
    println!("CONSISTENT plain: ok {} overlap {} other {}; entries at clearance 0: {} of which with distance > 0: {}", ok, over, other, all, far);
    assert!(ok > 100 && over > 10);
}

#[test]
fn consistent_with_folded_on_colliding_inputs() {
    let (mut far, mut all) = (0, 0);
    let (ok, over, other) = consistency(0x0bad_cafe_1111_2222, true, 2000, &mut far, &mut all);
    println!("CONSISTENT tall: ok {} overlap {} other {}; entries at clearance 0: {} of which with distance > 0: {}", ok, over, other, all, far);
    assert!(over > 300 && ok > 100);
}

// ---------------------------------------------------------------------------------------
// 5. bad input

#[test]
fn bad_input() {
    let base = rect_pts(100.0, 60.0);
    let good = wall(0, 0.0, 100.0, 90.0, 2.0, 30.0);
    let mut cases: Vec<(Vec<[f64; 2]>, f64, Vec<Flange>)> = Vec::new();
    cases.push((base.clone(), f64::NAN, vec![good.clone()]));
    cases.push((base.clone(), f64::INFINITY, vec![]));
    cases.push((base.clone(), 0.0, vec![good.clone()]));
    cases.push((base.clone(), -1.0, vec![good.clone()]));
    cases.push((vec![[0.0, 0.0], [1.0, 1.0]], 2.0, vec![]));
    cases.push((vec![[0.0, 0.0], [10.0, 10.0], [10.0, 0.0], [0.0, 10.0]], 2.0, vec![]));
    cases.push((vec![[0.0, 0.0], [10.0, 0.0], [20.0, 0.0]], 2.0, vec![]));
    let mut f = good.clone();
    f.side = 9;
    cases.push((base.clone(), 2.0, vec![f]));
    let mut f = good.clone();
    f.to = 120.0;
    cases.push((base.clone(), 2.0, vec![f]));
    let mut f = good.clone();
    f.angle = 0.0;
    cases.push((base.clone(), 2.0, vec![f]));
    let mut f = good.clone();
    f.angle = 180.0;
    cases.push((base.clone(), 2.0, vec![f]));
    let mut f = good.clone();
    f.radius = -1.0;
    cases.push((base.clone(), 2.0, vec![f]));
    let mut f = good.clone();
    f.to = f.from;
    cases.push((base.clone(), 2.0, vec![f]));
    let mut f = good.clone();
    f.outline = rect_out(0.0, 90.0, 30.0);
    cases.push((base.clone(), 2.0, vec![f]));
    let mut f = good.clone();
    f.radius = f64::NAN;
    cases.push((base.clone(), 2.0, vec![f]));
    cases.push((base.clone(), 2.0, vec![good.clone(), good.clone()]));
    for (b, t, fl) in &cases {
        let want = folded(b, *t, fl);
        let got = folded_clashes(b, *t, fl, 0.0);
        match (want, got) {
            (Err(Refusal::SelfOverlap), Ok(_)) => {}
            (Err(e), Err(g)) => assert_eq!(e, g, "{:?} {} {:?}", b, t, fl),
            (a, g) => panic!("{:?} / {:?} for {:?} {} {:?}", a.err(), g.err(), b, t, fl),
        }
    }
    // the clearance
    assert_eq!(folded_clashes(&base, 2.0, &[good.clone()], f64::NAN).unwrap_err(), Refusal::NotFinite);
    assert_eq!(folded_clashes(&base, 2.0, &[good.clone()], f64::INFINITY).unwrap_err(), Refusal::NotFinite);
    assert_eq!(folded_clashes(&base, 2.0, &[good.clone()], f64::NEG_INFINITY).unwrap_err(), Refusal::NotFinite);
    assert_eq!(folded_clashes(&base, 2.0, &[good.clone()], -0.001).unwrap_err(), Refusal::NotPositive);
    assert_eq!(folded_clashes(&base, 2.0, &[good.clone()], -1e-300).unwrap_err(), Refusal::NotPositive);
    assert!(folded_clashes(&base, 2.0, &[good.clone()], 0.0).unwrap().is_empty());
    assert!(folded_clashes(&base, 2.0, &[good.clone()], -0.0).unwrap().is_empty());
    // a negative clearance with another bad number: the first kind in the order of folded
    assert_eq!(folded_clashes(&base, f64::NAN, &[good.clone()], -1.0).unwrap_err(), Refusal::NotFinite);
    assert_eq!(folded_clashes(&base, -2.0, &[good.clone()], -1.0).unwrap_err(), Refusal::NotPositive);
}

#[test]
fn junk_never_panics() {
    let mut rng = Rng(0xdead_beef_0102_0304);
    let specials = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, 1e300, -1e300, 1e-300, 1e9, 1e10, 1e-9, -1.0];
    let mut oks = 0;
    for _ in 0..3000 {
        let tall = rng.next() < 0.5;
        let (mut base, mut t, mut fl) = random_input(&mut rng, tall);
        // damage something
        let k = (rng.next() * 6.0) as usize;
        for _ in 0..k {
            let sp = specials[(rng.next() * specials.len() as f64) as usize % specials.len()];
            match (rng.next() * 7.0) as usize {
                0 => t = sp,
                1 => {
                    let i = (rng.next() * base.len() as f64) as usize % base.len();
                    base[i][(rng.next() * 2.0) as usize % 2] = sp;
                }
                2 => {
                    if let Some(f) = fl.first_mut() {
                        f.from = sp;
                    }
                }
                3 => {
                    if let Some(f) = fl.first_mut() {
                        f.angle = sp;
                    }
                }
                4 => {
                    if let Some(f) = fl.first_mut() {
                        f.radius = sp;
                    }
                }
                5 => {
                    if let Some(f) = fl.first_mut() {
                        let i = (rng.next() * f.outline.len() as f64) as usize % f.outline.len();
                        f.outline[i][(rng.next() * 2.0) as usize % 2] = sp;
                    }
                }
                _ => {
                    if base.len() > 2 {
                        base.pop();
                    }
                }
            }
        }
        let clearance = specials[(rng.next() * specials.len() as f64) as usize % specials.len()].abs().min(1e3) * rng.next();
        if let Ok(l) = folded_clashes(&base, t, &fl, clearance) {
            oks += 1;
            assert!(l.len() <= 200);
            for c in &l {
                assert!(c.distance.is_finite() && c.distance >= 0.0);
                assert!(c.at.iter().all(|p| p.iter().all(|v| v.is_finite())));
            }
        }
        let _ = folded_clashes(&base, t, &fl, specials[(rng.next() * specials.len() as f64) as usize % specials.len()]);
    }
    println!("JUNK ok results {}", oks);
}

// ---------------------------------------------------------------------------------------
// the bound for bends: the distance of a bend to a point is at most 0.004 too small

#[test]
fn bend_against_a_plane_by_hand() {
    // a wall 90 degrees on side 0, radius r: the outside of the bend is a cylinder of radius r + t
    // around the axis at height t + r above the plate (z = t + r) and y = 0. A second wall far
    // away on side 2 leaning over so that its tip is above the bend; the distance of the two
    // is checked against the exact cylinder: the wall 90 degrees on side 2 has its outer cylinder
    // around y = 60: the plane of the free wall of side 0 (y = -(t + r) .. -r) against it.
    let base = rect_pts(100.0, 60.0);
    for (t, r) in [(2.0, 2.0), (3.0, 20.0), (4.0, 100.0)] {
        // flat piece on side 1 (x = 100) turned 90 degrees, 60 high, and a bend on side 0 turned 90:
        // the wall of side 1 stands at x in [100 + r, 100 + r + t]; the bend of side 0 reaches x = 100 only
        // in its length: shorten it to 0..80 so the nearest are the end face of the bend (x = 80) and
        // the wall of side 1: the distance is exactly 20 + r
        let fl = vec![wall(0, 0.0, 80.0, 90.0, r, 30.0), wall(1, 0.0, 60.0, 90.0, r, 30.0)];
        let list = folded_clashes(&base, t, &fl, 1e6).unwrap();
        let c = find(&list, &part(&[0], true), &part(&[1], false)).expect("bend 0 and wall 1");
        // the bend 0 lies in x <= 80, wall 1 in x >= 100 + r (and y >= 0, z >= t + r): the nearest
        // points are a point of the inner arc of the bend (at the distance r from its axis, which is
        // at y = 0, z = t + r) and the edge of wall 1 at y = 0, z = t + r: sqrt((20 + r)^2 + r^2).
        // The slices contain the bend: never larger than the truth, at most 0.004 smaller
        let truth = ((20.0 + r) * (20.0 + r) + r * r).sqrt();
        println!("BEND t {} r {}: {} vs {} (error {:e})", t, r, c.distance, truth, truth - c.distance);
        assert!(c.distance <= truth + 1e-9 && c.distance >= truth - 0.004, "t {} r {}: {} vs {}", t, r, c.distance, truth);
    }
}

// ---------------------------------------------------------------------------------------
// 6. speed

#[test]
fn speed() {
    let (base, fl) = owner();
    let start = std::time::Instant::now();
    let mut n = 0;
    for _ in 0..10 {
        n += folded_clashes(&base, 4.0, &fl, 5.0).unwrap().len();
    }
    let owner_ms = start.elapsed().as_secs_f64() * 1000.0 / 10.0;
    // 100 pieces: a plate 2000 x 2000 with 99 walls of width 60 every 80 mm on its four sides
    let big = rect_pts(2000.0, 2000.0);
    let mut flanges = Vec::new();
    for side in 0..4 {
        for k in 0..25 {
            if flanges.len() == 99 {
                break;
            }
            let from = 10.0 + 80.0 * k as f64;
            flanges.push(wall(side, from, from + 60.0, 90.0, 2.0, 30.0));
        }
    }
    let start = std::time::Instant::now();
    let list = folded_clashes(&big, 2.0, &flanges, 1.0).unwrap();
    let hundred_ms = start.elapsed().as_secs_f64() * 1000.0;
    // a hundred pieces in a tower of nested flanges as well
    let mut chainf: Option<Flange> = None;
    for k in 0..99 {
        let mut f = flange(if k == 98 { 0 } else { 2 }, 0.0, 50.0, if k % 2 == 0 { 70.0 } else { -70.0 }, 3.0, rect_out(0.0, 50.0, 40.0), vec![]);
        if let Some(c) = chainf.take() {
            f.flanges.push(c);
        }
        chainf = Some(f);
    }
    let tower = vec![chainf.unwrap()];
    let start = std::time::Instant::now();
    let t_list = folded_clashes(&rect_pts(50.0, 50.0), 2.0, &tower, 1.0);
    let tower_ms = start.elapsed().as_secs_f64() * 1000.0;
    // everything listed (clearance 1e6: every pair, all slices)
    let start = std::time::Instant::now();
    let all_owner = folded_clashes(&base, 4.0, &fl, 1e6).unwrap().len();
    let owner_all_ms = start.elapsed().as_secs_f64() * 1000.0;
    let start = std::time::Instant::now();
    let all_hundred = folded_clashes(&big, 2.0, &flanges, 1e6).unwrap().len();
    let hundred_all_ms = start.elapsed().as_secs_f64() * 1000.0;
    println!("SPEED all pairs: owner {:.2} ms ({} entries), 100 pieces {:.1} ms ({} entries)", owner_all_ms, all_owner, hundred_all_ms, all_hundred);
    assert!(hundred_all_ms < 5.0 * 2000.0);
    println!("SPEED owner {:.3} ms ({} entries), 100 pieces {:.1} ms ({} entries), tower of 99 {:.1} ms ({:?} entries)", owner_ms, n / 10, hundred_ms, list.len(), tower_ms, t_list.as_ref().map(|l| l.len()));
    assert!(owner_ms < 5.0 * 20.0, "owner {} ms", owner_ms);
    assert!(hundred_ms < 5.0 * 2000.0, "100 pieces {} ms", hundred_ms);
    assert!(tower_ms < 5.0 * 2000.0);
}
