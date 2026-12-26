// rounds and chamfers over short edges and corners: volumes against formulas
use cadaster_kernel::*;
use std::f64::consts::PI;

fn plate(p: &[[f64; 2]], h: f64) -> Body {
    prism(&Outline::Path(p.to_vec()), &[], h).unwrap()
}
fn top(b: &Body, z: f64) -> Vec<EdgeId> {
    (0..b.edges.len()).filter(|i| { let (a, c) = b.edge_ends(EdgeId(*i as u32), false); [a, c].iter().all(|v| (b.vertices[v.0 as usize][2] - z).abs() < 1e-9) }).map(|i| EdgeId(i as u32)).collect()
}
fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol * (1.0 + b.abs()), "{a} {b}");
}
// what is left of a convex outline that goes inwards by d, corners sharp: half planes one after the other
fn inset(p: &[[f64; 2]], d: f64) -> f64 {
    let n = p.len();
    let mut q: Vec<[f64; 2]> = p.to_vec();
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let side = |x: [f64; 2]| ((b[0] - a[0]) * (x[1] - a[1]) - (b[1] - a[1]) * (x[0] - a[0])) / l - d;
        let mut o = vec![];
        for k in 0..q.len() {
            let (x, y) = (q[k], q[(k + 1) % q.len()]);
            let (s, t) = (side(x), side(y));
            if s >= 0.0 { o.push(x) }
            if (s >= 0.0) != (t >= 0.0) { let f = s / (s - t); o.push([x[0] + (y[0] - x[0]) * f, x[1] + (y[1] - x[1]) * f]) }
        }
        q = o;
    }
    (0..q.len()).map(|i| (q[i], q[(i + 1) % q.len()])).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>() / 2.0
}
// the volume that is left when a round of r (or a chamfer) runs round the top of a convex plate: slices
fn left(p: &[[f64; 2]], h: f64, r: f64, round: bool) -> f64 {
    let n = 4000;
    let mut v = inset(p, 0.0) * (h - r);
    for k in 0..n {
        // (even steps of the angle: the slices are thin where the round is flat)
        let f = |k: f64| k / f64::from(n) * PI / 2.0;
        let (a, b, m) = (f(f64::from(k)), f(f64::from(k + 1)), f(f64::from(k) + 0.5));
        if round { v += inset(p, r * (1.0 - m.cos())) * r * (b.sin() - a.sin()) } else { v += inset(p, r * (f64::from(k) + 0.5) / f64::from(n)) * r / f64::from(n) }
    }
    v
}
fn ngon(n: usize, r: f64) -> Vec<[f64; 2]> {
    (0..n).map(|k| (k as f64 / n as f64 * 2.0 * PI).sin_cos()).map(|(s, c)| [r * c, r * s]).collect()
}

#[test]
fn corners_of_a_plate_are_mitred() {
    for p in [vec![[0.0, 0.0], [20.0, 0.0], [20.0, 12.0], [0.0, 12.0]], vec![[0.0, 0.0], [20.0, 0.0], [24.0, 9.0], [6.0, 14.0]], ngon(7, 10.0)] {
        let b = plate(&p, 8.0);
        for (over, round) in [(Over::Round(2.0), true), (Over::Chamfer(2.0), false)] {
            let r = roll_over(&b, &top(&b, 8.0), over).unwrap_or_else(|e| panic!("{e} {over:?} {p:?}"));
            near(r.body.volume_measured().unwrap().value, left(&p, 8.0, 2.0, round), 1e-6);
            assert_eq!((r.bars, r.mitres, r.body.faces.len()), (1, p.len(), 2 * p.len() + 2));
        }
    }
}

#[test]
fn small_corners_and_short_edges_do_not_stop_it() {
    // a round plate of 72 facets, 5 degrees each; the round is wider than a facet
    let p = ngon(72, 20.0);
    let b = plate(&p, 6.0);
    let r = roll_over(&b, &top(&b, 6.0), Over::Round(3.0)).unwrap();
    near(r.body.volume_measured().unwrap().value, left(&p, 6.0, 3.0, true), 1e-6);
    // one corner of a rectangle cut off by 0.3: the round of 1.5 swallows that edge
    let p = [[0.0, 0.0], [19.7, 0.0], [20.0, 0.3], [20.0, 12.0], [0.0, 12.0]];
    let b = plate(&p, 8.0);
    let r = roll_over(&b, &top(&b, 8.0), Over::Round(1.5)).unwrap();
    // (the ball that touches both long walls does not touch the short one: that face ends in a tip, a hair more is left than if it did)
    let (v, w) = (r.body.volume_measured().unwrap().value, left(&p, 8.0, 1.5, true));
    assert!(v >= w && v - w < 1e-3 * r.volume, "{v} {w}");
    // one long edge alone: the round runs out over the short one at its end
    let one: Vec<EdgeId> = top(&b, 8.0).into_iter().filter(|e| { let (x, y) = b.edge_ends(*e, false); let (x, y) = (b.vertices[x.0 as usize], b.vertices[y.0 as usize]); x[0] == 20.0 && y[0] == 20.0 }).collect();
    let q = roll_over(&b, &one, Over::Round(1.5)).unwrap();
    // (at the cut corner a little less than the whole length of 12)
    let area = (1.0 - PI / 4.0) * 2.25;
    assert!(q.volume < 12.0 * area && q.volume > 11.7 * area, "{} {}", q.volume, 12.0 * area);
}

#[test]
fn an_edge_that_ends_in_facets() {
    // a wedge roof over the end of an upright edge, in short steps
    let side = [[0.0, 0.0], [20.0, 0.0], [20.0, 9.0], [19.5, 9.3], [19.0, 9.5], [18.0, 9.8], [16.0, 10.0], [0.0, 10.0]];
    let b = plate(&side, 12.0);
    // the two edges along z at x = 20 that go up to the steps lie in the outline; the edge from (20, 0) to (20, 9) at each end cap
    let e: Vec<EdgeId> = (0..b.edges.len()).filter(|i| { let (x, y) = b.edge_ends(EdgeId(*i as u32), false); let (x, y) = (b.vertices[x.0 as usize], b.vertices[y.0 as usize]); x[0] == 20.0 && y[0] == 20.0 && x[2] == y[2] }).map(|i| EdgeId(i as u32)).collect();
    assert_eq!(e.len(), 2);
    let r = roll_over(&b, &e, Over::Round(1.3)).unwrap();
    // the section of the round times its length up to the steps above it
    let up = |x: f64| { let i = (2..7).find(|i| side[*i][0] >= x && side[*i + 1][0] <= x).unwrap(); let (a, c) = (side[i], side[i + 1]); a[1] + (c[1] - a[1]) * (a[0] - x) / (a[0] - c[0]) };
    let n = 20000;
    let want: f64 = (0..n).map(|k| 1.3 * (f64::from(k) + 0.5) / f64::from(n)).map(|t| (1.3 - (1.3f64 * 1.3 - (1.3 - t) * (1.3 - t)).sqrt()) * up(20.0 - t) * 1.3 / f64::from(n)).sum::<f64>() * 2.0;
    near(r.volume, want, 1e-5);
}

#[test]
fn inner_corners_and_arcs() {
    // an L: five outer corners and an inner one, two arcs that run on smoothly
    let o = Outline::Bent { start: [0.0, 0.0], sides: vec![Side::Line([26.0, 0.0]), Side::Arc { to: [30.0, 4.0], center: [26.0, 4.0], ccw: true }, Side::Line([30.0, 10.0]), Side::Line([12.0, 10.0]), Side::Line([12.0, 25.0]), Side::Line([0.0, 25.0]), Side::Line([0.0, 0.0])] };
    let b = prism(&o, &[], 8.0).unwrap();
    let r = roll_over(&b, &top(&b, 8.0), Over::Chamfer(1.0)).unwrap();
    // a chamfer of 1: half of 1 along the way of its middle line (1/3 inside), a little more or less at every corner
    let long = 26.0 + 6.0 + 18.0 + 15.0 + 12.0 + 25.0 - (5.0 - 1.0 - 1.0) * 2.0 / 3.0 + PI / 2.0 * (4.0 - 1.0 / 3.0);
    near(r.volume, 0.5 * long, 1e-7);
    // a round of the same with sharp corners only
    let l = plate(&[[0.0, 0.0], [30.0, 0.0], [30.0, 10.0], [12.0, 10.0], [12.0, 25.0], [0.0, 25.0]], 8.0);
    let r = roll_over(&l, &top(&l, 8.0), Over::Round(1.0)).unwrap();
    let area = 1.0 - PI / 4.0;
    let mid = (0.5 - PI / 4.0 * (1.0 - 4.0 / (3.0 * PI))) / area;
    near(r.volume, area * (110.0 - 4.0 * 2.0 * mid), 1e-7);
}

#[test]
fn what_it_does_not_do_it_says() {
    let l = plate(&[[0.0, 0.0], [30.0, 0.0], [30.0, 10.0], [12.0, 10.0], [12.0, 25.0], [0.0, 25.0]], 8.0);
    let no = |b: &Body, e: &[EdgeId], o: Over| roll_over(b, e, o).unwrap_err().text;
    // the inner upright edge; a block in the way at the end of an edge
    let inner = (0..l.edges.len()).find(|i| { let (x, y) = l.edge_ends(EdgeId(*i as u32), false); [x, y].iter().all(|v| l.vertices[v.0 as usize][..2] == [12.0, 10.0]) }).unwrap();
    assert!(no(&l, &[EdgeId(inner as u32)], Over::Round(1.0)).contains("inner edge"));
    let stop = top(&l, 8.0).into_iter().find(|e| { let (x, y) = l.edge_ends(*e, false); [x, y].iter().all(|v| l.vertices[v.0 as usize][1] == 10.0) }).unwrap();
    assert!(no(&l, &[stop], Over::Round(1.0)).contains("runs into"), "{}", no(&l, &[stop], Over::Round(1.0)));
    assert!(no(&l, &[stop], Over::Round(0.0)).contains("above 0") && no(&l, &[], Over::Round(1.0)).contains("no edge"));
    assert!(no(&l, &[EdgeId(999)], Over::Round(1.0)).contains("no edge 999"));
    // a step close to the edge: the round would cut into it
    let c = prism(&Outline::Path(vec![[0.0, 0.0], [20.0, 0.0], [20.0, 2.0], [15.0, 2.0], [15.0, 10.0], [0.0, 10.0]]), &[], 9.0).unwrap();
    let e = (0..c.edges.len()).find(|i| { let (x, y) = c.edge_ends(EdgeId(*i as u32), false); let (x, y) = (c.vertices[x.0 as usize], c.vertices[y.0 as usize]); x[0] == 20.0 && y[0] == 20.0 && x[1] == 2.0 && y[1] == 2.0 }).unwrap();
    assert!(roll_over(&c, &[EdgeId(e as u32)], Over::Round(1.0)).is_ok());
}
