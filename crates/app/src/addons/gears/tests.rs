// tests of the gears: volumes against a tool pressed into the blank (a sum of strips that knows nothing of the kernel's formulas), a pair turned
// through one pitch, changing, teeth off and on, later steps, undo, saving, refusals in words, and the panel
use super::panel::{spot, Field, Hit};
use super::*;
use crate::doc::Doc;
use crate::project::apply;
use kernel::{Edge, Surface};

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 900").unwrap();
    a
}
#[track_caller]
fn ok(a: &mut App, line: &str) -> String {
    assert!(a.run(line), "{line}: {}", a.note);
    a.note.clone()
}
#[track_caller]
fn no(a: &mut App, line: &str, why: &str) {
    let was = (a.project.recipe().to_vec(), a.project.list());
    assert!(!a.run(line) && a.note.starts_with('!') && a.note.contains(why), "{line}: {}", a.note);
    assert_eq!((a.project.recipe().to_vec(), a.project.list()), was, "{line}");
}
fn part<'a>(a: &'a App, name: &str) -> &'a Doc {
    match &a.project.nodes[a.project.find(name).unwrap()].kind {
        Kind::Part(d) => d,
        _ => panic!("{name} is no part"),
    }
}
fn volume(a: &App, name: &str) -> f64 {
    part(a, name).part.as_ref().unwrap().volume
}
#[track_caller]
fn near(a: f64, b: f64, by: f64) {
    assert!((a - b).abs() <= by, "{a} is not {b}");
}
fn all(a: &App) -> Vec<(String, String)> {
    a.project.nodes.iter().map(|n| (n.name.clone(), if let Kind::Part(d) = &n.kind { d.part.as_ref().map_or(String::new(), |p| format!("{:.9} {}", p.volume, p.solid.faces.len())) } else { String::new() })).collect()
}
#[track_caller]
fn opens_again(a: &App) {
    let mut b = app();
    b.load(&a.project_text()).unwrap();
    assert_eq!(all(&b), all(a));
    assert_eq!(b.project.recipe(), a.project.recipe());
}

/// area of an involute wheel: at every radius the widest place of the tool (flat tip, round corner, straight side) over all its positions
fn pressed(z: usize, m: f64, angle: f64, shift: f64, thin: f64) -> f64 {
    let (r, t) = (0.5 * m * z as f64, angle.to_radians());
    let (tip, root, rho) = (r + m * (1.0 + shift), r + m * (shift - 1.25), 0.38 * m);
    let side = |y: f64| 0.25 * PI * m + 0.5 * thin + (y - shift * m) * t.tan();
    let (yc, xc) = (root - r + rho, side(root - r + rho) - rho / t.cos());
    let half = |y: f64| {
        let d = yc - y;
        if d > rho * t.sin() { xc + (rho * rho - d * d).max(0.0).sqrt() } else { side(y) }
    };
    let n = 1500;
    let ring: f64 = (0..n).map(|i| {
        let p = root + (tip - root) * (i as f64 + 0.5) / n as f64;
        let k = 3000;
        // a point at the angle a stands in the tool at y = p cos b - r, x = p sin b - s, b = a + s / r
        let a = (0..=k).map(|j| -1.1 + 2.2 * j as f64 / k as f64).filter_map(|b: f64| {
            let y = p * b.cos() - r;
            (y > root - r).then(|| b - (p * b.sin() - half(y)) / r)
        }).fold(0.0, f64::max);
        (PI / z as f64 - a).max(0.0) * p
    }).sum::<f64>() * (tip - root) / n as f64 * 2.0 * z as f64;
    ring + PI * root * root
}

#[test]
fn volumes_against_a_pressed_tool() {
    let mut a = app();
    for (k, (z, m, extra, shift, back)) in [(20, 2.0, "", 0.0, 0.0), (10, 3.0, "", 0.0, 0.1), (45, 1.5, " helix 18", 0.2, 0.2), (16, 2.0, " herringbone helix -30", 0.3, 0.0)].into_iter().enumerate() {
        ok(&mut a, &format!("gears.make teeth {z} module {m} width 12 bore 6 endchamfer 0 shift {shift} backlash {back}{extra}"));
        let v = volume(&a, &format!("Gear.{}", k + 1));
        // slanted teeth: the plane of the end face sees a wider module and angle, and heights in the old one
        let slant = kept_at(&a.project, a.project.nodes.len() - 1).unwrap().helix.to_radians().cos();
        if slant == 1.0 {
            let want = (pressed(z, m, 20.0, shift, 0.5 * back) - PI * 9.0) * 12.0;
            println!("{z} teeth: {v:.3}, pressed {want:.3}");
            near(v / want, 1.0, 1e-4);
        } else {
            let g = kept_at(&a.project, a.project.nodes.len() - 1).unwrap().toothed().unwrap();
            near(2.0 * g.pitch, m * z as f64 / slant, 1e-9);
            near(v, (g.area - PI * 9.0) * 12.0, 1e-6 * v);
        }
    }
    // a ring: outside disc less the outline of its hole; blank and teeth back
    ok(&mut a, "gears.make teeth 40 module 2 width 8 inner rim 5 endchamfer 0 backlash 0");
    let g = kept_at(&a.project, 4).unwrap().toothed().unwrap();
    near(volume(&a, "Gear.5"), (PI * 47.5 * 47.5 - g.area) * 8.0, 1e-6);
    // (the gap of a ring is the tooth of a wheel: at the pitch circle half the pitch wide; between tip and root by the mean radius)
    assert!(g.area > PI * 38.0 * 38.0 && g.area < PI * 42.5 * 42.5);
    opens_again(&a);
}

/// the outline of a body on its foot, in space, as points: from its edges, not from the numbers of the gear
fn foot(a: &App, name: &str) -> Vec<[f64; 2]> {
    let i = a.project.find(name).unwrap();
    let (turn, shift) = a.project.pose_of(i);
    let b = &part(a, name).part.as_ref().unwrap().solid;
    let f = b.faces.iter().find(|f| matches!(&f.surface, Surface::Plane { origin, normal } if normal[2] < -0.5 && origin[2].abs() < 1e-9)).unwrap();
    let l = std::iter::once(&f.outer).chain(&f.inner).max_by_key(|l| l.len()).unwrap();
    let mut p = vec![];
    for &(e, back) in l {
        let (s, t) = b.edge_ends(e, back);
        let [s, t] = [s, t].map(|v| b.vertices[v.0 as usize]);
        match &b.edges[e.0 as usize] {
            Edge::Arc { center: c, axis, radius, .. } => {
                let up = if back { -axis[2] } else { axis[2] };
                let (u, w) = ((s[1] - c[1]).atan2(s[0] - c[0]), (t[1] - c[1]).atan2(t[0] - c[0]));
                let sweep = up * (up * (w - u)).rem_euclid(2.0 * PI);
                p.extend((0..8).map(|k| u + sweep * k as f64 / 8.0).map(|x| [c[0] + radius * x.cos(), c[1] + radius * x.sin()]));
            }
            _ => p.push([s[0], s[1]]),
        }
    }
    p.iter().map(|q| apply(&turn, [q[0], q[1], 0.0])).map(|q| [q[0] + shift[0], q[1] + shift[1]]).collect()
}

/// the area two outlines share, summed over level lines; `ring`: what of `a` lies outside of `b`
fn shared(a: &[[f64; 2]], b: &[[f64; 2]], ring: bool) -> f64 {
    let runs = |p: &[[f64; 2]], y: f64| {
        let mut x: Vec<f64> = (0..p.len()).filter_map(|i| {
            let (q, r) = (p[i], p[(i + 1) % p.len()]);
            ((q[1] > y) != (r[1] > y)).then(|| q[0] + (y - q[1]) / (r[1] - q[1]) * (r[0] - q[0]))
        }).collect();
        x.sort_by(f64::total_cmp);
        x.chunks(2).map(|c| [c[0], c[1]]).collect::<Vec<_>>()
    };
    let (lo, hi) = a.iter().fold((f64::MAX, f64::MIN), |(l, h), p| (l.min(p[1]), h.max(p[1])));
    let n = 1200;
    let h = (hi - lo) / n as f64;
    (0..n).map(|i| lo + (i as f64 + 0.5) * h).map(|y| {
        let (p, q) = (runs(a, y), runs(b, y));
        let both: f64 = p.iter().flat_map(|s| q.iter().map(move |t| (s[1].min(t[1]) - s[0].max(t[0])).max(0.0))).sum();
        h * if ring { p.iter().map(|s| s[1] - s[0]).sum::<f64>() - both } else { both }
    }).sum()
}

fn about(p: &[[f64; 2]], c: [f64; 2], t: f64) -> Vec<[f64; 2]> {
    let (s, k) = t.sin_cos();
    p.iter().map(|q| [q[0] - c[0], q[1] - c[1]]).map(|q| [c[0] + k * q[0] - s * q[1], c[1] + s * q[0] + k * q[1]]).collect()
}

#[test]
fn pairs_mesh_through_one_pitch_and_their_play_is_the_backlash() {
    for (line, zs, far, ring) in [
        ("gears.pair teeth 20 35 module 2 width 10 backlash 0.1 endchamfer 0", [20.0, 35.0], 55.0, false),
        ("gears.pair teeth 14 40 module 2 width 10 helix 20 backlash 0.2 endchamfer 0 shift 0.2 0", [14.0, 40.0], 0.0, false),
        ("gears.pair teeth 15 30 module 2 width 10 profile cycloid backlash 0.1 endchamfer 0", [15.0, 30.0], 45.0, false),
        ("gears.pair teeth 18 60 module 2 width 10 inner backlash 0.1 endchamfer 0", [18.0, 60.0], -42.0, true),
    ] {
        let mut a = app();
        println!("{}", ok(&mut a, line));
        assert!(a.note.contains("no overlap"), "{}", a.note);
        let at = a.project.pose_of(a.project.find("Gear.2").unwrap()).1;
        if far != 0.0 {
            near(at[0], far, 1e-9);
        }
        let (p, q) = (foot(&a, "Gear.1"), foot(&a, "Gear.2"));
        let hand = if ring { 1.0 } else { -1.0 };
        let over = |k: f64, more: f64| shared(&about(&p, [0.0; 2], k * 2.0 * PI / zs[0]), &about(&q, [at[0], at[1]], hand * k * 2.0 * PI / zs[1] + more), ring);
        for i in 0..20 {
            assert!(over(i as f64 / 20.0, 0.0) < 1e-9, "{line}: {i}");
        }
        // turned until it touches, both ways: together the backlash, along the pitch circle
        let r = 0.5 * zs[1] * kept_at(&a.project, a.project.find("Gear.2").unwrap()).unwrap().module_t();
        let free = |s: f64| {
            let (mut lo, mut hi) = (0.0, 0.4);
            for _ in 0..12 {
                let m = 0.5 * (lo + hi);
                if over(0.0, s * m / r) > 1e-6 { hi = m } else { lo = m }
            }
            lo
        };
        let play = free(1.0) + free(-1.0);
        println!("  play {play:.4}");
        near(play, if line.contains("0.2 endchamfer") { 0.2 } else { 0.1 }, 6e-3);
        opens_again(&a);
        assert!(a.run("undo") && a.project.nodes.iter().all(|n| !n.name.starts_with("Gear")), "one undo takes both back");
    }
}

#[test]
fn the_form_of_the_teeth_is_a_number_of_the_part() {
    let mut a = app();
    ok(&mut a, "gears.make teeth 30 module 2 width 10 bore 10 helix 20");
    let first = volume(&a, "Gear.1");
    // a blind hole on top, made later
    a.script("sketch cut on 1 face top; circle at 15 0 radius 3; extrude height 4").unwrap();
    let hole = PI * 9.0 * 4.0;
    near(first - volume(&a, "Gear.1"), hole, 1e-6);
    for (line, faces) in [("teeth 36", true), ("profile cycloid", true), ("profile involute helix 0", true), ("helix 25 herringbone", true), ("endchamfer 0", true), ("endchamfer 0.7 endangle 30", true), ("module 1.75 herringbone off", true)] {
        ok(&mut a, &format!("gears.change row \"Gear.1\" {line}"));
        let d = part(&a, "Gear.1");
        let (k, b) = (d.gear.clone().unwrap(), build(d.gear.as_ref().unwrap(), a.project.quality).unwrap());
        near(b.volume - volume(&a, "Gear.1"), hole, 1e-6);
        assert_eq!(faces, d.part.as_ref().unwrap().solid.faces.len() == b.faces + 2, "{line}");
        assert_eq!(k.bore, 10.0);
    }
    let with = all(&a);
    // teeth off: a disc of the tip diameter with its bore and the hole
    let note = ok(&mut a, "gears.change row \"Gear.1\" teeth off");
    assert!(note.contains("the blank"), "{note}");
    let k = part(&a, "Gear.1").gear.clone().unwrap();
    let tip = 0.5 * k.module_t() * 36.0 + 1.75;
    near(volume(&a, "Gear.1"), PI * 10.0 * (tip * tip - 25.0) - hole, 1e-6);
    assert_eq!(part(&a, "Gear.1").part.as_ref().unwrap().solid.faces.len(), 6);
    opens_again(&a);
    ok(&mut a, "gears.change row \"Gear.1\" teeth on");
    assert_eq!(all(&a), with);
    ok(&mut a, "undo");
    assert_eq!(part(&a, "Gear.1").part.as_ref().unwrap().solid.faces.len(), 6);
    ok(&mut a, "undo");
    assert_eq!(all(&a), with);
    let list = ok(&mut a, "gears.list");
    assert!(list.contains("gears.make teeth 36 profile involute module 1.75 width 10"), "{list}");
    // the line of the list makes the same gear
    let line = list.lines().nth(1).unwrap().trim().to_string();
    ok(&mut a, &line);
    near(volume(&a, "Gear.2") - volume(&a, "Gear.1"), hole, 1e-6);
}

#[test]
fn later_steps_on_slanted_teeth() {
    let mut a = app();
    ok(&mut a, "gears.make teeth 24 module 2 width 12 bore 10 herringbone");
    let v = volume(&a, "Gear.1");
    // a hub, a fillet in its foot by a point on it, a chamfer in the bore of the foot
    a.script("sketch add on 1 face top; circle at 0 0 radius 9; circle at 0 0 radius 5; extrude height 6 regions 1").unwrap_or_else(|e| panic!("{e}"));
    println!("{}", a.note);
    // another part cuts its hole through
    a.script("sketch xy name Pin; circle at 13 0 radius 2; extrude height 40").unwrap();
    ok(&mut a, "place row \"Part.1\" dx 0 dy 0 dz -10");
    let before = volume(&a, "Gear.1");
    ok(&mut a, "cut row \"Gear.1\" by \"Part.1\"");
    assert!(a.project.trouble().is_empty(), "{:?}", a.project.trouble());
    near(before - volume(&a, "Gear.1"), PI * 4.0 * 12.0, 1e-3);
    ok(&mut a, "gears.change row \"Gear.1\" teeth 28");
    assert!(a.project.trouble().is_empty(), "{:?}", a.project.trouble());
    assert!(v > 0.0);
    // its mirror image: the same volume, also with new numbers
    let v = volume(&a, "Gear.1");
    ok(&mut a, "mirror plane xz row \"Gear.1\"");
    assert!(a.project.trouble().is_empty(), "{:?}", a.project.trouble());
    near(volume(&a, "Gear.1"), v, 1e-3);
    assert!(part(&a, "Gear.1").part.as_ref().unwrap().read.as_ref().unwrap().boxed.is_none());
    opens_again(&a);
    // the edge of the bore, rounded: named by its number on the whole gear
    let mut a = app();
    ok(&mut a, "gears.make teeth 24 module 2 width 12 bore 10 helix 20");
    let v = volume(&a, "Gear.1");
    ok(&mut a, "fillet radius 1 near 5 0 12");
    // (the ring under a quarter circle of 1 mm at the rim of a hole of 5 mm: Pappus, centre of the corner at 1 - 0.2234 from the edge)
    let area = 1.0 - PI / 4.0;
    let out = 5.0 + (10.0 - 3.0 * PI) / (12.0 - 3.0 * PI);
    near(v - volume(&a, "Gear.1"), 2.0 * PI * out * area, 1e-5);
    ok(&mut a, "gears.change row \"Gear.1\" teeth 25");
    ok(&mut a, "chamfer size 1 near 5 0 0");
    opens_again(&a);
    // into the slanted teeth: not yet
    no(&mut a, "fillet radius 0.2 near 25 0 6", "");
    a.script("sketch cut on 1 face top; circle at 24 0 radius 2").unwrap();
    no(&mut a, "extrude height 3", "slanted teeth");
}

#[test]
fn what_is_refused_is_said() {
    let mut a = app();
    for (line, why) in [
        ("gears.make teeth 10 module 2 width 5 shift 0.8", "come to a point"),
        ("gears.make teeth 5 module 2 width 5", "undercut"),
        ("gears.make teeth 20 module 2 width 5 bore 33", "misfit"),
        ("gears.make teeth 20 module 2 width 5 bore 38", "misfit"),
        ("gears.make teeth 20 module 2 width 5 inner addendum 1", "base circle|addendum 0.6"),
        ("gears.make teeth 20 module 2 width 5 profile cycloid shift 0.2", "shift belongs to involute"),
        ("gears.make teeth 8 module 2 width 5 profile cycloid", "roll 3"),
        ("gears.make teeth 20 module 2 width 5 helix 70", "worms"),
        ("gears.make teeth 20 module 2 width 5 helix 0 herringbone", "needs a helix"),
        ("gears.make teeth 20 module 2 width 5 endchamfer 3", "end chamfer"),
        ("gears.make teeth 20.5", "whole number"),
        ("gears.make module 0", "above 0"),
        ("gears.make teeth 20 inner bore 5", "a ring has no bore"),
        ("gears.pair teeth 20 24 module 2 inner addendum 1", "goes|foul"),
        ("gears.pair teeth 30 24 module 2 inner", ""),
        ("gears.pair teeth 20", "teeth needs 2"),
        ("gears.change row \"Gear.1\" teeth 20", ""),
        ("gears.turn", "not an operation"),
    ] {
        let was = a.project.recipe().len();
        assert!(!a.run(line) && a.note.starts_with('!') && a.project.recipe().len() == was, "{line}: {}", a.note);
        println!("{line}\n   {}", a.note);
        assert!(why.split('|').any(|w| a.note.contains(w)), "{line}: {}", a.note);
    }
    // few teeth: made, with a word of warning, and the named shift ends the undercut
    let note = ok(&mut a, "gears.make teeth 8 module 2 width 10");
    println!("{note}");
    assert!(note.contains("undercut") && note.contains("shift 0."), "{note}");
    let shift = |n: &str| n.split("shift ").nth(1).unwrap().split(' ').next().unwrap().to_string();
    // (8 teeth of full height get pointed before the undercut is gone; 11 do not)
    assert!(note.contains("makes it less"), "{note}");
    let line = format!("gears.change row \"Gear.1\" shift {}", shift(&note));
    ok(&mut a, &line);
    let note = ok(&mut a, "gears.make teeth 11 module 2 width 10");
    println!("{note}");
    let line = format!("gears.change row \"Gear.2\" shift {}", shift(&note));
    let note = ok(&mut a, &line);
    assert!(!note.contains("undercut"), "{note}");
}

#[test]
fn bore_holes_and_teeth_in_each_others_way() {
    let mut a = app();
    ok(&mut a, "gears.make teeth 40 module 2 width 8 bore 30");
    a.script("sketch cut on 1 face top; circle at 30 0 radius 4; extrude height 3").unwrap();
    // fewer teeth: the hole would lie in them
    no(&mut a, "gears.change row \"Gear.1\" teeth 34", "misfit");
    // a sketch over the ends of teeth cuts what lies in the material (0.0.74). The number: OpenCascade, the gear of 34 teeth
    // written as STEP and cut there with the cylinder (23094.049 - 22957.470)
    ok(&mut a, "gears.change row \"Gear.1\" teeth 34 misfit cut");
    let g = part(&a, "Gear.1").gear.clone().unwrap();
    near(build(&g, a.project.quality).unwrap().volume - volume(&a, "Gear.1"), 136.5794, 1e-3);
    // the hole of another part through the feet of straight teeth
    let mut a = app();
    ok(&mut a, "gears.make teeth 40 module 2 width 8 bore 30 endchamfer 0");
    a.script("sketch xy name Pin; circle at 31 0 radius 1; extrude height 40").unwrap();
    ok(&mut a, "place row \"Part.1\" dx 0 dy 0 dz -10");
    ok(&mut a, "cut row \"Gear.1\" by \"Part.1\"");
    assert!(a.project.trouble().is_empty(), "{:?}", a.project.trouble());
    no(&mut a, "gears.change row \"Gear.1\" teeth 34", "misfit");
    println!("{}", ok(&mut a, "gears.change row \"Gear.1\" teeth 34 misfit cut"));
    assert!(a.project.trouble().is_empty(), "{:?}", a.project.trouble());
    let g = part(&a, "Gear.1").gear.clone().unwrap();
    near(build(&g, a.project.quality).unwrap().volume - volume(&a, "Gear.1"), PI * 8.0, 1e-3);
    assert!(a.project.recipe().last().unwrap().ends_with("misfit cut"));
    opens_again(&a);
    let mut b = app();
    b.script("set gears.misfit resize").unwrap();
    let note = ok(&mut b, "gears.make teeth 20 module 2 width 5 bore 34");
    assert!(note.contains("bore 31 instead of 34"), "{note}");
    assert_eq!(kept_at(&b.project, 0).unwrap().bore, 31.0);
    b.script("set gears.misfit cut").unwrap();
    let note = ok(&mut b, "gears.make teeth 20 module 2 width 5 bore 34");
    assert!(note.contains("only 0.5 mm"), "{note}");
    // in two pieces: never
    no(&mut b, "gears.make teeth 20 module 2 width 5 bore 36", "fall apart");
    opens_again(&b);
}

#[test]
fn the_panel_makes_changes_and_asks() {
    let mut a = app();
    ok(&mut a, "ui gears.panel");
    assert!(a.gearing().unwrap().shown.is_ok());
    let _ = a.frame();
    a.script("key 2; key 4; key enter; key enter").unwrap();
    assert!(a.gearing().is_none(), "{}", a.note);
    assert_eq!(kept_at(&a.project, 0).unwrap().teeth, 24);
    // change: herringbone, then teeth off
    super::panel::open(&mut a, Some(0));
    for hit in [Hit::Herringbone, Hit::Field(Field::Hole)] {
        let (x, y) = spot(&a, hit);
        a.script(&format!("click {x} {y}")).unwrap();
    }
    a.script("key 1; key 2; key enter; key enter").unwrap();
    let k = kept_at(&a.project, 0).unwrap().clone();
    assert!(k.herringbone && k.helix == 25.0 && k.bore == 12.0 && a.gearing().is_none(), "{k:?} {}", a.note);
    super::panel::open(&mut a, Some(0));
    let (x, y) = spot(&a, Hit::Off);
    a.script(&format!("click {x} {y}; key enter")).unwrap();
    assert!(kept_at(&a.project, 0).unwrap().off);
    // a bore too large: the question, its answer is kept and used
    super::panel::open(&mut a, Some(0));
    let (x, y) = spot(&a, Hit::Off);
    a.script(&format!("click {x} {y}")).unwrap();
    let (x, y) = spot(&a, Hit::Field(Field::Hole));
    a.script(&format!("click {x} {y}; key 5; key 0; key enter; key enter")).unwrap();
    assert!(a.popup.is_some() && a.gearing().is_some(), "{}", a.note);
    let _ = a.frame();
    a.popup = None;
    assert!(crate::addons::picked(&mut a, "gears_misfit", &[(String::new(), String::from("resize: the bore"))]));
    assert_eq!(a.set.s("gears.misfit").trim(), "resize");
    assert!(a.gearing().is_none() && kept_at(&a.project, 0).unwrap().bore < 50.0 && !kept_at(&a.project, 0).unwrap().off, "{}", a.note);
    // a pair
    ok(&mut a, "ui gears.panel");
    let (x, y) = spot(&a, Hit::Field(Field::Partner));
    a.script(&format!("click {x} {y}; key 4; key 0; key enter")).unwrap();
    assert_eq!(a.gearing().unwrap().shown.as_ref().map(Vec::len), Ok(2));
    let _ = a.frame();
    a.script("key enter").unwrap();
    assert_eq!(a.project.nodes.len(), 3, "{}", a.note);
    // every number of every field, and rubbish, never panics
    ok(&mut a, "ui gears.panel");
    a.script("key -; key enter; key 3; key enter; key tab; key tab; key 0; key enter").unwrap();
    let _ = a.frame();
}
