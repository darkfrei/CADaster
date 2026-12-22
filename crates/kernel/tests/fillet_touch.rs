// booleans where planes and lines touch the cylinder of a round: all operations both ways, on
// bodies with an outer fillet, with an inner one, and on a bare quarter round. Tools on a grid of
// half a millimetre. Whatever is returned must have the volume that an integral gives, a refusal
// is counted. Long: cargo test --test fillet_touch -- --ignored --nocapture
mod common;
use cadaster_kernel::{combine, fillet_edges, prism, Body, Combine, Edge, EdgeId, Outline, Refusal, Side, Surface, Vec3};
use common::{assert_closed, circle, rect};
use std::collections::BTreeMap;
use std::f64::consts::PI;

struct Dice(u64);
impl Dice {
    /// a multiple of a half, from a to b
    fn half(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let u = (self.0 >> 33) as f64 / (1u64 << 31) as f64;
        ((a + u * (b - a)) * 2.0).round() / 2.0
    }
}

/// the axes x, y, z of the prism to y, z, x
fn lying(b: &mut Body) {
    let turn = |p: Vec3| [p[2], p[0], p[1]];
    moved(b, &turn, [0.0; 3]);
}
fn moved(b: &mut Body, turn: &dyn Fn(Vec3) -> Vec3, o: Vec3) {
    let place = |p: Vec3| {
        let q = turn(p);
        [q[0] + o[0], q[1] + o[1], q[2] + o[2]]
    };
    b.vertices.iter_mut().for_each(|v| *v = place(*v));
    for e in &mut b.edges {
        if let Edge::Circle { center, axis, .. } | Edge::Arc { center, axis, .. } = e {
            (*center, *axis) = (place(*center), turn(*axis));
        }
    }
    for s in &mut b.faces {
        match &mut s.surface {
            Surface::Plane { origin, normal } => (*origin, *normal) = (place(*origin), turn(*normal)),
            Surface::Cylinder { origin, axis, .. } => (*origin, *axis) = (place(*origin), turn(*axis)),
            _ => {}
        }
    }
}

fn edge_along_x(b: &Body, y: f64, z: f64) -> EdgeId {
    let on = |v: cadaster_kernel::VertexId| {
        let p = b.vertices[v.0 as usize];
        (p[1] - y).abs() < 1e-9 && (p[2] - z).abs() < 1e-9
    };
    EdgeId(b.edges.iter().position(|e| matches!(e, Edge::Line { from, to } if on(*from) && on(*to))).unwrap() as u32)
}

/// 0..40 along x; the section in (y, z) between 0 and `top`
struct Part {
    body: Body,
    kinks: Vec<f64>,
    top: Box<dyn Fn(f64) -> f64>,
}

fn part(kind: usize, r: f64) -> Part {
    let root = |x: f64| x.max(0.0).sqrt();
    match kind {
        0 => {
            let mut b = prism(&rect(30.0, 20.0), &[], 40.0).unwrap();
            lying(&mut b);
            let e = edge_along_x(&b, 30.0, 20.0);
            let body = fillet_edges(&b, &[e], r).unwrap().body;
            let top = move |y: f64| if y < 30.0 - r { 20.0 } else { 20.0 - r + root(r * r - (y - 30.0 + r).powi(2)) };
            Part { body, kinks: vec![0.0, 30.0 - r, 30.0], top: Box::new(top) }
        }
        1 => {
            let mut b = prism(&Outline::Path(vec![[0.0, 0.0], [30.0, 0.0], [30.0, 8.0], [12.0, 8.0], [12.0, 20.0], [0.0, 20.0]]), &[], 40.0).unwrap();
            lying(&mut b);
            let e = edge_along_x(&b, 12.0, 8.0);
            let body = fillet_edges(&b, &[e], r).unwrap().body;
            let top = move |y: f64| if y < 12.0 { 20.0 } else if y < 12.0 + r { 8.0 + r - root(r * r - (y - 12.0 - r).powi(2)) } else { 8.0 };
            Part { body, kinks: vec![0.0, 12.0, 12.0 + r, 30.0], top: Box::new(top) }
        }
        _ => {
            // a quarter of a disc: the round face ends in sharp corners
            let q = 2.0 * r;
            let sides = vec![Side::Line([q, 0.0]), Side::Arc { to: [0.0, q], center: [0.0, 0.0], ccw: true }, Side::Line([0.0, 0.0])];
            let mut body = prism(&Outline::Bent { start: [0.0, 0.0], sides }, &[], 40.0).unwrap();
            lying(&mut body);
            Part { body, kinks: vec![0.0, q], top: Box::new(move |y| root(q * q - y * y)) }
        }
    }
}

/// Gauss with 5 points on many pieces of each stretch, run over by y = middle - half cos t, so that
/// roots at the ends come out smooth
fn integral(f: &dyn Fn(f64) -> f64, mut at: Vec<f64>) -> f64 {
    at.sort_by(f64::total_cmp);
    let x = [0.0, 0.538_469_310_105_683, 0.906_179_845_938_664];
    let w = [0.568_888_888_888_889, 0.478_628_670_499_366, 0.236_926_885_056_189];
    let n = 400;
    let h = PI / n as f64;
    at.windows(2).map(|p| {
        let (m, l) = ((p[0] + p[1]) / 2.0, (p[1] - p[0]) / 2.0);
        if l < 1e-12 {
            return 0.0;
        }
        (0..n).map(|k| {
            let c = (k as f64 + 0.5) * h;
            let g = |s: f64| f(m - l * (c + s * h / 2.0).cos()) * l * (c + s * h / 2.0).sin();
            h / 2.0 * (w[0] * g(0.0) + w[1] * (g(x[1]) + g(-x[1])) + w[2] * (g(x[2]) + g(-x[2])))
        }).sum::<f64>()
    }).sum()
}

#[test]
#[ignore = "long: thousands of random booleans"]
fn all_operations_on_a_grid() {
    let mut wrong = Vec::new();
    for kind in 0..3 {
        for tool in 0..3 {
            let mut d = Dice(1000 + 10 * kind as u64 + tool as u64);
            let mut why: BTreeMap<String, usize> = BTreeMap::new();
            for _ in 0..250 {
                let r = d.half(1.0, 9.0);
                let p = part(kind, r);
                let (x0, y, z) = (d.half(-5.0, 30.0), d.half(-8.0, 30.0), d.half(-8.0, 20.0));
                let s = d.half(1.0, 8.0);
                let (w, l) = (d.half(2.0, 12.0), d.half(5.0, 50.0));
                // a box w by s, an upright and a lying cylinder of radius s, all l long
                let mut t = prism(&if tool == 0 { rect(w, s) } else { circle(0.0, 0.0, s) }, &[], l).unwrap();
                if tool == 1 {
                    moved(&mut t, &|q| q, [x0, y, z]);
                } else {
                    moved(&mut t, &|q: Vec3| [q[2], q[0], q[1]], [x0, y, z]);
                }
                let half = |u: f64| (s * s - u * u).max(0.0).sqrt();
                let common = |a: (f64, f64), b: (f64, f64)| (a.1.min(b.1) - a.0.max(b.0)).max(0.0);
                let shared = |v: f64| {
                    let (xs, zs) = match tool {
                        0 => ((x0, x0 + l), (z, z + s)),
                        1 => ((x0 - half(v - y), x0 + half(v - y)), (z, z + l)),
                        _ => ((x0, x0 + l), (z - half(v - y), z + half(v - y))),
                    };
                    common(xs, (0.0, 40.0)) * common(zs, (0.0, (p.top)(v)))
                };
                let (lo, hi) = if tool == 0 { (y, y + w) } else { (y - s, y + s) };
                let (a0, a1) = (p.kinks[0].max(lo), p.kinks[p.kinks.len() - 1].min(hi));
                let both = if a1 > a0 {
                    let mut at: Vec<f64> = p.kinks.iter().copied().filter(|k| *k > a0 && *k < a1).collect();
                    at.extend([a0, a1]);
                    integral(&shared, at)
                } else {
                    0.0
                };
                let (va, vb) = (p.body.volume(), t.volume());
                let runs = [
                    ("cut", combine(&p.body, &t, Combine::Cut), va - both),
                    ("cut back", combine(&t, &p.body, Combine::Cut), vb - both),
                    ("fuse", combine(&p.body, &t, Combine::Fuse), va + vb - both),
                    ("common", combine(&p.body, &t, Combine::Common), both),
                ];
                for (op, got, want) in runs {
                    match got {
                        Ok(b) => {
                            *why.entry("ok".into()).or_default() += 1;
                            b.check().unwrap();
                            let v = b.volume_measured().unwrap().value;
                            if (v - want).abs() > 5e-3 {
                                wrong.push(format!("part {kind} r {r} tool {tool} at {:?} w {w} s {s} l {l} {op}: {v} is not {want}", [x0, y, z]));
                            }
                            assert_closed(&b.mesh_checked(0.02).unwrap());
                        }
                        Err(x @ (Refusal::Pieces | Refusal::Empty)) => {
                            *why.entry(format!("({x:?})")).or_default() += 1;
                            if x == Refusal::Empty && want > 5e-3 {
                                wrong.push(format!("part {kind} r {r} tool {tool} at {:?} w {w} s {s} l {l} {op}: empty, but {want}", [x0, y, z]));
                            }
                        }
                        Err(x) => *why.entry(format!("{x:?} {op}")).or_default() += 1,
                    }
                }
            }
            println!("TOUCH part {kind} tool {tool}: {why:?}");
        }
    }
    for w in &wrong {
        println!("WRONG {w}");
    }
    assert!(wrong.is_empty(), "{} wrong", wrong.len());
}
