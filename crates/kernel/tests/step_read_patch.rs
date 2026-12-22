// STEP reader, stage 7: faces on spline surfaces, on hand-written STEP texts (tests/spec). Volumes and
// areas are closed forms, or an integral over a disc taken independently.
mod spec;
use cadaster_kernel::{became, change, combine, prism, read_step, read_step_tree, write_step, Became, Body, Combine, Edge, Outline, Refusal, SplineSurface, Surface, MESH_BULGE_COARSE, MESH_REL};
use spec::*;
use std::f64::consts::{FRAC_1_SQRT_2, PI, SQRT_2};

// a circle's arc of n quarters from the angle t0 as a rational spline of degree 2: control points on the
// unit circle's polygon and weights
fn arc(n: usize, t0: f64) -> Vec<([f64; 2], f64)> {
    (0..=2 * n)
        .map(|k| {
            let (t, odd) = (t0 + PI / 4.0 * k as f64, k % 2 == 1);
            let r = if odd { SQRT_2 } else { 1.0 };
            // exact on the axes
            let tidy = |x: f64| if (x - x.round()).abs() < 1e-12 { x.round() } else { x };
            ([tidy(r * t.cos()), tidy(r * t.sin())], if odd { FRAC_1_SQRT_2 } else { 1.0 })
        })
        .collect()
}

fn quarters(n: usize) -> (Vec<f64>, Vec<usize>) {
    ((0..=n).map(|k| k as f64).collect(), (0..=n).map(|k| if k == 0 || k == n { 3 } else { 2 }).collect())
}

// a profile (rho, z, weight) with its knots, turned about z: u the turn, v along the profile; the normal
// points away from the axis when the profile goes up
fn turned(round: &[([f64; 2], f64)], profile: &[([f64; 2], f64)], degree: usize, kv: (Vec<f64>, Vec<usize>)) -> SplineSurface {
    let ku = quarters(round.len() / 2);
    SplineSurface {
        degree: [2, degree],
        nv: profile.len(),
        points: round.iter().flat_map(|(a, _)| profile.iter().map(move |(p, _)| [a[0] * p[0], a[1] * p[0], p[1]])).collect(),
        weights: Some(round.iter().flat_map(|(_, w)| profile.iter().map(move |(_, x)| w * x)).collect()),
        knots: [ku.0, kv.0],
        mults: [ku.1, kv.1],
        closed: [false; 2],
    }
}

fn line_knots() -> (Vec<f64>, Vec<usize>) {
    (vec![0.0, 1.0], vec![2, 2])
}

const R: f64 = 3.0;
const H: f64 = 7.0;

// a round bar whose wall is one closed patch with a seam, or two halves
fn bar(whole: bool) -> Spec {
    let mut s = Spec::default();
    let wall = [([R, 0.0], 1.0), ([R, H], 1.0)];
    let v = [[R, 0.0, 0.0], [-R, 0.0, 0.0], [R, 0.0, H], [-R, 0.0, H]].map(|p| s.v(p));
    let top = [0.0, 0.0, H];
    if whole {
        let (a, b) = (s.circle(v[0], O, Z, R), s.circle(v[2], top, Z, R));
        let l = s.e(v[0], v[2], C::Line);
        s.face(S::Patch(turned(&arc(4, 0.0), &wall, 1, line_knots())), true, vec![vec![(a, true), (l, true), (b, false), (l, false)]]);
        s.face(S::Plane(O, Z), false, vec![vec![(a, false)]]);
        s.face(S::Plane(top, Z), true, vec![vec![(b, true)]]);
        // a vertex the closed form does not use would be a loose point
        s.v = vec![s.v[0], s.v[2]];
        s.e.iter_mut().for_each(|e| (e.0, e.1) = (e.0 / 2, e.1 / 2));
        return s;
    }
    let (a, b) = (s.e(v[0], v[1], C::Circle(O, Z, R)), s.e(v[1], v[0], C::Circle(O, Z, R)));
    let (c, d) = (s.e(v[2], v[3], C::Circle(top, Z, R)), s.e(v[3], v[2], C::Circle(top, Z, R)));
    let (l, m) = (s.e(v[0], v[2], C::Line), s.e(v[1], v[3], C::Line));
    s.face(S::Patch(turned(&arc(2, 0.0), &wall, 1, line_knots())), true, vec![vec![(a, true), (m, true), (c, false), (l, false)]]);
    s.face(S::Patch(turned(&arc(2, PI), &wall, 1, line_knots())), true, vec![vec![(b, true), (l, true), (d, false), (m, false)]]);
    s.face(S::Plane(O, Z), false, vec![vec![(b, false), (a, false)]]);
    s.face(S::Plane(top, Z), true, vec![vec![(c, true), (d, true)]]);
    s
}

// a ball: both poles are sides drawn together to a point. One patch with a seam, or two halves
fn ball(whole: bool) -> Spec {
    let mut s = Spec::default();
    let (a, b) = (s.v([0.0, 0.0, -R]), s.v([0.0, 0.0, R]));
    let profile: Vec<([f64; 2], f64)> = arc(2, -PI / 2.0).iter().map(|(p, w)| ([R * p[0], R * p[1]], *w)).collect();
    let m = s.e(a, b, C::Circle(O, minus(Y), R));
    if whole {
        s.face(S::Patch(turned(&arc(4, 0.0), &profile, 2, quarters(2))), true, vec![vec![(m, true), (m, false)]]);
        return s;
    }
    let k = s.e(a, b, C::Circle(O, Y, R));
    s.face(S::Patch(turned(&arc(2, 0.0), &profile, 2, quarters(2))), true, vec![vec![(k, true), (m, false)]]);
    s.face(S::Patch(turned(&arc(2, PI), &profile, 2, quarters(2))), true, vec![vec![(m, true), (k, false)]]);
    s
}

// a cone: the tip is a side drawn together
fn cone() -> Spec {
    let mut s = Spec::default();
    let v = [[R, 0.0, 0.0], [-R, 0.0, 0.0], [0.0, 0.0, H]].map(|p| s.v(p));
    let (a, b) = (s.e(v[0], v[1], C::Circle(O, Z, R)), s.e(v[1], v[0], C::Circle(O, Z, R)));
    let (l, m) = (s.e(v[0], v[2], C::Line), s.e(v[1], v[2], C::Line));
    let side = [([R, 0.0], 1.0), ([0.0, H], 1.0)];
    s.face(S::Patch(turned(&arc(2, 0.0), &side, 1, line_knots())), true, vec![vec![(a, true), (m, true), (l, false)]]);
    s.face(S::Patch(turned(&arc(2, PI), &side, 1, line_knots())), true, vec![vec![(b, true), (l, true), (m, false)]]);
    s.face(S::Plane(O, Z), false, vec![vec![(b, false), (a, false)]]);
    s
}

const BIG: f64 = 6.0;
const TUBE: f64 = 2.0;

// a whole ring as one patch, closed both ways
fn ring() -> Spec {
    let mut s = Spec::default();
    let v = s.v([BIG + TUBE, 0.0, 0.0]);
    let (a, b) = (s.circle(v, O, Z, BIG + TUBE), s.circle(v, [BIG, 0.0, 0.0], minus(Y), TUBE));
    let profile: Vec<([f64; 2], f64)> = arc(4, 0.0).iter().map(|(p, w)| ([BIG + TUBE * p[0], TUBE * p[1]], *w)).collect();
    s.face(S::Patch(turned(&arc(4, 0.0), &profile, 2, quarters(4))), true, vec![vec![(a, true), (b, true), (a, false), (b, false)]]);
    s
}

const LONG: f64 = 8.0;
const WIDE: f64 = 5.0;

// a surface over the rectangle LONG x WIDE whose u and v are x and y: heights at its control points
fn hill(degree: [usize; 2], inner: [Vec<f64>; 2], height: &dyn Fn(usize, usize) -> f64) -> (SplineSurface, f64) {
    let size = [LONG, WIDE];
    let mut knots = [Vec::new(), Vec::new()];
    let mut mults = [Vec::new(), Vec::new()];
    let mut flat = [Vec::new(), Vec::new()];
    for k in 0..2 {
        knots[k] = [vec![0.0], inner[k].clone(), vec![size[k]]].concat();
        mults[k] = (0..knots[k].len()).map(|i| if i == 0 || i + 1 == knots[k].len() { degree[k] + 1 } else { 1 }).collect();
        flat[k] = knots[k].iter().zip(&mults[k]).flat_map(|(x, &m)| vec![*x; m]).collect();
    }
    let n = [0, 1].map(|k| flat[k].len() - degree[k] - 1);
    let place = |k: usize, i: usize| flat[k][i + 1..=i + degree[k]].iter().sum::<f64>() / degree[k] as f64;
    // the integral of a basis function: the length of its support over the degree + 1
    let share = |k: usize, i: usize| (flat[k][i + degree[k] + 1] - flat[k][i]) / (degree[k] + 1) as f64;
    let (mut points, mut volume) = (Vec::new(), 0.0);
    for i in 0..n[0] {
        for j in 0..n[1] {
            points.push([place(0, i), place(1, j), height(i, j)]);
            volume += height(i, j) * share(0, i) * share(1, j);
        }
    }
    (SplineSurface { degree, nv: n[1], points, weights: None, knots, mults, closed: [false; 2] }, volume)
}

// the block under a hill
fn block(top: &SplineSurface) -> Spec {
    let mut s = Spec::default();
    let nu = top.points.len() / top.nv;
    let base = [[0.0, 0.0], [LONG, 0.0], [LONG, WIDE], [0.0, WIDE]];
    let row = |v: Vec<usize>, k: usize| C::Spline(top.degree[k], v.into_iter().map(|i| top.points[i]).collect(), top.knots[k].clone(), top.mults[k].clone());
    let ends = [0, (nu - 1) * top.nv, nu * top.nv - 1, top.nv - 1];
    let low = base.map(|p| s.v([p[0], p[1], 0.0]));
    let high = ends.map(|i| s.v(top.points[i]));
    let foot: Vec<usize> = (0..4).map(|i| s.e(low[i], low[(i + 1) % 4], C::Line)).collect();
    let post: Vec<usize> = (0..4).map(|i| s.e(low[i], high[i], C::Line)).collect();
    // along the parameters: sides 0 and 1 forward, 2 and 3 against the walk round
    let rim = [
        s.e(high[0], high[1], row((0..nu).map(|i| i * top.nv).collect(), 0)),
        s.e(high[1], high[2], row((0..top.nv).map(|j| (nu - 1) * top.nv + j).collect(), 1)),
        s.e(high[3], high[2], row((0..nu).map(|i| i * top.nv + top.nv - 1).collect(), 0)),
        s.e(high[0], high[3], row((0..top.nv).collect(), 1)),
    ];
    let along = [true, true, false, false];
    s.face(S::Patch(top.clone()), true, vec![(0..4).map(|i| (rim[i], along[i])).collect()]);
    s.face(S::Plane(O, Z), false, vec![(0..4).rev().map(|i| (foot[i], false)).collect()]);
    let out = [minus(Y), X, Y, minus(X)];
    for i in 0..4 {
        s.face(S::Plane(s.v[low[i]], out[i]), true, vec![vec![(foot[i], true), (post[(i + 1) % 4], true), (rim[i], !along[i]), (post[i], false)]]);
    }
    s
}

fn wavy() -> (SplineSurface, f64) {
    hill([3, 2], [vec![2.0, 3.0, 6.0], vec![1.5]], &|i, j| 4.0 + (1.1 * i as f64).sin() + 0.4 * (j as f64 * 1.9).cos())
}

// the block with an upright round hole: the hill is trimmed by a closed curve
fn drilled() -> (Spec, f64) {
    let (top, v) = wavy();
    let mut s = block(&top);
    let (c, a) = ([4.5, 2.4], 1.3);
    let at = |t: f64| -> P { let (x, y) = (c[0] + a * t.cos(), c[1] + a * t.sin()); top.point(x, y) };
    let (lo, hi) = (s.v([c[0] + a, c[1], 0.0]), s.v(at(0.0)));
    let low = s.circle(lo, [c[0], c[1], 0.0], Z, a);
    let high = s.e(hi, hi, closed_curve(&at, 500));
    let l = s.e(lo, hi, C::Line);
    s.f[0].2.push(vec![(high, false)]);
    s.f[1].2.push(vec![(low, true)]);
    s.face(S::Cyl([c[0], c[1], 0.0], Z, a), false, vec![vec![(low, false), (l, true), (high, true), (l, false)]]);
    // the hill over the disc: midpoints in the radius squared, equal steps in the angle, extrapolated
    let sum = |n: usize| -> f64 {
        let mut z = 0.0;
        for i in 0..n {
            let r = ((i as f64 + 0.5) / n as f64).sqrt();
            for k in 0..240 {
                let t = 2.0 * PI * k as f64 / 240.0;
                z += top.point(c[0] + a * r * t.cos(), c[1] + a * r * t.sin())[2];
            }
        }
        z * PI * a * a / (n * 240) as f64
    };
    (s, v - (4.0 * sum(400) - sum(200)) / 3.0)
}

// name, body, volume, how well that volume is known
fn all() -> Vec<(&'static str, Spec, f64, f64)> {
    let (twist, vt) = hill([1, 1], [vec![], vec![]], &|i, j| [[2.0, 5.0], [4.0, 1.5]][i][j]);
    let (steep, vs) = hill([3, 3], [vec![], vec![]], &|i, j| 3.0 + if i == 1 && j == 2 { 9.0 } else { 0.0 });
    let (high, vh) = hill([6, 6], [vec![], vec![4.0]], &|i, j| 4.0 + (i as f64 * 0.9 + j as f64).sin());
    let (w, vw) = wavy();
    let (d, vd) = drilled();
    vec![
        ("bar_halves", bar(false), PI * R * R * H, 1e-11),
        ("bar_seam", bar(true), PI * R * R * H, 1e-11),
        ("ball_halves", ball(false), 4.0 / 3.0 * PI * R * R * R, 1e-11),
        ("ball_seam", ball(true), 4.0 / 3.0 * PI * R * R * R, 1e-11),
        ("cone", cone(), PI * R * R * H / 3.0, 1e-11),
        ("ring", ring(), 2.0 * PI * PI * BIG * TUBE * TUBE, 1e-11),
        ("twisted_top", block(&twist), vt, 1e-12),
        ("one_patch", block(&steep), vs, 1e-12),
        ("degree_six", block(&high), vh, 1e-12),
        ("wavy", block(&w), vw, 1e-12),
        ("drilled", d, vd, 1e-7),
    ]
}

#[test]
fn volumes_are_the_known_ones_and_survive_writing_moving_and_mirroring() {
    for (name, s, want, known) in all() {
        let b = body(&s, name);
        let m = b.volume_measured().unwrap();
        assert!((m.value - want).abs() <= known * want, "{}: {:?} known {} off {:e}", name, m, want, m.value / want - 1.0);
        assert!(m.error < 1e-10 * want && b.volume_checked().is_ok(), "{}: {:?}", name, m);
        assert!((b.volume() - want).abs() <= known * want, "{}", name);
        let shut = b.volume_closed().unwrap();
        assert!((shut.value - want).abs() <= known * want + 1e-6 && shut.strip_width < 1e-6, "{}: {:?}", name, shut);
        let a = b.area_measured().unwrap();
        let again = &read_step(write_step(&[b.clone()], name, 1e-6).as_bytes()).unwrap_or_else(|e| panic!("{} again: {}", name, e)).solids[0].body;
        assert_eq!(again.faces.iter().map(|f| f.surface.clone()).collect::<Vec<_>>(), b.faces.iter().map(|f| f.surface.clone()).collect::<Vec<_>>());
        let moved = b.placed([50.0, -30.0, 20.0], [0.0, 0.6, 0.8], X, [0.0, 0.8, -0.6]).unwrap();
        let turned = b.mirrored([1.0, 2.0, 3.0], [0.6, 0.0, 0.8]).unwrap_or_else(|e| panic!("{} mirrored: {}", name, e));
        for (what, c) in [("again", again), ("moved", &moved), ("turned", &turned)] {
            let v = c.volume_measured().unwrap();
            assert!((v.value - m.value).abs() < 1e-10 * want, "{} {}: {:?} {:?}", name, what, v, m);
            assert!((c.area_measured().unwrap().value - a.value).abs() < 1e-9 * a.value + a.error, "{} {}", name, what);
        }
    }
}

#[test]
fn areas_of_the_round_ones_are_the_closed_forms() {
    for (s, want) in [
        (bar(true), 2.0 * PI * R * (H + R)),
        (ball(false), 4.0 * PI * R * R),
        (ball(true), 4.0 * PI * R * R),
        (cone(), PI * R * (R + R.hypot(H))),
        (ring(), 4.0 * PI * PI * BIG * TUBE),
    ] {
        let m = body(&s, "").area_measured().unwrap();
        assert!((m.value - want).abs() < 1e-10 * want && m.error < 1e-9 * want, "{:?} {}", m, want);
    }
}

#[test]
fn meshes_are_closed_and_converge() {
    for (name, s, want, _) in all() {
        let b = body(&s, name);
        let mut errs = Vec::new();
        for k in 0..3 {
            let d = 0.25f64.powi(k);
            let m = b.mesh_checked_rel(0.02 * d, MESH_REL * d).unwrap_or_else(|e| panic!("{}: {}", name, e));
            let (closed, vol) = mesh_facts(&m);
            assert!(closed, "{} open at {}", name, d);
            errs.push((vol - want).abs() / want);
        }
        assert!(errs[0] < 2e-3 && (errs[2] < 1e-6 || errs[1] < errs[0] && errs[2] < errs[1] / 2.0), "{}: {:?}", name, errs);
        let m = b.mesh_checked_coarse(0.02, MESH_REL, MESH_BULGE_COARSE).unwrap();
        assert!(mesh_facts(&m).0, "{} coarse", name);
        assert_eq!(b.seam_edges().len(), match name { "bar_seam" | "ball_seam" => 1, "ring" => 2, _ => 0 }, "{}", name);
    }
}

#[test]
fn a_spline_where_a_hill_is_drilled_has_its_exact_rule() {
    let b = body(&drilled().0, "");
    let rules: Vec<_> = b.edges.iter().filter_map(|e| if let Edge::Spline { curve, meet: Some(m), .. } = e { Some((curve, m)) } else { None }).collect();
    assert_eq!(rules.len(), 5);
    let (c, m) = rules[4];
    let top = wavy().0;
    for k in 0..30 {
        let p = c.point(500.0 * k as f64 / 30.0);
        let q = m.point_near(p).unwrap();
        assert!(((q[0] - 4.5).hypot(q[1] - 2.4) - 1.3).abs() < 1e-12 && (top.point(q[0], q[1])[2] - q[2]).abs() < 1e-11);
        assert!((0..3).all(|i| (p[i] - q[i]).abs() < 1e-6));
    }
}

// SURFACE_CURVE, SEAM_CURVE and INTERSECTION_CURVE: the curve in space with its pictures on the faces
#[test]
fn curves_wrapped_with_their_pictures_are_read_by_the_curve_in_space() {
    for (name, s, want, known) in all() {
        let text = s.text();
        let mut out = String::new();
        let mut extra = String::new();
        let mut n = 900_000;
        for line in text.lines() {
            if let Some(at) = line.find("=EDGE_CURVE(") {
                let args: Vec<&str> = line[at + 12..].split(',').collect();
                let kind = ["SURFACE_CURVE", "SEAM_CURVE", "INTERSECTION_CURVE"][(n / 10 + name.len()) % 3];
                extra += &format!(
                    "#{}={}('',{},(#{},#{}),.PCURVE_S1.);\n#{}=PCURVE('',#1,#{});\n#{}=PCURVE('',#1,#{});\n#{}=DEFINITIONAL_REPRESENTATION('',(#{}),#{});\n#{}=LINE('',#1,#1);\n#{}=PARAMETRIC_REPRESENTATION_CONTEXT();\n",
                    n, kind, args[3], n + 1, n + 2, n + 1, n + 3, n + 2, n + 3, n + 3, n + 4, n + 5, n + 4, n + 5
                );
                out += &line.replace(args[3], &format!("#{}", n));
                n += 10;
            } else {
                out += line;
            }
            out += "\n";
        }
        let out = out.replacen("ENDSEC;\nEND-ISO", &format!("{}ENDSEC;\nEND-ISO", extra), 1);
        assert!(out.contains("PCURVE_S1"));
        let b = &read_step(out.as_bytes()).unwrap_or_else(|e| panic!("{}: {}", name, e)).solids[0].body;
        assert!((b.volume() - want).abs() <= known * want, "{}", name);
    }
}

#[test]
fn what_is_not_a_face_of_its_patch_is_refused_by_name() {
    let refusal = |s: &Spec| read_step(s.text().as_bytes()).unwrap_err();
    // the wrong side
    let mut s = block(&wavy().0);
    s.f[0].1 = false;
    let r = refusal(&s);
    assert!(r.kind == "ADVANCED_FACE" && r.text.contains("same_sense"), "{}", r);
    // a hill that is not under its rim
    let mut s = block(&wavy().0);
    if let S::Patch(p) = &mut s.f[0].0 {
        p.points[0][2] += 0.01;
    }
    let r = refusal(&s);
    assert!(r.kind == "EDGE_CURVE" && r.text.contains("leaves the spline surface"), "{}", r);
    // control points that run back: the surface folds, its rim still fits
    let (top, _) = hill([3, 3], [vec![], vec![]], &|_, _| 3.0);
    let mut s = block(&top);
    if let S::Patch(p) = &mut s.f[0].0 {
        for j in 1..3 {
            (p.points[4 + j][0], p.points[8 + j][0]) = (30.0, -30.0);
        }
    }
    let r = refusal(&s);
    assert!(r.kind == "ADVANCED_FACE" && (r.text.contains("folds") || r.text.contains("vanishes")), "{}", r);
    // broken numbers
    let t = block(&wavy().0).text();
    let i = t.find("B_SPLINE_SURFACE_WITH_KNOTS('',3,2").unwrap();
    let r = read_step(format!("{}{}", &t[..i], t[i..].replacen("'',3,2", "'',2,2", 1)).as_bytes()).unwrap_err();
    assert_eq!(r.kind, "B_SPLINE_SURFACE_WITH_KNOTS", "{}", r);
}

#[test]
fn one_thing_changed_is_refused_or_still_sound() {
    let mut seed = 77u64;
    let mut next = move |n: usize| -> usize {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 20) as usize % n
    };
    let rounds: usize = std::env::var("CADASTER_ROUNDS").ok().and_then(|x| x.parse().ok()).unwrap_or(8);
    let (mut read, mut refused, mut unmeshed) = (0, 0, 0);
    for (name, s, _, _) in all() {
        let text = s.text();
        let (from, to) = (text.find("DATA;").unwrap() + 6, text.find("MANIFOLD").unwrap());
        for _ in 0..rounds {
            let mut t = text.clone().into_bytes();
            let k = from + next(to - from);
            let Some(k) = (k..to).find(|&i| t[i].is_ascii_digit()) else { continue };
            t[k] = b'0' + next(10) as u8;
            let Ok(m) = read_step(&t) else {
                refused += 1;
                continue;
            };
            read += 1;
            let b = &m.solids[0].body;
            let what = || format!("{} byte {}: {}", name, k, String::from_utf8_lossy(&t[k.saturating_sub(60)..k + 20]));
            let v = b.volume_measured().unwrap_or_else(|e| panic!("{} {}", e, what())).value;
            let Ok(m) = b.mesh_checked(0.03) else {
                unmeshed += 1;
                println!("no mesh: {}", what());
                continue;
            };
            let (closed, vol) = mesh_facts(&m);
            if let Some(dir) = std::env::var_os("CADASTER_STEP_DUMP") {
                if !(closed && (vol - v).abs() < 0.05 * v + 0.1) {
                    std::fs::write(std::path::Path::new(&dir).join("changed.step"), &t).unwrap();
                }
            }
            assert!(closed && (vol - v).abs() < 0.05 * v + 0.1, "closed {} mesh {} measured {} {}", closed, vol, v, what());
        }
    }
    println!("read {}, refused {}, read but not meshed {}", read, refused, unmeshed);
    assert!(read > 0 && refused > 0 && unmeshed * 10 <= read);
}

// with CADASTER_STEP_DUMP=<folder> the texts and what the kernel writes of them go there
#[test]
fn dump_the_texts_for_a_judge() {
    let Some(dir) = std::env::var_os("CADASTER_STEP_DUMP") else { return };
    let dir = std::path::PathBuf::from(dir);
    for (name, s, v, _) in all() {
        std::fs::write(dir.join(format!("{}.step", name)), s.text()).unwrap();
        std::fs::write(dir.join(format!("{}.out.step", name)), write_step(&[body(&s, name)], name, 1e-6)).unwrap();
        std::fs::write(dir.join(format!("{}.vol", name)), format!("{:?}", v)).unwrap();
    }
    let _ = (read_step_tree, |s: Surface| s);
}

// changes of bodies with spline faces: such a face passes as it is where the tool stays clear of it (also
// turned inside out, as the wall of a hollow); a tool that meets it is refused by name, the body untouched
#[test]
fn a_change_beside_a_spline_face_is_right_and_one_through_it_is_refused() {
    let (top, v) = hill([3, 3], [vec![], vec![]], &|i, j| 3.0 + if i == 1 && j == 2 { 40.0 } else { 0.0 });
    let b = body(&block(&top), "");
    let slab = |x: [f64; 2], y: [f64; 2], z: [f64; 2]| {
        let o = Outline::Path(vec![[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]]);
        prism(&o, &[], z[1] - z[0]).unwrap().placed([0.0, 0.0, z[0]], X, Y, Z).unwrap()
    };
    let splines = |b: &Body| b.faces.iter().filter(|f| matches!(f.surface, Surface::Spline(_))).cloned().collect::<Vec<_>>();
    let sound = |c: &Body, want: f64| {
        let m = c.volume_measured().unwrap();
        assert!((m.value - want).abs() < 1e-9 * want, "{:?} {}", m, want);
        let (closed, vol) = mesh_facts(&c.mesh_checked_rel(0.01, MESH_REL).unwrap());
        assert!(closed && (vol / want - 1.0).abs() < 2e-3);
        let again = read_step(write_step(&[c.clone()], "", 1e-6).as_bytes()).unwrap().solids.remove(0).body;
        assert!((again.volume_measured().unwrap().value - want).abs() < 1e-9 * want);
        assert_eq!(splines(c)[0].surface, splines(&b)[0].surface);
    };
    // from below, clear of the hill
    let c = change(&b, &slab([1.0, 3.0], [1.0, 2.0], [-1.0, 1.0]), Combine::Cut).unwrap();
    sound(&c.body, v - 2.0);
    assert_eq!(became(&c.faces, b.faces.len()), (0..b.faces.len() as u32).map(Became::One).collect::<Vec<_>>());
    let c = change(&b, &slab([1.0, 3.0], [1.0, 2.0], [-1.0, 1.0]), Combine::Fuse).unwrap();
    sound(&c.body, v + 2.0);
    let mut c = b.clone();
    c.drill([4.0, -1.0, 1.0], Y, 0.5, 0.0, 10.0).unwrap();
    sound(&c, v - PI * 0.25 * WIDE);
    // the hill as the end of a hollow
    let c = change(&slab([-2.0, 11.0], [-2.0, 7.0], [1.0, 20.0]), &b, Combine::Cut).unwrap();
    sound(&c.body, 13.0 * 9.0 * 19.0 - (v - LONG * WIDE));
    // through the hill, and into its summit alone: that lies far above all edges of the body
    assert!(top.point(8.0 / 3.0, 10.0 / 3.0)[2] > 10.0);
    for t in [slab([1.0, 3.0], [1.0, 2.0], [-1.0, 8.0]), slab([2.5, 2.8], [3.2, 3.4], [8.5, 20.0]), slab([-1.0, 4.0], [-1.0, 2.0], [-1.0, 8.0])] {
        for how in [Combine::Cut, Combine::Fuse, Combine::Common] {
            let s = change(&b, &t, how).unwrap_err();
            assert!(s.refusal == Refusal::Unsupported && s.text.contains("free-form"), "{:?}", s);
            assert!(combine(&b, &t, how).is_err());
        }
    }
    let mut c = b.clone();
    assert!(c.drill([4.0, 2.5, -1.0], Z, 0.5, 0.0, 20.0).is_err() && c == b);
}
