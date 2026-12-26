// strokes pulled with a draft until their walls meet: the volume against the areas of the strokes at every height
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
fn arc(from: [f64; 2], to: [f64; 2], center: [f64; 2], ccw: bool) -> Drawn2 {
    Drawn2 { start: from, sides: vec![Side::Arc { to, center, ccw }], closed: false }
}

#[test]
fn letters_close_in_a_ridge() {
    let all: Vec<(&str, Vec<Drawn2>)> = vec![
        ("I", vec![chain(&[[0.0, 0.0], [0.0, 10.0]])]),
        ("L", vec![chain(&[[0.0, 10.0], [0.0, 0.0], [6.0, 0.0]])]),
        ("T", vec![chain(&[[0.0, 10.0], [8.0, 10.0]]), chain(&[[4.0, 10.0], [4.0, 0.0]])]),
        ("X", vec![chain(&[[0.0, 0.0], [8.0, 10.0]]), chain(&[[0.0, 10.0], [8.0, 0.0]])]),
        ("A", vec![chain(&[[0.0, 0.0], [4.0, 10.0], [8.0, 0.0]]), chain(&[[1.4, 3.5], [6.6, 3.5]])]),
        ("C", vec![arc([4.0, 0.0], [4.0, 10.0], [4.0, 5.0], false)]),
        ("J", vec![Drawn2 { start: [5.0, 10.0], sides: vec![Side::Line([5.0, 2.5]), Side::Arc { to: [0.0, 2.5], center: [2.5, 2.5], ccw: false }], closed: false }]),
        // an arc that meets a line at an angle: the edges between plane and cone are hyperbolas
        ("p", vec![chain(&[[0.0, 8.5], [0.0, -3.0]]), arc([0.0, 1.0], [0.0, 6.0], [2.0, 3.5], true)]),
        // two arcs that meet at an angle
("3", vec![arc([2.8 + 2.4 * 155f64.to_radians().cos(), 7.6 + 2.4 * 155f64.to_radians().sin()], [2.8, 5.2], [2.8, 7.6], false), arc([2.8, 5.2], [2.8 + 2.6 * 205f64.to_radians().cos(), 2.6 + 2.6 * 205f64.to_radians().sin()], [2.8, 2.6], false)]),
        ("S", vec![arc([2.5 + 2.5 * 0.8, 7.5 + 2.5 * 0.6], [2.5, 5.0], [2.5, 7.5], true), arc([2.5, 5.0], [2.5 - 2.5 * 0.8, 2.5 - 2.5 * 0.6], [2.5, 2.5], false)]),
        ("O", vec![Drawn2 { start: [8.0, 5.0], sides: vec![Side::Arc { to: [0.0, 5.0], center: [4.0, 5.0], ccw: true }, Side::Arc { to: [8.0, 5.0], center: [4.0, 5.0], ccw: true }], closed: true }]),
    ];
    for (name, l) in all {
        for (w, deg) in [(0.6, 30.0), (1.0, 45.0), (0.4, 10.0)] {
            let o = stroke(&l, w);
            let outer = o.iter().find(|l| !l.inner).unwrap();
            let holes: Vec<Outline> = o.iter().filter(|l| l.inner).map(|l| l.outline.clone()).collect();
            let k = f64::to_radians(deg).tan();
            assert!(to_ridge(&outer.outline, &holes, 0.9 * w / k, deg).is_none(), "{name} too low");
            let r = to_ridge(&outer.outline, &holes, 50.0, deg).unwrap_or_else(|| panic!("{name} {w} {deg}"));
            assert!((r.height - w / k).abs() < 1e-6, "{name} {}", r.height);
            // the sections are the strokes themselves, thinner and thinner
            let n = 400;
            let want: f64 = (0..n).map(|i| area(&l, w * (1.0 - (f64::from(i) + 0.5) / f64::from(n)))).sum::<f64>() * r.height / f64::from(n);
            let v = r.body.volume_measured().unwrap().value;
            assert!((v - want).abs() < 1e-4 * want, "{name} {w} {deg}: {v} {want}");
        }
    }
    // a plate closes in the ridge of a hipped roof; an L-shaped one closes nowhere at once
    let k = 30f64.to_radians().tan();
    let r = to_ridge(&Outline::Path(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 7.0], [0.0, 7.0]]), &[], 50.0, 30.0).unwrap();
    let want = (70.0 * 3.5 - 17.0 * 3.5 * 3.5 + 4.0 / 3.0 * 3.5f64.powi(3)) / k;
    assert!((r.body.volume_measured().unwrap().value - want).abs() < 1e-9 * want);
    assert!(to_ridge(&Outline::Path(vec![[0.0, 0.0], [20.0, 0.0], [20.0, 7.0], [9.0, 7.0], [9.0, 30.0], [0.0, 30.0]]), &[], 50.0, 30.0).is_none());
}
