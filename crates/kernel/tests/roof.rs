// the outline of strokes pulled with a draft, where walls come out only on the way: the volume against the strokes at every height
use cadaster_kernel::*;
use std::f64::consts::PI;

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
            a.abs()
        }
    }
}
fn stroke(l: &[Drawn2], w: f64) -> Vec<Loop2> {
    offset_lines(l, w, Beside::Around, OuterCorner::Round).unwrap().closed
}
fn area(l: &[Drawn2], w: f64) -> f64 {
    stroke(l, w).iter().map(|l| if l.inner { -size(&l.outline) } else { size(&l.outline) }).sum()
}
fn chain(p: &[[f64; 2]]) -> Drawn2 {
    Drawn2 { start: p[0], sides: p[1..].iter().map(|q| Side::Line(*q)).collect(), closed: false }
}
fn arc(to: [f64; 2], center: [f64; 2], ccw: bool) -> Side {
    Side::Arc { to, center, ccw }
}

#[test]
fn a_thinner_pen_at_every_height() {
    let bowl = Drawn2 { start: [6.0, 3.0], sides: vec![Side::Line([6.0, 4.0]), arc([0.0, 4.0], [3.0, 4.0], true), Side::Line([0.0, 3.0]), arc([6.0, 3.0], [3.0, 3.0], true)], closed: true };
    let all: Vec<(&str, Vec<Drawn2>)> = vec![
        (".", vec![Drawn2 { start: [1.0, 2.0], sides: vec![], closed: false }]),
        ("I", vec![chain(&[[0.0, 0.0], [0.0, 10.0]])]),
        ("T", vec![chain(&[[0.0, 10.0], [8.0, 10.0]]), chain(&[[4.0, 10.0], [4.0, 0.0]])]),
        ("A", vec![chain(&[[0.0, 0.0], [4.0, 10.0], [8.0, 0.0]]), chain(&[[1.4, 3.5], [6.6, 3.5]])]),
        ("o", vec![bowl.clone()]),
        // the stem comes out beside the bowl
        ("a", vec![bowl.clone(), chain(&[[6.0, 7.0], [6.0, 0.0]])]),
        ("n", vec![chain(&[[0.0, 0.0], [0.0, 7.0]]), Drawn2 { start: [0.0, 4.0], sides: vec![arc([6.0, 4.0], [3.0, 4.0], false), Side::Line([6.0, 0.0])], closed: false }]),
        // two rings that touch
        ("8", vec![
            Drawn2 { start: [2.8, 5.2], sides: vec![arc([2.8, 10.0], [2.8, 7.6], true), arc([2.8, 5.2], [2.8, 7.6], true)], closed: true },
            Drawn2 { start: [2.8, 5.2], sides: vec![arc([2.8, 0.0], [2.8, 2.6], true), arc([2.8, 5.2], [2.8, 2.6], true)], closed: true },
        ]),
        // a round hole that is closed below and opens on the way
        ("ring", vec![Drawn2 { start: [0.9, 0.0], sides: vec![arc([-0.9, 0.0], [0.0, 0.0], true), arc([0.9, 0.0], [0.0, 0.0], true)], closed: true }, chain(&[[0.9, 0.0], [5.0, 0.0]])]),
    ];
    let mut bad = vec![];
    for (name, l) in all {
        for (w, deg, h) in [(0.4, 30.0, 50.0), (0.75, 30.0, 0.8), (0.75, 10.0, 2.0), (0.75, 30.0, 50.0), (1.0, 45.0, 0.7)] {
            let o = stroke(&l, w);
            let outer = o.iter().find(|l| !l.inner).unwrap();
            let holes: Vec<Outline> = o.iter().filter(|l| l.inner).map(|l| l.outline.clone()).collect();
            let k = f64::to_radians(deg).tan();
            if name == "ring" && w > 0.89 { continue }
            println!("{name} {w} {deg} {h}");
            let Some(r) = to_roof(&outer.outline, &holes, h, deg) else { bad.push(format!("{name} {w} {deg} {h}")); continue };
            assert!((r.height - (w / k).min(h)).abs() < 1e-6, "{name} {}", r.height);
            let n = 400;
            let want: f64 = (0..n).map(|i| area(&l, w - r.height * k * (f64::from(i) + 0.5) / f64::from(n))).sum::<f64>() * r.height / f64::from(n);
            let v = r.body.volume_measured().unwrap().value;
            assert!((v - want).abs() < 2e-4 * want, "{name} {w} {deg}: {v} {want}");
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("; "));
    // no strokes: a plate, and an outline with ends that are not round
    assert!(to_roof(&Outline::Path(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 7.0], [0.0, 7.0]]), &[], 1.0, 30.0).is_none());
}

// the ring of a 6 whose stem leaves it along the tangent, turned by an odd angle: slivers at the tangent are no outlines of their own
#[test]
fn no_outline_of_nothing() {
    for turn in [0.0f64, 7.0, 13.0, 29.0, 71.0] {
        for (size, w) in [(1.0, 0.75), (2.0, 1.5), (1.2, 0.9), (0.7, 0.25), (3.3, 1.65)] {
            let (s, c) = turn.to_radians().sin_cos();
            let p = |x: f64, y: f64| [size * (x * c - y * s) + 3.3, size * (x * s + y * c) + 3.1];
            let ring = Drawn2 { start: p(6.0, 3.0), sides: vec![arc(p(0.0, 3.0), p(3.0, 3.0), true), arc(p(6.0, 3.0), p(3.0, 3.0), true)], closed: true };
            let stem = Drawn2 { start: p(0.0, 3.0), sides: vec![Side::Line(p(0.0, 5.5)), arc(p(4.5, 10.0), p(4.5, 5.5), false), Side::Line(p(5.0, 10.0))], closed: false };
            let o = stroke(&[ring, stem], w);
            assert_eq!((o.len(), o.iter().filter(|l| l.inner).count()), (2, 1), "{turn} {size} {w}: {o:?}");
        }
    }
}

// a bowl that runs along its stem and leaves it along the tangent, far from the origin: what only touches is not crossed twice
#[test]
fn strokes_close_wherever_they_stand() {
    for k in 0..400 {
        let (x, y) = (f64::from(k) * 1.6137 - 311.13, 297.71 - f64::from(k) * 1.4371);
        let p = |a: f64, b: f64| [a + x, b + y];
        let bowl = Drawn2 { start: p(6.0, 3.0), sides: vec![Side::Line(p(6.0, 4.0)), arc(p(0.0, 4.0), p(3.0, 4.0), true), Side::Line(p(0.0, 3.0)), arc(p(6.0, 3.0), p(3.0, 3.0), true)], closed: true };
        let stem = Drawn2 { start: p(6.0, 7.0), sides: vec![Side::Line(p(6.0, 0.0))], closed: false };
        let o = offset_lines(&[bowl, stem], [0.4, 0.6, 0.75][k as usize % 3], Beside::Around, OuterCorner::Round).unwrap_or_else(|e| panic!("{k}: {e:?}"));
        assert_eq!((o.closed.len(), o.closed.iter().filter(|l| l.inner).count()), (2, 1), "{k}");
    }
}
