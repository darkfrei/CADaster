// the line beside drawn lines: areas against formulas, crossings and touches, one side only
use cadaster_kernel::*;
use std::f64::consts::PI;

fn chain(p: &[[f64; 2]]) -> Drawn2 {
    Drawn2 { start: p[0], sides: p[1..].iter().map(|q| Side::Line(*q)).collect(), closed: false }
}
fn ring(p: &[[f64; 2]]) -> Drawn2 {
    Drawn2 { start: p[0], sides: p[1..].iter().chain([&p[0]]).map(|q| Side::Line(*q)).collect(), closed: true }
}
fn circle(c: [f64; 2], r: f64) -> Drawn2 {
    let (a, b) = ([c[0] + r, c[1]], [c[0] - r, c[1]]);
    Drawn2 { start: a, sides: vec![Side::Arc { to: b, center: c, ccw: true }, Side::Arc { to: a, center: c, ccw: true }], closed: true }
}
// signed: an inner outline counts below 0
fn area(l: &Loop2) -> f64 {
    (if l.inner { -1.0 } else { 1.0 }) * size(&l.outline)
}
fn size(o: &Outline) -> f64 {
    match o {
        Outline::Circle { radius, .. } => PI * radius * radius,
        Outline::Path(_) => unreachable!(),
        Outline::Bent { start, sides } => {
            let (mut p, mut a) = (*start, 0.0);
            for s in sides {
                let q = match s {
                    Side::Line(q) => *q,
                    Side::Arc { to, center: c, ccw } => {
                        let ang = |p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
                        let r = (p[0] - c[0]).hypot(p[1] - c[1]);
                        let t = if *ccw { (ang(*to) - ang(p)).rem_euclid(2.0 * PI) } else { -(ang(p) - ang(*to)).rem_euclid(2.0 * PI) };
                        a += 0.5 * r * r * (t - t.sin());
                        *to
                    }
                    Side::Curve(_) => unreachable!(),
                };
                a += 0.5 * (p[0] * q[1] - p[1] * q[0]);
                p = q;
            }
            a
        }
    }
}
fn around(l: &[Drawn2], by: f64) -> Vec<Loop2> {
    let o = lines(l, by);
    // every one pulls to a sound body
    for x in &o {
        prism(&x.outline, &[], 1.0).unwrap_or_else(|e| panic!("{e:?} {x:?}"));
    }
    o
}
fn lines(l: &[Drawn2], by: f64) -> Vec<Loop2> {
    let o = offset_lines(l, by, Beside::Around, OuterCorner::Round).unwrap();
    assert!(o.open.is_empty());
    o.closed
}
fn sum(l: &[Loop2]) -> f64 {
    l.iter().map(area).sum()
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9 * (1.0 + b.abs()), "{a} {b}");
}

#[test]
fn a_stroke_and_its_corners() {
    let o = around(&[chain(&[[0.0, 0.0], [10.0, 0.0]])], 1.5);
    assert_eq!(o.len(), 1);
    near(sum(&o), 30.0 + PI * 2.25);
    // a corner of 90 degrees: outside a quarter circle, inside the segments are shortened to where they meet
    let o = around(&[chain(&[[0.0, 0.0], [10.0, 0.0], [10.0, 7.0]])], 1.0);
    assert!(o.len() == 1 && matches!(&o[0].outline, Outline::Bent { sides, .. } if sides.len() == 7), "{o:?}");
    near(sum(&o), 20.0 + 14.0 + PI + PI / 4.0 - 1.0);
    // back over itself, and a dot
    near(sum(&around(&[chain(&[[0.0, 0.0], [10.0, 0.0], [4.0, 0.0]])], 1.5)), 30.0 + PI * 2.25);
    let dot = Drawn2 { start: [3.0, 4.0], sides: vec![], closed: false };
    assert_eq!(around(&[dot], 2.0), [Loop2 { outline: Outline::Circle { center: [3.0, 4.0], radius: 2.0 }, inner: false }]);
}

#[test]
fn round_strokes_have_an_inner_outline_until_it_closes() {
    let o = around(&[circle([1.0, 2.0], 5.0)], 1.0);
    near(sum(&o), PI * (36.0 - 16.0));
    assert_eq!(o.len(), 2);
    assert_eq!(around(&[circle([1.0, 2.0], 5.0)], 5.0).len(), 1);
    near(sum(&around(&[circle([1.0, 2.0], 5.0)], 7.0)), PI * 144.0);
    // an arc of three quarters with its two ends
    let a = Drawn2 { start: [5.0, 0.0], sides: vec![Side::Arc { to: [0.0, -5.0], center: [0.0, 0.0], ccw: true }], closed: false };
    near(sum(&around(&[a.clone()], 1.0)), 0.75 * PI * 20.0 + PI);
    // thicker than the gap between its ends: the ring closes there, and a hole is left round the middle (it is 5 away)
    let o = around(&[a], 4.0);
    assert!(o.len() == 2 && o.iter().any(|l| l.inner && size(&l.outline) > PI));
}

#[test]
fn strokes_that_cross_and_touch_are_one() {
    // a plus
    let (h, v) = (chain(&[[-10.0, 0.0], [10.0, 0.0]]), chain(&[[0.0, -10.0], [0.0, 10.0]]));
    let o = around(&[h.clone(), v], 1.0);
    assert_eq!(o.len(), 1);
    near(sum(&o), 2.0 * (40.0 + PI) - 4.0);
    // a T whose upright ends on the bar: the bar has no bump, the end of the upright vanishes
    let o = around(&[h.clone(), chain(&[[0.0, 0.0], [0.0, -10.0]])], 1.0);
    near(sum(&o), 40.0 + PI + 2.0 * 9.0 + PI / 2.0);
    // an A: a triangle with legs, one hole
    let o = around(&[chain(&[[-4.0, 0.0], [0.0, 10.0], [4.0, 0.0]]), chain(&[[-2.4, 4.0], [2.4, 4.0]])], 0.5);
    assert_eq!(o.len(), 2);
    assert!(area(&o[0]).max(area(&o[1])) > 0.0 && area(&o[0]).min(area(&o[1])) < 0.0);
    // two strokes just so far apart that their borders lie on each other; one drawn twice; two that share a piece
    let up = chain(&[[-10.0, 2.0], [10.0, 2.0]]);
    // (the round ends touch there with a tip between them: right, but no outline to pull)
    let o = lines(&[h.clone(), up], 1.0);
    near(sum(&o), 80.0 + 2.0 * PI);
    near(sum(&around(&[h.clone(), h.clone()], 1.0)), 40.0 + PI);
    near(sum(&around(&[h, chain(&[[5.0, 0.0], [20.0, 0.0]])], 1.0)), 60.0 + PI);
    // a square drawn as four strokes is a frame
    let c = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
    let o = around(&(0..4).map(|i| chain(&[c[i], c[(i + 1) % 4]])).collect::<Vec<_>>(), 1.0);
    near(sum(&o), 4.0 * 20.0 + PI - 4.0);
}

#[test]
fn one_side_of_a_closed_outline() {
    let l = ring(&[[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [5.0, 5.0], [5.0, 15.0], [0.0, 15.0]]);
    let of = |by: f64, w: Beside, c: OuterCorner| offset_lines(std::slice::from_ref(&l), by, w, c).unwrap().closed;
    // drawn counter-clockwise: outside is to the right
    near(sum(&of(1.0, Beside::Right, OuterCorner::Sharp)), 150.0 + 70.0 + 4.0);
    // (five outer corners and one inner one)
    near(sum(&of(1.0, Beside::Right, OuterCorner::Round)), 150.0 + 70.0 + 5.0 * PI / 4.0 - 1.0);
    near(sum(&of(1.0, Beside::Left, OuterCorner::Sharp)), 18.0 * 3.0 + 3.0 * 10.0);
    // the inner corner of the L gets a round line beside it from the inside
    near(sum(&of(1.0, Beside::Left, OuterCorner::Round)), 18.0 * 3.0 + 3.0 * 10.0 + 1.0 - PI / 4.0);
    // too thick inwards: nothing; a waist that closes leaves two
    assert!(of(3.0, Beside::Left, OuterCorner::Round).is_empty());
    let dumb = ring(&[[0.0, 0.0], [10.0, 0.0], [10.0, 4.0], [20.0, 4.0], [20.0, 0.0], [30.0, 0.0], [30.0, 10.0], [20.0, 10.0], [20.0, 6.0], [10.0, 6.0], [10.0, 10.0], [0.0, 10.0]]);
    assert_eq!(offset_lines(&[dumb], 1.5, Beside::Left, OuterCorner::Round).unwrap().closed.len(), 2);
    // beside an open line on one side: an open line, the way it was drawn
    let o = offset_lines(&[chain(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]])], 1.0, Beside::Left, OuterCorner::Round).unwrap();
    assert!(o.closed.is_empty() && o.open == [chain(&[[0.0, 1.0], [9.0, 1.0], [9.0, 10.0]])], "{o:?}");
}

#[test]
fn random_strokes_have_the_area_that_points_say() {
    let mut s = 12345u64;
    let mut r = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 33) as f64 / (1u64 << 31) as f64 };
    for n in 0..60 {
        let l: Vec<Drawn2> = (0..3).map(|_| {
            // (on a grid, so that things meet, touch and run along each other)
            let mut g = || [(r() * 6.0).floor() * 2.0, (r() * 6.0).floor() * 2.0];
            let p: Vec<[f64; 2]> = (0..4).map(|_| g()).collect();
            chain(&p)
        }).collect();
        let by = [0.5, 1.0, 1.7][n % 3];
        let o = offset_lines(&l, by, Beside::Around, OuterCorner::Round).unwrap_or_else(|e| panic!("{n} {e:?} {l:?}"));
        // a raster of the distance itself
        let (mut hit, k) = (0u32, 1200);
        let step = 16.0 / f64::from(k);
        for i in 0..k {
            for j in 0..k {
                let q = [-3.0 + (f64::from(i) + 0.5) * step, -3.0 + (f64::from(j) + 0.5) * step];
                let near = l.iter().any(|d| {
                    let mut p = d.start;
                    d.sides.iter().any(|s| {
                        let Side::Line(e) = s else { unreachable!() };
                        let (v, w) = ([e[0] - p[0], e[1] - p[1]], [q[0] - p[0], q[1] - p[1]]);
                        let m = v[0] * v[0] + v[1] * v[1];
                        let t = if m > 0.0 { ((v[0] * w[0] + v[1] * w[1]) / m).clamp(0.0, 1.0) } else { 0.0 };
                        p = *e;
                        (w[0] - t * v[0]).hypot(w[1] - t * v[1]) < by
                    })
                });
                hit += u32::from(near);
            }
        }
        let want = f64::from(hit) * step * step;
        assert!((sum(&o.closed) - want).abs() < 0.003 * want + 0.3, "{n}: {} {want} {l:?}", sum(&o.closed));
    }
}
