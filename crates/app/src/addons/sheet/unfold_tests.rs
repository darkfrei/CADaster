// the two ends of the unfolding against the two real bodies: the folded part and the part that
// `sheet.flat` makes. Numbers: run with --nocapture
use super::*;
use crate::app::App;
use crate::project::Kind;
use crate::settings::Settings;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    for c in cmds.split(';').map(str::trim).filter(|c| !c.is_empty()) {
        assert!(a.run(c), "{c}: {}", a.note);
    }
    a
}

fn example(name: &str) -> String {
    let path = format!("{}/../../examples/{name}.txt", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("key ") && *l != "clear").collect::<Vec<_>>().join(";")
}

fn row(a: &App, name: &str) -> usize {
    a.project.find(name).unwrap_or_else(|e| panic!("{e}"))
}

fn doc(a: &App, i: usize) -> &crate::doc::Doc {
    match &a.project.nodes[a.project.owner(i)].kind {
        Kind::Part(d) => d,
        _ => panic!("not a part"),
    }
}

// the distance of a point from a triangle
fn off(p: V3, t: [V3; 3]) -> f64 {
    let len = |v: V3| dot(v, v).sqrt();
    let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let mut best = f64::MAX;
    for i in 0..3 {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        let d = sub(b, a);
        let k = (dot(sub(p, a), d) / dot(d, d).max(1e-300)).clamp(0.0, 1.0);
        best = best.min(len(sub(p, [0, 1, 2].map(|j| a[j] + d[j] * k))));
    }
    let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
    let l = len(n);
    if l > 1e-14 && (0..3).all(|i| dot(cross(sub(t[(i + 1) % 3], t[i]), sub(p, t[i])), n) >= 0.0) {
        best = best.min((dot(sub(p, t[0]), n) / l).abs());
    }
    best
}

// how far the farthest of the points lies from the triangles
fn worst(points: &[V3], corners: &[V3], tri: &[[u32; 3]]) -> f64 {
    let t: Vec<[V3; 3]> = tri.iter().map(|t| t.map(|i| corners[i as usize])).collect();
    let boxes: Vec<(V3, V3)> = t.iter().map(|t| ([0, 1, 2].map(|i| t[0][i].min(t[1][i]).min(t[2][i])), [0, 1, 2].map(|i| t[0][i].max(t[1][i]).max(t[2][i])))).collect();
    points
        .iter()
        .map(|p| {
            let mut best = f64::MAX;
            for (t, (lo, hi)) in t.iter().zip(&boxes) {
                if (0..3).all(|i| p[i] > lo[i] - best && p[i] < hi[i] + best) {
                    best = best.min(off(*p, *t));
                }
            }
            best
        })
        .fold(0.0, f64::max)
}

fn volume(p: &Part) -> f64 {
    p.triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| p.points[i as usize]);
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0
        })
        .sum()
}

struct Ends {
    /// corners of the first picture from the true folded body, corners of the folded mesh from
    /// the first picture
    start: [f64; 2],
    /// the last picture from the flat body, corners of the flat body from the last picture
    end: [f64; 2],
    /// the volume in the last picture less that of the flat body, as a part of it
    volume: f64,
}

fn check(a: &mut App, name: &str, gap: f64) -> Ends {
    let flat = if gap > 0.0 { format!("sheet.flat row \"{name}\" gap {gap}") } else { format!("sheet.flat row \"{name}\"") };
    assert!(a.run(&flat), "{name}: {}", a.note);
    let (i, new) = (row(a, name), a.project.nodes.len() - 1);
    let d = doc(a, i);
    let part = d.part.as_ref().unwrap();
    let u = Unfolder::new(&d.bent_sheet().unwrap(), part, gap).unwrap();
    let pose = |i: usize| {
        let (turn, shift) = a.project.pose_of(i);
        Place { turn, shift }
    };
    let (from, to) = (u.to_part.then(&pose(i)), u.to_flat.then(&pose(new)));
    let mut p = u.picture();
    let mut start = [0.0f64; 2];
    let mut end = [0.0f64; 2];
    let mut vol = 0.0;
    for one_by_one in [false, true] {
        u.pose(&u.opened(0.0, one_by_one), &u.on_the_way(&from, &to, ease(0.0)), &mut p);
        assert!(p.points.iter().flatten().all(|x| x.is_finite()));
        // the true body: its round faces cut very finely, put where the part stands
        let place = Place::of(&part.base).then(&pose(i));
        let fine = part.solid.mesh(4e-7);
        let fine_points: Vec<V3> = fine.points.iter().map(|q| place.put(*q)).collect();
        let real = a.project.placed[i].as_ref().unwrap();
        start = [start[0].max(worst(&p.points, &fine_points, &fine.triangles)), start[1].max(worst(&real.points, &p.points, &p.triangles))];
        u.pose(&u.opened(1.0, one_by_one), &u.on_the_way(&from, &to, ease(1.0)), &mut p);
        let flat = a.project.placed[new].as_ref().unwrap();
        end = [end[0].max(worst(&p.points, &flat.points, &flat.triangles)), end[1].max(worst(&flat.points, &p.points, &p.triangles))];
        vol = (volume(&p) - flat.volume) / flat.volume;
    }
    if end[0] > 1e-6 {
        let flat = a.project.placed[new].as_ref().unwrap();
        for (q, s) in p.points.iter().zip(&u.spots) {
            let far = worst(&[*q], &flat.points, &flat.triangles);
            if far > 1e-6 {
                println!("  {far:.4} zone {} s {:.4} c {:.6} h {:.4} depth {:?}", s.zone, s.s, s.c, s.h, match &u.zones[s.zone].what { What::Bend(b) => (b.s[0], b.s[1], b.angle), What::Plate(p) => (p[0][0], p[0][1], p.len() as f64) });
            }
        }
    }
    println!("{name:<22} gap {gap}: start {:.1e} {:.1e}, end {:.1e} {:.1e} mm, volume {vol:.1e}; {} -> {} triangles, {} bends", start[0], start[1], end[0], end[1], part.triangles.len(), p.triangles.len(), u.bends());
    // half way: nothing is torn off, every direction has a length
    u.pose(&u.opened(0.5, false), &u.on_the_way(&from, &to, ease(0.5)), &mut p);
    assert!(p.points.iter().flatten().all(|x| x.is_finite()));
    assert!(p.normals.iter().flatten().all(|n| (n.iter().map(|x| x * x).sum::<f32>().sqrt() - 1.0).abs() < 0.3));
    assert_eq!(u.from.len(), p.triangles.len());
    Ends { start, end, volume: vol }
}

fn exact(a: &mut App, name: &str) {
    let e = check(a, name, 0.0);
    assert!(e.start.iter().chain(&e.end).all(|x| *x < 1e-6), "{name}: start {:?} end {:?}", e.start, e.end);
    assert!(e.volume.abs() < 1e-9, "{name}: volume {}", e.volume);
}

#[test]
fn both_ends_are_the_real_bodies_plates_with_flanges() {
    exact(&mut app(&example("short-rim")), "Part.1");
    let mut a = app(&example("box-from-block"));
    let names: Vec<String> = (0..a.project.nodes.len()).filter(|i| matches!(&a.project.nodes[*i].kind, Kind::Part(d) if d.bent_sheet().is_some())).map(|i| a.project.nodes[i].name.clone()).collect();
    assert_eq!(names.len(), 3, "{names:?}");
    for n in names.iter().filter(|n| *n != "L.1 sheet") {
        exact(&mut a, n);
    }
    // the L-shaped box has no flat pattern: its walls would lie on each other. The picture of
    // it says so
    assert!(!a.run("sheet.flat row \"L.1 sheet\"") && a.note.contains("lie on each other"));
    assert!(a.run("sheet.unfold_view on row \"L.1 sheet\"") && a.note.contains("lie on each other"), "{}", a.note);
    // the sheet on the other side of its plane, and an obtuse angle
    exact(&mut app("rect from 0 0 to 100 60; sheet.plate thickness 2 radius 3 k 0.4 flip; sheet.flange side 1 angle 120 height 30"), "Part.1");
}

#[test]
fn both_ends_are_the_real_bodies_profiles() {
    for tail in ["", " flip"] {
        exact(&mut app(&format!("chain points 0 0 30 0 30 20 60 20 60 0; sheet.profile thickness 3 radius 3 k 0.325 length 40{tail}")), "Part.1");
        // the longest piece in the middle: it stays, both sides open; angles other than 90
        exact(&mut app(&format!("chain points 0 30 10 0 90 5 110 40 150 45; sheet.profile thickness 2 radius 4 k 0.4 length 25{tail}; place dx 5 dy 7 dz 9 row \"Part.1\"; turn row \"Part.1\" axis x angle 35")), "Part.1");
    }
}

#[test]
#[ignore = "slow"]
fn both_ends_are_the_real_bodies_trays() {
    let mut a = app(&example("trays"));
    for n in ["Tray 90", "Tray 80", "Tray 70", "Tray 60", "Tray 80 with rim"] {
        exact(&mut a, n);
    }
    // with a gap the flat pattern takes gap / 2 off both ends of every wall at once, also in the
    // corner of the floor: the picture keeps that corner whole
    let e = check(&mut a, "Tray 90", 0.2);
    assert!(e.start.iter().all(|x| *x < 1e-6) && e.end.iter().all(|x| *x < 0.11), "{:?} {:?}", e.start, e.end);
}

#[test]
fn both_ends_are_the_real_bodies_mirrored() {
    let mut a = app("rect from 0 0 to 100 60; sheet.plate thickness 2 radius 3 k 0.4; sheet.flange side 1 angle 70 height 30; copy row \"Part.1\"");
    let copy = a.project.nodes.last().unwrap().name.clone();
    assert!(a.run(&format!("mirror plane yz row \"{copy}\"")), "{}", a.note);
    exact(&mut a, &copy);
}

// a plate of 100 x 60, drawn counter-clockwise or clockwise, above or below its plane; the
// number of the side that lies along y = 0
fn plate(ccw: bool, flip: bool) -> (String, usize) {
    let (points, side) = if ccw { ("0 0 100 0 100 60 0 60", 0) } else { ("0 0 0 60 100 60 100 0", 3) };
    (format!("poly points {points}; sheet.plate thickness 2 radius 3 k 0.4{}", if flip { " flip" } else { "" }), side)
}

// the flat part that was made last: its corners in its own sketch
fn blank(a: &App) -> Vec<V3> {
    doc(a, a.project.nodes.len() - 1).part.as_ref().unwrap().points.clone()
}

// from and to along x of the points for which `take` holds
fn span(p: &[V3], take: &dyn Fn(&V3) -> bool) -> [f64; 2] {
    p.iter().filter(|q| take(q)).fold([f64::MAX, f64::MIN], |m, q| [m[0].min(q[0]), m[1].max(q[0])])
}

fn near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
}

/// numbers worked out by hand. Left and right are seen from outside with the wall standing up.
/// Above the plane, looking along +y at the wall on y = 0, left is x = 0. Below the plane the
/// wall hangs down: turned upright, left is x = 100. The sense of the outline plays no part.
#[test]
fn unequal_ends_by_hand() {
    for ccw in [true, false] {
        for flip in [false, true] {
            let (cmds, side) = plate(ccw, flip);
            let name = format!("ccw {ccw} flip {flip}");
            // the wall is 30 high: 25 straight after the bend, which takes (3 + 0.4 x 2) x pi / 2
            let mut a = app(&format!("{cmds}; sheet.flange side {side} angle 90 height 30 ends 10 30"));
            let want = if flip { [30.0, 90.0] } else { [10.0, 70.0] };
            let deep = 25.0 + 3.8 * std::f64::consts::FRAC_PI_2;
            // the folded body itself: its points far from the plane of the plate
            assert!(near(span(&doc(&a, 1).part.as_ref().unwrap().points, &|q| q[2].abs() > 10.0), want), "{name}: the body");
            assert!(a.run("sheet.flat row \"Part.1\""), "{}", a.note);
            let p = blank(&a);
            assert!(near(span(&p, &|q| q[1] < -1.0), want), "{name}: {:?}", span(&p, &|q| q[1] < -1.0));
            assert!((p.iter().fold(0.0f64, |m, q| m.min(q[1])) + deep).abs() < 1e-6, "{name}");
            // the plate itself has not moved
            assert!(near(span(&p, &|q| q[1] > -1e-9), [0.0, 100.0]) && (p.iter().fold(0.0f64, |m, q| m.max(q[1])) - 60.0).abs() < 1e-9);
            // a short rim: 5 left, 12 right, a slit of 2 beside it
            let mut a = app(&format!("{cmds}; sheet.flange side {side} angle 90 height 30 rim 15 inset 5 12 slit 2"));
            let want = if flip { [12.0, 95.0] } else { [5.0, 88.0] };
            let body = doc(&a, 1).part.as_ref().unwrap().points.clone();
            let out = body.iter().fold(0.0f64, |m, q| m.min(q[1]));
            assert!(near(span(&body, &|q| q[1] < out + 1.0), want), "{name}: the rim of the body");
            assert!(a.run("sheet.flat row \"Part.1\""), "{}", a.note);
            let p = blank(&a);
            let low = p.iter().fold(0.0f64, |m, q| m.min(q[1]));
            assert!(near(span(&p, &|q| q[1] < low + 1.0), want), "{name}: rim {:?}", span(&p, &|q| q[1] < low + 1.0));
            // the slits: their far sides are 2 mm away from the rim
            for x in [want[0] - 2.0, want[1] + 2.0] {
                assert!(p.iter().any(|q| (q[0] - x).abs() < 1e-6), "{name}: no slit at {x}");
            }
        }
    }
}

/// the whole folded body unrolled against the blank, point by point, for every mix of side of the
/// plane, sense of the outline and mirror image
#[test]
#[ignore = "slow"]
fn every_flange_word_on_both_sides_of_the_plane() {
    let forms: [&[&str]; 6] = [
        &["angle 90 height 30 ends 10 30"],
        &["angle 70 height 40 rim 15 inset 5 12 slit 2"],
        &["angle 110 height 35 ends 4 9 rim 20 inset 3 11 slit 1"],
        &["angle 90 height 30 ends 6 15 rim 12 in"],
        // two walls that meet at a corner, each with a free end
        &["angle 90 height 30 ends 0 25 rim 10", "angle 60 height 25 ends 0 14 rim 8 inset 0 6"],
        &["angle 90 length 30 ends 25 0", "angle 80 height 25 ends 14 0 gap 0.5"],
    ];
    for ccw in [true, false] {
        for flip in [false, true] {
            for (n, form) in forms.iter().enumerate() {
                let (mut cmds, side) = plate(ccw, flip);
                for (i, f) in form.iter().enumerate() {
                    cmds += &format!("; sheet.flange side {} {f}", (side + i) % 4);
                }
                println!("ccw {ccw} flip {flip} form {n}");
                let mut a = app(&cmds);
                exact(&mut a, "Part.1");
                assert!(a.run("mirror plane yz row \"Part.1\""), "{}", a.note);
                exact(&mut a, "Part.1");
            }
        }
    }
}

/// trays on either side of their lines, and mirrored
#[test]
#[ignore = "slow"]
fn trays_and_profiles_turned_over() {
    for tail in ["", " flip"] {
        let mut a = app(&format!("chain points -10 0 0 0 10 40 30 42; sheet.profile thickness 2 radius 3 k 0.4 tray 200 120{tail}"));
        exact(&mut a, "Part.1");
        assert!(a.run("mirror plane yz row \"Part.1\""), "{}", a.note);
        exact(&mut a, "Part.1");
        let mut a = app(&format!("chain points 0 0 30 0 40 25 90 30; sheet.profile thickness 2 radius 3 k 0.4 length 50{tail}"));
        assert!(a.run("mirror plane yz row \"Part.1\""), "{}", a.note);
        exact(&mut a, "Part.1");
        // the bend lines of a profile lie in the middle of its bends
        let d = doc(&a, 1);
        let u = Unfolder::new(&d.bent_sheet().unwrap(), d.part.as_ref().unwrap(), 0.0).unwrap();
        let o = u.opened(1.0, false);
        let fr = u.frames(&o);
        let mut mine: Vec<f64> = u.zones.iter().enumerate().filter(|(_, z)| matches!(z.what, What::Bend(_))).map(|(i, _)| u.to_flat.put(u.point(&Spot { zone: i, s: 0.0, c: 0.5, h: 0.0, flat_s: 0.0 }, &fr, &o))[0]).collect();
        mine.sort_by(f64::total_cmp);
        let theirs: Vec<f64> = d.part.as_ref().unwrap().flat.as_ref().unwrap().bends.iter().map(|b| b.0).collect();
        assert!(mine.len() == 2 && mine.iter().zip(&theirs).all(|(a, b)| (a - b).abs() < 1e-9), "{mine:?} {theirs:?}");
    }
}

/// the near pairs of a plate below its plane: the corner where the two walls really meet, and a
/// point that lies on the body
#[test]
fn clashes_on_both_sides_of_the_plane() {
    for ccw in [true, false] {
        for flip in [false, true] {
            // the corner of side 0 and its neighbour: the free ends are the far ones
            let (cmds, side) = plate(ccw, flip);
            // seen from outside with the wall up the corner x = 100 is the right end above the
            // plane and the left one below it; the neighbour there is the side x = 100
            let other = if ccw { 1 } else { 2 };
            let (ends, theirs) = if flip { ("0 30", "20 0") } else { ("30 0", "0 20") };
            let mut a = app(&format!("{cmds}; sheet.flange side {side} angle 90 height 30 ends {ends}; sheet.flange side {other} angle 90 height 30 ends {theirs}"));
            assert!(a.run("sheet.clashes distance 0.25"), "{}", a.note);
            let line = a.note.lines().find(|l| l.contains(&format!("wall of side {side}")) && l.contains(&format!("wall of side {other}"))).unwrap_or_else(|| panic!("ccw {ccw} flip {flip}: {}", a.note)).to_string();
            let at: Vec<f64> = line.split(" at ").nth(1).unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect();
            let part = doc(&a, 1).part.as_ref().unwrap();
            let fine = part.solid.mesh(1e-4);
            let on = Place::of(&part.base);
            let points: Vec<V3> = fine.points.iter().map(|q| on.put(*q)).collect();
            let far = worst(&[[at[0], at[1], at[2]]], &points, &fine.triangles);
            assert!(far < 0.01, "ccw {ccw} flip {flip}: {line} lies {far} mm off the body");
            // the same two walls set back at that corner do not come near each other
            let (ends, theirs) = if flip { ("30 0", "0 20") } else { ("0 30", "20 0") };
            let mut a = app(&format!("{cmds}; sheet.flange side {side} angle 90 height 30 ends {ends}; sheet.flange side {other} angle 90 height 30 ends {theirs}"));
            assert!(a.run("sheet.clashes distance 0.25") && !a.note.lines().any(|l| l.contains(&format!("wall of side {side} - wall of side {other}"))), "{}", a.note);
        }
    }
}

#[test]
fn the_neutral_fibre_and_the_plates_keep_their_lengths() {
    let a = app(&example("short-rim"));
    let d = doc(&a, row(&a, "Part.1"));
    let u = Unfolder::new(&d.bent_sheet().unwrap(), d.part.as_ref().unwrap(), 0.0).unwrap();
    let place = Place { turn: crate::project::ID, shift: [0.0; 3] };
    for (z, zone) in u.zones.iter().enumerate() {
        let What::Bend(b) = &zone.what else { continue };
        let h = if b.up { u.t * (1.0 - u.k) } else { u.t * u.k };
        for x in [0.0, 0.3, 0.7, 0.999999, 1.0] {
            let o = u.opened(x, false);
            let fr = u.frames(&o);
            let p: Vec<V3> = (0..=2000).map(|i| u.point(&Spot { zone: z, s: 0.0, c: i as f64 / 2000.0, h, flat_s: 0.0 }, &fr, &o)).collect();
            let long: f64 = p.windows(2).map(|w| dot(sub(w[1], w[0]), sub(w[1], w[0])).sqrt()).sum();
            assert!((long - b.angle * (u.r + u.k * u.t)).abs() < 1e-5, "{x}: {long}");
        }
    }
    // the base face does not move
    let mut p = u.picture();
    let mut q = u.picture();
    u.pose(&u.opened(0.0, false), &place, &mut p);
    u.pose(&u.opened(0.6, false), &place, &mut q);
    let still = p.points.iter().zip(&q.points).zip(&u.spots).filter(|(_, s)| s.zone == 0).all(|((a, b), _)| a == b);
    assert!(still);
}

#[test]
fn half_a_turn_is_turned_too() {
    for angle in [0.0, 1e-9, 0.5, 3.0, std::f64::consts::PI] {
        let (s, c) = angle.sin_cos();
        let m = [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]];
        let half = part_of_turn(&m, 0.5);
        let twice = crate::project::mul(&half, &half);
        assert!((0..3).all(|i| (0..3).all(|j| (twice[i][j] - m[i][j]).abs() < 1e-9)), "{angle}: {twice:?}");
    }
}
