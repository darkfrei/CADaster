// the triangles of the screen (screen.rs): by size on the screen, only of what is seen, never part of anything but the picture
use crate::app::App;
use crate::screen::wake;
use crate::settings::Settings;
use std::time::{Duration, Instant};

const VASE: &str = "size 1000 800; vase.make section polygon 4 radius 36 round 6 height 180 radius_at 0 36 90 38 140 18 180 20 twist 180 between smooth name V";

// (bodies of the same numbers share their meshes, also those of two projects: every test has a vase of its own)
fn vase(height: f64) -> String {
    VASE.replace("height 180", &format!("height {height}")).replace(" 180 20 twist", &format!(" {height} 20 twist"))
}

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    // these tests are about triangles, not about the view: the body is fitted as it was before 0.0.159
    a.set.put_quiet("view.fit_after_build", "on");
    a.script(script).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

// how many triangles are drawn for a row now; None: those of the body itself
fn drawn(a: &App, i: usize) -> Option<usize> {
    a.screen_part(i, &a.view, a.size).map(|p| p.triangles.len())
}

fn zoom(a: &mut App, by: f64) {
    a.view.zoom *= by;
    a.screen_now(&a.view, a.size);
}

#[test]
fn a_part_has_triangles_for_its_size_on_the_screen() {
    let mut a = app(&vase(181.0));
    assert_eq!(drawn(&a, 0), None, "nothing is made before it is seen");
    a.set.put_quiet("view.zoom_max", "1e9");
    let mut last = 0;
    let mut counts = vec![];
    a.view.zoom *= 0.02;
    for _ in 0..9 {
        zoom(&mut a, 2.0);
        let n = drawn(&a, 0).unwrap();
        assert!(2 * n >= last && n <= 200_000, "{counts:?} {n}");
        last = n;
        counts.push(n);
    }
    assert!(counts[0] < 500 && last > 40_000, "{counts:?}");
    // back again: all of it is still there, no job is left
    let k = a.project.part_doc().part.as_ref().unwrap().screen.clone();
    let made = crate::screen::count(&k);
    a.view.zoom /= 512.0;
    a.screen_now(&a.view, a.size);
    a.view.zoom *= 512.0;
    a.screen_now(&a.view, a.size);
    assert!(crate::screen::count(&k) <= made + 1 && drawn(&a, 0) == Some(last));
    // the ceiling, and the switch
    a.set.put_quiet("view.mesh_most", "20000");
    let mut b = app(&vase(182.0));
    b.set.put_quiet("view.mesh_most", "20000");
    zoom(&mut b, 100.0);
    assert!(drawn(&b, 0).unwrap() <= 20_000);
    b.set.put_quiet("view.mesh_adaptive", "off");
    zoom(&mut b, 1.0);
    let fixed = drawn(&b, 0).unwrap();
    zoom(&mut b, 0.01);
    assert_eq!(drawn(&b, 0), Some(fixed));
}

#[test]
fn what_is_not_seen_has_none() {
    let mut a = app(&format!("{}; copy row V.1; place row V.2 dx 5000; copy row V.1; vase.change row V.3 height 150; hide row V.3; assembly name Box; copy row V.1; vase.change row V.4 height 140; move row V.4 to Box; hide row Box; rect from 300 0 to 340 40; extrude height 10; activate row V.1; key x", vase(183.0)));
    let rows: Vec<usize> = ["V.1", "V.3", "V.4", "Part.1"].iter().map(|n| a.project.find(n).unwrap()).collect();
    let kept = |a: &App, i: usize| crate::screen::count(&a.project.doc_at(i).unwrap().part.as_ref().unwrap().screen);
    a.screen_now(&a.view, a.size);
    assert_eq!(rows.iter().map(|&i| kept(&a, i)).collect::<Vec<_>>(), [1, 0, 0, 0]);
    // shown: now it has one; a box of flat faces never asks for any
    a.script("show row V.3; show row Box").unwrap();
    a.screen_now(&a.view, a.size);
    assert_eq!(rows.iter().map(|&i| kept(&a, i)).collect::<Vec<_>>(), [1, 1, 1, 0]);
    // outside the window nothing is drawn at all
    let all = a.frame().solid.len();
    a.view.middle[0] -= 1e5;
    assert!(a.frame().solid.is_empty() && all > 0);
}

// the window: threads beside it, and never while the mouse moves
#[test]
fn the_window_makes_them_when_the_mouse_rests() {
    let mut a = app(&format!("{}; instance row V.1; place row V.1.1 dx 90", vase(184.0)));
    let now = Instant::now();
    a.moved(500.0, 400.0);
    let (_, next) = wake(&mut a, now);
    assert!(next.is_some_and(|t| t > now) && drawn(&a, 0).is_none());
    std::thread::sleep(Duration::from_millis(1));
    assert!(drawn(&a, 0).is_none());
    // (the picture that is drawn meanwhile: the body itself)
    assert!(!a.frame().solid.is_empty());
    let later = Instant::now() + Duration::from_secs(1);
    let mut again = false;
    for _ in 0..2000 {
        let (draw, next) = wake(&mut a, later);
        again |= draw;
        if again && next.is_none() && drawn(&a, 0).is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    // the instance has the same ones
    assert!(again && drawn(&a, 0).is_some() && drawn(&a, 0) == drawn(&a, 1));
    let k = a.project.doc_at(0).unwrap().part.as_ref().unwrap().screen.clone();
    assert_eq!(crate::screen::count(&k), 1);
}

// STL, STEP, volumes, the list, what the mouse hits: the same bytes whatever the screen shows
#[test]
fn only_the_picture_changes() {
    let script = format!("{VASE}; rect from 100 0 to 140 40; extrude height 20; fillet edges 0 radius 3; vase.make section star 6 radius 28 inner 22 round 1.5 height 100 twist 60 name S; place row S dy 120; rect from -100 0 to -70 30; extrude height 40 twist 80; key x");
    let look = |a: &mut App| {
        let mut out = vec![a.project.list()];
        for i in 0..a.project.nodes.len() {
            if let Some(p) = a.part_of(i) {
                out.push(format!("{:?} {} {:?}", p.volume, p.triangles.len(), p.points.first()));
                out.push(p.step_text("x").into_owned());
            }
        }
        for n in 0..60 {
            let (x, y) = (200.0 + 10.0 * f64::from(n), 100.0 + 53.0 * f64::from(n % 12));
            out.push(format!("{:?}", a.pick_front(x, y).map(|b| (b.0.to_bits(), b.1, b.2))));
            a.moved(x, y);
            out.push(format!("{:?} {:?}", a.hover, a.hover_edge));
        }
        let o = a.stl_options();
        out.push(format!("{:?}", crate::stl::write(&a.project, None, &o).map(|x| crate::inner::checksum(&x.0))));
        out.push(format!("{:?}", crate::stepasm::write(&a.project, &a.lib, &a.set, None, "P", &a.export_turn())));
        out
    };
    let mut a = app(&script);
    let before = look(&mut a);
    for by in [1.0, 6.0, 0.05] {
        a.view.zoom *= by;
        a.screen_now(&a.view, a.size);
        let _ = a.frame();
        a.view.zoom /= by;
    }
    let vase = a.project.find("V").unwrap();
    assert!(drawn(&a, vase).is_some());
    let after = look(&mut a);
    for (x, y) in before.iter().zip(&after) {
        assert_eq!(x, y);
    }
    // a screw wall and a rounded edge have their true normals: close to the flat triangle everywhere
    let twisted = a.project.nodes.len() - 1;
    let p = a.screen_part(twisted, &a.view, a.size).expect("a twisted pull has its own normals");
    let worst = p.triangles.iter().zip(&p.normals).map(|(t, n)| {
        let [q, r, s] = t.map(|i| p.points[i as usize]);
        let (u, v) = ([0, 1, 2].map(|k| r[k] - q[k]), [0, 1, 2].map(|k| s[k] - q[k]));
        let f = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let l = f.iter().map(|x| x * x).sum::<f64>().sqrt();
        n.iter().map(|n| (0..3).map(|k| f64::from(n[k]) * f[k] / l).sum::<f64>()).fold(1.0, f64::min)
    }).fold(1.0, f64::min);
    assert!(worst > 0.95, "{worst}");
}

#[test]
fn a_round_corner_is_one_line_when_it_is_small() {
    let mut a = app("size 1000 800; vase.make section star 6 inner 22.4 round 1.5 radius 28 radius_at 0 28 55 46 115 26 160 34 twist -90 name S");
    let lines = |a: &App| {
        let p = a.screen_part(0, &a.view, a.size).unwrap();
        let pts: Vec<[f64; 3]> = p.points.iter().map(|q| a.view.at(q, a.size.0, a.size.1)).collect();
        let (out, instead) = crate::screen::ridges(&p, &pts);
        (out.len(), instead.len())
    };
    zoom(&mut a, 1.0);
    assert_eq!(lines(&a), (24, 12));
    zoom(&mut a, 30.0);
    assert_eq!(lines(&a), (0, 0));
}

#[test]
fn a_vase_with_a_hole_keeps_its_net() {
    let mut a = app("size 1000 800; vase.make section circle radius 40 height 100 radius_at 0 40 50 46 100 30 wall 2 floor 2 name Vase; negative hole diameter 5 depth 12 at 48 0 50 normal 1 0 0 of Vase");
    assert!(!a.note.starts_with('!'), "{}", a.note);
    zoom(&mut a, 1.0);
    let i = a.project.find("Vase").unwrap();
    let (p, own) = (a.screen_part(i, &a.view, a.size).unwrap(), a.part_of(i).unwrap());
    // (the net has points at even heights: many on one level)
    let mut z: Vec<i64> = p.points.iter().map(|q| (q[2] * 1e6).round() as i64).collect();
    z.sort_unstable();
    let most = z.chunk_by(|a, b| a == b).filter(|c| c[0] > 5_000_000 && c[0] < 95_000_000).map(|c| c.len()).max().unwrap();
    assert!(most > 30 && p.edges.len() == own.edges.len() && p.face_of.iter().max() < Some(&(own.faces as u32)), "{most}");
}
