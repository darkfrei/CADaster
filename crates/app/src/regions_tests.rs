// tests of regions.rs: areas by formula, degenerate input, ids, random arrangements
use super::regions::*;
use std::f64::consts::PI;

type L = (usize, [f64; 2], [f64; 2]);
type C = (usize, [f64; 2], f64);

fn rect(first: usize, a: [f64; 2], b: [f64; 2]) -> Vec<L> {
    let p = [a, [b[0], a[1]], b, [a[0], b[1]]];
    (0..4).map(|i| (first + i, p[i], p[(i + 1) % 4])).collect()
}

fn areas(a: &Arrangement) -> Vec<f64> {
    let mut v: Vec<f64> = a.regions.iter().map(|r| r.area).collect();
    v.sort_by(f64::total_cmp);
    v
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * (1.0 + b.abs())
}

fn same(got: Vec<f64>, mut want: Vec<f64>) {
    want.sort_by(f64::total_cmp);
    assert_eq!(got.len(), want.len(), "{got:?} vs {want:?}");
    for (g, w) in got.iter().zip(&want) {
        assert!(near(*g, *w), "{got:?} vs {want:?}");
    }
}

#[test]
fn rect_with_circle() {
    let a = arrange(&rect(0, [0.0, 0.0], [100.0, 60.0]), &[(0, [50.0, 30.0], 10.0)]);
    same(areas(&a), vec![6000.0 - 100.0 * PI, 100.0 * PI]);
    // the big one has the circle as its hole
    let big = (0..2).find(|&i| a.regions[i].area > 1000.0).unwrap();
    let (_, holes) = a.region_walks(big);
    assert_eq!(holes.len(), 1);
    assert!(a.unused.is_empty() && a.zero.is_empty());
}

#[test]
fn plus_sign() {
    let mut l = rect(0, [-50.0, -10.0], [50.0, 10.0]);
    l.extend(rect(4, [-10.0, -50.0], [10.0, 50.0]));
    let a = arrange(&l, &[]);
    same(areas(&a), vec![400.0, 800.0, 800.0, 800.0, 800.0]);
    // all five together: the plus, 100 x 20 + 20 x 100 - 20 x 20
    let all: Vec<usize> = (0..5).collect();
    let u = a.union(&all);
    assert_eq!(u.len(), 1);
    assert!(near(walk_area(&u[0].0), 3600.0));
    assert!(u[0].1.is_empty());
    assert_eq!(u[0].0.len(), 12, "the plus has 12 corners after simplify");
    // the four arms without the middle: a hole that touches the outside at its corners
    let mid = (0..5).find(|&i| near(a.regions[i].area, 400.0)).unwrap();
    let arms: Vec<usize> = (0..5).filter(|&i| i != mid).collect();
    let u = a.union(&arms);
    let total: f64 = u.iter().map(|(o, h)| walk_area(o) + h.iter().map(|x| walk_area(x)).sum::<f64>()).sum();
    assert!(near(total, 3200.0), "{total}");
}

#[test]
fn two_circles_crossing() {
    let (r, d) = (10.0f64, 10.0f64);
    let a = arrange(&[], &[(0, [0.0, 0.0], r), (1, [d, 0.0], r)]);
    let lens = 2.0 * r * r * (d / (2.0 * r)).acos() - d / 2.0 * (4.0 * r * r - d * d).sqrt();
    same(areas(&a), vec![lens, PI * r * r - lens, PI * r * r - lens]);
    // the lens is bounded by both circles
    let li = (0..3).find(|&i| near(a.regions[i].area, lens)).unwrap();
    assert_eq!(a.regions[li].key, vec![Src::Circle(0), Src::Circle(1)]);
}

#[test]
fn line_through_rect() {
    let mut l = rect(0, [0.0, 0.0], [100.0, 60.0]);
    l.push((4, [30.0, -20.0], [30.0, 80.0]));
    let a = arrange(&l, &[]);
    same(areas(&a), vec![1800.0, 4200.0]);
    // the line sticks out at both ends: the ends bound nothing but the line is used
    assert!(a.unused.is_empty());
    // a line beside it bounds nothing at all
    l.push((5, [200.0, 0.0], [300.0, 0.0]));
    let a = arrange(&l, &[]);
    assert_eq!(a.unused, vec![Src::Line(5)]);
}

#[test]
fn degenerate_input() {
    // a zero line, the same line twice, a dangling line into the middle
    let mut l = rect(0, [0.0, 0.0], [10.0, 10.0]);
    l.push((4, [5.0, 5.0], [5.0, 5.0]));
    l.push((5, [0.0, 0.0], [10.0, 0.0]));
    l.push((6, [10.0, 5.0], [5.0, 5.0]));
    let a = arrange(&l, &[]);
    assert_eq!(a.zero, vec![Src::Line(4)]);
    same(areas(&a), vec![100.0]);
    assert!(a.regions[0].key.contains(&Src::Line(5)) && !a.regions[0].key.contains(&Src::Line(6)));
    // outside tangent circles: two discs; inside tangent: disc and crescent
    let a = arrange(&[], &[(0, [0.0, 0.0], 5.0), (1, [10.0, 0.0], 5.0)]);
    same(areas(&a), vec![25.0 * PI, 25.0 * PI]);
    let a = arrange(&[], &[(0, [0.0, 0.0], 10.0), (1, [5.0, 0.0], 5.0)]);
    same(areas(&a), vec![25.0 * PI, 75.0 * PI]);
    // a line tangent to a circle
    let mut l = rect(0, [-10.0, -10.0], [10.0, 10.0]);
    l.push((4, [-20.0, 10.0], [20.0, 10.0]));
    let a = arrange(&l, &[(0, [0.0, 0.0], 10.0)]);
    // the circle touches all four sides: the disc and four corners
    let corner = (400.0 - 100.0 * PI) / 4.0;
    same(areas(&a), vec![100.0 * PI, corner, corner, corner, corner]);
    // the same circle twice, nothing at all, a line alone
    let a = arrange(&[], &[(0, [1.0, 1.0], 3.0), (1, [1.0, 1.0], 3.0)]);
    same(areas(&a), vec![9.0 * PI]);
    assert_eq!(a.regions[0].key, vec![Src::Circle(0), Src::Circle(1)]);
    assert!(arrange(&[], &[]).regions.is_empty());
    let a = arrange(&[(0, [0.0, 0.0], [1.0, 1.0])], &[]);
    assert!(a.regions.is_empty() && a.unused == vec![Src::Line(0)]);
    // a triangle of three long lines
    let a = arrange(&[(0, [-10.0, 0.0], [20.0, 0.0]), (1, [-5.0, -10.0], [10.0, 20.0]), (2, [15.0, -10.0], [0.0, 20.0])], &[]);
    // corners (0,0) (10,0) (5,10): area 50
    same(areas(&a), vec![50.0]);
    // NaN does not panic
    let a = arrange(&[(0, [f64::NAN, 0.0], [1.0, 1.0])], &[(0, [0.0, 0.0], f64::INFINITY)]);
    assert!(a.regions.is_empty());
}

#[test]
fn circle_in_lens_and_nested() {
    // a disc inside the disc inside a square: three regions, each with one hole at most
    let a = arrange(&rect(0, [-20.0, -20.0], [20.0, 20.0]), &[(0, [0.0, 0.0], 10.0), (1, [0.0, 0.0], 5.0)]);
    same(areas(&a), vec![1600.0 - 100.0 * PI, 75.0 * PI, 25.0 * PI]);
    // the ring and the small disc melt into the big disc
    let ring = (0..3).find(|&i| near(a.regions[i].area, 75.0 * PI)).unwrap();
    let small = (0..3).find(|&i| near(a.regions[i].area, 25.0 * PI)).unwrap();
    let u = a.union(&[ring, small]);
    assert_eq!(u.len(), 1);
    assert!(u[0].1.is_empty());
    assert!(matches!(u[0].0[..], [Piece::Arc { sweep, .. }] if near(sweep, 2.0 * PI)));
    assert!(near(walk_area(&u[0].0), 100.0 * PI));
}

#[test]
fn arcs_in_boundary() {
    // a slot: a rectangle with a circle over each short side
    let mut l = vec![];
    l.push((0, [0.0, -5.0], [20.0, -5.0]));
    l.push((1, [0.0, 5.0], [20.0, 5.0]));
    l.push((2, [0.0, -5.0], [0.0, 5.0]));
    l.push((3, [20.0, -5.0], [20.0, 5.0]));
    let a = arrange(&l, &[(0, [0.0, 0.0], 5.0), (1, [20.0, 0.0], 5.0)]);
    // 4 half discs and the middle (the rectangle less the two inner half discs)
    same(areas(&a), vec![12.5 * PI, 12.5 * PI, 12.5 * PI, 12.5 * PI, 200.0 - 25.0 * PI]);
    let all: Vec<usize> = (0..5).collect();
    let u = a.union(&all);
    assert_eq!(u.len(), 1);
    assert!(near(walk_area(&u[0].0), 200.0 + 25.0 * PI));
    assert_eq!(u[0].0.len(), 4, "the slot: two lines and two arcs: {:?}", u[0].0);
    // the middle alone: two lines and two arcs bent inward
    let mid = (0..5).find(|&i| near(a.regions[i].area, 200.0 - 25.0 * PI)).unwrap();
    let u = a.union(&[mid]);
    assert_eq!(u[0].0.len(), 4, "{:?}", u[0].0);
    assert!(near(walk_area(&u[0].0), 200.0 - 25.0 * PI));
}

// ---------------------------------------------------------------- ids

fn ids_of(lines: &[L], circles: &[C], t: &mut Ids) -> Vec<(String, f64)> {
    t.update(arrange(lines, circles));
    let mut v: Vec<(String, f64)> = t.ids.iter().cloned().zip(t.arr.regions.iter().map(|r| r.area)).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

fn id_of_area(v: &[(String, f64)], area: f64) -> String {
    v.iter().find(|x| near(x.1, area)).map(|x| x.0.clone()).unwrap_or_else(|| panic!("no region of area {area} in {v:?}"))
}

#[test]
fn ids_stay_when_moved_or_added() {
    let mut t = Ids::default();
    let mut l = rect(0, [0.0, 0.0], [100.0, 60.0]);
    let c = vec![(0, [50.0, 30.0], 10.0)];
    let v = ids_of(&l, &c, &mut t);
    let (big, disc) = (id_of_area(&v, 6000.0 - 100.0 * PI), id_of_area(&v, 100.0 * PI));
    assert_eq!((big.as_str(), disc.as_str()), ("1", "2"));
    // the circle moves a little: the same ids
    let v = ids_of(&l, &[(0, [52.0, 31.0], 10.0)], &mut t);
    assert_eq!(id_of_area(&v, 100.0 * PI), disc);
    assert_eq!(id_of_area(&v, 6000.0 - 100.0 * PI), big);
    // a rectangle elsewhere: a new number, the others stay
    l.extend(rect(4, [200.0, 0.0], [220.0, 10.0]));
    let v = ids_of(&l, &c, &mut t);
    assert_eq!(id_of_area(&v, 100.0 * PI), disc);
    assert_eq!(id_of_area(&v, 6000.0 - 100.0 * PI), big);
    assert_eq!(id_of_area(&v, 200.0), "3");
    // a line of the big rectangle moves (it gets wider): still the same ids
    l[1] = (1, [110.0, 0.0], [110.0, 60.0]);
    l[0] = (0, [0.0, 0.0], [110.0, 0.0]);
    l[2] = (2, [110.0, 60.0], [0.0, 60.0]);
    let v = ids_of(&l, &c, &mut t);
    assert_eq!(id_of_area(&v, 6600.0 - 100.0 * PI), big);
    assert_eq!(id_of_area(&v, 100.0 * PI), disc);
    // a line cuts the big one (not the circle): 1.1 left, 1.2 right
    l.push((8, [80.0, -10.0], [80.0, 70.0]));
    let v = ids_of(&l, &c, &mut t);
    assert_eq!(id_of_area(&v, 4800.0 - 100.0 * PI), "1.1");
    assert_eq!(id_of_area(&v, 1800.0), "1.2");
    assert_eq!(id_of_area(&v, 100.0 * PI), disc);
    assert_eq!(id_of_area(&v, 200.0), "3");
    assert_eq!(t.find("1").len(), 2);
    // the cut line moves a little: the pieces keep their sub-numbers
    l[8] = (8, [85.0, -10.0], [85.0, 70.0]);
    let v = ids_of(&l, &c, &mut t);
    assert_eq!(id_of_area(&v, 5100.0 - 100.0 * PI), "1.1");
    assert_eq!(id_of_area(&v, 1500.0), "1.2");
    // a new circle: number 4, never one that was given before
    let v = ids_of(&l, &[c[0], (1, [210.0, 40.0], 3.0)], &mut t);
    assert_eq!(id_of_area(&v, 9.0 * PI), "4");
}

#[test]
fn ids_of_halves_with_one_key() {
    // a line through a circle: both halves are bounded by the line and the circle
    let mut t = Ids::default();
    let c = vec![(0, [0.0, 0.0], 10.0)];
    let v = ids_of(&[], &c, &mut t);
    assert_eq!(v[0].0, "1");
    let v = ids_of(&[(0, [-20.0, 2.0], [20.0, 2.0])], &c, &mut t);
    assert_eq!(v.len(), 2);
    assert_eq!((v[0].0.as_str(), v[1].0.as_str()), ("1.1", "1.2"));
    let upper = t.ids[(0..2).find(|&i| t.arr.regions[i].inside[1] > 2.0).unwrap()].clone();
    // the line moves: the same key for both, the old inner points tell them apart
    let _ = ids_of(&[(0, [-20.0, 3.0], [20.0, 3.0])], &c, &mut t);
    let upper2 = t.ids[(0..2).find(|&i| t.arr.regions[i].inside[1] > 3.0).unwrap()].clone();
    assert_eq!(upper, upper2);
}

// ---------------------------------------------------------------- random

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
#[ignore = "slow"]
fn random_arrangements() {
    let mut rng = Rng(0x9e3779b97f4a7c15);
    let mut checked = 0;
    for round in 0..300 {
        // closed shapes: rectangles and circles; and free lines that cut them
        let mut lines: Vec<L> = vec![];
        let mut circles: Vec<C> = vec![];
        let mut rects: Vec<[f64; 4]> = vec![];
        let n_rect = (rng.f() * 4.0) as usize;
        let n_circ = (rng.f() * 4.0) as usize;
        let n_line = (rng.f() * 3.0) as usize;
        // a coarse grid now and then: shared ends and lines on one another
        let snap = |v: f64, round: usize| if round % 3 == 0 { (v / 10.0).round() * 10.0 } else { v };
        for _ in 0..n_rect {
            let (x0, y0) = (snap(rng.f() * 80.0, round), snap(rng.f() * 80.0, round));
            let (x1, y1) = (x0 + snap(5.0 + rng.f() * 40.0, round).max(5.0), y0 + snap(5.0 + rng.f() * 40.0, round).max(5.0));
            let k = lines.len();
            lines.extend(rect(k, [x0, y0], [x1, y1]));
            rects.push([x0, y0, x1, y1]);
        }
        for i in 0..n_circ {
            circles.push((i, [snap(rng.f() * 100.0, round), snap(rng.f() * 100.0, round)], snap(3.0 + rng.f() * 25.0, round).max(3.0)));
        }
        for _ in 0..n_line {
            let k = lines.len();
            lines.push((k, [rng.f() * 120.0 - 10.0, rng.f() * 120.0 - 10.0], [rng.f() * 120.0 - 10.0, rng.f() * 120.0 - 10.0]));
        }
        let a = arrange(&lines, &circles);
        // every region has a positive area and its inner point inside it
        for (i, r) in a.regions.iter().enumerate() {
            assert!(r.area > 0.0, "round {round}");
            assert!(a.contains(i, r.inside), "round {round}: region {i} does not hold its inner point");
        }
        // sampled: a point in a shape lies in exactly one region; a point outside all regions
        // is in no shape; the regions in the shapes add up to the area of the union
        let in_shape = |q: [f64; 2]| rects.iter().any(|r| q[0] > r[0] && q[0] < r[2] && q[1] > r[1] && q[1] < r[3]) || circles.iter().any(|c| (q[0] - c.1[0]).hypot(q[1] - c.1[1]) < c.2);
        let n = 200;
        let (lo, hi) = (-30.0, 150.0);
        let cell = (hi - lo) / n as f64;
        let mut union = 0.0;
        for ix in 0..n {
            for iy in 0..n {
                let q = [lo + (ix as f64 + 0.5) * cell + 1e-7, lo + (iy as f64 + 0.5) * cell + 3e-7];
                let s = in_shape(q);
                if s {
                    union += cell * cell;
                }
                let holders = (0..a.regions.len()).filter(|&i| a.contains(i, q)).count();
                assert!(holders <= 1, "round {round}: a point in {holders} regions");
                if s {
                    assert_eq!(holders, 1, "round {round}: {q:?} is in a shape but in no region");
                }
            }
        }
        let regions_in: f64 = a.regions.iter().filter(|r| in_shape(r.inside)).map(|r| r.area).sum();
        // the grid misses up to about half a cell along every boundary
        let border: f64 = rects.iter().map(|r| 2.0 * (r[2] - r[0] + r[3] - r[1])).sum::<f64>() + circles.iter().map(|c| 2.0 * PI * c.2).sum::<f64>();
        assert!((regions_in - union).abs() <= 0.5 * cell * border + 1e-6, "round {round}: regions {regions_in} union {union}");
        // the union of all regions is as large as all regions together
        let all: Vec<usize> = (0..a.regions.len()).collect();
        let total: f64 = a.union(&all).iter().map(|(o, h)| walk_area(o) + h.iter().map(|x| walk_area(x)).sum::<f64>()).sum();
        let sum: f64 = a.regions.iter().map(|r| r.area).sum();
        assert!((total - sum).abs() <= 1e-6 * (1.0 + sum), "round {round}: union {total} sum {sum}");
        // ids: an update with the same sketch changes nothing
        let mut t = Ids::default();
        t.update(a.clone());
        let before = t.ids.clone();
        t.update(arrange(&lines, &circles));
        assert_eq!(before, t.ids, "round {round}");
        checked += 1;
    }
    assert_eq!(checked, 300);
}

#[test]
fn sides_that_are_arcs() {
    // a slot: two lines and two half circles; the rest of the circles is not there
    let half = |i: usize, a: [f64; 2], b: [f64; 2]| (i, Piece::bulged(a, b, 1.0));
    let l: Vec<L> = vec![(0, [0.0, 0.0], [20.0, 0.0]), (2, [20.0, 10.0], [0.0, 10.0])];
    let arcs = [half(1, [20.0, 0.0], [20.0, 10.0]), half(3, [0.0, 10.0], [0.0, 0.0])];
    let slot = 200.0 + 25.0 * PI;
    let a = arrange_arcs(&l, &[], &arcs);
    same(areas(&a), vec![slot]);
    assert_eq!(a.regions[0].key, (0..4).map(Src::Line).collect::<Vec<_>>());
    // a line where only the missing half of a circle would be: it cuts the slot in two there
    let mut m = l.clone();
    m.push((4, [16.0, -5.0], [16.0, 15.0]));
    let a = arrange_arcs(&m, &[], &arcs);
    same(areas(&a), vec![160.0 + 12.5 * PI, 40.0 + 12.5 * PI]);
    // a line through the arc itself, and the whole circle on top of it
    let mut m = l.clone();
    m.push((4, [15.0, 5.0], [30.0, 5.0]));
    m.push((5, [15.0, 5.0], [15.0, -5.0]));
    let a = arrange_arcs(&m, &[], &arcs);
    same(areas(&a), vec![25.0 + 6.25 * PI, slot - 25.0 - 6.25 * PI]);
    let a = arrange_arcs(&l, &[(0, [20.0, 5.0], 5.0)], &arcs);
    same(areas(&a), vec![200.0 - 12.5 * PI + 12.5 * PI, 25.0 * PI]);
    // an arc given twice, once the other way round, is one
    let twice = [arcs[0], arcs[1], (7, Piece::bulged([20.0, 10.0], [20.0, 0.0], -1.0))];
    same(areas(&arrange_arcs(&l, &[], &twice)), vec![slot]);
    // two arcs that cross once: only where both are there
    let (p, q) = (Piece::bulged([-10.0, 0.0], [10.0, 0.0], 1.0), Piece::bulged([0.0, 0.0], [20.0, 0.0], -1.0));
    let a = arrange_arcs(&[], &[], &[(0, p), (1, q)]);
    assert!(a.regions.is_empty() && a.unused.len() == 2);
}

#[test]
fn a_bulge_gives_the_arc_through_both_ends() {
    for k in 1..60 {
        let sweep = k as f64 * 0.104;
        for s in [1.0, -1.0] {
            let (a, b) = ([3.0, -7.0], [11.0, 2.5]);
            let Piece::Arc { c, r, ccw, sweep: got, .. } = Piece::bulged(a, b, s * (sweep / 4.0).tan()) else { panic!() };
            assert!(((a[0] - c[0]).hypot(a[1] - c[1]) - r).abs() < 1e-12 * r && ((b[0] - c[0]).hypot(b[1] - c[1]) - r).abs() < 1e-12 * r);
            assert!(ccw == (s > 0.0) && (got - sweep).abs() < 1e-12);
            // the turn from a to b, counter-clockwise, is the sweep (or what is left of a circle)
            let (d, e) = ([a[0] - c[0], a[1] - c[1]], [b[0] - c[0], b[1] - c[1]]);
            let turn = (d[0] * e[1] - d[1] * e[0]).atan2(d[0] * e[0] + d[1] * e[1]).rem_euclid(2.0 * PI);
            let want = if s > 0.0 { sweep } else { 2.0 * PI - sweep };
            assert!((turn - want).abs() < 1e-9, "{sweep} {s}: {turn}");
        }
    }
    assert_eq!(Piece::bulged([0.0, 0.0], [1.0, 0.0], 0.0), Piece::Seg([0.0, 0.0], [1.0, 0.0]));
}

// ------------------------------------------------------------------------ on a face, runs

fn square(x: f64, y: f64, a: f64) -> Vec<Piece> {
    let p = [[x, y], [x + a, y], [x + a, y + a], [x, y + a]];
    (0..4).map(|i| Piece::Seg(p[i], p[(i + 1) % 4])).collect()
}

fn round(x: f64, y: f64, r: f64) -> Vec<Piece> {
    vec![Piece::Arc { from: [x + r, y], to: [x + r, y], c: [x, y], r, ccw: true, sweep: 2.0 * PI }]
}

#[test]
fn the_border_of_a_face_bounds_the_rest() {
    // a square face with a round hole, two circles drawn on it: one in it, one over its right edge
    let border = [square(0.0, 0.0, 20.0), round(4.0, 4.0, 2.0)];
    let circles = [(0, [10.0, 12.0], 3.0), (1, [20.0, 10.0], 2.0)];
    let (arr, rest) = arrange_on_face(&[], &circles, &[], &border);
    // the hole of the face is no region
    assert_eq!((arr.regions.len(), rest.iter().filter(|r| **r).count()), (4, 1));
    let r = rest.iter().position(|r| *r).unwrap();
    assert!(near(arr.regions[r].area, 400.0 - 4.0 * PI - 9.0 * PI - 2.0 * PI), "{}", arr.regions[r].area);
    assert!(arr.region_at([4.0, 4.0]).is_none() && arr.region_at([30.0, 30.0]).is_none());
    assert!(arr.meets(r, &border) && !arr.meets(arr.region_at([10.0, 12.0]).unwrap(), &border));
    // the ids of the drawing are those it has beside a face; the rest is called rest
    let mut ids = Ids::default();
    ids.update_on_face(arr, &rest);
    let mut names = ids.ids.clone();
    names.sort();
    assert_eq!(names, ["1", "2", "3", "rest"]);
    assert_eq!(ids.find("rest"), [r]);
    // the face changes: the drawn cells keep their numbers, the rest falls into two pieces
    let inner = ids.ids[ids.arr.region_at([10.0, 12.0]).unwrap()].clone();
    let (arr, rest) = arrange_on_face(&[(0, [0.0, 8.0], [20.0, 8.0])], &circles[..1], &[], &border);
    ids.update_on_face(arr, &rest);
    assert_eq!(ids.ids[ids.arr.region_at([10.0, 12.0]).unwrap()], inner);
    assert_eq!(ids.find("rest").len(), 2);
}

#[test]
fn runs_turn_only_at_shared_ends() {
    // two squares that cross: no junction, each line runs round its own square
    let mut lines: Vec<(usize, [f64; 2], [f64; 2])> = vec![];
    for w in [square(0.0, 0.0, 10.0), square(5.0, 5.0, 10.0)] {
        for p in w {
            lines.push((lines.len(), p.start(), p.end()));
        }
    }
    let net = Net::new(&lines, &[]);
    let run = net.start(6).unwrap();
    assert!(run.closed && net.simple(&run).is_ok());
    assert!(near(walk_area(&net.walk(&run)).abs(), 100.0));
    // a line drawn twice is one line; an arc over a side is another way
    let mut lines = lines[..4].to_vec();
    lines.push((9, lines[1].2, lines[1].1));
    let net = Net::new(&lines, &[(12, Piece::bulged([10.0, 0.0], [10.0, 10.0], 1.0))]);
    assert_eq!((net.known(9), net.known(7)), (Some(1), None));
    let run = net.start(0).unwrap();
    assert!(!run.closed);
    assert_eq!(net.ways(&run), [1, 12]);
    let half = 12.5 * PI;
    for (way, want) in [(9, 100.0), (12, 100.0 + half)] {
        let r = net.go_on(&run, way).unwrap();
        assert!(r.closed && near(walk_area(&net.walk(&r)).abs(), want), "{way}");
    }
    // both ways lead back: it does not close by itself; two lines may bound a run
    assert!(net.close(&run).unwrap_err().contains("2 ways"));
    assert!(near(walk_area(&net.walk(&net.read(&[12, 1]).unwrap())).abs(), half));
    // back to a corner it went through: refused
    let lasso = [(0, [0.0, 0.0], [5.0, 0.0]), (1, [5.0, 0.0], [9.0, 3.0]), (2, [9.0, 3.0], [9.0, -3.0]), (3, [9.0, -3.0], [5.0, 0.0])];
    let net = Net::new(&lasso, &[]);
    let run = net.start(0).unwrap();
    assert!(net.go_on(&run, 1).is_ok_and(|r| !r.closed && r.lines == [0, 1, 2]));
    let stuck = net.go_on(&run, 1).unwrap();
    assert!(net.go_on(&stuck, 3).unwrap_err().contains("may not cross itself"));
}

/// closed splines, ellipses, circles and lines at random: every place of a grid lies in just the region that says so, and the areas are
/// those of the grid
#[test]
fn random_curves_cut_the_plane_into_its_pieces() {
    use crate::curves::{spline, Ellipse, Spacing};
    let mut k = 5u64;
    let mut draw = move |a: f64, b: f64| {
        k = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        a + (b - a) * (k >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut seen = 0;
    for round in 0..14 {
        let mut arcs: Vec<(usize, Piece)> = vec![];
        let mut closed: Vec<Vec<Piece>> = vec![];
        for n in 0..3 {
            let spans = if (round + n) % 2 == 0 {
                let c = [draw(-20.0, 20.0), draw(-20.0, 20.0)];
                let p: Vec<[f64; 2]> = (0..6).map(|i| (draw(12.0, 20.0), i as f64 / 6.0 * 2.0 * PI)).map(|(r, a)| [c[0] + r * a.cos(), c[1] + r * a.sin()]).collect();
                spline(&p, true, [None; 2], Spacing::Chord).unwrap()
            } else {
                Ellipse { at: [draw(-20.0, 20.0), draw(-20.0, 20.0)], radii: [draw(5.0, 30.0), draw(5.0, 30.0)], angle: draw(0.0, 180.0) }.whole()
            };
            let w: Vec<Piece> = spans.into_iter().map(Piece::Curve).collect();
            for p in &w {
                arcs.push((arcs.len(), *p));
            }
            closed.push(w);
        }
        let lines = [(100, [draw(-60.0, -40.0), draw(-20.0, 20.0)], [draw(40.0, 60.0), draw(-20.0, 20.0)])];
        let circles = [(0, [draw(-20.0, 20.0), draw(-20.0, 20.0)], draw(5.0, 20.0))];
        let a = arrange_arcs(&lines, &circles, &arcs);
        let mut count = vec![0usize; a.regions.len()];
        let step = 2.0;
        for i in -30..30 {
            for j in -30..30 {
                let q = [(i as f64 + 0.37) * step, (j as f64 + 0.41) * step];
                let near = closed.iter().flatten().any(|p| p.dist(q) < 1e-6);
                let held = closed.iter().any(|w| winding(w, q) != 0) || (q[0] - circles[0].1[0]).hypot(q[1] - circles[0].1[1]) < circles[0].2;
                let of: Vec<usize> = (0..a.regions.len()).filter(|&r| a.contains(r, q)).collect();
                // (three things that meet outside of each other enclose a piece that is in none of them)
                assert!(near || of.len() == 1 || of.is_empty() && !held, "round {round}: {q:?} lies in {of:?}");
                of.iter().for_each(|r| count[*r] += 1);
            }
        }
        for (r, n) in a.regions.iter().zip(&count) {
            assert!((r.area - *n as f64 * step * step).abs() < 0.12 * r.area + 60.0, "round {round}: area {} over {n} places", r.area);
        }
        seen += a.regions.len();
    }
    assert!(seen > 140, "{seen}");
}
