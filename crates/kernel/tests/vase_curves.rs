// vases on sections with curves: ellipse, closed spline, lines + arcs + spline; twisted or not, solid or with a wall; the volume against slices
// summed here, STEP there and back, the regular net, the lean, and what is refused
use cadaster_kernel::*;
use std::f64::consts::PI;

type P2 = [f64; 2];

fn ellipse(a: f64, b: f64) -> Outline {
    let v = Span::ellipse([0.0; 2], [a, 0.0], [0.0, b], 0.0, 2.0 * PI);
    Outline::Bent { start: v[0].start(), sides: v.into_iter().map(Side::Curve).collect() }
}

/// a smooth closed curve r = r0 (1 + d cos n t) as cubic pieces with the same curvature in their joints: the periodic C2 spline through points
fn waves(n: usize, r0: f64, d: f64, m: usize) -> Outline {
    let p: Vec<P2> = (0..m).map(|k| { let t = 2.0 * PI * k as f64 / m as f64; let r = r0 * (1.0 + d * (n as f64 * t).cos()); [r * t.cos(), r * t.sin()] }).collect();
    // slopes: s[i-1] + 4 s[i] + s[i+1] = 3 (p[i+1] - p[i-1]), round and round
    let mut s = vec![[0.0; 2]; m];
    for _ in 0..200 {
        for i in 0..m {
            let (a, b) = ((i + m - 1) % m, (i + 1) % m);
            s[i] = [0, 1].map(|k| (3.0 * (p[b][k] - p[a][k]) - s[a][k] - s[b][k]) / 4.0);
        }
    }
    let side = |i: usize| { let j = (i + 1) % m; Side::Curve(Span::cubic([p[i], [0, 1].map(|k| p[i][k] + s[i][k] / 3.0), [0, 1].map(|k| p[j][k] - s[j][k] / 3.0), p[j]])) };
    Outline::Bent { start: p[0], sides: (0..m).map(side).collect() }
}

/// a rounded outline of lines, arcs and a spline that all run on smoothly: a box 60 x 40 whose right side bulges
fn mixed() -> Outline {
    let bulge = |a: P2, b: P2, q: P2, c: P2| Side::Curve(Span::cubic([a, b, q, c]));
    Outline::Bent {
        start: [-20.0, -20.0],
        sides: vec![
            Side::Line([20.0, -20.0]),
            // the arc of 10 mm, then the spline from straight up to straight up
            Side::Arc { to: [30.0, -10.0], center: [20.0, -10.0], ccw: true },
            bulge([30.0, -10.0], [30.0, -4.0], [36.0, -6.0], [36.0, 0.0]),
            bulge([36.0, 0.0], [36.0, 6.0], [30.0, 4.0], [30.0, 10.0]),
            Side::Arc { to: [20.0, 20.0], center: [20.0, 10.0], ccw: true },
            Side::Line([-20.0, 20.0]),
            Side::Arc { to: [-30.0, 10.0], center: [-20.0, 10.0], ccw: true },
            Side::Line([-30.0, -10.0]),
            Side::Arc { to: [-20.0, -20.0], center: [-20.0, -10.0], ccw: true },
        ],
    }
}

/// a drop with one sharp tip on the right
fn drop() -> Outline {
    let c = |p: [P2; 4]| Side::Curve(Span::cubic(p));
    Outline::Bent { start: [30.0, 0.0], sides: vec![c([[30.0, 0.0], [10.0, 12.0], [-20.0, 24.0], [-20.0, 0.0]]), c([[-20.0, 0.0], [-20.0, -24.0], [10.0, -12.0], [30.0, 0.0]])] }
}

// many points of a section, and the normals to the inside
fn walk(o: &Outline) -> Vec<(P2, P2)> {
    let Outline::Bent { start, sides } = o else { panic!() };
    let mut at = *start;
    let mut out = vec![];
    let n = 4000;
    for s in sides {
        for k in 0..n {
            let t = (k as f64 + 0.5) / n as f64;
            let (p, d) = match s {
                Side::Line(b) => ([at[0] + t * (b[0] - at[0]), at[1] + t * (b[1] - at[1])], [b[0] - at[0], b[1] - at[1]]),
                Side::Arc { to, center: c, .. } => {
                    let a = (at[1] - c[1]).atan2(at[0] - c[0]);
                    let sweep = ((to[1] - c[1]).atan2(to[0] - c[0]) - a).rem_euclid(2.0 * PI);
                    let r = (at[0] - c[0]).hypot(at[1] - c[1]);
                    let (s, k) = (a + t * sweep).sin_cos();
                    ([c[0] + r * k, c[1] + r * s], [-s, k])
                }
                Side::Curve(c) => { let j = c.jet(t); (j[0], j[1]) }
            };
            let l = d[0].hypot(d[1]);
            out.push((p, [-d[1] / l, d[0] / l]));
        }
        at = match s { Side::Line(b) | Side::Arc { to: b, .. } => *b, Side::Curve(c) => c.end() };
    }
    out
}

fn area(p: &[P2]) -> f64 {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>().abs() / 2.0
}

/// the volume by 400 slices (two Gauss places in each): the section scaled by the law, less the same moved in by the wall
fn slices(o: &Outline, v: &Vase) -> f64 {
    let law = Law::new(&if v.radius.is_empty() { vec![[0.0, 1.0], [v.height, 1.0]] } else { v.radius.clone() }, v.between).unwrap();
    let w = walk(o);
    let cut = |a: f64, b: f64, wall: f64| {
        let h = (b - a) / 400.0;
        (0..800).map(|i| {
            let z = a + h * ((i / 2) as f64 + if i % 2 == 0 { 0.5 - 0.5 / 3f64.sqrt() } else { 0.5 + 0.5 / 3f64.sqrt() });
            let k = law.at(z)[0] / law.at(0.0)[0];
            0.5 * h * area(&w.iter().step_by(4).map(|(p, n)| [k * p[0] + wall * n[0], k * p[1] + wall * n[1]]).collect::<Vec<_>>())
        }).sum::<f64>()
    };
    cut(0.0, v.height, 0.0) - v.wall.map_or(0.0, |w| cut(w.floor, v.height, w.thickness))
}

fn laws(radius: Vec<P2>, twist: Vec<P2>, wall: Option<VaseWall>, between: Between) -> Vase {
    Vase { height: 100.0, radius, twist, between, wall, tolerance: 1e-6 }
}

fn made(o: &Outline, v: &Vase, name: &str) -> VaseMade {
    let m = vase(o, v).unwrap_or_else(|e| panic!("{name}: {e}"));
    let want = slices(o, v);
    let got = m.body.volume_measured().unwrap().value;
    println!("{name}: faces {} pieces {} volume {got:.4} slices {want:.4} error {:.1e} gap {:.1e}", m.body.faces.len(), m.pieces, m.error, m.volume_gap);
    assert!((got / want - 1.0).abs() < 4e-6, "{name}: {got} {want}");
    let text = write_step(&[m.body.clone()], name, 2e-6);
    if let Ok(to) = std::env::var("LOFT_DUMP") {
        std::fs::create_dir_all(&to).unwrap();
        std::fs::write(format!("{to}/{name}.step"), &text).unwrap();
        println!("KERNEL {name} {got:.9}");
    }
    let r = read_step(text.as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert!((r.solids[0].body.volume_measured().unwrap().value / got - 1.0).abs() < 1e-9, "{name}");
    m
}

fn all() -> Vec<(&'static str, Outline)> {
    vec![("ellipse", ellipse(30.0, 20.0)), ("waves", waves(5, 28.0, 0.12, 20)), ("mixed", mixed())]
}

#[test]
fn on_curves_twisted_and_not() {
    let belly = vec![[0.0, 30.0], [35.0, 42.0], [75.0, 24.0], [100.0, 32.0]];
    let wall = Some(VaseWall { thickness: 2.0, floor: 3.0 });
    for (n, o) in all() {
        for (t, twist) in [("still", vec![]), ("even", vec![[0.0, 0.0], [100.0, 90.0]]), ("back", vec![[0.0, 0.0], [50.0, 60.0], [100.0, -10.0]])] {
            for (r, radius) in [("pillar", vec![]), ("belly", belly.clone())] {
                for (w, wall) in [("solid", None), ("open", wall)] {
                    made(&o, &laws(radius.clone(), twist.clone(), wall, Between::Smooth), &format!("{n}_{t}_{r}_{w}"));
                }
            }
        }
        // rings with an edge
        let m = made(&o, &laws(vec![[0.0, 30.0], [40.0, 40.0], [100.0, 25.0]], vec![[0.0, 0.0], [100.0, 45.0]], wall, Between::Straight), &format!("{n}_rings"));
        assert_eq!(m.inside.len(), m.outside.len());
    }
}

#[test]
fn a_pillar_is_exact() {
    let m = made(&ellipse(30.0, 20.0), &laws(vec![], vec![], None, Between::Smooth), "ellipse_pillar");
    assert!((m.body.volume_measured().unwrap().value / (PI * 600.0 * 100.0) - 1.0).abs() < 1e-12 && m.error == 0.0);
    // straight up in radius: a slanted cone on an ellipse
    let m = made(&ellipse(30.0, 20.0), &laws(vec![[0.0, 30.0], [100.0, 15.0]], vec![], None, Between::Straight), "ellipse_cone");
    assert!((m.body.volume_measured().unwrap().value / (PI * 600.0 * 100.0 * (1.0 + 0.5 + 0.25) / 3.0) - 1.0).abs() < 1e-12 && m.error == 0.0);
}

#[test]
fn the_regular_net_and_the_screen() {
    for (n, o) in all() {
        let v = laws(vec![[0.0, 30.0], [35.0, 42.0], [75.0, 24.0], [100.0, 32.0]], vec![[0.0, 0.0], [100.0, 70.0]], Some(VaseWall { thickness: 2.0, floor: 3.0 }), Between::Smooth);
        let m = vase(&o, &v).unwrap();
        let net = vase_mesh(&o, &v, 0.05, 0.0).unwrap_or_else(|e| panic!("{n}: {e}"));
        assert!(net.mesh.is_closed() && net.off <= 0.05, "{n} {}", net.off);
        let vol: f64 = net.mesh.triangles.iter().map(|t| { let [a, b, c] = t.map(|i| net.mesh.points[i as usize]); (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0 }).sum();
        println!("{n}: {} triangles, {} columns, off {:.3}", net.mesh.triangles.len(), net.columns, net.off);
        assert!((vol / m.volume - 1.0).abs() < 0.02, "{n}: {vol} {}", m.volume);
        let skin = vase_skin(&o, &v, &m.body, None, 0.05, 0.0).unwrap();
        assert!(skin.normals.iter().all(|n| n.is_some()) && skin.mesh.triangles.len() < net.mesh.triangles.len());
        // points of the exact walls lie on the law
        let fine = m.body.mesh_checked(0.02).unwrap();
        for (inner, faces) in [(false, &m.outside), (true, &m.inside)] {
            let p: Vec<_> = fine.triangles.iter().zip(&fine.face_of).filter(|t| faces.contains(&FaceId(*t.1))).flat_map(|t| t.0.map(|i| fine.points[i as usize])).collect();
            let far = vase_surface_distance(&o, &v, inner, &p).unwrap().into_iter().fold(0.0, f64::max);
            assert!(far < 3e-6, "{n} {inner}: {far:e}");
        }
    }
}

#[test]
fn lean_and_reach() {
    // an ellipse 30 x 20 on a cone: the wall leans most at the ends of the long axis, by 30 (1 - 0.5) / 100
    let l = wall_lean(&ellipse(30.0, 20.0), &laws(vec![[0.0, 30.0], [100.0, 15.0]], vec![], None, Between::Straight)).unwrap();
    assert!((l.degrees - 0.15f64.atan().to_degrees()).abs() < 1e-6 && !l.outwards, "{l:?}");
    assert!((reach(&mixed()) - walk(&mixed()).iter().map(|p| p.0[0].hypot(p.0[1])).fold(0.0, f64::max)).abs() < 1e-3);
    // against the normals of the body
    let v = laws(vec![[0.0, 30.0], [50.0, 45.0], [100.0, 28.0]], vec![[0.0, 0.0], [100.0, 80.0]], None, Between::Smooth);
    let o = waves(5, 28.0, 0.12, 20);
    let l = wall_lean(&o, &v).unwrap();
    let skin = vase_skin(&o, &v, &vase(&o, &v).unwrap().body, None, 0.01, 0.0).unwrap();
    let worst = skin.normals.iter().flatten().flatten().filter(|n| n[2].abs() < 0.99).map(|n| normal_lean(*n).abs()).fold(0.0, f64::max);
    assert!((worst - l.degrees).abs() < 0.3 && worst <= l.degrees + 1e-6, "{worst} {l:?}");
}

#[test]
fn what_is_refused_and_what_of_a_drop() {
    let wall = Some(VaseWall { thickness: 2.0, floor: 3.0 });
    // the tip of a drop: solid it goes anywhere, a wall of the same size all the way up too
    made(&drop(), &laws(vec![[0.0, 30.0], [100.0, 40.0]], vec![[0.0, 0.0], [100.0, 40.0]], None, Between::Smooth), "drop_solid");
    let m = vase(&drop(), &laws(vec![], vec![[0.0, 0.0], [100.0, 40.0]], wall, Between::Smooth)).unwrap();
    assert!(m.inside.len() == 2);
    let no = |o: &Outline, v: &Vase| vase(o, v).unwrap_err();
    let e = no(&drop(), &laws(vec![[0.0, 30.0], [100.0, 40.0]], vec![], wall, Between::Smooth));
    assert!(e.why == Refusal::WallCorner && e.text.contains("30.000 0.000"), "{e}");
    let e = no(&ellipse(30.0, 6.0), &laws(vec![], vec![], Some(VaseWall { thickness: 4.0, floor: 0.0 }), Between::Smooth));
    // (the smallest radius of the ellipse is 6 * 6 / 30)
    assert!(e.why == Refusal::WallTooThick && e.text.contains("1.199 mm"), "{e}");
    assert!(inset(&ellipse(30.0, 20.0), 1.0).is_err());
}
