use super::*;
use crate::settings::Settings;

const TRAY: &str = "sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 90 50";

fn app(live: bool) -> App {
    let mut a = App::new(Settings::defaults());
    a.sized(800, 600);
    assert!(a.run(TRAY), "{}", a.note);
    a.look_at_bodies();
    a.unfold.live = live;
    a
}

fn later(s: f64) -> Instant {
    Instant::now() + Duration::from_secs_f64(s)
}

#[test]
fn the_settings_are_checked_and_read() {
    let check = crate::settings_window::check_value;
    assert!(check("sheet.unfold_animation", "on", "off").is_ok() && check("sheet.unfold_animation", "on", "maybe").is_err());
    assert!(check("sheet.unfold_order", "together", "one_by_one").is_ok() && check("sheet.unfold_order", "together", "x").is_err());
    assert!(check("sheet.unfold_seconds", "1.2", "0.1").is_ok() && check("sheet.unfold_seconds", "1.2", "0,5").is_ok());
    assert!(check("sheet.unfold_seconds", "1.2", "0.05").is_err() && check("sheet.unfold_seconds", "1.2", "11").is_err());
    let mut a = app(true);
    assert!(switched_on(&a) && !one_by_one(&a) && seconds(&a) == 1.2);
    // a wrong number in the file is brought into the range
    a.set.put_quiet("sheet.unfold_seconds", "500");
    assert_eq!(seconds(&a), 10.0);
    // the settings window lists them (page Program)
    for k in ["sheet.unfold_animation", "sheet.unfold_seconds", "sheet.unfold_order"] {
        assert!(Settings::all().any(|s| s.0 == k));
    }
}

#[test]
fn a_flat_part_opens_and_the_timer_runs_only_then() {
    let mut a = app(true);
    let now = Instant::now();
    assert_eq!(wake(&mut a, now), (false, None));
    assert!(a.run("sheet.flat row \"Part.1\""), "{}", a.note);
    let new = a.project.nodes.len() - 1;
    assert!(running(&a));
    assert_eq!(a.project.recipe().len(), 2);
    // the new part shows the opening body, the folded one stays as it is
    assert!(picture(&a, new).is_some() && picture(&a, a.project.part).is_none());
    let t0 = Instant::now();
    let (draw, next) = wake(&mut a, t0);
    assert!(draw && next == Some(t0 + FRAME));
    // too early: it sleeps on
    assert_eq!(wake(&mut a, t0 + FRAME / 2), (false, next));
    assert!(wake(&mut a, t0 + FRAME).0);
    // the time is over: one last picture, then no timer any more
    assert_eq!(wake(&mut a, t0 + Duration::from_secs_f64(1.21)), (true, None));
    assert_eq!(wake(&mut a, t0 + Duration::from_secs_f64(1.22)), (false, None));
    assert!(!running(&a) && picture(&a, new).is_none());
}

#[test]
fn a_click_or_a_key_jumps_to_the_end() {
    for by_key in [true, false] {
        let mut a = app(true);
        assert!(a.run("sheet.unfold_view"));
        assert!(running(&a));
        let (mode, picks) = (a.mode, a.picks.clone());
        if by_key {
            a.key('x');
        } else {
            a.press(500.0, 400.0, "left");
            a.release("left");
        }
        assert!(!running(&a) && a.mode == mode && a.picks == picks);
        // the end state is there: flat
        assert_eq!(shown_as(&a, a.project.part), Some((a.project.part, 0.0, 1.0, false)));
    }
}

#[test]
fn switched_off_there_is_no_moving_picture() {
    let mut a = app(true);
    a.set.put_quiet("sheet.unfold_animation", "off");
    assert!(a.run("sheet.flat row \"Part.1\"") && !running(&a));
    assert!(a.run("sheet.unfold_view on") && !running(&a));
    a.frame();
    assert!(!a.run("sheet.bend_anim") && a.note.contains("switched off"), "{}", a.note);
    assert_eq!(wake(&mut a, later(0.0)), (false, None));
    assert_eq!(a.unfold.made.get(), 0);
    // on again: there are some
    a.set.put_quiet("sheet.unfold_animation", "on");
    assert!(a.run("sheet.bend_anim") && running(&a));
    a.frame();
    assert_eq!(a.unfold.made.get(), 1);
}

#[test]
fn without_a_window_nothing_plays() {
    let mut a = app(false);
    assert!(a.run("sheet.flat row \"Part.1\"") && a.run("sheet.bend_anim") && a.run("sheet.unfold_view"));
    assert!(!running(&a) && shown_flat(&a, a.project.part));
}

#[test]
fn unfold_view_is_view_state_and_not_a_step() {
    let mut a = app(false);
    let (log, part) = (a.project.recipe().to_vec(), a.project.part);
    let real = a.part_of(part).unwrap().clone();
    let mass = real.volume;
    assert!(a.run("sheet.unfold_view"), "{}", a.note);
    assert_eq!(a.project.recipe(), log);
    // picture flat: as high as the sheet is thick; the body, its volume and its STEP text stay
    let p = picture(&a, part).unwrap();
    let high = |p: &Part| p.points.iter().fold(f64::MIN, |m, q| m.max(q[2])) - p.points.iter().fold(f64::MAX, |m, q| m.min(q[2]));
    assert!((high(&p) - 4.0).abs() < 1e-9 && high(&real) > 40.0);
    let now = a.part_of(part).unwrap();
    assert!(now.points == real.points && now.volume == mass && now.step == real.step);
    // the file has it as a note, and it comes back
    let text = a.project_text();
    assert!(text.ends_with("# view unfolded \"Part.1\"\n"), "{text}");
    let mut b = App::new(Settings::defaults());
    b.load(&text).unwrap();
    assert!(shown_flat(&b, b.project.part) && b.project.recipe() == log);
    // a renamed row stays flat, also when the name is taken back
    assert!(a.run("rename row \"Part.1\" to Box") && shown_flat(&a, part));
    assert!(a.run("undo") && shown_flat(&a, part));
    // off, and the file is the same as without it
    assert!(a.run("sheet.unfold_view off row \"Part.1\"") && !shown_flat(&a, part) && picture(&a, part).is_none());
    assert!(!a.project_text().contains("unfolded"));
    // words it does not know, rows without bends
    assert!(!a.run("sheet.unfold_view maybe") && a.note.contains("Example"));
    assert!(a.run("part name Block") && a.run("rect from 0 0 to 10 10") && a.run("extrude height 5"));
    assert!(!a.run("sheet.unfold_view row Block") && a.note.contains("no bends"), "{}", a.note);
}

#[test]
fn a_flat_picture_follows_a_change_and_is_picked_where_it_is_seen() {
    let mut a = App::new(Settings::defaults());
    a.sized(800, 600);
    for c in ["rect from 0 0 to 100 60", "sheet.plate thickness 2 radius 3 k 0.4", "sheet.flange side 1 angle 90 height 40"] {
        assert!(a.run(c), "{}", a.note);
    }
    assert!(a.run("sheet.unfold_view on"));
    let part = a.project.part;
    let far = |a: &App| picture(a, part).unwrap().points.iter().fold(f64::MIN, |m, q| m.max(q[0]));
    let short = far(&a);
    assert!(a.run("sheet.flange side 1 angle 90 height 60"), "{}", a.note);
    assert!((far(&a) - short - 20.0).abs() < 1e-9);
    // from above a click beside the folded part hits the wall that lies flat there
    a.view = crate::view::View::front();
    a.view.fit([80.0, 30.0, 0.0], 100.0, 0.35, (0.01, 50.0));
    let at = a.view.at(&[far(&a) - 5.0, 30.0, 2.0], 800, 600);
    let hit = a.pick_body_pub(at[0], at[1]).expect("the flat wall");
    assert_eq!(hit.0, part);
    assert!(hit.1 < a.part_of(part).unwrap().triangles.len());
    assert!(a.run("sheet.unfold_view off") && a.pick_body_pub(at[0], at[1]).is_none());
}

#[test]
fn bend_anim_opens_and_closes() {
    let mut a = app(true);
    assert!(a.run("ui sheet.bend_anim"), "{}", a.note);
    let (log, row) = (a.project.recipe().len(), a.project.part);
    let x = |a: &App| shown_as(a, row).unwrap().2;
    for (at, want) in [(0.0, 0.0), (1.0 / 2.25, 1.0), (0.5, 1.0), (1.0, 0.0)] {
        script(&mut a, &["anim", "at", &format!("{at}")]).unwrap();
        assert!((x(&a) - want).abs() < 1e-9, "{at}: {}", x(&a));
    }
    assert!(a.run("ui sheet.unfold_view"));
    assert_eq!(a.project.recipe().len(), log);
}

// the bends that move at the part x of the time: (priority, how far open)
fn moves(a: &App, x: f64, single: bool) -> Vec<(u32, f64)> {
    let part = a.project.part;
    let mut v = with_made(a, part, part, 0.0, |m| m.unfolder.moves(x, single)).unwrap();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn plate(cmds: &[&str]) -> App {
    let mut a = App::new(Settings::defaults());
    a.sized(1000, 700);
    for c in ["rect from 0 0 to 200 100", "sheet.plate thickness 2 radius 3 k 0.4"].iter().chain(cmds) {
        assert!(a.run(c), "{c}: {}", a.note);
    }
    a
}

fn priorities(a: &App) -> Vec<(usize, u32)> {
    a.part_doc().flanges_kept().0.iter().map(|f| (f.side, f.priority)).collect()
}

#[test]
fn a_tray_opens_its_rims_first_when_one_by_one() {
    let mut a = App::new(Settings::defaults());
    assert!(a.run("sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 80 50 bend 80 20"));
    assert_eq!(moves(&a, 0.5, true), [(1, 0.0), (1, 0.0), (1, 0.0), (1, 0.0), (2, 1.0), (2, 1.0), (2, 1.0), (2, 1.0)]);
    assert!(moves(&a, 0.5, false).iter().all(|m| m.1 == 0.5));
}

#[test]
fn without_a_word_the_priority_is_the_order_of_making() {
    let mut a = plate(&["sheet.flange side 3 angle 90 height 30", "sheet.flange sides 0,2 angle 90 height 20"]);
    assert_eq!(priorities(&a), [(0, 2), (2, 3), (3, 1)]);
    // a change of another value keeps the number, a removed flange leaves the others theirs
    assert!(a.run("sheet.flange side 3 height 40") && a.run("sheet.flange side 0 off") && a.run("sheet.flange side 1 angle 90 height 10"));
    assert_eq!(priorities(&a), [(1, 4), (2, 3), (3, 1)]);
    // the commands of an old project have no such word: they are read as they stand
    let text = a.project_text();
    assert!(!text.contains("priority"));
    let mut b = App::new(Settings::defaults());
    b.load(&text).unwrap();
    assert_eq!(priorities(&b), priorities(&a));
    // unfolding begins with the highest number, one after the other
    assert_eq!(moves(&a, 1.0 / 3.0, true), [(1, 0.0), (3, 0.0), (4, 1.0)]);
    assert_eq!(moves(&a, 2.0 / 3.0, true), [(1, 0.0), (3, 1.0), (4, 1.0)]);
}

#[test]
fn bends_of_one_priority_move_together() {
    let mut a = plate(&["sheet.flange side 0 angle 90 height 30 rim 10", "sheet.flange sides 1,3 angle 90 height 20 priority 2"]);
    assert_eq!(priorities(&a), [(0, 1), (1, 2), (3, 2)]);
    let q = moves(&a, 0.25, true);
    // the rim of side 0 goes with its wall
    assert_eq!(q, [(1, 0.0), (1, 0.0), (2, 0.5), (2, 0.5)]);
    assert_eq!(moves(&a, 0.75, true), [(1, 0.5), (1, 0.5), (2, 1.0), (2, 1.0)]);
    // a model value: in the log, back with undo, kept by save and open, and no other shape
    let (log, volume) = (a.project.recipe().len(), a.part_doc().part.as_ref().unwrap().volume);
    assert!(a.run("sheet.flange sides 1,3 priority=1") && a.note.contains("1: sides 0, 1, 3"), "{}", a.note);
    assert_eq!((a.project.recipe().len(), a.part_doc().part.as_ref().unwrap().volume), (log + 1, volume));
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!(priorities(&b), [(0, 1), (1, 1), (3, 1)]);
    assert!(a.run("undo"));
    assert_eq!(priorities(&a), [(0, 1), (1, 2), (3, 2)]);
    for bad in ["0", "1.5", "-1", "1000", "first", ""] {
        assert!(!a.run(&format!("sheet.flange side 0 priority {bad}")) && a.note.contains("whole number"), "{bad}: {}", a.note);
    }
    assert!(a.run("sheet.flat row \"Part.1\"") && a.note.contains("order of bending 1: side 0; 2: sides 1, 3"), "{}", a.note);
}

#[test]
fn the_flange_panel_shows_and_changes_the_priority() {
    let mut a = plate(&["sheet.flange side 0 angle 90 height 30", "sheet.flange side 1 angle 90 height 20"]);
    a.look_at_bodies();
    a.view = crate::view::View::front();
    a.view.fit([100.0, 50.0, 0.0], 120.0, 0.35, (0.01, 50.0));
    a.flange_start_mode(false);
    let click = |a: &mut App, at: [f64; 2]| {
        a.moved(at[0], at[1]);
        a.press(at[0], at[1], "left");
        a.release("left");
    };
    let side = |a: &App, x: f64, y: f64| {
        let q = a.view.at(&[x, y, 0.0], 1000, 700);
        [q[0], q[1]]
    };
    let button = |a: &App, what: &str| a.flange_boxes().into_iter().find(|b| b.4 == what).map(|b| [b.0 + b.2 / 2.0, b.1 + b.3 / 2.0]).unwrap();
    // side 2 has no flange yet: it would be the third
    let at = side(&a, 100.0, 100.0);
    click(&mut a, at);
    assert_eq!((a.flange().unwrap().side, a.flange().unwrap().priority), (Some(2), 3), "{}", a.note);
    a.frame();
    // the button - of the row, then OK
    let at = button(&a, "m9");
    click(&mut a, at);
    assert_eq!(a.flange().unwrap().priority, 2);
    a.key('\n');
    assert!(a.project.recipe().last().unwrap().ends_with(" priority 2"), "{:?}", a.project.recipe().last());
    assert_eq!(priorities(&a), [(0, 1), (1, 2), (2, 2)]);
    // the panel lies inside of the window
    let at = side(&a, 100.0, 100.0);
    click(&mut a, at);
    assert_eq!(a.flange().unwrap().priority, 2);
    assert!(a.flange_boxes().iter().all(|b| b.1 + b.3 <= 700.0));
}

#[test]
fn an_add_on_that_is_off_has_no_button_and_no_animation() {
    let mut a = app(true);
    assert!(a.run("sheet.unfold_view on"));
    a.unfold.run = None;
    assert!(a.run("sheet.bend_anim") && running(&a));
    assert!(a.run("set addons.sheet off"));
    assert!(!running(&a) && picture(&a, a.project.part).is_none());
    assert!(!a.run("sheet.bend_anim") && !a.run("sheet.unfold_view") && !a.run("ui sheet.bend_anim") && !running(&a));
    a.key(SHOW_KEY);
    assert!(!running(&a));
    for set in ["default", "direct"] {
        assert!(a.run(&format!("ribbon set {set}")));
        assert!(!a.ribbon.entries.iter().any(|e| e.run.contains("sheet.")), "{set}");
        assert!(a.run("set addons.sheet on"));
        for id in ["ui sheet.bend_anim", "ui sheet.unfold_view"] {
            assert!(a.ribbon.entries.iter().any(|e| e.run == id && !e.soon), "{set} {id}");
        }
        assert!(a.run("set addons.sheet off"));
    }
    // on again: the row is still flat
    assert!(a.run("set addons.sheet on") && picture(&a, a.project.part).is_some());
}

#[test]
fn a_new_project_shows_nothing_flat() {
    let mut a = app(false);
    assert!(a.run("sheet.unfold_view on"));
    clear(&mut a);
    assert!(!shown_flat(&a, a.project.part) && notes(&a).is_empty());
}

// the picture of the running animation at a part of its time
fn at(a: &mut App, x: f64) -> Canvas {
    script(a, &["anim", "at", &format!("{x}")]).unwrap();
    a.frame()
}

#[test]
fn the_processor_draws_only_the_edges_while_it_moves() {
    let mut a = app(true);
    a.view.fit([100.0, 60.0, 20.0], 200.0, 0.35, (0.01, 50.0));
    // the outline of the active part has another number of lines in every position
    a.set.put_quiet("view.active_outline", "off");
    assert!(a.run("sheet.unfold_view on"));
    let (first, half, last) = (at(&mut a, 0.0), at(&mut a, 0.5), at(&mut a, 1.0));
    let row = a.project.part;
    let edges = |a: &App| picture(a, row).unwrap().edges.len();
    script(&mut a, &["anim", "at", "0.5"]).unwrap();
    // the two ends are filled as every body, between them there are two triangles per edge line
    let full = |c: &Canvas| (c.solid.len() + c.lines.len()) / 18;
    // flat, the ends of the walls that the folded tray does not show are drawn as well
    assert!(full(&last) >= full(&first));
    // between the ends the triangles are gone: only lines are left of the sheet
    assert_eq!(full(&last) - full(&half), picture(&a, row).unwrap().triangles.len());
    assert!(full(&half) >= 2 * edges(&a) && half.moving.is_none());
    // a part that is shown flat and stands still is filled
    finish(&mut a);
    assert_eq!(full(&a.frame()), full(&last));
}

#[test]
fn the_card_keeps_the_mesh_and_gets_only_the_places() {
    let mut a = App::new(Settings::defaults());
    a.sized(1000, 700);
    for c in ["rect from 0 0 to 200 100", "sheet.plate thickness 2 radius 3 k 0.4", "sheet.flange side 0 angle 70 height 40 rim 15", "sheet.flange side 1 angle 90 height 20"] {
        assert!(a.run(c), "{}", a.note);
    }
    a.corner();
    a.view.fit([100.0, 50.0, 10.0], 150.0, 0.35, (0.01, 50.0));
    (a.unfold.live, a.unfold.card) = (true, true);
    assert!(a.run("sheet.unfold_view on"));
    let row = a.project.part;
    // the two ends are drawn like every body
    assert!(at(&mut a, 0.0).moving.is_none() && at(&mut a, 1.0).moving.is_none());
    let (p, q) = (at(&mut a, 0.3).moving.unwrap(), at(&mut a, 0.6).moving.unwrap());
    assert!(p.id == q.id && Rc::ptr_eq(&p.mesh, &q.mesh) && p.zones != q.zones);
    // what the card works out from it (the function `place` of the shader) are the points of the
    // picture the processor makes, in window pixels
    let world = picture(&a, row).unwrap();
    let spots = world.triangles.iter().flatten().map(|i| a.view.at(&world.points[*i as usize], 1000, 700));
    let [t, k, ..] = q.look[1];
    let all = q.look[0][3];
    let mut far = 0.0f32;
    for (v, want) in q.mesh.0.chunks_exact(crate::gpu_bones::TRI).zip(spots) {
        let z = &q.zones[v[4] as usize];
        let along = v[0] + (v[1] - v[0]) * all;
        let (y, n) = if z[3] == 0.0 {
            (v[2], v[3])
        } else {
            let hi = if z[3] > 0.0 { v[3] } else { t - v[3] };
            let (e, g) = (t * (1.0 - k) - hi, v[2] * z[7]);
            let high = hi + z[11] / z[7] * 2.0 * (g / 2.0).sin().powi(2) + e * (1.0 - g.cos());
            (z[11] / z[7] * g.sin() + e * g.sin(), if z[3] > 0.0 { high } else { t - high })
        };
        for i in 0..3 {
            far = far.max((z[i] + along * z[4 + i] + y * z[8 + i] + n * z[12 + i] - want[i] as f32).abs());
        }
    }
    assert!(far < 0.01, "{far} pixels");
    // the layers over the faces: green while it is only active; the clicked face has its own colour
    let rgb = |c: u32| [16, 8, 0].map(|s| ((c >> s) & 255) as f32 / 255.0);
    (a.picked, a.face) = (None, None);
    a.picks.clear();
    let l = at(&mut a, 0.4).moving.unwrap().look;
    assert_eq!((&l[7][..3], l[7][3], l[8][0]), (&rgb(a.col("active"))[..], 0.05, -1.0));
    a.face = Some((row, 0));
    let l = at(&mut a, 0.4).moving.unwrap().look;
    assert_eq!((&l[7][..3], l[8][1], &l[9][..3]), (&rgb(a.col("active"))[..], a.set.n("view.selected_last_opacity") as f32, &rgb(a.col("selected_last"))[..]));
    a.face = None;
    // a changed part is another mesh
    assert!(a.run("sheet.flange side 1 height 30") && a.run("sheet.bend_anim"));
    let r = at(&mut a, 0.2).moving.unwrap();
    assert_ne!(r.id, q.id);
}

#[test]
fn the_card_gets_the_colours_of_the_edge_faces() {
    let mut a = App::new(Settings::defaults());
    a.sized(1000, 700);
    for c in ["sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 80 50"] {
        assert!(a.run(c), "{}", a.note);
    }
    (a.unfold.live, a.unfold.card) = (true, true);
    a.set.put_quiet("sheet.square_tolerance_deg", "0");
    assert!(a.run("sheet.unfold_view on"));
    let row = a.project.part;
    // what the shader makes of the number (gpu_bones.rs, vs_sheet), against the colours of the other painters
    let check = |a: &mut App| {
        let m = at(a, 0.4).moving.unwrap();
        let want: HashMap<u32, u32> = a.edge_colours(row).into_iter().collect();
        let faces = &picture(a, row).unwrap().face_of;
        let mut seen = [0; 2];
        for (v, f) in m.mesh.0.chunks_exact(crate::gpu_bones::TRI * 3).zip(faces) {
            let red = v[4].fract();
            assert!(v[4] < 255.0 && (v[4].floor() as usize) < m.zones.len());
            let color: Vec<f32> = match red > 0.1 {
                true => (0..3).map(|i| m.look[10][i] + (m.look[11][i] - m.look[10][i]) * ((red - 0.125) / 0.75).clamp(0.0, 1.0)).collect(),
                false => m.look[3][..3].to_vec(),
            };
            let should = want.get(f).copied().unwrap_or(a.color_of(row));
            for (i, s) in [16, 8, 0].into_iter().enumerate() {
                assert!((color[i] * 255.0 - ((should >> s) & 255) as f32).abs() < 1.1, "face {f}: {color:?} {should:06x}");
            }
            seen[usize::from(red > 0.1)] += 1;
        }
        (m.id, seen)
    };
    let (id, seen) = check(&mut a);
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
    // the same colours: the same mesh; other ones: another mesh
    assert_eq!(check(&mut a).0, id);
    a.set.put_quiet("sheet.edge_colors", "off");
    let (other, seen) = check(&mut a);
    assert!(other != id && seen[1] == 0);
}
