// gear teeth against numbers that do not come from teeth.rs: the tool pressed into the blank in small steps, the closed formula of the
// involute, an area by summing strips, and two outlines laid over each other
use cadaster_kernel::*;
use std::f64::consts::PI;

fn wheel(count: usize, module: f64, shift: f64) -> Teeth {
    Teeth { count, module, flank: Flank::Involute { angle: 20.0 }, shift: shift * module, addendum: module, dedendum: 1.25 * module, round: 0.38 * module, thin: 0.0, inner: false, tolerance: 1e-3 }
}

fn cycloid(count: usize, module: f64, roll: f64) -> Teeth {
    Teeth { flank: Flank::Cycloid { roll: roll * module }, ..wheel(count, module, 0.0) }
}

/// the outline as points
fn polygon(o: &Outline, n: usize) -> Vec<[f64; 2]> {
    let Outline::Bent { start, sides } = o else { panic!() };
    let mut at = *start;
    let mut out = vec![];
    for s in sides {
        match s {
            Side::Line(to) => {
                out.push(at);
                at = *to;
            }
            Side::Curve(_) => unreachable!("no curves here"),
            Side::Arc { to, center: c, ccw } => {
                let (a, b) = ((at[1] - c[1]).atan2(at[0] - c[0]), (to[1] - c[1]).atan2(to[0] - c[0]));
                let r = (at[0] - c[0]).hypot(at[1] - c[1]);
                let sweep = if *ccw { (b - a).rem_euclid(2.0 * PI) } else { -(a - b).rem_euclid(2.0 * PI) };
                out.extend((0..n).map(|i| a + sweep * i as f64 / n as f64).map(|x| [c[0] + r * x.cos(), c[1] + r * x.sin()]));
                at = *to;
            }
        }
    }
    out
}

/// half the width of the tooth of the rack at the height y over the pitch line (the tool that cuts a wheel), drawn from its description: flat
/// tip, round corner, flank; the corner circle is found by trying, not by the formula of teeth.rs
fn rack_width(t: &Teeth, round: f64) -> impl Fn(f64) -> f64 + '_ {
    let flank = move |y: f64| {
        let w = PI * t.module / 4.0 + t.thin / 2.0;
        match t.flank {
            Flank::Involute { angle } => w + (y - t.shift) * angle.to_radians().tan(),
            Flank::Cycloid { roll } => {
                let f = (1.0 - y.abs() / roll).acos();
                w + y.signum() * roll * (f - f.sin())
            }
        }
    };
    let bottom = t.shift - t.dedendum;
    // the centre as far to the right as the flank lets it: smallest over heights of flank(y) - reach of the circle there
    let c = (0..=20000).map(|i| i as f64 / 10000.0 - 1.0).map(|k| flank(bottom + round + k * round) - round * (1.0 - k * k).sqrt()).fold(f64::MAX, f64::min);
    move |y: f64| {
        if y < bottom {
            return -1.0;
        }
        let d = bottom + round - y;
        let ball = if d > 0.0 { c + (round * round - d * d).max(0.0).sqrt() } else { f64::MAX };
        ball.min(flank(y))
    }
}

#[test]
fn the_outline_is_what_the_pressed_tool_leaves() {
    for (t, name) in [
        (wheel(20, 2.0, 0.0), "20"),
        (wheel(8, 2.0, 0.0), "8, undercut"),
        (wheel(12, 1.5, 0.0), "12, undercut"),
        (wheel(17, 2.0, 0.0), "17, undercut by a hair"),
        (wheel(8, 2.0, 0.5), "8, shifted"),
        (wheel(60, 4.0, -0.2), "60, shifted inwards"),
        (Teeth { flank: Flank::Involute { angle: 25.0 }, thin: 0.1, ..wheel(24, 2.0, 0.0) }, "25 degrees, thinner"),
        (cycloid(12, 2.0, 3.0), "cycloid with radial feet"),
        (cycloid(30, 2.0, 3.0), "cycloid"),
    ] {
        let g = toothed(&t).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let width = rack_width(&t, g.round);
        let r = g.pitch;
        // does the tool, rolled through, ever hold this point (at the angle a from the middle of a gap)
        let cut = |rho: f64, a: f64| {
            let n = 8000;
            (0..=n).any(|i| {
                let s = r * 1.2 * (2.0 * i as f64 / n as f64 - 1.0) * (12.0 / t.count as f64).min(1.0);
                let b = a + s / r;
                let (x, y) = (rho * b.sin() - s, rho * b.cos() - r);
                y < 1.3 * t.module + t.shift && x.abs() < width(y)
            })
        };
        // points a little beside the outline
        let p = polygon(&g.outline, 3);
        let per = p.len() / t.count;
        let half = PI / t.count as f64;
        let off = 0.005;
        let mut seen = 0;
        for i in 1..per - 1 {
            let (a, b) = (p[i - 1], p[i + 1]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = d[0].hypot(d[1]);
            for (k, inside) in [(off, false), (-off, true)] {
                // the outline runs counter-clockwise: its right side is the free one
                let q = [p[i][0] + k * d[1] / l, p[i][1] - k * d[0] / l];
                let rho = q[0].hypot(q[1]);
                if rho > g.tip - 0.05 * t.module {
                    continue;
                }
                let angle = (q[1].atan2(q[0])).rem_euclid(2.0 * half) - half;
                assert_eq!(cut(rho, angle), !inside, "{name}: radius {rho}, angle {angle}, {inside}");
                seen += 1;
            }
        }
        assert!(seen > 20, "{name}: {seen}");
        println!("{name}: {} sides a tooth, undercut {:?}, tip {:.3}, error {:.1e}, round {:.3}", per / 3, g.undercut, g.tip_width, g.error, g.round);
    }
}

#[test]
fn few_teeth_have_thin_necks() {
    for z in [4, 5, 6, 7, 8, 9, 10, 12, 14, 17, 20] {
        let g = toothed(&wheel(z, 1.0, 0.0));
        if let Ok(g) = g {
            println!("{z} teeth: neck {:.3} of the module, {:.3} of the pitch width, tip {:.3}", g.neck, g.neck / (PI / 2.0), g.tip_width);
            assert_eq!(g.neck < 0.99 * PI / 2.0, z < 14, "{z}");
        }
    }
}

#[test]
fn flanks_are_involutes_by_the_closed_formula() {
    let inv = |a: f64| a.tan() - a;
    for (n, m, x) in [(20, 2.0, 0.0), (9, 3.0, 0.3), (200, 1.0, 0.0)] {
        let g = toothed(&Teeth { tolerance: 1e-4, ..wheel(n, m, x) }).unwrap();
        let (r, a0) = (m * n as f64 / 2.0, 20f64.to_radians());
        let thick = PI / (2.0 * n as f64) + 2.0 * x * a0.tan() / n as f64;
        let mut seen = 0;
        for p in polygon(&g.outline, 4) {
            let rho = p[0].hypot(p[1]);
            if rho < g.flank_from + 1e-6 || rho > g.tip - 1e-6 {
                continue;
            }
            // the angle of the flank from the middle of the tooth on +X
            let want = thick + inv(a0) - inv((g.base / rho).acos());
            let half = PI / n as f64;
            let a = ((p[1].atan2(p[0]) + half).rem_euclid(2.0 * half) - half).abs();
            assert!((a - want).abs() * g.base < 1.2e-4, "{n}: {}", (a - want) * r);
            seen += 1;
        }
        assert!(seen > 50);
    }
}

/// the length two outlines share, summed over level lines: an area that knows nothing of arcs or involutes
fn shared(a: &[[f64; 2]], b: &[[f64; 2]], y: [f64; 2], lines: usize) -> f64 {
    let runs = |p: &[[f64; 2]], y: f64| {
        let mut x: Vec<f64> = (0..p.len()).filter_map(|i| {
            let (q, r) = (p[i], p[(i + 1) % p.len()]);
            ((q[1] > y) != (r[1] > y)).then(|| q[0] + (y - q[1]) / (r[1] - q[1]) * (r[0] - q[0]))
        }).collect();
        x.sort_by(f64::total_cmp);
        x.chunks(2).map(|c| [c[0], c[1]]).collect::<Vec<_>>()
    };
    let h = (y[1] - y[0]) / lines as f64;
    (0..lines).map(|i| y[0] + (i as f64 + 0.5) * h).map(|y| {
        let (p, q) = (runs(a, y), runs(b, y));
        p.iter().flat_map(|s| q.iter().map(move |t| (s[1].min(t[1]) - s[0].max(t[0])).max(0.0))).sum::<f64>() * h
    }).sum()
}

fn placed(p: &[[f64; 2]], turn: f64, x: f64) -> Vec<[f64; 2]> {
    let (s, c) = turn.sin_cos();
    p.iter().map(|q| [c * q[0] - s * q[1] + x, s * q[0] + c * q[1]]).collect()
}

#[test]
fn pairs_run_without_touching_and_with_their_play() {
    let play = 0.1;
    let thin = |t: Teeth| Teeth { thin: play / 2.0, ..t };
    for (a, b, name) in [
        (thin(wheel(20, 2.0, 0.0)), thin(wheel(35, 2.0, 0.0)), "20 with 35"),
        (thin(wheel(12, 2.0, 0.3)), thin(wheel(30, 2.0, 0.1)), "12 with 30, shifted"),
        (thin(cycloid(12, 2.0, 3.0)), thin(cycloid(30, 2.0, 3.0)), "cycloids 12 with 30"),
        (thin(wheel(18, 2.0, 0.0)), Teeth { inner: true, addendum: 1.6, ..thin(wheel(60, 2.0, 0.0)) }, "18 in a ring of 60"),
    ] {
        let (g, h) = (toothed(&a).unwrap(), toothed(&b).unwrap());
        let x = axes_apart(&a, &b).unwrap() * if b.inner { -1.0 } else { 1.0 };
        // a gap of the second one stands at the pitch point
        let gap = PI / b.count as f64;
        let start = if b.inner { gap } else { PI + gap };
        let hand = if b.inner { 1.0 } else { -1.0 };
        let (p, q) = (polygon(&g.outline, 8), polygon(&h.outline, 8));
        // the ring: its material is outside the outline
        let over = |ta: f64, tb: f64| {
            let (u, v) = (placed(&p, ta, 0.0), placed(&q, tb, x));
            let all = shared(&u, &v, [-g.tip, g.tip], 1500);
            if b.inner { shared(&u, &u, [-g.tip, g.tip], 1500) - all } else { all }
        };
        let n = 24;
        for i in 0..n {
            let k = i as f64 / n as f64 * 2.0 * PI;
            let (ta, tb) = (k / a.count as f64, start + hand * k / b.count as f64);
            assert!(over(ta, tb) < 1e-9, "{name} at {i}: {}", over(ta, tb));
        }
        // turned until they touch, to both sides: together that is the play
        let free = |s: f64| {
            let (mut lo, mut hi) = (0.0, 0.2);
            for _ in 0..14 {
                let m = 0.5 * (lo + hi);
                if over(0.0, start + s * m / h.pitch) > 1e-7 { hi = m } else { lo = m }
            }
            lo
        };
        let way = free(1.0) + free(-1.0);
        assert!((way - play).abs() < 5e-3, "{name}: play {way}");
        // and the measure of the kernel says the same
        let m = running(&g, &h, x, [0.0, start], 24);
        let want = play / 2.0 * 20f64.to_radians().cos();
        println!("{name}: play {way:.4}, smallest gap {:.4} .. {:.4} (half the play, square to the flanks: {want:.4})", m.gap, m.widest);
        assert!(m.gap > 0.0 && m.gap < play / 2.0 + 2e-3, "{m:?}");
        // moved together until they foul: both find it
        let near = x - x.signum() * 0.5 * hand.min(0.0).abs() + if b.inner { -0.5 } else { 0.0 };
        assert!(running(&g, &h, near, [0.0, start], 24).gap < 0.0, "{name}");
    }
}

#[test]
fn bodies_have_the_volume_of_their_outline() {
    for (t, layers) in [
        (wheel(20, 2.0, 0.0), vec![[0.0, 0.0], [10.0, 0.0]]),
        (wheel(20, 2.0, 0.0), vec![[0.0, 0.0], [10.0, 16.54]]),
        (wheel(9, 2.0, 0.3), vec![[0.0, 0.0], [6.0, 14.0], [12.0, 0.0]]),
        (Teeth { inner: true, ..wheel(40, 2.0, 0.0) }, vec![[0.0, 0.0], [6.0, 5.0], [12.0, 0.0]]),
        (cycloid(30, 2.0, 3.0), vec![[0.0, 0.0], [10.0, -9.0]]),
    ] {
        let g = toothed(&t).unwrap();
        let h = layers[layers.len() - 1][0];
        let hole = Outline::Circle { center: [0.0; 2], radius: if t.inner { g.root + 0.01 } else { 3.0 } };
        let (wall, out) = if t.inner { (g.root + 0.01, g.root + 5.0) } else { (g.root - 0.01, g.root - 0.01) };
        let blank = prism(&Outline::Circle { center: [0.0; 2], radius: out }, &[hole], h).unwrap();
        let b = with_teeth(&blank, wall, &g, &layers, None).unwrap();
        let p = polygon(&g.outline, 24);
        let area = shared(&p, &p, [-g.root.max(g.tip) - 0.01, g.root.max(g.tip) + 0.013], 6000);
        let want = h * if t.inner { PI * out * out - area } else { area - PI * 9.0 };
        let v = b.volume_measured().unwrap();
        assert!((v.value / want - 1.0).abs() < 1e-5, "{t:?}: {} {want}", v.value);
        assert!((g.area / area - 1.0).abs() < 1e-5);
        let m = mesh_with_screws(&b, 0.01, 0.01).unwrap();
        let c = m.points[0];
        let six: f64 = m.triangles.iter().map(|t| {
            let [p, q, r] = t.map(|i| [0, 1, 2].map(|k| m.points[i as usize][k] - c[k]));
            p[0] * (q[1] * r[2] - q[2] * r[1]) + p[1] * (q[2] * r[0] - q[0] * r[2]) + p[2] * (q[0] * r[1] - q[1] * r[0])
        }).sum();
        assert!(m.is_closed() && (six / 6.0 / want - 1.0).abs() < 3e-3, "{} {want}", six / 6.0);
        // the ends cut off by a cone: what goes is the integral of the depth of the cone over the outline
        for angle in [30.0, 45.0] {
            let e = EndCut { depth: 0.8, angle };
            let c = with_teeth(&blank, wall, &g, &layers, Some(e)).unwrap();
            let v = c.volume_measured().unwrap_or_else(|x| panic!("{t:?} {x:?}"));
            assert!(v.closing < 1e-4, "slits: {v:?}");
            let from = e.from(&g);
            // (the depth summed up as a stack of outlines cut by circles: what of the outline lies beyond the circle rho)
            let far = g.tip.max(from) + 0.013;
            let circle = |rho: f64| (0..720).map(|i| i as f64 / 720.0 * 2.0 * PI).map(|a| [rho * a.cos(), rho * a.sin()]).collect::<Vec<_>>();
            let beyond = |rho: f64| {
                let k = (2.0 * PI / 720.0f64).sin() * 720.0 / 2.0 / PI;
                let ring = shared(&circle(rho / k.sqrt()), &p, [-far, far], 1500);
                if t.inner { PI * rho * rho - ring } else { g.area - ring }
            };
            let n = 40;
            let lost: f64 = (0..n).map(|i| from + (g.tip - from) * (i as f64 + 0.5) / n as f64).map(beyond).sum::<f64>() * e.depth / n as f64 * angle.to_radians().tan();
            let said = b.volume_measured().unwrap().value - v.value;
            println!("{} teeth, {angle} degrees: {said:.4} taken off, by strips {:.4}, by the table {:.4}", t.count, 2.0 * lost, 2.0 * e.volume(&g));
            assert!((said / (2.0 * lost) - 1.0).abs() < 4e-3 && (said / (2.0 * e.volume(&g)) - 1.0).abs() < 3e-3);
            let m = mesh_with_screws(&c, 0.01, 0.01).unwrap_or_else(|x| panic!("{t:?} {x:?}"));
            let o = m.points[0];
            let six: f64 = m.triangles.iter().map(|t| {
                let [p, q, r] = t.map(|i| [0, 1, 2].map(|k| m.points[i as usize][k] - o[k]));
                p[0] * (q[1] * r[2] - q[2] * r[1]) + p[1] * (q[2] * r[0] - q[0] * r[2]) + p[2] * (q[0] * r[1] - q[1] * r[0])
            }).sum();
            assert!(m.is_closed() && (six / 6.0 / v.value - 1.0).abs() < 3e-3, "{} {}", six / 6.0, v.value);
            // mirrored, along the axis and across it: the same volume, a closed skin
            for n in [[1.0, 0.0, 0.0], [0.6, 0.8, 0.0], [0.0, 0.0, 1.0]] {
                for (body, want) in [(&b, b.volume_measured().unwrap().value), (&c, v.value)] {
                    let w = body.mirrored([0.0; 3], n).unwrap_or_else(|x| panic!("{t:?} {n:?} {x:?}"));
                    assert!((w.volume_measured().unwrap().value / want - 1.0).abs() < 1e-9);
                    let k = mesh_with_screws(&w, 0.01, 0.01).unwrap();
                    let o = k.points[0];
                    let six: f64 = k.triangles.iter().map(|t| {
                        let [p, q, r] = t.map(|i| [0, 1, 2].map(|j| k.points[i as usize][j] - o[j]));
                        p[0] * (q[1] * r[2] - q[2] * r[1]) + p[1] * (q[2] * r[0] - q[0] * r[2]) + p[2] * (q[0] * r[1] - q[1] * r[0])
                    }).sum();
                    assert!((six / 6.0 / want - 1.0).abs() < 3e-3, "{} {want}", six / 6.0);
                }
            }
            if let Ok(dir) = std::env::var("TEETH_STEP") {
                std::fs::write(format!("{dir}/{}-{}-{angle}.step", t.count, layers.len()), c.step("gear")).unwrap();
                println!("  volume {:.6}", v.value);
            }
        }
        for e in [EndCut { depth: 9.0, angle: 45.0 }, EndCut { depth: 1.0, angle: 89.0 }] {
            assert!(with_teeth(&blank, wall, &g, &layers, Some(e)).is_err());
        }
        // a blank that reaches into the teeth is not taken, nor one without the wall
        assert!(with_teeth(&blank, wall - 1.0, &g, &layers, None).is_err());
    }
}

#[test]
fn what_cannot_be_is_said() {
    let says = |t: Teeth| toothed(&t).unwrap_err();
    assert!(matches!(says(wheel(8, 2.0, 0.8)), TeethFault::Pointed { .. }));
    assert!(matches!(says(Teeth { inner: true, ..wheel(20, 2.0, 0.0) }), TeethFault::TipInsideBase { most } if (most - 20.0 * (1.0 - 20f64.to_radians().cos())).abs() < 1e-9));
    assert!(matches!(says(cycloid(8, 2.0, 3.0)), TeethFault::Roll { .. }));
    assert_eq!(says(Teeth { shift: 0.2, ..cycloid(20, 2.0, 3.0) }), TeethFault::ShiftCycloid);
    assert_eq!(says(wheel(20, 0.0, 0.0)), TeethFault::Number("module"));
    assert_eq!(says(wheel(2, 2.0, 0.0)), TeethFault::TooFew);
    assert_eq!(says(wheel(20, f64::NAN, 0.0)), TeethFault::NotFinite);
    assert!(matches!(says(Teeth { dedendum: 5.0, ..wheel(40, 2.0, 0.0) }), TeethFault::GapPointed));
    // no numbers make it panic or give a line that is no outline
    let mut x = 1u64;
    let mut next = |lo: f64, hi: f64| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        lo + (hi - lo) * (x >> 33) as f64 / (1u64 << 31) as f64
    };
    let (mut made, mut unproven) = (0, vec![]);
    for _ in 0..3000 {
        let m = next(0.2, 5.0);
        let flank = if next(0.0, 1.0) < 0.7 { Flank::Involute { angle: next(8.0, 40.0) } } else { Flank::Cycloid { roll: next(0.5, 5.0) * m } };
        let shift = if matches!(flank, Flank::Cycloid { .. }) { 0.0 } else { next(-0.8, 1.2) * m };
        let t = Teeth { count: next(3.0, 90.0) as usize, module: m, flank, shift, addendum: next(0.3, 1.4) * m, dedendum: next(0.4, 1.6) * m, round: next(0.0, 0.6) * m, thin: next(-0.05, 0.1) * m, inner: next(0.0, 1.0) < 0.4, tolerance: next(1e-3, 5e-3) };
        match toothed(&t) {
            Ok(g) => {
                made += 1;
                if made % 10 == 0 {
                    prism(&g.outline, &[], 1.0).unwrap_or_else(|e| panic!("{t:?}: {e:?}"));
                }
            }
            Err(TeethFault::Unproven) => unproven.push(format!("{t:?}")),
            Err(_) => {}
        }
    }
    println!("{made} of 3000 made, {} without proof", unproven.len());
    assert!(unproven.is_empty(), "{}", unproven[0]);
    assert!(made > 800);
}
