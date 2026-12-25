// block 10: a tray folded from one sheet (`tray`)
mod common;
use cadaster_kernel::{tray, Body, Edge, Mesh, Outline, Refusal, Side, Surface};
use common::*;
use std::f64::consts::PI;

fn unit(a: [f64; 2]) -> [f64; 2] {
    let l = a[0].hypot(a[1]);
    [a[0] / l, a[1] / l]
}

fn left(d: [f64; 2]) -> [f64; 2] {
    [-d[1], d[0]]
}

// the sheet of thickness t whose lower face follows the chain of corner points, corners
// rounded with inside radius r (a left turn: the lower face is the outside, radius r + t; a
// right turn: the lower face is the inside, radius r). Counter-clockwise outline.
fn sheet(chain: &[[f64; 2]], t: f64, r: f64) -> Outline {
    let m = chain.len() - 1;
    let d: Vec<[f64; 2]> = (0..m).map(|i| unit([chain[i + 1][0] - chain[i][0], chain[i + 1][1] - chain[i][1]])).collect();
    let add = |p: [f64; 2], v: [f64; 2], s: f64| [p[0] + s * v[0], p[1] + s * v[1]];
    // for every corner: (A, B, centre, ccw)
    let mut corners = Vec::new();
    for i in 1..m {
        let cr = d[i - 1][0] * d[i][1] - d[i - 1][1] * d[i][0];
        let dt = d[i - 1][0] * d[i][0] + d[i - 1][1] * d[i][1];
        let phi = cr.atan2(dt);
        let is_left = phi > 0.0;
        let rr = if is_left { r + t } else { r };
        let tl = rr * (phi.abs() / 2.0).tan();
        let a = add(chain[i], d[i - 1], -tl);
        let b = add(chain[i], d[i], tl);
        let c = add(a, left(d[i - 1]), if is_left { rr } else { -rr });
        corners.push((a, b, c, is_left));
    }
    // lower items: points where lines start and end
    let mut lower: Vec<Side> = Vec::new();
    for &(a, b, c, ccw) in corners.iter() {
        lower.push(Side::Line(a));
        lower.push(Side::Arc { to: b, center: c, ccw });
    }
    lower.push(Side::Line(chain[m]));
    // upper chain walked backwards: from the shifted end to the shifted start
    let lo = |s: &Side| match s {
        Side::Line(p) => *p,
        Side::Curve(_) => unreachable!("no curves here"),
        Side::Arc { to, .. } => *to,
    };
    let mut pts = vec![chain[0]];
    pts.extend(lower.iter().map(lo));
    let mut sides = lower.clone();
    // cap at the far end, then the upper face reversed
    let last_dir = d[m - 1];
    let far = add(chain[m], left(last_dir), t);
    sides.push(Side::Line(far));
    // upper points: shift every lower point by t along the left normal of the line it ends or starts
    let mut up: Vec<Side> = Vec::new();
    for k in (0..lower.len()).rev() {
        let from_pt = pts[k];
        match &lower[k] {
            Side::Line(_) => {
                let dir = if k / 2 < m { d[k / 2] } else { d[m - 1] };
                up.push(Side::Line(add(from_pt, left(dir), t)));
            }
            Side::Curve(_) => unreachable!("no curves here"),
            Side::Arc { center, ccw, .. } => {
                let dir = d[k / 2];
                up.push(Side::Arc { to: add(from_pt, left(dir), t), center: *center, ccw: !*ccw });
            }
        }
    }
    sides.extend(up);
    // the last upper side ends at the shifted start; close with the cut end
    sides.push(Side::Line(chain[0]));
    Outline::Bent { start: chain[0], sides }
}

// (area, integral of u) of a counter-clockwise Bent outline: the chord polygon plus or minus
// the circular segments (independent of the kernel's own formula)
fn moments(o: &Outline) -> (f64, f64) {
    let as_bent;
    let o = match o {
        Outline::Path(p) => {
            as_bent = Outline::Bent { start: p[0], sides: p[1..].iter().map(|&q| Side::Line(q)).chain(std::iter::once(Side::Line(p[0]))).collect() };
            &as_bent
        }
        _ => o,
    };
    let Outline::Bent { start, sides } = o else { panic!() };
    let mut pts = vec![*start];
    for s in sides {
        pts.push(match s {
            Side::Line(p) => *p,
            Side::Curve(_) => unreachable!("no curves here"),
            Side::Arc { to, .. } => *to,
        });
    }
    pts.pop();
    let n = pts.len();
    let (mut a, mut mu) = (0.0, 0.0);
    for i in 0..n {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        let cr = p[0] * q[1] - q[0] * p[1];
        a += 0.5 * cr;
        mu += (p[0] + q[0]) * cr / 6.0;
    }
    for (i, s) in sides.iter().enumerate() {
        if let Side::Arc { to, center, ccw } = s {
            let p = pts[i];
            let r = (p[0] - center[0]).hypot(p[1] - center[1]);
            let a0 = (p[1] - center[1]).atan2(p[0] - center[0]);
            let a1 = (to[1] - center[1]).atan2(to[0] - center[0]);
            let th = if *ccw { (a1 - a0).rem_euclid(2.0 * PI) } else { (a0 - a1).rem_euclid(2.0 * PI) };
            let seg = 0.5 * r * r * (th - th.sin());
            let mid = if *ccw { a0 + th / 2.0 } else { a0 - th / 2.0 };
            let dist = 4.0 * r * (th / 2.0).sin().powi(3) / (3.0 * (th - th.sin()));
            let su = seg * (center[0] + dist * mid.cos());
            let sign = if *ccw { 1.0 } else { -1.0 };
            a += sign * seg;
            mu += sign * su;
        }
    }
    (a, mu)
}

fn formula(w: f64, d: f64, o: &Outline, floor: Option<(f64, f64)>) -> f64 {
    let (a, mu) = moments(o);
    let (a, mu) = if a < 0.0 { (-a, -mu) } else { (a, mu) };
    let mut v = a * (2.0 * w + 2.0 * d) + 8.0 * mu;
    if let Some((u0, thick)) = floor {
        v += (w + 2.0 * u0) * (d + 2.0 * u0) * thick;
    }
    v
}

fn judge(b: &Body, name: &str) -> String {
    let path = format!("/tmp/b10/{}.step", name);
    std::fs::write(&path, b.step(name)).unwrap();
    let out = std::process::Command::new("python3")
        .args(["/home/claude/cadaster/tools/check_step.py", &path])
        .output()
        .expect("python3");
    String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.contains("solids")).collect::<Vec<_>>().join("")
}

fn judged(b: &Body, name: &str, volume: f64) {
    let line = judge(b, name);
    println!("JUDGE {} {} expected {:.9} kernel {:.9} kernel area {:.9}", name, line, volume, b.volume(), b.area());
    let ja: f64 = line.split("area ").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
    assert!((ja - b.area()).abs() <= 5e-8 * ja, "{}: judge area {} vs kernel {}", name, ja, b.area());
    assert!(line.contains("solids 1 "), "{}: {}", name, line);
    assert!(line.contains("valid True"), "{}: {}", name, line);
    let v: f64 = line.split("volume ").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
    assert!((v - volume).abs() <= 1e-6 * volume, "{}: judge volume {} vs {}", name, v, volume);
    assert!((b.volume() - volume).abs() <= 1e-9 * volume, "{}: kernel volume {} vs {}", name, b.volume(), volume);
}

// the box of the task: u0 = -20, sheet 4, inside radius 10, top of the lower face at v = 50
fn box_section(alpha_deg: f64, rim: bool) -> Outline {
    let a = alpha_deg.to_radians();
    let p1 = [0.0, 0.0];
    let l = 50.0 / a.sin();
    let p2 = [p1[0] + l * a.cos(), l * a.sin()];
    let mut chain = vec![[-20.0, 0.0], p1, p2];
    if rim {
        chain.push([p2[0] + 15.0, p2[1]]);
    }
    sheet(&chain, 4.0, 10.0)
}


fn plain(pts: &[[f64; 2]]) -> Outline {
    Outline::Path(pts.to_vec())
}

fn count_arcs(b: &Body) -> usize {
    b.edges.iter().filter(|e| matches!(e, Edge::EllipseArc { .. })).count()
}

// every face that uses an edge
fn faces_of(b: &Body, e: usize) -> Vec<usize> {
    (0..b.faces.len())
        .filter(|&i| {
            let f = &b.faces[i];
            std::iter::once(&f.outer).chain(f.inner.iter()).any(|l| l.iter().any(|&(x, _)| x.0 as usize == e))
        })
        .collect()
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn cyl_dist(p: [f64; 3], o: [f64; 3], a: [f64; 3], r: f64) -> f64 {
    let d = sub(p, o);
    let l = dot(a, a).sqrt();
    let c = cross(d, a);
    (dot(c, c).sqrt() / l - r).abs()
}

fn plane_dist(p: [f64; 3], o: [f64; 3], n: [f64; 3]) -> f64 {
    dot(sub(p, o), n).abs() / dot(n, n).sqrt()
}

// the mating of the corners, measured: returns (points on elliptic seams, points on straight
// mitre / generator lines) after checking every one of them against both neighbours (1e-9)
fn mating(b: &Body) -> (usize, usize) {
    let (mut on_arcs, mut on_lines) = (0, 0);
    for (k, e) in b.edges.iter().enumerate() {
        let fs = faces_of(b, k);
        assert_eq!(fs.len(), 2, "edge {} is used by {} faces", k, fs.len());
        match e {
            Edge::EllipseArc { from, to, center, major, minor } => {
                let (Surface::Cylinder { origin: o1, axis: a1, radius: r1 }, Surface::Cylinder { origin: o2, axis: a2, radius: r2 }) =
                    (&b.faces[fs[0]].surface, &b.faces[fs[1]].surface)
                else {
                    panic!("a seam between something else than two cylinders")
                };
                assert!((r1 - r2).abs() < 1e-12, "radii differ");
                assert!(dot(*a1, *a2).abs() < 1e-12, "axes are not square to each other");
                let t = |v: u32| {
                    let d = sub(b.vertices[v as usize], *center);
                    (dot(d, *minor) / dot(*minor, *minor)).atan2(dot(d, *major) / dot(*major, *major))
                };
                let (t0, t1) = (t(from.0), t(to.0));
                let sweep = (t1 - t0).rem_euclid(2.0 * PI);
                assert!(sweep > 0.0);
                for i in 0..50 {
                    let s = t0 + sweep * i as f64 / 49.0;
                    let p: [f64; 3] = std::array::from_fn(|j| center[j] + major[j] * s.cos() + minor[j] * s.sin());
                    assert!(cyl_dist(p, *o1, *a1, *r1) < 1e-9, "seam point off cylinder 1");
                    assert!(cyl_dist(p, *o2, *a2, *r2) < 1e-9, "seam point off cylinder 2");
                    on_arcs += 1;
                }
            }
            Edge::Line { from, to } => {
                if let (Surface::Plane { origin: o1, normal: n1 }, Surface::Plane { origin: o2, normal: n2 }) =
                    (&b.faces[fs[0]].surface, &b.faces[fs[1]].surface)
                {
                    let (p, q) = (b.vertices[from.0 as usize], b.vertices[to.0 as usize]);
                    for i in 0..50 {
                        let s = i as f64 / 49.0;
                        let x: [f64; 3] = std::array::from_fn(|j| p[j] + (q[j] - p[j]) * s);
                        assert!(plane_dist(x, *o1, *n1) < 1e-9 && plane_dist(x, *o2, *n2) < 1e-9, "line point off a plane");
                        on_lines += 1;
                    }
                }
            }
            _ => {}
        }
    }
    (on_arcs, on_lines)
}

fn watertight(b: &Body, chord: f64) -> Mesh {
    let m = b.mesh(chord);
    assert_closed(&m);
    assert_eq!(m.edges.len(), b.edges.len());
    for (k, e) in b.edges.iter().enumerate() {
        if matches!(e, Edge::EllipseArc { .. }) {
            assert!(m.edges[k].len() >= 3, "an elliptic arc is not sampled");
        }
    }
    let (mv, v) = (mesh_volume(&m), b.volume());
    // a chord of an arc is off by at most `chord`: convex pieces lose, concave pieces gain
    // volume, never more than chord x area in all; a mesh facing inward would give -v
    assert!((mv - v).abs() <= chord * b.area() + 1e-9 * v, "mesh volume {} vs {} at chord {}", mv, v, chord);
    m
}

#[test]
fn frame_and_open_box() {
    let o = plain(&[[0.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0]]);
    let b = tray(100.0, 60.0, &o, false).unwrap();
    assert_eq!(b.check(), Ok(()));
    assert_eq!(b.faces.len(), 10);
    assert!((b.volume() - 51000.0).abs() < 1e-9);
    judged(&b, "frame", 51000.0);
    mating(&b);
    for c in [0.5, 0.05, 0.01] {
        watertight(&b, c);
    }
    // the top and the bottom are one face each, with a hole
    let flat = b.faces.iter().filter(|f| matches!(f.surface, Surface::Plane { normal, .. } if normal[2].abs() == 1.0)).collect::<Vec<_>>();
    assert_eq!(flat.len(), 2);
    assert!(flat.iter().all(|f| f.inner.len() == 1 && f.outer.len() == 4));

    let o = plain(&[[-10.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 4.0], [-10.0, 4.0]]);
    let b = tray(100.0, 60.0, &o, true).unwrap();
    assert_eq!(b.check(), Ok(()));
    let v = formula(100.0, 60.0, &o, Some((-10.0, 4.0)));
    judged(&b, "open_box", v);
    // floor top, bottom, rim top, outer wall 4, inner wall 4
    assert_eq!(b.faces.len(), 11);
    let tops = |z: f64, nz: f64| {
        b.faces.iter().filter(|f| matches!(f.surface, Surface::Plane { origin, normal } if normal[2] == nz && (origin[2] - z).abs() < 1e-12)).count()
    };
    assert_eq!((tops(0.0, -1.0), tops(4.0, 1.0), tops(30.0, 1.0)), (1, 1, 1));
    mating(&b);
    for c in [0.5, 0.05, 0.01] {
        watertight(&b, c);
    }
}

fn check_box(alpha: f64, rim: bool, name: &str) -> Body {
    let o = box_section(alpha, rim);
    let b = tray(200.0, 120.0, &o, true).unwrap();
    assert_eq!(b.check(), Ok(()));
    let v = formula(200.0, 120.0, &o, Some((-20.0, 4.0)));
    judged(&b, name, v);
    let (arcs, lines) = mating(&b);
    println!("{}: faces {} edges {} elliptic arcs {} (mating points on arcs {}, on lines {})", name, b.faces.len(), b.edges.len(), count_arcs(&b), arcs, lines);
    for c in [0.5, 0.05, 0.01] {
        watertight(&b, c);
    }
    b
}

#[test]
fn the_box() {
    let b = check_box(90.0, false, "box90");
    // floor bottom and top (plate merged), inner bend 4, inner wall 4, rim top, outer wall 4, outer bend 4
    assert_eq!(b.faces.len(), 19);
    assert_eq!(count_arcs(&b), 8);
    // the plate and the sides are one body: one face at the bottom, one on the floor
    let flat0 = b.faces.iter().filter(|f| matches!(f.surface, Surface::Plane { origin, normal } if normal[2] == -1.0 && origin[2] == 0.0)).count();
    assert_eq!(flat0, 1);
}

#[test]
fn leaning_walls_and_the_rim() {
    for (a, n) in [(80.0, "box80"), (70.0, "box70"), (60.0, "box60")] {
        let b = check_box(a, false, n);
        // 19 as for 90 degrees, but the cut end of the wall is slanted: four faces, not one
        assert_eq!(b.faces.len(), 22);
        assert_eq!(count_arcs(&b), 8);
    }
    // a second bend: the rim bent outward again to horizontal, length 15
    for (a, n) in [(60.0, "box60_rim"), (90.0, "box90_rim")] {
        let b = check_box(a, true, n);
        println!("{} has {} faces", n, b.faces.len());
        assert_eq!(count_arcs(&b), 16);
    }
}

#[test]
fn square_tray_meets_in_the_middle() {
    // a square with u0 = -width/2: the plate has size 0, the floor stays one face
    let o = plain(&[[-50.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 4.0], [-50.0, 4.0]]);
    let b = tray(100.0, 100.0, &o, true).unwrap();
    assert_eq!(b.check(), Ok(()));
    assert_eq!(b.faces.len(), 11);
    let v = formula(100.0, 100.0, &o, Some((-50.0, 4.0)));
    judged(&b, "square_flat", v);
    mating(&b);
    for c in [0.5, 0.05, 0.01] {
        watertight(&b, c);
    }
    // the floor top and the bottom are one face each, without a hole
    for (z, nz) in [(0.0, -1.0), (4.0, 1.0)] {
        let fs: Vec<_> = b.faces.iter().filter(|f| matches!(f.surface, Surface::Plane { origin, normal } if normal[2] == nz && origin[2] == z)).collect();
        assert_eq!(fs.len(), 1);
        assert!(fs[0].inner.is_empty() && fs[0].outer.len() == 4);
    }
    // the same with the sheet of the task, bent 90 and 70 degrees, u0 = -width/2 = -60
    for (alpha, name) in [(90.0_f64, "square_box90"), (70.0, "square_box70")] {
        let a = alpha.to_radians();
        let l = 50.0 / a.sin();
        let o = sheet(&[[-60.0, 0.0], [0.0, 0.0], [l * a.cos(), l * a.sin()]], 4.0, 10.0);
        let b = tray(120.0, 120.0, &o, true).unwrap();
        assert_eq!(b.check(), Ok(()));
        judged(&b, name, formula(120.0, 120.0, &o, Some((-60.0, 4.0))));
        mating(&b);
        for c in [0.5, 0.05, 0.01] {
            watertight(&b, c);
        }
    }
    // a sloped floor that ends in a point in the middle: four triangles, no plate
    let o = plain(&[[-50.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 10.0], [-50.0, 4.0]]);
    let b = tray(100.0, 100.0, &o, true).unwrap();
    assert_eq!(b.check(), Ok(()));
    judged(&b, "square_pit", formula(100.0, 100.0, &o, Some((-50.0, 4.0))));
    for c in [0.5, 0.05, 0.01] {
        watertight(&b, c);
    }
    // refused: one step further in, a rectangle that touches itself, a frame that collapses
    let o = plain(&[[-51.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 4.0], [-51.0, 4.0]]);
    assert_eq!(tray(100.0, 100.0, &o, true), Err(Refusal::SelfOverlap));
    let o = plain(&[[-50.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 4.0], [-50.0, 4.0]]);
    assert_eq!(tray(100.0, 120.0, &o, true).map(|_| ()), Err(Refusal::SelfOverlap));
    assert_eq!(tray(100.0, 100.0, &o, false).map(|_| ()), Err(Refusal::SelfOverlap));
    // a rectangle, one hair short of the middle line, is fine only when its walls are not thin
    let o = plain(&[[-49.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 4.0], [-49.0, 4.0]]);
    let b = tray(100.0, 120.0, &o, true).unwrap();
    judged(&b, "rect_near_middle", formula(100.0, 120.0, &o, Some((-49.0, 4.0))));
}

#[test]
fn refusals() {
    let ok = plain(&[[-10.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 4.0], [-10.0, 4.0]]);
    assert!(tray(100.0, 60.0, &ok, true).is_ok());
    // the smallest u is an arc
    let round = Outline::Bent {
        start: [0.0, 0.0],
        sides: vec![
            Side::Line([10.0, 0.0]),
            Side::Line([10.0, 20.0]),
            Side::Line([0.0, 20.0]),
            Side::Arc { to: [0.0, 0.0], center: [0.0, 10.0], ccw: true },
        ],
    };
    assert_eq!(tray(100.0, 60.0, &round, true).map(|_| ()), Err(Refusal::Unsupported));
    // the smallest u is two segments (collinear, or meeting in a point)
    let two = plain(&[[-10.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 4.0], [-10.0, 4.0], [-10.0, 2.0]]);
    assert_eq!(tray(100.0, 60.0, &two, true).map(|_| ()), Err(Refusal::Unsupported));
    let tip = plain(&[[-10.0, 2.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0]]);
    assert_eq!(tray(100.0, 60.0, &tip, true).map(|_| ()), Err(Refusal::Unsupported));
    // a slanted smallest side, u0 > 0, a circle
    let slant = plain(&[[-10.0, 0.0], [5.0, 0.0], [5.0, 30.0], [-8.0, 30.0]]);
    assert_eq!(tray(100.0, 60.0, &slant, true).map(|_| ()), Err(Refusal::Unsupported));
    let far = plain(&[[2.0, 0.0], [5.0, 0.0], [5.0, 30.0], [2.0, 30.0]]);
    assert_eq!(tray(100.0, 60.0, &far, false).map(|_| ()), Err(Refusal::Unsupported));
    assert_eq!(tray(100.0, 60.0, &Outline::Circle { center: [0.0, 0.0], radius: 3.0 }, false).map(|_| ()), Err(Refusal::Unsupported));
    // numbers
    assert_eq!(tray(0.0, 60.0, &ok, true).map(|_| ()), Err(Refusal::NotPositive));
    assert_eq!(tray(100.0, -1.0, &ok, true).map(|_| ()), Err(Refusal::NotPositive));
    assert_eq!(tray(f64::NAN, 60.0, &ok, true).map(|_| ()), Err(Refusal::NotFinite));
    assert_eq!(tray(100.0, f64::INFINITY, &ok, true).map(|_| ()), Err(Refusal::NotFinite));
    let nan = plain(&[[-10.0, 0.0], [5.0, f64::NAN], [5.0, 30.0], [0.0, 30.0]]);
    assert_eq!(tray(100.0, 60.0, &nan, true).map(|_| ()), Err(Refusal::NotFinite));
    // the outline refusals of prism
    let bow = plain(&[[-10.0, 0.0], [5.0, 30.0], [5.0, 0.0], [-10.0, 30.0]]);
    assert_eq!(tray(100.0, 60.0, &bow, true).map(|_| ()), Err(Refusal::SelfCrossing));
    assert_eq!(tray(100.0, 60.0, &plain(&[[0.0, 0.0], [1.0, 1.0]]), true).map(|_| ()), Err(Refusal::TooFewPoints));
    // the section reaches beyond the middle
    let deep = plain(&[[-31.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 4.0], [-31.0, 4.0]]);
    assert_eq!(tray(100.0, 60.0, &deep, true).map(|_| ()), Err(Refusal::SelfOverlap));
    // a rectangle exactly at the middle line of its short side: faces would touch
    let mid = plain(&[[-30.0, 0.0], [5.0, 0.0], [5.0, 30.0], [0.0, 30.0], [0.0, 4.0], [-30.0, 4.0]]);
    assert_eq!(tray(100.0, 60.0, &mid, true).map(|_| ()), Err(Refusal::SelfOverlap));
}

#[test]
fn drill_through_floor_and_wall() {
    let o = box_section(90.0, false);
    let b0 = tray(200.0, 120.0, &o, true).unwrap();
    let v0 = b0.volume();
    // through the middle of the floor (4 thick)
    let mut b = b0.clone();
    b.drill([100.0, 60.0, -5.0], [0.0, 0.0, 1.0], 5.0, 0.0, 20.0).unwrap();
    assert_eq!(b.check(), Ok(()));
    let v1 = v0 - PI * 25.0 * 4.0;
    assert!((b.volume() - v1).abs() < 1e-9 * v0, "{} vs {}", b.volume(), v1);
    judged(&b, "box90_floor_hole", v1);
    watertight(&b, 0.05);
    // through the middle of one wall (4 thick, y from 0 to 4)
    let mut b = b0.clone();
    b.drill([100.0, -5.0, 25.0], [0.0, 1.0, 0.0], 5.0, 0.0, 20.0).unwrap();
    assert_eq!(b.check(), Ok(()));
    let v2 = v0 - PI * 25.0 * 4.0;
    assert!((b.volume() - v2).abs() < 1e-9 * v0);
    judged(&b, "box90_wall_hole", v2);
    watertight(&b, 0.05);
    // both, and a leaning wall (60 degrees): the hole is cut square to the wall
    let o60 = box_section(60.0, false);
    let c0 = tray(200.0, 120.0, &o60, true).unwrap();
    let mut c = c0.clone();
    c.drill([100.0, 60.0, -5.0], [0.0, 0.0, 1.0], 7.0, 0.0, 20.0).unwrap();
    // a hole along y through the sloped wall near y = 0: axis height 25
    let n = c.drill([100.0, -20.0, 25.0], [0.0, 1.0, 0.0], 4.0, 0.0, 60.0);
    println!("drill through the 60 degree wall along y: {:?}", n);
    assert_eq!(c.check(), Ok(()));
    let v60 = c0.volume() - PI * 49.0 * 4.0 - PI * 16.0 * 4.0 / 60f64.to_radians().sin();
    assert!((c.volume() - v60).abs() < 1e-9 * v60, "{} vs {}", c.volume(), v60);
    // area: the floor hole takes two discs and adds its wall; the hole through the leaning wall
    // takes two ellipses (pi r^2 / sin 60 each) and adds a wall of 2 pi r x 4 / sin 60: with
    // r = 4 = the sheet thickness that is exactly zero
    let a60 = c0.area() - 2.0 * PI * 49.0 + 2.0 * PI * 7.0 * 4.0;
    assert!((c.area() - a60).abs() < 1e-9 * a60, "{} vs {}", c.area(), a60);
    judged(&c, "box60_two_holes", v60);
    watertight(&c, 0.05);
    // a hole through the wall at the corner crosses the mitre edges: refused, body untouched
    let mut e = b0.clone();
    let r = e.drill([3.0, -5.0, 25.0], [0.0, 1.0, 0.0], 5.0, 0.0, 20.0);
    println!("drill at the corner: {:?}", r);
    assert!(r.is_err());
    assert_eq!(e, b0);
    // a vertical hole through the rim at the corner
    let r = e.drill([4.0, 3.0, 60.0], [0.0, 0.0, -1.0], 2.0, 0.0, 80.0);
    println!("vertical drill through the rim at the corner: {:?}", r);
    assert_eq!(e.check(), Ok(()));
    // a stepped bore through the floor
    let mut d = b0.clone();
    d.bore([100.0, 60.0, -1.0], [0.0, 0.0, 1.0], &[[1.0, 6.0], [3.0, 6.0], [3.0, 3.0], [5.0, 3.0]]).unwrap();
    assert_eq!(d.check(), Ok(()));
    let v3 = v0 - PI * 36.0 * 2.0 - PI * 9.0 * 2.0;
    assert!((d.volume() - v3).abs() < 1e-9 * v0, "{} vs {}", d.volume(), v3);
    judged(&d, "box90_bore", v3);
}

#[test]
fn face_at_and_features() {
    let o = box_section(90.0, false);
    let b = tray(200.0, 120.0, &o, true).unwrap();
    let top = b.face_at([100.0, 60.0, 4.0]).expect("floor top");
    let bottom = b.face_at([100.0, 60.0, 0.0]).expect("floor bottom");
    let rim = b.face_at([100.0, 2.0, 50.0]).expect("rim top");
    assert!(top != bottom && top != rim);
    assert!(matches!(b.faces[top.0 as usize].surface, Surface::Plane { origin, normal } if origin[2] == 4.0 && normal[2] == 1.0));
    assert!(matches!(b.faces[bottom.0 as usize].surface, Surface::Plane { origin, normal } if origin[2] == 0.0 && normal[2] == -1.0));
    // the floor face is one face over the whole floor, also near the edge of the plate
    assert_eq!(b.face_at([20.0, 30.0, 4.0]), Some(top));
    assert_eq!(b.face_at([100.0, 60.0, 10.0]), None);
    // a side wall is not a +z / -z face
    assert_eq!(b.face_at([100.0, 2.0, 25.0]), None);
    // boss and pocket on the floor top: with the plain lines of the floor they work
    let mut c = b.clone();
    match c.boss(top, &rect_at(60.0, 30.0, 20.0, 10.0), 6.0) {
        Ok(_) => {
            assert_eq!(c.check(), Ok(()));
            let v = b.volume() + 20.0 * 10.0 * 6.0;
            assert!((c.volume() - v).abs() < 1e-9 * v);
            judged(&c, "box90_boss", v);
            println!("boss on the floor: Ok");
        }
        Err(e) => {
            assert_eq!(e, Refusal::Unsupported);
            println!("boss on the floor: {:?}", e);
        }
    }
    let mut c = b.clone();
    match c.pocket(top, &rect_at(60.0, 30.0, 20.0, 10.0), 2.0) {
        Ok(_) => {
            assert_eq!(c.check(), Ok(()));
            let v = b.volume() - 20.0 * 10.0 * 2.0;
            assert!((c.volume() - v).abs() < 1e-9 * v);
            judged(&c, "box90_pocket", v);
            println!("pocket in the floor: Ok");
        }
        Err(e) => {
            assert_eq!(e, Refusal::Unsupported);
            println!("pocket in the floor: {:?}", e);
        }
    }
}

fn rect_at(x: f64, y: f64, w: f64, h: f64) -> Outline {
    Outline::Path(vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]])
}

#[test]
fn random_trays() {
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let (mut ok, mut refused) = (0, 0);
    let mut kinds: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for _ in 0..200 {
        let (w, d) = (rng.range(40.0, 300.0), rng.range(40.0, 300.0));
        let (t, r) = (rng.range(1.0, 6.0), rng.range(2.0, 15.0));
        let alpha = rng.range(30.0, 120.0).to_radians();
        let u0 = -rng.range(0.0, 0.5) * w.min(d) * rng.range(0.2, 1.0);
        let tl = (r + t) * (alpha / 2.0).tan();
        let c = u0 + tl + rng.range(0.5, 30.0);
        let l = rng.range(10.0, 60.0);
        let mut chain = vec![[u0, 0.0], [c, 0.0], [c + l * alpha.cos(), l * alpha.sin()]];
        if rng.next() < 0.5 {
            // a second bend: back by a random angle up to the same one
            let back = alpha * rng.range(0.3, 1.0);
            let a2 = alpha - back;
            let l2 = rng.range(5.0, 30.0);
            let p = chain[2];
            chain.push([p[0] + l2 * a2.cos(), p[1] + l2 * a2.sin()]);
        }
        let o = sheet(&chain, t, r);
        let floor = rng.next() < 0.8;
        match tray(w, d, &o, floor) {
            Ok(b) => {
                ok += 1;
                assert_eq!(b.check(), Ok(()));
                let v = formula(w, d, &o, floor.then_some((u0, t)));
                assert!((b.volume() - v).abs() <= 1e-9 * v, "volume {} vs {}", b.volume(), v);
                watertight(&b, 0.2);
                mating(&b);
            }
            Err(e) => {
                refused += 1;
                *kinds.entry(format!("{:?}", e)).or_default() += 1;
            }
        }
    }
    println!("random trays: {} ok, {} refused {:?}", ok, refused, kinds);
    assert!(ok >= 100);
}
